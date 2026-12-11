//! Generator position: timestamp and sequence packed as one linear counter
//!
//! The position is `timestamp << sequence_bits | sequence`, so the position after
//! the last sequence of a millisecond is sequence 0 of the next millisecond. This
//! makes "next ID, spilling into the next millisecond when this one is full" a
//! plain `+ 1`, which lets generation reserve IDs with a single `fetch_add`.

/// A generator position for a given number of sequence bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    raw: u64,
    seq_bits: u8,
}

impl State {
    /// Create a position from timestamp and sequence
    #[cfg(test)]
    pub const fn new(timestamp: u64, sequence: u16, seq_bits: u8) -> Self {
        Self { raw: (timestamp << seq_bits) | (sequence as u64), seq_bits }
    }

    /// Wrap a raw position read from the atomic state
    #[inline]
    pub const fn from_raw(raw: u64, seq_bits: u8) -> Self {
        Self { raw, seq_bits }
    }

    /// Extract timestamp from position
    #[inline]
    pub const fn timestamp(self) -> u64 {
        self.raw >> self.seq_bits
    }

    /// Extract sequence from position
    #[inline]
    #[allow(clippy::cast_possible_truncation)] // masked to at most 16 bits
    pub const fn sequence(self) -> u16 {
        (self.raw & ((1 << self.seq_bits) - 1)) as u16
    }

    /// Get the raw position
    #[cfg(test)]
    pub const fn raw(self) -> u64 {
        self.raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_roundtrip() {
        let ts = 123_456_789u64;
        let seq = 4095u16;
        let state = State::new(ts, seq, 12);

        assert_eq!(state.timestamp(), ts);
        assert_eq!(state.sequence(), seq);
    }

    #[test]
    fn test_state_max_values() {
        let max_ts = (1u64 << 48) - 1;
        let max_seq = u16::MAX;
        let state = State::new(max_ts, max_seq, 16);

        assert_eq!(state.timestamp(), max_ts);
        assert_eq!(state.sequence(), max_seq);
    }

    #[test]
    fn test_state_zero() {
        let state = State::new(0, 0, 12);
        assert_eq!(state.raw(), 0);
        assert_eq!(state.timestamp(), 0);
        assert_eq!(state.sequence(), 0);
    }

    #[test]
    fn test_last_sequence_plus_one_is_next_millisecond() {
        for seq_bits in [6, 12, 16] {
            let max_seq = u16::try_from((1u32 << seq_bits) - 1).unwrap();
            let last = State::new(41, max_seq, seq_bits);
            let next = State::from_raw(last.raw() + 1, seq_bits);
            assert_eq!(next, State::new(42, 0, seq_bits));
        }
    }
}
