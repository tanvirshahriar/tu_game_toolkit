use crate::error::{Result, TUGameError};
use crate::game::TUGame;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Serializable snapshot of a TU game.
/// For table games, `values` is present; for oracle games, it is omitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub n: usize,
    pub values: Option<Vec<f64>>,
}

/// Save a game (if it is table-based) to JSON.
pub fn save_game_json(game: &TUGame, path: impl AsRef<Path>) -> Result<()> {
    // We can only serialize table games without introspecting an oracle.
    let snap = snapshot(game)?;
    let s = serde_json::to_string_pretty(&snap).map_err(|_| TUGameError::Numerical("json serialize failed"))?;
    std::fs::write(path, s).map_err(|_| TUGameError::Numerical("failed to write file"))?;
    Ok(())
}

/// Load a table-based game from JSON produced by [`save_game_json`].
pub fn load_game_json(path: impl AsRef<Path>) -> Result<TUGame> {
    let bytes = std::fs::read_to_string(path).map_err(|_| TUGameError::Numerical("failed to read file"))?;
    let snap: GameSnapshot = serde_json::from_str(&bytes).map_err(|_| TUGameError::Numerical("json parse failed"))?;
    match snap.values {
        Some(values) => TUGame::table(snap.n, values),
        None => Err(TUGameError::Numerical("snapshot has no values (oracle games cannot be loaded)")),
    }
}

/// Save Shapley values to CSV with columns: player, value.
pub fn save_shapley_csv(values: &[f64], path: impl AsRef<Path>) -> Result<()> {
    let mut wtr = csv::Writer::from_path(path).map_err(|_| TUGameError::Numerical("failed to create csv"))?;
    wtr.write_record(["player", "value"]).map_err(|_| TUGameError::Numerical("csv write failed"))?;
    for (i, v) in values.iter().enumerate() {
        wtr.write_record([i.to_string(), v.to_string()]).map_err(|_| TUGameError::Numerical("csv write failed"))?;
    }
    wtr.flush().map_err(|_| TUGameError::Numerical("csv flush failed"))?;
    Ok(())
}

/// Make a markdown table for Shapley values.
pub fn shapley_markdown(values: &[f64]) -> String {
    let mut s = String::from("| player | shapley |\n|---:|---:|\n");
    for (i, v) in values.iter().enumerate() {
        s.push_str(&format!("| {} | {:.6} |\n", i, v));
    }
    s
}

/// Save Banzhaf values (or indices) to CSV.
pub fn save_banzhaf_csv(values: &[f64], path: impl AsRef<Path>) -> Result<()> {
    let mut wtr =
        csv::Writer::from_path(path).map_err(|_| TUGameError::Numerical("failed to create csv"))?;
    wtr.write_record(["player", "value"])
        .map_err(|_| TUGameError::Numerical("csv write failed"))?;
    for (i, v) in values.iter().enumerate() {
        wtr.write_record([i.to_string(), v.to_string()])
            .map_err(|_| TUGameError::Numerical("csv write failed"))?;
    }
    wtr.flush()
        .map_err(|_| TUGameError::Numerical("csv flush failed"))?;
    Ok(())
}

/// Make a markdown table for Banzhaf values (or indices).
pub fn banzhaf_markdown(values: &[f64]) -> String {
    let mut s = String::from("| player | banzhaf |\n|---:|---:|\n");
    for (i, v) in values.iter().enumerate() {
        s.push_str(&format!("| {} | {:.6} |\n", i, v));
    }
    s
}

fn snapshot(game: &TUGame) -> Result<GameSnapshot> {
    // Hack: detect table by attempting to serialize by querying all masks via v_mask and size 2^n.
    // If n is too large, refuse.
    let n = game.n();
    if n > 30 {
        return Err(TUGameError::Numerical("refusing to snapshot games with n>30"));
    }
    let total = 1u64 << n;
    let mut values = Vec::with_capacity(total as usize);
    for mask in 0..total {
        values.push(game.value_mask(mask)?);
    }
    Ok(GameSnapshot { n, values: Some(values) })
}

#[cfg(feature = "plot")]
pub mod plot {
    use super::*;
    use plotters::prelude::*;

    /// Save a simple bar chart of Shapley values to a PNG file.
    pub fn save_shapley_png(values: &[f64], path: impl AsRef<std::path::Path>) -> Result<()> {
        let root = BitMapBackend::new(path.as_ref(), (900, 500)).into_drawing_area();
        root.fill(&WHITE).map_err(|_| TUGameError::Numerical("plot fill failed"))?;

        let max_v = values
            .iter()
            .cloned()
            .fold(0.0f64, |a, b| a.max(b.abs()))
            .max(1e-9);

        let mut chart = ChartBuilder::on(&root)
            .margin(15)
            .caption("Shapley values", ("sans-serif", 30))
            .x_label_area_size(40)
            .y_label_area_size(60)
            .build_cartesian_2d(0..values.len(), -max_v..max_v)
            .map_err(|_| TUGameError::Numerical("plot build failed"))?;

        chart.configure_mesh().draw().map_err(|_| TUGameError::Numerical("plot mesh failed"))?;

        chart.draw_series(values.iter().enumerate().map(|(i, v)| {
            Rectangle::new([(i, 0.0), (i + 1, *v)], BLUE.filled())
        }))
        .map_err(|_| TUGameError::Numerical("plot series failed"))?;

        root.present().map_err(|_| TUGameError::Numerical("plot present failed"))?;
        Ok(())
    }

    /// Save a simple bar chart of Banzhaf values to a PNG file.
    pub fn save_banzhaf_png(values: &[f64], path: impl AsRef<std::path::Path>) -> Result<()> {
        let root = BitMapBackend::new(path.as_ref(), (900, 500)).into_drawing_area();
    root.fill(&WHITE)
        .map_err(|_| TUGameError::Numerical("plot fill failed"))?;

    let max_v = values
        .iter()
        .cloned()
        .map(|x| x.abs())
        .fold(0.0_f64, f64::max)
        .max(1e-9);

    let mut chart = ChartBuilder::on(&root)
        .margin(15)
        .caption("Banzhaf values", ("sans-serif", 30))
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0..values.len(), (-max_v * 1.05)..(max_v * 1.05))
        .map_err(|_| TUGameError::Numerical("plot build failed"))?;

    chart
        .configure_mesh()
        .draw()
        .map_err(|_| TUGameError::Numerical("plot mesh failed"))?;

    chart
        .draw_series(values.iter().enumerate().map(|(i, v)| {
            Rectangle::new([(i, 0.0), (i + 1, *v)], BLUE.filled())
        }))
        .map_err(|_| TUGameError::Numerical("plot series failed"))?;

    root.present()
        .map_err(|_| TUGameError::Numerical("plot present failed"))?;
    Ok(())
}

/// Save a simple scatter plot (x[i], y[i]) to a PNG file.
pub fn save_scatter_png(
    x: &[f64],
    y: &[f64],
    title: &str,
    x_label: &str,
    y_label: &str,
    path: impl AsRef<std::path::Path>,
) -> Result<()> {
    if x.len() != y.len() {
        return Err(TUGameError::Numerical("scatter x and y must have same length"));
    }

    let root = BitMapBackend::new(path.as_ref(), (900, 500)).into_drawing_area();
    root.fill(&WHITE).map_err(|_| TUGameError::Numerical("plot fill failed"))?;

    let (min_x, max_x) = min_max(x).ok_or(TUGameError::Numerical("empty data"))?;
    let (min_y, max_y) = min_max(y).ok_or(TUGameError::Numerical("empty data"))?;

    let pad_x = (max_x - min_x).abs().max(1e-9) * 0.08;
    let pad_y = (max_y - min_y).abs().max(1e-9) * 0.12;

    let mut chart = ChartBuilder::on(&root)
        .margin(15)
        .caption(title, ("sans-serif", 30))
        .x_label_area_size(45)
        .y_label_area_size(60)
        .build_cartesian_2d((min_x - pad_x)..(max_x + pad_x), (min_y - pad_y)..(max_y + pad_y))
        .map_err(|_| TUGameError::Numerical("plot build failed"))?;

    chart
        .configure_mesh()
        .x_desc(x_label)
        .y_desc(y_label)
        .draw()
        .map_err(|_| TUGameError::Numerical("plot mesh failed"))?;

    chart
        .draw_series(x.iter().zip(y.iter()).map(|(xi, yi)| {
            Circle::new((*xi, *yi), 4, RED.filled())
        }))
        .map_err(|_| TUGameError::Numerical("plot series failed"))?;

    root.present().map_err(|_| TUGameError::Numerical("plot present failed"))?;
    Ok(())
}

fn min_max(xs: &[f64]) -> Option<(f64, f64)> {
    let mut it = xs.iter().cloned();
    let first = it.next()?;
    let mut mn = first;
    let mut mx = first;
    for v in it {
        if v < mn { mn = v; }
        if v > mx { mx = v; }
    }
    Some((mn, mx))
}

}
