//! Wild animals (render-only): rabbits, deer, ducks and a fox that wander and flee.

use crate::*;

/// Wild animals (render-only, nothing in the sim): rabbits in the meadows, deer at the forest edge, ducks on the
/// water, a fox at night. They wander, rest (deer graze) and run from the farmer and the dog.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind { Rabbit, Deer, Duck, Fox }

pub(crate) struct Critter { pub(crate) kind: Kind, pub(crate) x: f32, pub(crate) y: f32, pub(crate) tx: f32, pub(crate) ty: f32, pub(crate) rest: f32, pub(crate) flip: bool, pub(crate) running: bool }

/// Whether a wild animal of this kind may stand on tile (x, y).
pub(crate) fn critter_fits(world: &World, kind: Kind, x: f32, y: f32) -> bool {
    if x < 1.0 || y < 1.0 || x >= (MAP_W - 1) as f32 || y >= (MAP_H - 1) as f32 { return false; }
    let (tx, ty) = (x as usize, y as usize);
    let t = world.tile(tx, ty);
    let forest = sim::terrain::ground(tx, ty, world.seed) == sim::terrain::Ground::Forest;
    match kind {
        Kind::Duck => t == Tile::Pond,
        Kind::Deer => matches!(t, Tile::Grass | Tile::Flower) && forest,
        Kind::Rabbit => matches!(t, Tile::Grass | Tile::Flower) && !forest && !reserved(tx, ty),
        Kind::Fox => matches!(t, Tile::Grass | Tile::Flower | Tile::Path),
    }
}

/// Keeps a few wild animals around the view: drops the ones far off, brings new ones in just outside the view,
/// and moves each one (wander, rest, flee).
pub(crate) fn update_critters(cs: &mut Vec<Critter>, world: &World, view: (f32, f32, f32, f32), threats: [(f32, f32); 2], dt: f32, night: bool, icy: bool) {
    use macroquad::rand::gen_range;
    let (vx0, vy0, vx1, vy1) = view;
    let near = |x: f32, y: f32, m: f32| x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
    let winter = world.season() == Season::Winter;
    cs.retain(|c| near(c.x, c.y, 14.0) && match c.kind {
        Kind::Duck => !icy,
        // the fox and, after dark, the rabbits and deer slip away once out of sight (they walk off, see below)
        Kind::Fox => night || near(c.x, c.y, 0.0),
        _ => !night || near(c.x, c.y, 0.0),
    });
    let want = |k: Kind| match k {
        Kind::Rabbit => if night { 0 } else if winter { 2 } else { 4 },
        Kind::Deer => if night { 0 } else { 3 },
        Kind::Duck => if icy { 0 } else { 4 },
        Kind::Fox => if night { 1 } else { 0 },
    };
    for kind in [Kind::Rabbit, Kind::Deer, Kind::Duck, Kind::Fox] {
        if cs.iter().filter(|c| c.kind == kind).count() >= want(kind) { continue; }
        for _ in 0..4 {
            let (x, y) = (gen_range(vx0 - 8.0, vx1 + 8.0).floor() + 0.5, gen_range(vy0 - 8.0, vy1 + 8.0).floor() + 0.5);
            // ducks may already be out on the water; the others walk in from outside the view
            if (kind != Kind::Duck && near(x, y, 0.5)) || !critter_fits(world, kind, x, y) { continue; }
            cs.push(Critter { kind, x, y, tx: x, ty: y, rest: gen_range(0.0, 3.0), flip: gen_range(0, 2) == 0, running: false });
            break;
        }
    }
    for c in cs.iter_mut() {
        let (fear, walk, run) = match c.kind { Kind::Rabbit => (3.0, 1.4, 4.5), Kind::Deer => (5.0, 0.9, 4.8), Kind::Duck => (2.5, 0.5, 1.6), Kind::Fox => (4.0, 1.6, 4.0) };
        let threat = threats.iter().copied().min_by(|a, b| (a.0 - c.x).hypot(a.1 - c.y).total_cmp(&(b.0 - c.x).hypot(b.1 - c.y))).unwrap();
        let d = (threat.0 - c.x).hypot(threat.1 - c.y);
        if d < fear && !c.running {
            // run away from the threat, to a spot the animal can stand on
            for _ in 0..6 {
                let a = (c.y - threat.1).atan2(c.x - threat.0) + gen_range(-0.7, 0.7);
                let r = gen_range(4.0, 7.0);
                let (x, y) = (c.x + a.cos() * r, c.y + a.sin() * r);
                if critter_fits(world, c.kind, x, y) { c.tx = x; c.ty = y; c.running = true; c.rest = 0.0; break; }
            }
        }
        let (dx, dy) = (c.tx - c.x, c.ty - c.y);
        let dist = dx.hypot(dy);
        if dist < 0.05 {
            c.running = false;
            if c.rest > 0.0 { c.rest -= dt; continue; }
            c.rest = gen_range(2.0, 7.0);
            // out of hours (rabbits and deer at night, the fox by day) they head off out of view, not vanish in it
            let leaving = match c.kind { Kind::Fox => !night, Kind::Rabbit | Kind::Deer => night, Kind::Duck => false };
            let (ox, oy) = if leaving {
                let (cx, cy) = ((vx0 + vx1) / 2.0, (vy0 + vy1) / 2.0);
                let d = (c.x - cx).hypot(c.y - cy).max(0.1);
                c.rest = 0.3;
                ((c.x - cx) / d * 4.0, (c.y - cy) / d * 3.0)
            } else { (0.0, 0.0) };
            for _ in 0..6 {
                let (x, y) = (c.x + ox + gen_range(-4.0, 4.0), c.y + oy + gen_range(-3.0, 3.0));
                if critter_fits(world, c.kind, x, y) { c.tx = x; c.ty = y; break; }
            }
            continue;
        }
        let step = ((if c.running { run } else { walk }) * dt).min(dist);
        let (nx, ny) = (c.x + dx / dist * step, c.y + dy / dist * step);
        if critter_fits(world, c.kind, nx, ny) { c.x = nx; c.y = ny; } else { c.tx = c.x; c.ty = c.y; }
        if dx.abs() > 0.01 { c.flip = dx < 0.0; }
    }
}
