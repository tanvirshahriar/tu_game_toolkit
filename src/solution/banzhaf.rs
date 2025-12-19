//! Banzhaf value / (normalized) Banzhaf index for TU characteristic-function games.
//!
//! For TU games, the (normalized) Banzhaf *value* for player i is:
//!   β_i = (1 / 2^(n-1)) * sum_{S ⊆ N\{i}} [ v(S ∪ {i}) - v(S) ]
//!
//! This can be negative for general TU games.
//! For voting/simple games, people often report a *normalized index* (e.g., divide by sum |β_i|).

use crate::{error::GameError, game::GameValueAccess};

/// How to post-process raw Banzhaf values into a “power index”.
#[derive(Debug, Clone, Copy)]
pub enum Normalize {
    /// Return the TU Banzhaf values (can be negative).
    None,
    /// Divide by sum of absolute values (common for power-index reporting).
    L1Abs,
    /// Divide by sum of values (only sensible when values are nonnegative).
    Sum,
}

#[derive(Debug, Clone, Copy)]
pub struct MonteCarloConfig {
    pub samples: usize,
    pub seed: u64,
    pub normalize: Normalize,
}

impl Default for MonteCarloConfig {
    fn default() -> Self {
        Self { samples: 50_000, seed: 0, normalize: Normalize::None }
    }
}

/// Exact Banzhaf values in O(n * 2^n). Requires n <= 63 if you use u64 masks internally.
pub fn exact<G: GameValueAccess>(game: &G, normalize: Normalize) -> Result<Vec<f64>, GameError> {
    let n = game.n();
    if n == 0 {
        return Ok(vec![]);
    }
    if n > 63 {
        return Err(GameError::TooManyPlayers { n, max: 63 });
    }

    let total_masks: u64 = 1u64 << n;
    let mut beta = vec![0.0f64; n];

    // For each coalition S (mask), add marginal contribution of adding i not in S.
    for mask in 0..total_masks {
        let v_s = game.value_mask(mask)?;
        for i in 0..n {
            let bit = 1u64 << i;
            if (mask & bit) == 0 {
                let with = mask | bit;
                let v_with = game.value_mask(with)?;
                beta[i] += v_with - v_s;
            }
        }
    }

    // Divide by 2^(n-1) to get the “expected marginal over random coalitions excluding i”.
    let denom = (1u64 << (n - 1)) as f64;
    for x in &mut beta {
        *x /= denom;
    }

    Ok(apply_normalize(beta, normalize))
}

/// Monte Carlo estimate of Banzhaf values in O(samples * n).
///
/// Trick: sample a random mask M uniformly over 2^n.
/// For each i, let base = M with i removed. base is uniform over subsets of N\{i}.
/// Then add v(base ∪ {i}) - v(base).
pub fn monte_carlo<G: GameValueAccess>(
    game: &G,
    cfg: MonteCarloConfig,
) -> Result<Vec<f64>, GameError> {
    let n = game.n();
    if n == 0 {
        return Ok(vec![]);
    }
    if n > 63 {
        return Err(GameError::TooManyPlayers { n, max: 63 });
    }
    if cfg.samples == 0 {
        return Err(GameError::InvalidConfig("samples must be > 0"));
    }

    let mut rng = splitmix64(cfg.seed);
    let full_mask_max = (1u64 << n) - 1u64;

    let mut beta = vec![0.0f64; n];

    for _ in 0..cfg.samples {
        let m = next_u64(&mut rng) & full_mask_max;

        for i in 0..n {
            let bit = 1u64 << i;
            let base = m & !bit;         // remove i if present
            let with = base | bit;       // add i
            let v_base = game.value_mask(base)?;
            let v_with = game.value_mask(with)?;
            beta[i] += v_with - v_base;
        }
    }

    let denom = cfg.samples as f64;
    for x in &mut beta {
        *x /= denom;
    }

    Ok(apply_normalize(beta, cfg.normalize))
}

fn apply_normalize(mut v: Vec<f64>, norm: Normalize) -> Vec<f64> {
    match norm {
        Normalize::None => v,
        Normalize::L1Abs => {
            let s: f64 = v.iter().map(|x| x.abs()).sum();
            if s > 0.0 {
                for x in &mut v {
                    *x /= s;
                }
            }
            v
        }
        Normalize::Sum => {
            let s: f64 = v.iter().sum();
            if s != 0.0 {
                for x in &mut v {
                    *x /= s;
                }
            }
            v
        }
    }
}

/// Tiny deterministic RNG (SplitMix64) so you don’t need rand as a dependency.
fn splitmix64(seed: u64) -> u64 { seed }

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
