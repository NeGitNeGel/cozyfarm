//! Headless tests, one file per topic. Shared helpers live here.

use super::*;
use super::terrain::in_home;

fn run_days(w: &mut World, days: f64) {
    let dt = 0.05;
    for _ in 0..(DAY * days / dt as f64) as usize { w.step(dt); }
}

fn field(w: &World) -> usize { w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. })) }

mod ai;
mod animals;
mod climate;
mod economy;
mod farming;
mod festivals;
mod save;
mod story;
mod survival;
mod ui;
mod world;
