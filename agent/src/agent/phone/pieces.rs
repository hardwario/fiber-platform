//! Messages in pieces (`docs/ble.md`, "Messages in pieces"): one byte in front of each piece says
//! whether it is the first or the last, and its number.

/// The longest message, in bytes.
pub const MAX_MESSAGE: usize = 4096;
/// The MTU every link has at least.
pub const SMALLEST_MTU: usize = 23;
/// The longest value a characteristic can have, whatever the MTU.
const MAX_VALUE: usize = 512;

const LAST: u8 = 0x80;
const FIRST: u8 = 0x40;
const NUMBER: u8 = 0x3F;

/// Cuts a message for a link with this MTU.
pub fn cut(message: &[u8], mtu: usize) -> Vec<Vec<u8>> {
    let room = (mtu.max(SMALLEST_MTU) - 3).min(MAX_VALUE) - 1;
    let count = message.len().div_ceil(room).max(1);
    (0..count)
        .map(|n| {
            let mut head = (n % 64) as u8;
            if n == 0 {
                head |= FIRST;
            }
            if n + 1 == count {
                head |= LAST;
            }
            let part = message.iter().skip(n * room).take(room);
            std::iter::once(head).chain(part.copied()).collect()
        })
        .collect()
}

/// Joins the pieces of one message after another.
#[derive(Debug, Default)]
pub struct Join {
    /// What came so far, and the number the next piece must have; none between two messages, or
    /// after one that was dropped.
    open: Option<(Vec<u8>, u8)>,
}

impl Join {
    /// Takes a piece; gives the message when it was the last one. A message with a piece missing or
    /// longer than [`MAX_MESSAGE`] is dropped.
    pub fn push(&mut self, piece: &[u8]) -> Option<Vec<u8>> {
        let (&head, part) = piece.split_first()?;
        let number = head & NUMBER;
        let mut message = match self.open.take() {
            _ if head & FIRST != 0 => Vec::new(),
            Some((message, next)) if next == number => message,
            _ => return None,
        };
        if message.len() + part.len() > MAX_MESSAGE {
            return None;
        }
        message.extend_from_slice(part);
        if head & LAST != 0 {
            return Some(message);
        }
        self.open = Some((message, (number + 1) & NUMBER));
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(pieces: &[Vec<u8>]) -> Option<Vec<u8>> {
        let mut join = Join::default();
        let mut messages: Vec<_> = pieces.iter().filter_map(|piece| join.push(piece)).collect();
        assert!(messages.len() <= 1);
        messages.pop()
    }

    #[test]
    fn a_short_message_is_one_piece() {
        assert_eq!(cut(b"{}", 23), [b"\xC0{}".to_vec()]);
        assert_eq!(cut(b"", 23), [vec![0xC0]]);
        assert_eq!(joined(&cut(b"{}", 23)).unwrap(), b"{}");
    }

    #[test]
    fn long_messages_at_every_mtu() {
        let message: Vec<u8> = (0..MAX_MESSAGE).map(|n| (n % 251) as u8).collect();
        // As the document counts them: 216 pieces of 19 bytes at the smallest MTU.
        let pieces = cut(&message, 23);
        assert_eq!(pieces.len(), 216);
        assert_eq!(pieces[0].len(), 20);
        assert_eq!(pieces[0][0], 0x40);
        assert_eq!(pieces[63][0], 63);
        assert_eq!(pieces[64][0], 0, "the number starts again after 63");
        assert_eq!(pieces[215][0], 0x80 | (215 % 64));
        for mtu in [0, 23, 24, 185, 247, 517, 65535] {
            let pieces = cut(&message, mtu);
            assert!(
                pieces
                    .iter()
                    .all(|p| p.len() <= mtu.max(23) - 3 && p.len() <= 512)
            );
            assert_eq!(joined(&pieces).unwrap(), message, "MTU {mtu}");
        }
    }

    #[test]
    fn what_is_dropped() {
        let pieces = cut(&[7; 60], 23);
        assert_eq!(pieces.len(), 4);
        // One piece missing, one twice, the first missing.
        assert_eq!(
            joined(&[pieces[0].clone(), pieces[2].clone(), pieces[3].clone()]),
            None
        );
        assert_eq!(joined(&[pieces[0].clone(), pieces[0][..].into()]), None);
        assert_eq!(joined(&pieces[1..]), None);
        // Longer than 4 KB.
        let long = cut(&[7; MAX_MESSAGE + 1], 23);
        assert_eq!(joined(&long), None);
        let mut join = Join::default();
        assert_eq!(join.push(&[]), None);
        // A first piece starts a new message, whatever came before.
        assert_eq!(join.push(&pieces[0]), None);
        assert_eq!(join.push(b"\xC0{}").unwrap(), b"{}");
    }
}
