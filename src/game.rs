use crate::coalition::{Coalition, PlayerId};
use crate::error::{Result, TUGameError};

/// Internal representation of v(S).
enum GameRepr {
    /// Explicit table of size 2^n, indexed by coalition bitmask.
    Table(Vec<f64>),
    /// Oracle v(mask) callable for any mask.
    Oracle(Box<dyn Fn(u64) -> f64 + Send + Sync>),
}

/// A transferable-utility (TU) cooperative game specified by a characteristic function v: 2^N -> R.
///
/// Players are identified by 0-based indices {0..n-1}. Coalitions are u64 bitmasks.
pub struct TUGame {
    n: usize,
    repr: GameRepr,
}

impl std::fmt::Debug for TUGame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TUGame")
            .field("n", &self.n)
            .field("repr", &match &self.repr {
                GameRepr::Table(v) => format!("Table(len={})", v.len()),
                GameRepr::Oracle(_) => "Oracle(..)".to_string(),
            })
            .finish()
    }
}

impl TUGame {
    /// Create a game from an explicit table `values`, where values[mask] = v(S_mask).
    ///
    /// This is convenient for small n. For larger games, prefer [`Self::oracle`].
    pub fn table(n: usize, values: Vec<f64>) -> Result<Self> {
        validate_n(n)?;
        let expected = pow2_usize(n).ok_or(TUGameError::Numerical("2^n overflows usize"))?;
        if values.len() != expected {
            return Err(TUGameError::InvalidValueTableLen { expected, got: values.len() });
        }
        Ok(Self { n, repr: GameRepr::Table(values) })
    }

    /// Create a game from an oracle function. This avoids storing 2^n values.
    ///
    /// Note: exact algorithms will still enumerate coalitions/permutations and will be exponential-time.
    pub fn oracle<F>(n: usize, f: F) -> Result<Self>
    where
        F: Fn(u64) -> f64 + Send + Sync + 'static,
    {
        validate_n(n)?;
        Ok(Self { n, repr: GameRepr::Oracle(Box::new(f)) })
    }

    /// Convenience: build a table game by evaluating `f(mask)` for all masks.
    pub fn from_fn_table<F>(n: usize, f: F) -> Result<Self>
    where
        F: Fn(u64) -> f64,
    {
        validate_n(n)?;
        let size = pow2_usize(n).ok_or(TUGameError::Numerical("2^n overflows usize"))?;
        let mut values = Vec::with_capacity(size);
        for mask in 0..(size as u64) {
            values.push(f(mask));
        }
        Self::table(n, values)
    }

    pub fn n(&self) -> usize { self.n }

    /// Returns v(S) for a coalition mask.
    pub fn value_mask(&self, mask: u64) -> Result<f64> {
        Coalition::new(mask, self.n)?; // validate
        Ok(match &self.repr {
            GameRepr::Table(values) => values[mask as usize],
            GameRepr::Oracle(f) => (f)(mask),
        })
    }

    /// Returns v(S) for a coalition.
    pub fn value(&self, coalition: Coalition) -> Result<f64> {
        if coalition.n() != self.n {
            return Err(TUGameError::InvalidCoalitionMask { mask: coalition.mask(), n: self.n });
        }
        self.value_mask(coalition.mask())
    }

    /// Set v(S) in the table representation.
    pub fn set_value_mask(&mut self, mask: u64, v: f64) -> Result<()> {
        Coalition::new(mask, self.n)?;
        match &mut self.repr {
            GameRepr::Table(values) => {
                values[mask as usize] = v;
                Ok(())
            }
            GameRepr::Oracle(_) => Err(TUGameError::FeatureRequired("table-representation")),
        }
    }

    /// Grand coalition mask.
    pub fn grand_mask(&self) -> u64 {
        (1u64 << self.n) - 1
    }

    /// Singleton coalition mask {i}.
    pub fn singleton_mask(&self, i: PlayerId) -> Result<u64> {
        if i >= self.n { return Err(TUGameError::PlayerOutOfRange(i, self.n)); }
        Ok(1u64 << i)
    }
}

fn validate_n(n: usize) -> Result<()> {
    if !(1..=63).contains(&n) {
        return Err(TUGameError::InvalidPlayerCount(n));
    }
    Ok(())
}

fn pow2_usize(n: usize) -> Option<usize> {
    (1usize).checked_shl(n as u32)
}
