//! The weekly Atlas pages: one small scene per Saturday map update, after the main story's first page (scene 13).
//! Each page is a scene with its own id from `ATLAS_FIRST` up (one per week, so the first page is id 64), a new
//! place on the map, and the page's note. Add a page here, raise `ATLAS_OPEN` by one in `mod.rs`, and give the
//! place a `Place` and a spot in `terrain.rs` (see the weekly-cycle skill). Never change a released id.

use super::Scene;

pub static ATLAS_SCENES: &[Scene] = &[];
