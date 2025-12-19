use std::fs;
use tu_game_toolkit::{banzhaf, generators, shapley, viz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let weights = vec![4u32, 3, 2, 1, 1];
    let quota = 6u32;

    let game = generators::weighted_voting_game(&weights, quota)?;

    let out_dir = "results/weighted_voting";
    fs::create_dir_all(out_dir)?;

    let phi = shapley::exact(&game)?;
    let bz_raw = banzhaf::exact(&game, banzhaf::Normalize::None)?;
    let bz_l1  = banzhaf::exact(&game, banzhaf::Normalize::L1Abs)?;

    viz::save_shapley_csv(&phi, format!("{out_dir}/shapley.csv"))?;
    viz::save_banzhaf_csv(&bz_raw, format!("{out_dir}/banzhaf_raw.csv"))?;
    viz::save_banzhaf_csv(&bz_l1,  format!("{out_dir}/banzhaf_l1.csv"))?;

    #[cfg(feature = "plot")]
    {
        viz::plot::save_shapley_png(&phi, format!("{out_dir}/shapley.png"))?;
        viz::plot::save_banzhaf_png(&bz_raw, format!("{out_dir}/banzhaf_raw.png"))?;
        viz::plot::save_banzhaf_png(&bz_l1,  format!("{out_dir}/banzhaf_l1.png"))?;
    }

    Ok(())
}
