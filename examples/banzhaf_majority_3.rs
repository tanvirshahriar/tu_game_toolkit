use tu_game_toolkit::{solution::banzhaf, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 3-player majority game:
    // v(S) = 1 if |S| >= 2 else 0
    let game = TUGame::from_fn_table(3, |mask| {
        if mask.count_ones() >= 2 { 1.0 } else { 0.0 }
    })?;

    let beta_raw = banzhaf::exact(&game, banzhaf::Normalize::None)?;
    let beta_idx = banzhaf::exact(&game, banzhaf::Normalize::L1Abs)?;

    println!("Banzhaf (raw):  {:?}", beta_raw); // expected ~[0.5, 0.5, 0.5]
    println!("Banzhaf (L1):   {:?}", beta_idx); // expected ~[0.333..., 0.333..., 0.333...]

    Ok(())
}