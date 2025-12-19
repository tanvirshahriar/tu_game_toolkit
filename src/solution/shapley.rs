use crate::error::{Result, TUGameError};
use crate::game::TUGame;
use rand::seq::SliceRandom;
use rand::{SeedableRng};
use rand_chacha::ChaCha20Rng;

/// Compute the Shapley value exactly by enumerating all coalitions (O(n 2^n)).
///
/// Returns a vector φ of length n where φ[i] is player i's Shapley value.
pub fn exact(game: &TUGame) -> Result<Vec<f64>> {
    let n = game.n();
    if n > 30 {
        // Not a correctness limit, just a safety guard: O(n 2^n) blows up quickly.
        return Err(TUGameError::FeatureRequired("exact-shapley-requires-n<=30 (use monte_carlo instead)"));
    }

    let mut phi = vec![0.0f64; n];
    let total_masks = 1u64 << n;

    for i in 0..n {
        for mask in 0..total_masks {
            if (mask & (1u64 << i)) != 0 {
                continue; // S must not include i
            }
            let k = mask.count_ones() as usize; // |S|
            let w = 1.0 / (n as f64) / binom_f64((n - 1) as u32, k as u32);
            let with_i = mask | (1u64 << i);
            let delta = game.value_mask(with_i)? - game.value_mask(mask)?;
            phi[i] += w * delta;
        }
    }
    Ok(phi)
}

/// Configuration for Monte Carlo Shapley approximation.
#[derive(Clone, Copy, Debug)]
pub struct MonteCarloConfig {
    /// Number of sampled random permutations.
    pub samples: usize,
    /// RNG seed for reproducibility.
    pub seed: u64,
}

impl Default for MonteCarloConfig {
    fn default() -> Self {
        Self { samples: 50_000, seed: 0x5EED_5EED }
    }
}

/// Approximate the Shapley value by sampling random permutations.
///
/// Complexity: O(samples * n).
pub fn monte_carlo(game: &TUGame, cfg: MonteCarloConfig) -> Result<Vec<f64>> {
    let n = game.n();
    if cfg.samples == 0 {
        return Err(TUGameError::Numerical("samples must be > 0"));
    }

    let mut rng = ChaCha20Rng::seed_from_u64(cfg.seed);
    let mut players: Vec<usize> = (0..n).collect();

    let mut accum = vec![0.0f64; n];

    for _ in 0..cfg.samples {
        players.shuffle(&mut rng);

        let mut mask = 0u64;
        let mut prev = game.value_mask(mask)?;

        for &p in &players {
            mask |= 1u64 << p;
            let cur = game.value_mask(mask)?;
            let marginal = cur - prev;
            accum[p] += marginal;
            prev = cur;
        }
    }

    for v in &mut accum {
        *v /= cfg.samples as f64;
    }
    Ok(accum)
}

/// Simple binomial coefficient in f64 computed multiplicatively to avoid overflow.
fn binom_f64(n: u32, k: u32) -> f64 {
    let k = k.min(n - k);
    if k == 0 { return 1.0; }
    let mut num = 1.0;
    let mut den = 1.0;
    for i in 1..=k {
        num *= (n - (k - i)) as f64;
        den *= i as f64;
    }
    num / den
}
