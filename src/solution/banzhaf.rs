use crate::error::{Result, TUGameError};
use crate::game::TUGame;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;

/// Normalization options for converting raw Banzhaf values into a "power index".
#[derive(Debug, Clone, Copy)]
pub enum Normalize {
    /// No normalization (returns TU Banzhaf values; may be negative).
    None,
    /// Divide by sum of absolute values (common for voting-game power indices).
    L1Abs,
    /// Divide by sum of values (only sensible when values are nonnegative).
    Sum,
}

/// Config for Monte Carlo Banzhaf estimation.
#[derive(Debug, Clone, Copy)]
pub struct MonteCarloConfig {
    pub samples: usize,
    pub seed: u64,
    pub normalize: Normalize,
}

impl Default for MonteCarloConfig {
    fn default() -> Self {
        Self {
            samples: 50_000,
            seed: 0,
            normalize: Normalize::None,
        }
    }
}

/// Exact Banzhaf values in O(n * 2^n).
///
/// Definition (TU Banzhaf value):
///   β_i = (1 / 2^(n-1)) * sum_{S ⊆ N\{i}} [ v(S ∪ {i}) - v(S) ]
///
/// Note: for general TU games this can be negative. For "power indices", use normalization.
pub fn exact(game: &TUGame, normalize: Normalize) -> Result<Vec<f64>> {
    let n = game.n();
    if n == 0 {
        return Ok(vec![]);
    }

    // Keep consistent with the crate's "small n" exact algorithms.
    if n > 30 {
        return Err(TUGameError::Numerical(
            "exact Banzhaf requires n <= 30 (use monte_carlo for larger n)",
        ));
    }

    let total_masks: u64 = 1u64 << n;
    let mut beta = vec![0.0f64; n];

    // Iterate all coalitions S and add marginal for each i ∉ S.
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

    // Average over coalitions S ⊆ N\{i}: there are 2^(n-1) such coalitions.
    let denom = (1u64 << (n - 1)) as f64;
    for x in &mut beta {
        *x /= denom;
    }

    Ok(apply_normalize(beta, normalize))
}

/// Approximate the Banzhaf value via Monte Carlo sampling (O(samples * n)).
///
/// We sample a random coalition M ⊆ N uniformly. For each player i, define base = M \\ {i},
/// which is uniform over subsets of N\\{i}. Then add the marginal v(base ∪ {i}) - v(base).
pub fn monte_carlo(game: &TUGame, cfg: MonteCarloConfig) -> Result<Vec<f64>> {
    let n = game.n();
    if n == 0 {
        return Ok(vec![]);
    }

    if n > 63 {
        return Err(TUGameError::Numerical(
            "monte_carlo Banzhaf requires n <= 63 (u64 mask limitation)",
        ));
    }

    if cfg.samples == 0 {
        return Err(TUGameError::Numerical("samples must be > 0"));
    }

    let mut rng = ChaCha20Rng::seed_from_u64(cfg.seed);
    let full_mask_max = (1u64 << n) - 1u64;

    let mut beta = vec![0.0f64; n];

    for _ in 0..cfg.samples {
        let m = (rng.gen::<u64>()) & full_mask_max;

        for i in 0..n {
            let bit = 1u64 << i;
            let base = m & !bit; // remove i
            let with = base | bit;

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

fn apply_normalize(mut values: Vec<f64>, norm: Normalize) -> Vec<f64> {
    match norm {
        Normalize::None => values,
        Normalize::L1Abs => {
            let s: f64 = values.iter().map(|x| x.abs()).sum();
            if s > 0.0 {
                for x in &mut values {
                    *x /= s;
                }
            }
            values
        }
        Normalize::Sum => {
            let s: f64 = values.iter().sum();
            if s != 0.0 {
                for x in &mut values {
                    *x /= s;
                }
            }
            values
        }
    }
}
