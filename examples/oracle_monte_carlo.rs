use tu_game_toolkit::{solution::shapley, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Large game via oracle: v(S)=sqrt(|S|)
    let game = TUGame::oracle(25, |mask| (mask.count_ones() as f64).sqrt())?;
    let cfg = shapley::MonteCarloConfig { samples: 200_000, seed: 123 };
    let phi = shapley::monte_carlo(&game, cfg)?;
    println!("Approx Shapley: {phi:?}");
    Ok(())
}
