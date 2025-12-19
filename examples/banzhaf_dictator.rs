use tu_game_toolkit::{solution::banzhaf, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n = 6;

    // Dictator game: player 0 "controls" value.
    // v(S) = 1 if S contains player 0, else 0
    let game = TUGame::from_fn_table(n, |mask| {
        if (mask & 1u64) != 0 { 1.0 } else { 0.0 }  // bit 0 corresponds to player 0
    })?;

    let beta_raw = banzhaf::exact(&game, banzhaf::Normalize::None)?;
    let beta_idx = banzhaf::exact(&game, banzhaf::Normalize::L1Abs)?;

    println!("Banzhaf (raw): {:?}", beta_raw); // expected [1, 0, 0, 0, 0, 0]
    println!("Banzhaf (L1):  {:?}", beta_idx); // expected [1, 0, 0, 0, 0, 0]

    Ok(())
}
