# tu_game_toolkit

A Rust library for **transferable-utility (TU) cooperative games**: compute Shapley values (exact or Monte Carlo), check the core, and export results.

## Install

```bash
cargo add tu_game_toolkit
```

Optional features:

- `lp`: attempt to **find** a core allocation via a linear program (requires `good_lp`)
- `plot`: plotting helpers via `plotters`

```bash
cargo add tu_game_toolkit --features plot,lp
```

## Quickstart

### 1) Create a small table-based game

```rust
use tu_game_toolkit::{TUGame, solution::shapley};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 3-player "simple majority" game:
    // v(S)=1 if |S|>=2 else 0
    let game = TUGame::from_fn_table(3, |mask| {
        let k = mask.count_ones();
        if k >= 2 { 1.0 } else { 0.0 }
    })?;

    let phi = shapley::exact(&game)?;
    println!("{phi:?}");
    Ok(())
}
```

### 2) Approximate Shapley with Monte Carlo (works with oracle games too)

```rust
use tu_game_toolkit::{TUGame, solution::shapley};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n = 20;
    let game = TUGame::oracle(n, move |mask| mask.count_ones() as f64)?; // v(S)=|S|
    let phi = shapley::monte_carlo(&game, shapley::MonteCarloConfig { samples: 100_000, seed: 42 })?;
    println!("{phi:?}");
    Ok(())
}
```

### 3) Check the core

```rust
use tu_game_toolkit::{TUGame, solution::core};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game = TUGame::from_fn_table(3, |mask| (mask.count_ones() as f64).powi(2))?;
    let x = vec![1.0, 1.0, game.value_mask(game.grand_mask())? - 2.0];
    let report = core::check(&game, &x, 1e-9)?;
    println!("{report:#?}");
    Ok(())
}
```

### 4) Export results

```rust
use tu_game_toolkit::{viz, TUGame, solution::shapley};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game = TUGame::from_fn_table(4, |mask| mask.count_ones() as f64)?;
    let phi = shapley::exact(&game)?;

    viz::save_shapley_csv(&phi, "shapley.csv")?;
    viz::save_game_json(&game, "game.json")?;
    Ok(())
}
```

## Design overview

- `Coalition`: a `u64` bitmask wrapper, plus helpers
- `TUGame`: game container with either:
  - `Table(Vec<f64>)` for small games (values[mask] = v(S))
  - `Oracle(Box<dyn Fn(u64)->f64>)` for large games where v(S) is computed on demand
- `solution::shapley`
  - `exact`: O(n 2^n) enumeration of coalitions
  - `monte_carlo`: O(samples · n) permutation sampling
- `solution::core`
  - `check`: verifies core membership for a proposed allocation
  - `find_allocation` (feature `lp`): attempt to find a feasible core allocation via LP
- `viz`: CSV/JSON exports; optional plotting under `plot`

## Use of AI
AI, specigfically ChatGPT, has been used to generate documentation for the codebase.
Documentation aims to makes more readable for human developers. ChatGPT has also been
used for suggestions regarding Rust code optimization as I am in the process of learning
the language. Otherwise all code is original.

## License

MIT
