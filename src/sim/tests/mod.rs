//! Headless tests, one file per topic. Shared helpers live here.

use super::*;
use super::terrain::in_home;

fn run_days(w: &mut World, days: f64) {
    // by the clock, not by step count: a story scene holds the clock still while its lines play
    let end = w.time + DAY * days;
    while w.time < end - 1e-6 { w.step(0.05); }
}

fn field(w: &World) -> usize { w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. })) }

mod ai;
mod animals;
mod climate;
mod economy;
mod farming;
mod festivals;
mod route;
mod save;
mod story;
mod survival;
mod wind;
mod ui;
mod world;
