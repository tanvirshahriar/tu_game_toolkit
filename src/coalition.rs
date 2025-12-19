use crate::error::{Result, TUGameError};

/// Player identifiers are 0-based indices.
pub type PlayerId = usize;

/// A coalition represented as a bitmask over players {0..n-1}.
///
/// Bit i is 1 iff player i ∈ coalition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Coalition {
    mask: u64,
    n: usize,
}

impl Coalition {
    /// Create a coalition from a raw bitmask; validates that bits above n are not set.
    pub fn new(mask: u64, n: usize) -> Result<Self> {
        if !(1..=63).contains(&n) {
            return Err(TUGameError::InvalidPlayerCount(n));
        }
        let allowed_mask = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
        if mask & !allowed_mask != 0 {
            return Err(TUGameError::InvalidCoalitionMask { mask, n });
        }
        Ok(Self { mask, n })
    }

    /// Empty coalition ∅.
    pub fn empty(n: usize) -> Self {
        Self { mask: 0, n }
    }

    /// Grand coalition N.
    pub fn grand(n: usize) -> Self {
        Self { mask: (1u64 << n) - 1, n }
    }

    pub fn n(&self) -> usize { self.n }

    pub fn mask(&self) -> u64 { self.mask }

    /// Returns true iff player `i` is in the coalition.
    pub fn contains(&self, i: PlayerId) -> Result<bool> {
        if i >= self.n {
            return Err(TUGameError::PlayerOutOfRange(i, self.n));
        }
        Ok((self.mask & (1u64 << i)) != 0)
    }

    /// Returns coalition size |S|.
    pub fn size(&self) -> usize {
        self.mask.count_ones() as usize
    }

    /// Add a player to the coalition.
    pub fn with_player(&self, i: PlayerId) -> Result<Self> {
        if i >= self.n { return Err(TUGameError::PlayerOutOfRange(i, self.n)); }
        Ok(Self { mask: self.mask | (1u64 << i), n: self.n })
    }

    /// Remove a player from the coalition.
    pub fn without_player(&self, i: PlayerId) -> Result<Self> {
        if i >= self.n { return Err(TUGameError::PlayerOutOfRange(i, self.n)); }
        Ok(Self { mask: self.mask & !(1u64 << i), n: self.n })
    }

    /// Iterate player ids in this coalition.
    pub fn players(&self) -> impl Iterator<Item = PlayerId> + '_ {
        (0..self.n).filter(|&i| (self.mask & (1u64 << i)) != 0)
    }
}
