//! The ground that does not move, baked: grass, fields, paths, flowers and small details of the view and a few tiles
//! round it are drawn once into a texture, one pixel per sprite pixel, and laid down in one go until something on
//! them changes. Water, bridges and crops stay live and are drawn over it.
use crate::{art, sim::{self, Season, Tile, World, MAP_H, MAP_W}, sprites::TILE, sprites_gen::{DETAILS, GROUND_VARIANTS}, S_DETAIL, S_FLOWERS, S_GARDEN, S_GROUND};
use macroquad::prelude::*;

/// How many tiles beyond the view are baked too, so a gliding camera bakes only now and then.
const MARGIN: usize = 6;

/// Which season's art the ground wears: the atlas, how far the winter atlas is laid over it (0..1), bare of blossoms.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Coat { pub(crate) base: usize, pub(crate) snow: f32, pub(crate) winter: bool }

#[derive(Default)]
pub(crate) struct Ground { baked: Option<RenderTarget>, area: (usize, usize, usize, usize), coat: Option<Coat>, tiles: Vec<u8> }

/// What the baked ground shows of a tile.
fn looks(t: Tile) -> u8 {
    match t { Tile::Pond => 1, Tile::Soil | Tile::Crop { .. } => 2, Tile::Path => 3, Tile::Flower => 4, Tile::Garden => 5, Tile::Grass => 6, _ => 0 }
}

/// Which of the 8 neighbours count as the same kind, for the edge tiles; off the map counts as same.
pub(crate) fn mask(x: usize, y: usize, same: &dyn Fn(usize, usize) -> bool) -> u8 {
    let mut m = 0;
    for (bit, dx, dy) in [(art::N, 0, -1), (art::E, 1, 0), (art::S, 0, 1), (art::W, -1, 0), (art::NE, 1, -1), (art::SE, 1, 1), (art::SW, -1, 1), (art::NW, -1, -1)] {
        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
        if nx < 0 || ny < 0 || nx as usize >= MAP_W || ny as usize >= MAP_H || same(nx as usize, ny as usize) { m |= bit; }
    }
    m
}

/// A path tile with water on both sides is a bridge: water flows under it.
pub(crate) fn is_bridge(world: &World, x: usize, y: usize) -> bool {
    let wet = |dx: i32, dy: i32| {
        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
        nx >= 0 && ny >= 0 && (nx as usize) < MAP_W && (ny as usize) < MAP_H && world.tile(nx as usize, ny as usize) == Tile::Pond
    };
    world.tile(x, y) == Tile::Path && (wet(-1, 0) && wet(1, 0) || wet(0, -1) && wet(0, 1))
}

/// The tiles from `from` to `to` (not included) with a margin, inside the map: (x0, y0, x1, y1).
fn around(from: (usize, usize), to: (usize, usize)) -> (usize, usize, usize, usize) {
    (from.0.saturating_sub(MARGIN), from.1.saturating_sub(MARGIN), (to.0 + MARGIN).min(MAP_W), (to.1 + MARGIN).min(MAP_H))
}

impl Ground {
    /// Bakes the ground of the tiles `from`..`to` again if they moved out of the baked area or look different now.
    /// Changes the camera: call it before the frame's own.
    pub(crate) fn refresh(&mut self, art: &art::Art, world: &World, from: (usize, usize), to: (usize, usize), coat: Coat) {
        // melting snow fades in steps too small to see, not anew every frame
        let coat = Coat { snow: (coat.snow * 64.0).round() / 64.0, ..coat };
        let (x0, y0, x1, y1) = self.area;
        let whole = around(from, to);
        // a view that shrank a lot (zoomed in) lets go of the large texture
        let inside = from.0 >= x0 && from.1 >= y0 && to.0 <= x1 && to.1 <= y1 && (x1 - x0) * (y1 - y0) <= 4 * (whole.2 - whole.0) * (whole.3 - whole.1);
        let area = if inside && self.baked.is_some() { self.area } else { whole };
        // the ring just outside counts too: the edges of fields and paths follow their neighbours
        let tiles = (area.1.saturating_sub(1)..(area.3 + 1).min(MAP_H)).flat_map(|y| (area.0.saturating_sub(1)..(area.2 + 1).min(MAP_W)).map(move |x| looks(world.tile(x, y))));
        if area == self.area && self.coat == Some(coat) && self.baked.is_some() && tiles.clone().eq(self.tiles.iter().copied()) { return; }
        self.tiles.clear();
        self.tiles.extend(tiles);
        let (w, h) = (((area.2 - area.0) * TILE) as f32, ((area.3 - area.1) * TILE) as f32);
        if self.baked.as_ref().is_none_or(|t| (t.texture.width(), t.texture.height()) != (w, h)) {
            let t = render_target(w as u32, h as u32);
            t.texture.set_filter(FilterMode::Nearest);
            self.baked = Some(t);
        }
        (self.area, self.coat) = (area, Some(coat));
        set_camera(&Camera2D { target: vec2(w / 2.0, h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), render_target: self.baked.clone(), ..Default::default() });
        clear_background(BLANK);
        // one texture at a time keeps it to a few batches; nothing drawn here reaches over its own tile
        for layer in 0..3 {
            for y in area.1..area.3 {
                for x in area.0..area.2 { draw_tile(art, world, (x, y), ((x - area.0) * TILE, (y - area.1) * TILE), coat, layer); }
            }
        }
        set_default_camera();
    }

    /// Lays the baked ground on the view: `cam` its top-left and `ts` a tile, in screen pixels.
    pub(crate) fn draw(&self, cam: (f32, f32), ts: f32) {
        let Some(t) = &self.baked else { return };
        let (x0, y0, x1, y1) = self.area;
        draw_texture_ex(&t.texture, x0 as f32 * ts - cam.0, y0 as f32 * ts - cam.1, WHITE,
            DrawTextureParams { dest_size: Some(vec2((x1 - x0) as f32 * ts, (y1 - y0) as f32 * ts)), ..Default::default() });
    }
}

/// One layer of a tile: 0 the grass, 1 the edges of fields and paths, 2 flowers and details.
fn draw_tile(art: &art::Art, world: &World, (x, y): (usize, usize), at: (usize, usize), coat: Coat, layer: usize) {
    let (t, seed) = (world.tile(x, y), world.seed);
    let th = sim::terrain::tile_hash(x, y, seed);
    let (px, py) = (at.0 as f32, at.1 as f32);
    let draw = |i: usize| {
        let params = DrawTextureParams { source: Some(art.rects[i]), ..Default::default() };
        draw_texture_ex(&art.atlas[coat.base], px, py, WHITE, params.clone());
        if coat.snow > 0.0 { draw_texture_ex(&art.atlas[3], px, py, Color::new(1.0, 1.0, 1.0, coat.snow), params); }
    };
    let edge = |kind: usize, same: &dyn Fn(usize, usize) -> bool| {
        draw_texture_ex(&art.edges, px, py, WHITE, DrawTextureParams { source: Some(art::Art::edge(kind, mask(x, y, same))), ..Default::default() });
    };
    match (layer, t) {
        (0, _) => draw(S_GROUND + sim::terrain::ground(x, y, seed) as usize * GROUND_VARIANTS + th as usize % GROUND_VARIANTS),
        (1, Tile::Soil | Tile::Crop { .. }) => edge(art::EDGE_SOIL, &|x, y| matches!(world.tile(x, y), Tile::Soil | Tile::Crop { .. })),
        (1, Tile::Path) if !is_bridge(world, x, y) => edge(art::EDGE_PATH, &|x, y| world.tile(x, y) == Tile::Path),
        (2, Tile::Flower) => draw(S_FLOWERS + (th >> 4) as usize % 2),
        (2, Tile::Garden) => draw(S_GARDEN),
        (2, Tile::Grass) if th.is_multiple_of(7) => {
            let d = (th >> 8) as usize % DETAILS;
            if match d { 0 | 2 | 5 => !coat.winter, 4 => sim::terrain::ground(x, y, seed) == sim::terrain::Ground::Forest, _ => true } { draw(S_DETAIL + d); }
        }
        _ => {}
    }
}

/// The coat of the season: the winter art is laid over the season's as snow settles (see main.rs).
pub(crate) fn coat(world: &World) -> Coat {
    let winter = world.season() == Season::Winter;
    let bare = if winter { 2 } else { world.season() as usize };
    let (base, snow) = if world.snow >= 0.999 { (3, 0.0) } else { (bare, world.snow) };
    Coat { base, snow, winter }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baked_area_reaches_past_the_view_but_not_off_the_map() {
        assert_eq!(around((50, 40), (60, 50)), (50 - MARGIN, 40 - MARGIN, 60 + MARGIN, 50 + MARGIN));
        assert_eq!(around((0, 2), (MAP_W, MAP_H - 1)), (0, 0, MAP_W, MAP_H));
    }

    #[test]
    fn a_growing_crop_does_not_bake_the_ground_again_but_a_dug_tile_does() {
        let crop = |growth| Tile::Crop { growth, kind: sim::CropKind::Potato };
        assert_eq!(looks(crop(0.1)), looks(crop(1.9)));
        assert_eq!(looks(crop(0.1)), looks(Tile::Soil));
        assert_ne!(looks(Tile::Grass), looks(Tile::Soil));
        // a felled tree uncovers grass, which may carry a detail
        assert_ne!(looks(Tile::Tree), looks(Tile::Grass));
    }
}
