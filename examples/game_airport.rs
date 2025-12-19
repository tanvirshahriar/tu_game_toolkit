use std::fs;
use tu_game_toolkit::{generators, shapley, viz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lengths = vec![1.0, 2.0, 3.0, 5.0, 8.0];
    let game = generators::airport_cost_game(&lengths)?;

    let out_dir = "results/airport";
    fs::create_dir_all(out_dir)?;

    let phi = shapley::exact(&game)?;
    let cost_shares: Vec<f64> = phi.iter().map(|x| -*x).collect();

    viz::save_shapley_csv(&cost_shares, format!("{out_dir}/shapley_cost_shares.csv"))?;

    #[cfg(feature = "plot")]
    {
        viz::plot::save_scatter_png(
            &lengths,
            &cost_shares,
            "Airport: runway length vs Shapley cost share",
            "runway length",
            "Shapley cost share",
            format!("{out_dir}/length_vs_costshare.png"),
        )?;
    

        viz::plot::save_bar_png(
            &cost_shares,
            "Airport: Shapley cost shares",
            format!("{out_dir}/costshares.png"),
        )?;
    }

    Ok(())
}
