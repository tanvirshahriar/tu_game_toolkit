use tu_game_toolkit::{solution::banzhaf, viz, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game = TUGame::from_fn_table(6, |mask| mask.count_ones() as f64)?;
    let beta = banzhaf::exact(&game, banzhaf::Normalize::None)?;

    viz::save_banzhaf_csv(&beta, "banzhaf.csv")?;

    #[cfg(feature = "plot")]
    {
        viz::plot::save_banzhaf_png(&beta, "banzhaf.png")?;
        println!("Wrote banzhaf.csv and banzhaf.png");
    }

    #[cfg(not(feature = "plot"))]
    {
        println!("Wrote banzhaf.csv (enable --features plot to also write banzhaf.png)");
    }

    Ok(())
}
