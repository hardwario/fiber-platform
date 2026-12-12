//! The power source and the two voltages, from the south bridge's raw counts
//! (`docs/firmware/south-link.md`, `Status`).

use std::ops::RangeInclusive;

use fiber_protocol::south::Status;

/// The full scale of the 12-bit ADC.
const FULL_SCALE: f64 = 4095.0;
/// The supply at which `VREFINT_CAL` was measured.
const CAL_SUPPLY: f64 = 3.0;

/// The south bridge's supply, the CM4's 3.3 V rail, as its reference may read it. Outside, the
/// reference reads wrong, and every voltage with it: with the reference switched off by a fault
/// in the firmware, a FIBER worked out 3.69 V on PoE and 21.1 V on its battery, and showed the
/// battery at 20.85 V; with it on, 3.30 V on both (2026-12-12, T66). 3.6 V is also the most the
/// STM32C031 is made for.
pub const SUPPLY: RangeInclusive<f64> = 3.0..=3.6;

/// The input above which the FIBER is on PoE; and below which it is on its battery. Between the
/// two the source stays what it was, so it does not flap.
pub const POE_ABOVE: f64 = 10.5;
pub const BATTERY_BELOW: f64 = 9.0;

/// How many readings are averaged (one a second). One count on the input's divider is about
/// 5 mV, and on a FIBER the input spread over 0.13 V (28 counts) from reading to reading
/// (2026-11-19), so a single reading moved by more than 0.05 V every few seconds. With 8, losing
/// PoE still shows within 3 readings.
pub const AVERAGED: usize = 8;

/// The two voltages, in volts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volts {
    pub input: f64,
    pub battery: f64,
}

/// Below this the battery is not there: a Li-Ion cell that works never reads under 2.5 V. With no
/// cell fitted the FIBER on the bench read 1.7 V (2026-11-19), about 10 % high, as the reference
/// was switched off then (T66).
pub const NO_BATTERY_BELOW: f64 = 2.0;

impl Volts {
    /// The battery's voltage, or none when no cell is fitted (or it is dead).
    pub fn cell(&self) -> Option<f64> {
        (self.battery >= NO_BATTERY_BELOW).then_some(self.battery)
    }
}

/// The south bridge's supply in volts, from the reference's count and its calibration. `None`
/// without either.
pub fn supply(status: &Status, vrefint_cal: u16) -> Option<f64> {
    (status.vref != 0 && vrefint_cal != 0)
        .then(|| CAL_SUPPLY * f64::from(vrefint_cal) / f64::from(status.vref))
}

/// The counts in volts: the supply from the reference and its calibration, each pin from its
/// count, the battery through 68 k / 68 k, the input through 330 k / 68 k. `None` without a
/// reference count or a calibration, and with a supply outside [`SUPPLY`]: no voltage is better
/// than an impossible one.
pub fn volts(status: &Status, vrefint_cal: u16) -> Option<Volts> {
    let supply = supply(status, vrefint_cal).filter(|supply| SUPPLY.contains(supply))?;
    let pin = |count: u16| f64::from(count) * supply / FULL_SCALE;
    Some(Volts {
        input: pin(status.vin) * 398.0 / 68.0,
        battery: pin(status.vbat) * 2.0,
    })
}

/// The last [`AVERAGED`] readings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Average {
    readings: [Option<Volts>; AVERAGED],
    next: usize,
}

impl Average {
    /// Takes a reading; returns the average of the ones kept.
    pub fn add(&mut self, volts: Volts) -> Volts {
        self.readings[self.next] = Some(volts);
        self.next = (self.next + 1) % AVERAGED;
        let kept: Vec<Volts> = self.readings.iter().flatten().copied().collect();
        let n = kept.len() as f64;
        Volts {
            input: kept.iter().map(|v| v.input).sum::<f64>() / n,
            battery: kept.iter().map(|v| v.battery).sum::<f64>() / n,
        }
    }

    /// Forgets the readings: the next one starts afresh.
    pub fn clear(&mut self) {
        *self = Average::default();
    }
}

/// Where the power comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Poe,
    Battery,
    /// The south bridge does not answer, its reference reads wrong, or the board has no
    /// dividers.
    Unknown,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Poe => "poe",
            Source::Battery => "battery",
            Source::Unknown => "unknown",
        }
    }
}

/// The source and the voltages as the agent shows them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Power {
    pub source: Source,
    pub volts: Option<Volts>,
}

impl Default for Power {
    fn default() -> Self {
        Power {
            source: Source::Unknown,
            volts: None,
        }
    }
}

impl Power {
    /// Takes new voltages (`None`: none to be had). Returns the new source when it changed
    /// between PoE and battery, for `power/event`.
    pub fn update(&mut self, volts: Option<Volts>) -> Option<Source> {
        self.volts = volts;
        let before = self.source;
        self.source = match (volts, before) {
            (None, _) => Source::Unknown,
            (Some(v), _) if v.input >= POE_ABOVE => Source::Poe,
            (Some(v), _) if v.input < BATTERY_BELOW => Source::Battery,
            // In between: as it was; from unknown, by the middle.
            (Some(_), Source::Poe | Source::Battery) => before,
            (Some(v), Source::Unknown) if v.input >= (POE_ABOVE + BATTERY_BELOW) / 2.0 => Source::Poe,
            (Some(_), Source::Unknown) => Source::Battery,
        };
        let changed = matches!(
            (before, self.source),
            (Source::Poe, Source::Battery) | (Source::Battery, Source::Poe)
        );
        changed.then_some(self.source)
    }

    /// Whether `volts` differ from the ones shown by more than 0.05 V.
    pub fn moved(&self, volts: Option<Volts>) -> bool {
        match (self.volts, volts) {
            (Some(a), Some(b)) => (a.input - b.input).abs() > 0.05 || (a.battery - b.battery).abs() > 0.05,
            (a, b) => a.is_some() != b.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(vbat: u16, vin: u16, vref: u16) -> Status {
        Status {
            vbat,
            vin,
            vref,
            ..Status::default()
        }
    }

    #[test]
    fn counts_to_volts() {
        // A supply of 3.3 V: the reference reads 3.0 / 3.3 of its calibration.
        let cal = 1655;
        let vref = (f64::from(cal) * 3.0 / 3.3).round() as u16;
        let v = volts(&status(2544, 862, vref), cal).unwrap();
        assert!((v.battery - 4.10).abs() < 0.01, "{v:?}");
        assert!((v.input - 4.06).abs() < 0.01, "{v:?}");
        let v = volts(&status(0, 2557, vref), cal).unwrap();
        assert!((v.input - 12.05).abs() < 0.02, "{v:?}");
        assert_eq!(volts(&status(1, 1, 0), cal), None);
        assert_eq!(volts(&status(1, 1, 1500), 0), None);
    }

    #[test]
    fn a_wrong_reference_shows_no_volts() {
        // The counts of `fiber-19cb4010` (2026-12-12, T66). With the reference switched off by
        // the firmware: the battery would have shown 20.85 V, and 3.65 V on PoE.
        let cal = 1662;
        let battery = status(2005, 10, 236);
        assert!((supply(&battery, cal).unwrap() - 21.1).abs() < 0.1);
        assert_eq!(volts(&battery, cal), None);
        let poe = status(2033, 2560, 1353);
        assert!((supply(&poe, cal).unwrap() - 3.69).abs() < 0.01);
        assert_eq!(volts(&poe, cal), None);
        // With it on.
        let v = volts(&status(2020, 2560, 1512), cal).unwrap();
        assert!((v.input - 12.07).abs() < 0.01, "{v:?}");
        assert!((v.battery - 3.25).abs() < 0.01, "{v:?}");
        let v = volts(&status(1957, 4, 1514), cal).unwrap();
        assert!((v.battery - 3.15).abs() < 0.01, "{v:?}");
        assert!(v.input < 0.05, "{v:?}");
        // The edges.
        let at = |supply: f64| (f64::from(cal) * 3.0 / supply).round() as u16;
        assert!(volts(&status(1, 1, at(3.01)), cal).is_some());
        assert!(volts(&status(1, 1, at(3.59)), cal).is_some());
        assert_eq!(volts(&status(1, 1, at(2.95)), cal), None);
        assert_eq!(volts(&status(1, 1, at(3.65)), cal), None);
    }

    fn input(v: f64) -> Option<Volts> {
        Some(Volts {
            input: v,
            battery: 4.0,
        })
    }

    #[test]
    fn the_source_does_not_flap() {
        let mut power = Power::default();
        assert_eq!(power.update(input(12.0)), None, "unknown to PoE is no event");
        assert_eq!(power.source, Source::Poe);
        assert_eq!(power.update(input(9.5)), None, "in between: as it was");
        assert_eq!(power.update(input(8.0)), Some(Source::Battery));
        assert_eq!(power.update(input(10.0)), None);
        assert_eq!(power.source, Source::Battery);
        assert_eq!(power.update(input(11.0)), Some(Source::Poe));
        assert_eq!(power.update(None), None);
        assert_eq!(power.source, Source::Unknown);
    }

    #[test]
    fn readings_are_averaged() {
        let mut average = Average::default();
        let at = |input| Volts { input, battery: 4.0 };
        assert_eq!(average.add(at(13.0)).input, 13.0);
        assert!((average.add(at(13.2)).input - 13.1).abs() < 1e-9);
        // Noise of 0.13 V around 12.1 V moves the average by less than 0.05 V.
        let mut average = Average::default();
        let mut power = Power::default();
        power.update(Some(average.add(at(12.1))));
        for i in 0..40 {
            let noisy = 12.1 + if i % 2 == 0 { 0.065 } else { -0.065 };
            let shown = average.add(at(noisy));
            assert!(!power.moved(Some(shown)), "reading {i}: {shown:?}");
        }
        // PoE gone: the battery shows within 3 readings.
        let mut events = Vec::new();
        for _ in 0..3 {
            events.extend(power.update(Some(average.add(at(0.0)))));
        }
        assert_eq!(events, [Source::Battery]);
        average.clear();
        assert_eq!(average.add(at(4.0)).input, 4.0);
    }

    #[test]
    fn no_cell_below_two_volts() {
        let v = |battery| Volts {
            input: 12.07,
            battery,
        };
        assert_eq!(v(1.7).cell(), None);
        assert_eq!(v(1.99).cell(), None);
        assert_eq!(v(2.0).cell(), Some(2.0));
        assert_eq!(v(4.11).cell(), Some(4.11));
    }

    #[test]
    fn small_moves_are_not_news() {
        let mut power = Power::default();
        power.update(input(12.0));
        assert!(!power.moved(input(12.04)));
        assert!(power.moved(input(12.1)));
        assert!(power.moved(None));
    }
}
