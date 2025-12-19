use std::fs;
use tu_game_toolkit::{generators, shapley, viz};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n = 8usize;
    let edges: Vec<(usize, usize, f64)> = vec![
        (0, 1, 1.0), (0, 2, 0.5), (1, 2, 0.8), (1, 3, 1.3),
        (2, 4, 1.1), (3, 4, 0.7), (3, 5, 1.5), (4, 6, 0.9),
        (5, 6, 1.2), (5, 7, 0.6), (6, 7, 0.4),
    ];

    let game = generators::synergy_graph_game(n, &edges)?;
    let deg  = generators::weighted_degrees(n, &edges)?;

    let out_dir = "results/synergy_graph";
    fs::create_dir_all(out_dir)?;

    let phi = shapley::exact(&game)?;
    viz::save_shapley_csv(&phi, format!("{out_dir}/shapley.csv"))?;
    viz::save_shapley_csv(&deg, format!("{out_dir}/weighted_degree.csv"))?;

    #[cfg(feature = "plot")]
    {
        viz::plot::save_scatter_png(
            &deg,
            &phi,
            "Synergy graph: weighted degree vs Shapley",
            "weighted degree",
            "Shapley value",
            format!("{out_dir}/degree_vs_shapley.png"),
        )?;
    }
    Ok(())
}
