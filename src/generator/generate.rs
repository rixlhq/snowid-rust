//! ID generation logic
//!
//! The generator state is a linear position (see `state`): the position after a
//! millisecond's last sequence is the next millisecond's sequence 0. Logical
//! generation therefore reserves IDs with a single `fetch_add`, which never fails
//! or retries under contention. Only catching up with wall-clock time, and the
//! wall-clock-only `try_*` methods (which must never run ahead), compare-and-swap.
//!
//! All atomics use `Relaxed` ordering: the state is the only shared data, and
//! uniqueness and monotonicity follow from the single modification order of that
//! one atomic, which read-modify-write operations always observe at its latest value.

use std::sync::atomic::Ordering::Relaxed;

use super::SnowID;
use super::state::State;

/// Error returned by non-blocking generation APIs when the current millisecond is exhausted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TryGenerateError {
    /// Timestamp whose sequence space is exhausted.
    pub timestamp: u64,
}

impl SnowID {
    /// Generate a new `SnowID` without waiting for wall-clock time on sequence exhaustion.
    ///
    /// When the current millisecond has no remaining sequence values, this method advances the
    /// generator's logical timestamp and returns immediately. The timestamp component can run
    /// ahead of wall-clock time under sustained overload.
    #[inline]
    pub fn generate(&self) -> u64 {
        let floor = self.floor(self.now_ms());
        let next = self.state.fetch_add(1, Relaxed) + 1;
        // Behind wall-clock time: the position just taken is in a past millisecond.
        // It is simply skipped (nobody else can get it) and the generator catches up.
        let position = if next >= floor { next } else { self.catch_up(floor, 1) };
        self.id_at(position)
    }

    /// Try to generate a new `SnowID` without waiting for the next millisecond.
    ///
    /// This returns an error instead of spinning or sleeping when the current
    /// millisecond has no remaining sequence values.
    ///
    /// # Errors
    ///
    /// Returns [`TryGenerateError`] when the current millisecond's sequence space
    /// is exhausted.
    #[inline]
    pub fn try_generate(&self) -> Result<u64, TryGenerateError> {
        let mut current = self.state.load(Relaxed);
        loop {
            let now = self.now_ms();
            let next = (current + 1).max(self.floor(now));
            if self.position(next).timestamp() > now {
                return Err(TryGenerateError { timestamp: self.position(current).timestamp() });
            }
            match self.state.compare_exchange_weak(current, next, Relaxed, Relaxed) {
                Ok(_) => return Ok(self.id_at(next)),
                Err(actual) => current = actual,
            }
        }
    }

    /// Generate as many IDs as can be reserved immediately into `out`.
    ///
    /// Returns the number of IDs written. This method never waits for the next
    /// millisecond; callers can retry later when fewer than `out.len()` IDs are
    /// returned.
    #[inline]
    pub fn try_generate_batch(&self, out: &mut [u64]) -> usize {
        let Some(wanted) = Self::count(out) else {
            return 0;
        };
        let mut current = self.state.load(Relaxed);
        loop {
            let now = self.now_ms();
            let first = (current + 1).max(self.floor(now));
            let last_of_now = self.floor(now + 1) - 1;
            if first > last_of_now {
                return 0;
            }
            let last = last_of_now.min(first + wanted - 1);
            match self.state.compare_exchange_weak(current, last, Relaxed, Relaxed) {
                Ok(_) => {
                    // At most one millisecond of sequences, which always fits in `usize`.
                    let written = usize::try_from(last - first + 1).unwrap_or(out.len());
                    self.fill(&mut out[..written], first);
                    return written;
                },
                Err(actual) => current = actual,
            }
        }
    }

    /// Fill `out` with `SnowIDs` without waiting for wall-clock time on sequence exhaustion.
    ///
    /// This reserves a logical timestamp range with one atomic state update, then fills the full
    /// buffer. The timestamp component can run ahead of wall-clock time under sustained overload.
    #[inline]
    pub fn generate_batch(&self, out: &mut [u64]) {
        let Some(count) = Self::count(out) else {
            return;
        };
        let floor = self.floor(self.now_ms());
        // Check before reserving so a batch never takes (and discards) positions
        // behind wall-clock time. The state never decreases, so a position at or
        // past `floor` stays valid for the `fetch_add` that follows.
        let first = if self.state.load(Relaxed) + 1 >= floor {
            self.state.fetch_add(count, Relaxed) + 1
        } else {
            self.catch_up(floor, count)
        };
        self.fill(out, first);
    }

    /// Reserves `count` positions for a generator that is behind wall-clock time,
    /// starting at `floor` (the current millisecond's sequence 0). Returns the first.
    fn catch_up(&self, floor: u64, count: u64) -> u64 {
        let mut current = self.state.load(Relaxed);
        loop {
            let first = (current + 1).max(floor);
            match self.state.compare_exchange_weak(current, first + count - 1, Relaxed, Relaxed) {
                Ok(_) => return first,
                // Another thread caught up: plain reservation is valid again.
                Err(actual) if actual + 1 >= floor => return self.state.fetch_add(count, Relaxed) + 1,
                Err(actual) => current = actual,
            }
        }
    }

    #[inline]
    fn fill(&self, out: &mut [u64], first: u64) {
        for (position, id) in (first..).zip(out.iter_mut()) {
            *id = self.id_at(position);
        }
    }

    /// Number of IDs `out` asks for, or `None` when it is empty.
    #[inline]
    fn count(out: &[u64]) -> Option<u64> {
        u64::try_from(out.len()).ok().filter(|&count| count > 0)
    }

    /// First position of millisecond `timestamp`.
    #[inline]
    const fn floor(&self, timestamp: u64) -> u64 {
        timestamp << self.seq_bits
    }

    #[inline]
    const fn position(&self, raw: u64) -> State {
        State::from_raw(raw, self.seq_bits)
    }

    #[inline]
    const fn id_at(&self, position: u64) -> u64 {
        let position = self.position(position);
        self.assemble_id(position.timestamp(), position.sequence())
    }
}
