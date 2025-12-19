use crate::error::{Result, TUGameError};
use crate::game::TUGame;
use serde::{Deserialize, Serialize};

/// Report from checking whether an allocation is in the core.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreReport {
    pub in_core: bool,
    pub efficiency_gap: f64,
    pub worst_violation: f64,
    /// A few violating coalition masks (if any), with their violation amount (positive means constraint broken).
    pub violating_coalitions: Vec<(u64, f64)>,
}

/// Check whether an allocation `x` lies in the core (within tolerance `eps`).
///
/// Core constraints:
/// - Efficiency: sum_i x_i = v(N)
/// - Coalitional rationality: for all S ⊆ N, sum_{i∈S} x_i >= v(S)
pub fn check(game: &TUGame, x: &[f64], eps: f64) -> Result<CoreReport> {
    let n = game.n();
    if x.len() != n {
        return Err(TUGameError::Numerical("allocation length must equal n"));
    }

    let v_n = game.value_mask(game.grand_mask())?;
    let sum_x: f64 = x.iter().sum();
    let efficiency_gap = (sum_x - v_n).abs();

    let mut worst_violation = 0.0f64;
    let mut viols: Vec<(u64, f64)> = Vec::new();

    let total_masks = 1u64 << n;
    for mask in 0..total_masks {
        if mask == 0 || mask == game.grand_mask() {
            continue;
        }
        let mut sum_s = 0.0;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 {
                sum_s += x[i];
            }
        }
        let v_s = game.value_mask(mask)?;
        let violation = (v_s - sum_s) - eps; // positive => broken
        if violation > 0.0 {
            worst_violation = worst_violation.max(violation);
            if viols.len() < 10 {
                viols.push((mask, violation));
            }
        }
    }

    let in_core = efficiency_gap <= eps && worst_violation <= 0.0;

    Ok(CoreReport {
        in_core,
        efficiency_gap,
        worst_violation,
        violating_coalitions: viols,
    })
}

/// Try to find a core allocation (feasibility problem).
///
/// This is only available with the `lp` feature enabled (uses a linear program).
pub fn find_allocation(game: &TUGame, eps: f64) -> Result<Vec<f64>> {
    #[cfg(feature = "lp")]
    {
        find_allocation_lp(game, eps)
    }
    #[cfg(not(feature = "lp"))]
    {
        let _ = (game, eps);
        Err(TUGameError::FeatureRequired("lp"))
    }
}

#[cfg(feature = "lp")]
fn find_allocation_lp(game: &TUGame, eps: f64) -> Result<Vec<f64>> {
    use good_lp::{constraint, variable, variables, Solution, SolverModel};
    use good_lp::solvers::MiniLpSolver;

    let n = game.n();
    let mut vars = variables!();
    let mut x_vars = Vec::with_capacity(n);
    for _ in 0..n {
        x_vars.push(vars.add(variable().lower_bound(-1.0e12)));
    }

    // objective: 0 (feasibility)
    let mut objective = 0.0 * x_vars[0];

    let mut model = vars.minimise(objective).using(MiniLpSolver);

    // Efficiency: sum x_i == v(N)
    let v_n = game.value_mask(game.grand_mask())?;
    let mut sum_expr = 0.0 * x_vars[0];
    for (idx, v) in x_vars.iter().enumerate() {
        if idx == 0 { sum_expr = 1.0 * *v; } else { sum_expr = sum_expr + 1.0 * *v; }
    }
    model = model.with(constraint!(sum_expr == v_n));

    // Coalitional rationality: for all S proper non-empty, sum_{i∈S} x_i >= v(S) - eps
    let total_masks = 1u64 << n;
    for mask in 1..(total_masks - 1) {
        let mut expr = 0.0 * x_vars[0];
        let mut first = true;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 {
                if first {
                    expr = 1.0 * x_vars[i];
                    first = false;
                } else {
                    expr = expr + 1.0 * x_vars[i];
                }
            }
        }
        let v_s = game.value_mask(mask)?;
        model = model.with(constraint!(expr >= v_s - eps));
    }

    let solution = model.solve().map_err(|_| TUGameError::Numerical("LP infeasible (core likely empty)"))?;
    let mut x = vec![0.0; n];
    for i in 0..n {
        x[i] = solution.value(x_vars[i]);
    }
    Ok(x)
}
