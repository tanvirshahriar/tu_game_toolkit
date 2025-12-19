use std::fs;

use tu_game_toolkit::{banzhaf, shapley, viz, TUGame};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Pick which demo game to run:
    //   cargo run --example compare_shapley_banzhaf -- majority3
    //   cargo run --example compare_shapley_banzhaf -- dictator6
    let which = std::env::args().nth(1).unwrap_or_else(|| "majority3".to_string());

    let (name, game) = match which.as_str() {
        "majority3" => {
            // 3-player majority voting game: v(S)=1 if |S|>=2 else 0
            let g = TUGame::from_fn_table(3, |mask| if mask.count_ones() >= 2 { 1.0 } else { 0.0 })?;
            ("majority3", g)
        }
        "dictator6" => {
            // Dictator game with n=6: v(S)=1 iff player 0 is in S
            let n = 6;
            let g = TUGame::from_fn_table(n, |mask| if (mask & 1u64) != 0 { 1.0 } else { 0.0 })?;
            ("dictator6", g)
        }
        other => {
            eprintln!("Unknown game '{other}'. Use: majority3 or dictator6");
            std::process::exit(2);
        }
    };

    // Put outputs in a nice folder for reports
    let out_dir = format!("results/{name}");
    fs::create_dir_all(&out_dir)?;

    // Compute indices
    let phi = shapley::exact(&game)?; // Shapley
    let beta_raw = banzhaf::exact(&game, banzhaf::Normalize::None)?;   // Banzhaf (raw TU value)
    let beta_l1  = banzhaf::exact(&game, banzhaf::Normalize::L1Abs)?;  // Banzhaf (power index style)

    // Save data
    viz::save_game_json(&game, format!("{out_dir}/game.json"))?;
    viz::save_shapley_csv(&phi, format!("{out_dir}/shapley.csv"))?;
    viz::save_banzhaf_csv(&beta_raw, format!("{out_dir}/banzhaf_raw.csv"))?;
    viz::save_banzhaf_csv(&beta_l1, format!("{out_dir}/banzhaf_l1.csv"))?;

    // Optional plots (requires --features plot)
    #[cfg(feature = "plot")]
    {
        viz::plot::save_shapley_png(&phi, format!("{out_dir}/shapley.png"))?;
        viz::plot::save_banzhaf_png(&beta_raw, format!("{out_dir}/banzhaf_raw.png"))?;
        viz::plot::save_banzhaf_png(&beta_l1, format!("{out_dir}/banzhaf_l1.png"))?;
    }

    println!("Wrote outputs to {out_dir}/");
    Ok(())
}
