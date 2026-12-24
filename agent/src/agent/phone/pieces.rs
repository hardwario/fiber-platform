//! A message in pieces (`docs/ble.md`, "Messages in pieces"): one header byte, then the next part
//! of the message. Bit 7 of the header is set on the last piece, bit 6 on the first, and bits 0 to
//! 5 count the pieces from 0, going on from 63 to 0.

/// The longest message, either way.
pub const MESSAGE_AT_MOST: usize = 4096;

/// The smallest ATT MTU, before the phone asks for more.
pub const MTU_AT_LEAST: usize = 23;

const LAST: u8 = 0x80;
const FIRST: u8 = 0x40;
const NUMBER: u8 = 0x3f;

/// How much of a message one piece carries at this MTU: the MTU less 3 (the ATT header), less the
/// piece's own byte.
pub fn room(mtu: usize) -> usize {
    mtu.max(MTU_AT_LEAST) - 3 - 1
}

/// Cuts a message into pieces for an MTU. An empty message is one piece with only its header.
pub fn cut(message: &[u8], mtu: usize) -> Vec<Vec<u8>> {
    let room = room(mtu);
    let parts: Vec<&[u8]> = if message.is_empty() {
        vec![&[]]
    } else {
        message.chunks(room).collect()
    };
    let count = parts.len();
    parts
        .into_iter()
        .enumerate()
        .map(|(n, part)| {
            let mut header = (n % 64) as u8;
            if n == 0 {
                header |= FIRST;
            }
            if n + 1 == count {
                header |= LAST;
            }
            let mut piece = Vec::with_capacity(part.len() + 1);
            piece.push(header);
            piece.extend_from_slice(part);
            piece
        })
        .collect()
}

/// Joins pieces into messages. A first piece starts a new message, and whatever came before and did
/// not end is dropped; so is a message longer than [`MESSAGE_AT_MOST`], and one with a piece
/// missing.
#[derive(Debug, Default)]
pub struct Joiner {
    /// The message so far, and the number the next piece must carry; none between messages.
    open: Option<(Vec<u8>, u8)>,
}

impl Joiner {
    /// Takes a piece: a whole message when it was the last one.
    pub fn take(&mut self, piece: &[u8]) -> Option<Vec<u8>> {
        let (&header, part) = piece.split_first()?;
        if header & FIRST != 0 {
            self.open = Some((Vec::new(), 0));
        }
        let (mut message, next) = self.open.take()?;
        if header & NUMBER != next || message.len() + part.len() > MESSAGE_AT_MOST {
            return None;
        }
        message.extend_from_slice(part);
        if header & LAST != 0 {
            return Some(message);
        }
        self.open = Some((message, (next + 1) & NUMBER));
        None
    }

    /// Drops what is half joined: the link went.
    pub fn clear(&mut self) {
        self.open = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_message_is_one_piece() {
        let pieces = cut(br#"{"id":"a1"}"#, 23);
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0][0], LAST | FIRST);
        assert_eq!(&pieces[0][1..], br#"{"id":"a1"}"#);
    }

    #[test]
    fn four_kilobytes_at_the_smallest_mtu_are_216_pieces() {
        // docs/ble.md: 216 pieces of 19 bytes.
        let message = vec![b'x'; MESSAGE_AT_MOST];
        let pieces = cut(&message, 23);
        assert_eq!(pieces.len(), 216);
        assert!(pieces.iter().all(|p| p.len() <= 20));
        assert_eq!(pieces[0][0], FIRST);
        assert_eq!(pieces[63][0], 63);
        assert_eq!(pieces[64][0], 0, "the number goes on from 63 to 0");
        assert_eq!(pieces[215][0], LAST | (215 % 64) as u8);
    }

    #[test]
    fn cut_and_joined_again() {
        for mtu in [23, 24, 100, 185, 247, 517] {
            for len in [0, 1, 18, 19, 20, 500, MESSAGE_AT_MOST] {
                let message: Vec<u8> = (0..len).map(|n| (n % 251) as u8).collect();
                let mut joiner = Joiner::default();
                let pieces = cut(&message, mtu);
                let (last, rest) = pieces.split_last().unwrap();
                for piece in rest {
                    assert!(piece.len() <= mtu - 3);
                    assert_eq!(joiner.take(piece), None);
                }
                assert_eq!(joiner.take(last), Some(message), "mtu {mtu}, {len} bytes");
            }
        }
    }

    #[test]
    fn a_first_piece_drops_what_came_before() {
        let mut joiner = Joiner::default();
        let long = cut(&[b'a'; 40], 23);
        assert_eq!(joiner.take(&long[0]), None);
        assert_eq!(joiner.take(&[FIRST | LAST, b'b']), Some(b"b".to_vec()));
        // The rest of the dropped message starts nothing.
        assert_eq!(joiner.take(&long[1]), None);
        assert_eq!(joiner.take(&long[2]), None);
    }

    #[test]
    fn a_missing_piece_drops_the_message() {
        let mut joiner = Joiner::default();
        let pieces = cut(&[b'a'; 60], 23);
        assert_eq!(pieces.len(), 4);
        assert_eq!(joiner.take(&pieces[0]), None);
        assert_eq!(joiner.take(&pieces[2]), None);
        assert_eq!(joiner.take(&pieces[3]), None);
        // The next message comes through.
        assert_eq!(joiner.take(&[FIRST | LAST]), Some(Vec::new()));
    }

    #[test]
    fn too_long_is_dropped() {
        let mut joiner = Joiner::default();
        let pieces = cut(&vec![b'a'; MESSAGE_AT_MOST + 1], 23);
        assert!(pieces.iter().all(|p| joiner.take(p).is_none()));
    }

    #[test]
    fn nothing_but_noise() {
        let mut joiner = Joiner::default();
        assert_eq!(joiner.take(&[]), None);
        assert_eq!(joiner.take(&[LAST, b'x']), None, "a last piece with no first");
        assert_eq!(joiner.take(&[3, b'x']), None);
    }
}
