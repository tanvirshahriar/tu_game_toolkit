//! Built-in game generators (small, plot-friendly examples).
//!
//! These helpers create common TU-game families as characteristic functions v(S).
//! They are designed for distinct numerical behavior so you can generate visible
//! plots for a report (e.g., Shapley vs Banzhaf, Shapley vs parameters).

use crate::error::{Result, TUGameError};
use crate::game::TUGame;

/// Create a weighted voting (simple) game:
/// v(S)=1 iff sum weights in S >= quota, else 0.
pub fn weighted_voting_game(weights: &[u32], quota: u32) -> Result<TUGame> {
    let n = weights.len();
    if n == 0 || n > 63 {
        return Err(TUGameError::InvalidPlayerCount(n));
    }
    let w = weights.to_vec();
    Ok(TUGame::oracle(n, move |mask| {
        let mut sum = 0u32;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 {
                sum = sum.saturating_add(w[i]);
            }
        }
        if sum >= quota { 1.0 } else { 0.0 }
    })?)
}

/// Airport cost game encoded as TU value game:
/// cost C(S)=max runway length in S, but we return v(S)=-C(S).
/// Then Shapley on v gives negative values; interpret -phi as cost shares.
pub fn airport_cost_game(runway_lengths: &[f64]) -> Result<TUGame> {
    let n = runway_lengths.len();
    if n == 0 || n > 63 {
        return Err(TUGameError::InvalidPlayerCount(n));
    }
    let l = runway_lengths.to_vec();
    Ok(TUGame::oracle(n, move |mask| {
        if mask == 0 { return 0.0; }
        let mut mx = 0.0f64;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 && l[i] > mx {
                mx = l[i];
            }
        }
        -mx
    })?)
}

/// Glove sides for glove game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GloveSide {
    Left,
    Right,
}

/// Glove game: v(S) = pair_value * min(#Left(S), #Right(S))
pub fn glove_game(sides: &[GloveSide], pair_value: f64) -> Result<TUGame> {
    let n = sides.len();
    if n == 0 || n > 63 {
        return Err(TUGameError::InvalidPlayerCount(n));
    }
    let sides = sides.to_vec();
    Ok(TUGame::oracle(n, move |mask| {
        let mut l = 0u32;
        let mut r = 0u32;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 {
                match sides[i] {
                    GloveSide::Left => l += 1,
                    GloveSide::Right => r += 1,
                }
            }
        }
        pair_value * (l.min(r) as f64)
    })?)
}

/// Synergy-on-graph: v(S)=sum edge weights whose endpoints are both in S.
pub fn synergy_graph_game(n: usize, edges: &[(usize, usize, f64)]) -> Result<TUGame> {
    if n == 0 || n > 63 {
        return Err(TUGameError::InvalidPlayerCount(n));
    }
    for &(u, v, _) in edges {
        if u >= n || v >= n {
            return Err(TUGameError::PlayerOutOfRange(u.max(v), n));
        }
        if u == v {
            return Err(TUGameError::Numerical("self-loops are not supported in synergy_graph_game"));
        }
    }
    let e = edges.to_vec();
    Ok(TUGame::oracle(n, move |mask| {
        let mut total = 0.0f64;
        for &(u, v, w) in &e {
            let um = (mask & (1u64 << u)) != 0;
            let vm = (mask & (1u64 << v)) != 0;
            if um && vm {
                total += w;
            }
        }
        total
    })?)
}

/// Weighted degrees for synergy graphs: deg[i] = sum weights incident to i.
pub fn weighted_degrees(n: usize, edges: &[(usize, usize, f64)]) -> Result<Vec<f64>> {
    if n == 0 {
        return Ok(vec![]);
    }
    let mut deg = vec![0.0f64; n];
    for &(u, v, w) in edges {
        if u >= n || v >= n {
            return Err(TUGameError::PlayerOutOfRange(u.max(v), n));
        }
        if u == v {
            return Err(TUGameError::Numerical("self-loops are not supported"));
        }
        deg[u] += w;
        deg[v] += w;
    }
    Ok(deg)
}
