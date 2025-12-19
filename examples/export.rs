use tu_game_toolkit::{viz, TUGame, solution::shapley};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game = TUGame::from_fn_table(4, |mask| mask.count_ones() as f64)?;
    let phi = shapley::exact(&game)?;

    viz::save_shapley_csv(&phi, "shapley.csv")?;
    viz::save_game_json(&game, "game.json")?;
    Ok(())
}