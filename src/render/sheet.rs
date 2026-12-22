//! Atlas indices of every picture in the sprite sheet, and the picture helpers.

use crate::*;

// atlas indices
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
pub(crate) const S_GRASS: usize = 0;
#[allow(dead_code)]
pub(crate) const S_FLOWER: usize = 1;
#[allow(dead_code)]
pub(crate) const S_SOIL: usize = 2;
pub(crate) const S_SPROUT: usize = 3;
pub(crate) const S_LEAFY: usize = 4;
pub(crate) const S_CARROT: usize = 5;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_HOUSE: usize = 6;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
pub(crate) const S_TREE: usize = 7;
#[allow(dead_code)]
pub(crate) const S_ROCK: usize = 8;
pub(crate) const S_CHEST: usize = 9;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_GREENHOUSE: usize = 10;
pub(crate) const S_POTATO: usize = 11;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_COOP: usize = 12;
pub(crate) const S_CHICKEN: usize = 13;
pub(crate) const S_FENCE: usize = 14;
pub(crate) const S_FARMER: usize = 15; // 15, 16, 17 = idle, walk A, walk B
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
pub(crate) const S_DOG: usize = 35;
/// Garden decor bought after the weathervane, in DECOR order: bench, birdhouse, fountain, statue.
pub(crate) const S_DECOR: usize = 36;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
pub(crate) const S_BARN: usize = 40;
pub(crate) const S_COW: usize = 41;
// generated sprites (sprites_gen.rs), after the cow
pub(crate) const S_GROUND: usize = S_COW + 1;
pub(crate) const S_TREES: usize = S_GROUND + GROUND_KINDS * GROUND_VARIANTS;
pub(crate) const S_ROCKS: usize = S_TREES + TREE_KINDS * TREE_VARIANTS;
pub(crate) const S_DETAIL: usize = S_ROCKS + ROCK_VARIANTS;
pub(crate) const S_FLOWERS: usize = S_DETAIL + DETAILS; // two flower tiles
/// Buildings at full size (sprites_bld.rs), the last sprites.
pub(crate) const S_BLD: usize = S_FLOWERS + 2;
/// Phase C pictures (sprites_life.rs): farmer from behind, tools, crop stages, animals, villagers, village, icons.
pub(crate) const S_LIFE: usize = S_BLD + sprites_bld::COUNT;
/// Wind sway frames (`sprites_gen::sway`), `SWAYS.len()` per picture: trees by kind and variant, then the apple
/// tree and the ripe apple tree (the scarecrow stands still).
pub(crate) const S_SWAY: usize = S_LIFE + sprites_life::COUNT;
pub(crate) const SWAY_APPLE: usize = TREE_KINDS * TREE_VARIANTS;
/// Bare winter trees, after the sway frames (two more swaying pictures: the apple tree and the ripe one).
pub(crate) const S_BARE: usize = S_SWAY + (SWAY_APPLE + 2) * sprites_gen::SWAYS.len();
/// The bare bush stands in for an orchard tree in winter.
pub(crate) const S_BARE_SMALL: usize = S_BARE + 3 * TREE_VARIANTS;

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

/// The villagers of the story who are drawn from their own look (`sprites_life::LOOK_*`), in drawing order.
pub(crate) const STORY_FOLK: [(story::Who, usize); 10] = {
    use sprites_life::*;
    use story::Who::*;
    [(Ezra, LOOK_EZRA), (Bea, LOOK_BEA), (Rosalind, LOOK_ROSALIND), (Pip, LOOK_PIP), (Hollis, LOOK_HOLLIS), (Nell, LOOK_NELL),
     (Marisol, LOOK_MARISOL), (Tobias, LOOK_TOBIAS), (Agnes, LOOK_AGNES), (June, LOOK_JUNE)]
};

pub(crate) fn look_of(who: story::Who) -> Option<usize> { STORY_FOLK.iter().find(|f| f.0 == who).map(|f| f.1) }
