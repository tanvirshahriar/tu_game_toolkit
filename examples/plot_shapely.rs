use tu_game_toolkit::{solution::shapley, viz, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Example game: v(S) = |S| (additive) with 6 players
    let game = TUGame::from_fn_table(6, |mask| mask.count_ones() as f64)?;

    // Compute Shapley values (exact)
    let phi = shapley::exact(&game)?;

    // Save plot (requires --features plot)
    viz::plot::save_shapley_png(&phi, "shapley.png")?;

    // (Optional) also export CSV/JSON
    viz::save_shapley_csv(&phi, "shapley.csv")?;
    viz::save_game_json(&game, "game.json")?;

    println!("Wrote shapley.png, shapley.csv, game.json");
    Ok(())
}
