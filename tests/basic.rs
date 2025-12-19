use approx::assert_relative_eq;
use tu_game_toolkit::{solution::{core, shapley}, TUGame};

fn additive_game(n: usize, w: &[f64]) -> TUGame {
    TUGame::from_fn_table(n, |mask| {
        let mut s = 0.0;
        for i in 0..n {
            if (mask & (1u64 << i)) != 0 {
                s += w[i];
            }
        }
        s
    }).unwrap()
}

#[test]
fn shapley_exact_additive() {
    let w = [1.0, 2.0, 3.0, 4.0];
    let game = additive_game(4, &w);
    let phi = shapley::exact(&game).unwrap();
    for i in 0..4 {
        assert_relative_eq!(phi[i], w[i], epsilon = 1e-9);
    }
}

#[test]
fn core_check_additive() {
    let w = [1.0, 2.0, 3.0, 4.0];
    let game = additive_game(4, &w);
    let x = w.to_vec();
    let rep = core::check(&game, &x, 1e-9).unwrap();
    assert!(rep.in_core, "expected in core, got {rep:?}");
}
