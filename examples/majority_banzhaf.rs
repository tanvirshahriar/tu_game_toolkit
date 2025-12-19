use tu_game_toolkit::{solution::banzhaf, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game = TUGame::from_fn_table(3, |mask| if mask.count_ones() >= 2 { 1.0 } else { 0.0 })?;
    let beta = banzhaf::exact(&game, banzhaf::Normalize::None)?;
    println!("Banzhaf: {beta:?}");
    Ok(())
}
