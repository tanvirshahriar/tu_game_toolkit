use tu_game_toolkit::{solution::shapley, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 3-player majority game: v(S)=1 if |S|>=2 else 0
    let game = TUGame::from_fn_table(3, |mask| if mask.count_ones() >= 2 { 1.0 } else { 0.0 })?;
    let phi = shapley::exact(&game)?;
    println!("Shapley: {phi:?}");
    Ok(())
}
