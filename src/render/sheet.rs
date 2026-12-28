//! Atlas indices of every picture in the sprite sheet, and the picture helpers.

use crate::*;

// atlas indices
#[allow(dead_code)]
pub(crate) const S_SOIL: usize = 2;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_HOUSE: usize = 6;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
pub(crate) const S_TREE: usize = 7;
#[allow(dead_code)]
pub(crate) const S_ROCK: usize = 8;
pub(crate) const S_CHEST: usize = 9;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_GREENHOUSE: usize = 10;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_COOP: usize = 12;
pub(crate) const S_FENCE: usize = 14;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_WELL: usize = 18;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_WINDMILL: usize = 19;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_LANTERN: usize = 20;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_WINDMILL_B: usize = 21;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
pub(crate) const S_WATER: usize = 22; // 22, 23 = two ripple frames
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_MARKET: usize = 24;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_HOUSE_UP: usize = 25; // 25..=27 upgrade overlays
pub(crate) const S_BEEHIVE: usize = 28;
pub(crate) const S_GARDEN: usize = 29;
pub(crate) const S_SCARECROW: usize = 30;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
pub(crate) const S_PATH: usize = 34;
/// Garden decor bought after the weathervane, in DECOR order: bench, birdhouse, fountain, statue.
pub(crate) const S_DECOR: usize = 36;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_BARN: usize = 40;
// generated sprites (sprites_gen.rs), after the barn and an empty place
pub(crate) const S_TREES: usize = S_BARN + 2;
pub(crate) const S_ROCKS: usize = S_TREES + TREE_KINDS * TREE_VARIANTS;
pub(crate) const S_DETAIL: usize = S_ROCKS + ROCK_VARIANTS;
pub(crate) const S_FLOWERS: usize = S_DETAIL + DETAILS; // two flower tiles
/// Buildings at full size (sprites_bld.rs), the last sprites.
pub(crate) const S_BLD: usize = S_FLOWERS + 2;
/// Tools, the village, HUD icons (sprites_life.rs).
pub(crate) const S_LIFE: usize = S_BLD + sprites_bld::COUNT;
/// Wind sway frames (`sprites_gen::sway`), `SWAYS.len()` per picture: trees by kind and variant, then the apple
/// tree and the ripe apple tree (the scarecrow stands still).
pub(crate) const S_SWAY: usize = S_LIFE + sprites_life::COUNT;
pub(crate) const SWAY_APPLE: usize = TREE_KINDS * TREE_VARIANTS;
/// Bare winter trees, after the sway frames (two more swaying pictures: the apple tree and the ripe one).
pub(crate) const S_BARE: usize = S_SWAY + (SWAY_APPLE + 2) * sprites_gen::SWAYS.len();
/// Crops by kind and stage (sprites_crop.rs).
pub(crate) const S_CROPS: usize = S_BARE + TREE_KINDS * TREE_VARIANTS;
/// The bare orchard tree, then the great oak in leaf and bare.
pub(crate) const S_BARE_APPLE: usize = S_CROPS + sprites_crop::COUNT;
pub(crate) const S_GREAT_OAK: usize = S_BARE_APPLE + 1;
/// People (sprites_folk.rs), then animals (sprites_animal.rs): the last sprites.
pub(crate) const S_FOLK: usize = S_GREAT_OAK + 2;
pub(crate) const S_ANIMAL: usize = S_FOLK + sprites_folk::COUNT;

/// The picture of person `look` from this side (`sprites_folk::FRONT`, `BACK` or `SIDEWAYS`), walking frame 0-2.
pub(crate) fn folk_pic(look: usize, view: usize, frame: usize) -> usize { S_FOLK + look * sprites_folk::VIEWS + view + frame }

/// One of the `WORKERS` at work with their arm like this (`ARM_UP`, `ARM_OUT`, `ARM_DOWN`); others just stand sideways.
pub(crate) fn work_pic(look: usize, arm: usize) -> usize {
    use sprites_folk::{ARMS, FOLK_WORK, SIDEWAYS, WORKERS};
    WORKERS.iter().position(|w| *w == look).map_or(folk_pic(look, SIDEWAYS, 0), |i| S_FOLK + FOLK_WORK + i * ARMS + arm)
}

/// Someone standing and facing us: now and then their eyes shut for a moment, each in their own time.
pub(crate) fn standing_pic(look: usize, vt: f64) -> usize {
    folk_pic(look, if (vt + look as f64 * 1.7).rem_euclid(3.9 + look as f64 * 0.13) < 0.14 { sprites_folk::BLINK } else { sprites_folk::FRONT }, 0)
}

/// The picture of a crop at this growth; standing wheat leans `lean` px in the wind.
pub(crate) fn crop_pic(kind: CropKind, growth: f32, lean: i32) -> usize {
    use sprites_crop as c;
    let stage = if growth < 0.35 { return S_CROPS + c::SEEDS } else if growth < 0.8 { return S_CROPS + c::SPROUTS }
        else if growth < 1.3 { c::YOUNG } else if growth < RIPE { c::GROWN } else if growth > RIPE + WITHER * 0.6 { c::WILTED } else { c::RIPE };
    let blown = sprites_gen::SWAYS.iter().position(|o| *o == lean).filter(|_| kind == CropKind::Wheat && (stage == c::GROWN || stage == c::RIPE));
    S_CROPS + match blown { Some(k) => c::WHEAT_SWAY + (stage - c::GROWN) * sprites_gen::SWAYS.len() + k, None => kind as usize * c::STAGES + stage }
}

/// The picture to draw for `still` leaning `lean` px in the wind (0 = the still picture), sway slot `slot`.
pub(crate) fn swayed(still: usize, slot: usize, lean: i32) -> usize {
    match sprites_gen::SWAYS.iter().position(|o| *o == lean) { Some(k) => S_SWAY + slot * sprites_gen::SWAYS.len() + k, None => still }
}

/// The full-size picture of a building (`sprites_bld`), for the ones drawn that way.
pub(crate) fn bld_pic(b: Building) -> Option<usize> {
    use sprites_bld as p;
    match b {
        Building::Barn => Some(p::BARN), Building::Greenhouse => Some(p::GREENHOUSE), Building::Coop => Some(p::COOP),
        Building::Windmill => Some(p::WINDMILL), Building::Market => Some(p::MARKET), Building::Well => Some(p::WELL),
        Building::Lantern => Some(p::LANTERN), _ => None,
    }
}

/// The tool the farmer holds for a job (an index into `sprites_life::tool`).
pub(crate) fn tool_for(act: Act) -> Option<usize> {
    use sprites_life as l;
    match act {
        Act::Till => Some(l::HOE), Act::Chop => Some(l::AXE), Act::Mine => Some(l::PICK), Act::Fish => Some(l::ROD),
        Act::Plant => Some(l::SEEDS), Act::Harvest | Act::Orchard => Some(l::BASKET), Act::Build | Act::Upgrade => Some(l::HAMMER),
        Act::Garden => Some(l::CAN), _ => None,
    }
}

pub(crate) const S_SAPLING: usize = 31;
pub(crate) const S_APPLE: usize = 32;
pub(crate) const S_APPLE_RIPE: usize = 33;

/// The villagers of the story and their own look (`sprites_folk::LOOK_*`).
pub(crate) const STORY_FOLK: [(story::Who, usize); 10] = {
    use sprites_folk::*;
    use story::Who::*;
    [(Ezra, LOOK_EZRA), (Bea, LOOK_BEA), (Rosalind, LOOK_ROSALIND), (Pip, LOOK_PIP), (Hollis, LOOK_HOLLIS), (Nell, LOOK_NELL),
     (Marisol, LOOK_MARISOL), (Tobias, LOOK_TOBIAS), (Agnes, LOOK_AGNES), (June, LOOK_JUNE)]
};

/// How one of the valley's people looks.
pub(crate) fn soul_look(s: Soul) -> usize { match s { Soul::Villager(i) => i, Soul::Named(w) => look_of(w).unwrap_or(0) } }

pub(crate) fn look_of(who: story::Who) -> Option<usize> { STORY_FOLK.iter().find(|f| f.0 == who).map(|f| f.1) }
