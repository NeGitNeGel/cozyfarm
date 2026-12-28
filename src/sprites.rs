//! Sprites are authored as character grids and compiled into the binary.
//! One shared palette; every sprite is packed into a single texture atlas at startup.

pub const TILE: usize = 16;

/// (char, RGBA). '.' is transparent.
pub const PALETTE: &[(u8, [u8; 4])] = &[
    (b'o', [59, 32, 39, 255]),
    (b'O', [242, 139, 48, 255]), (b'L', [255, 184, 92, 255]), (b'D', [196, 90, 30, 255]),
    (b'g', [90, 168, 60, 255]), (b'G', [47, 110, 47, 255]), (b'l', [143, 212, 90, 255]),
    (b'H', [232, 196, 106, 255]), (b'h', [184, 145, 63, 255]), (b'b', [192, 57, 43, 255]),
    (b'w', [122, 74, 42, 255]), (b's', [245, 201, 160, 255]), (b'S', [217, 160, 122, 255]),
    (b'e', [43, 29, 29, 255]), (b'r', [233, 138, 138, 255]),
    (b'c', [208, 80, 60, 255]), (b'B', [63, 111, 181, 255]), (b'N', [44, 77, 133, 255]),
    (b'y', [240, 208, 80, 255]), (b'n', [107, 66, 38, 255]),
    // terrain
    (b'1', [120, 190, 90, 255]), (b'2', [100, 170, 76, 255]), (b'3', [150, 210, 110, 255]),
    (b'4', [139, 94, 60, 255]), (b'5', [112, 72, 45, 255]), (b'6', [160, 112, 74, 255]),
    (b'f', [250, 240, 120, 255]), (b'p', [240, 130, 170, 255]),
    // house
    (b'k', [178, 72, 52, 255]), (b'K', [130, 50, 40, 255]),
    (b'W', [236, 214, 170, 255]), (b'V', [150, 200, 230, 255]),
    // rock
    (b'x', [170, 170, 175, 255]), (b'X', [130, 130, 138, 255]), (b'z', [95, 95, 105, 255]),
    // water
    (b'a', [96, 160, 214, 255]), (b'A', [176, 218, 242, 255]),
    // chicken
    (b'q', [248, 246, 240, 255]),
    // generated ground (sprites_gen.rs): grass, dry grass, forest floor, gravel
    (b'7', [106, 178, 72, 255]), (b'8', [84, 150, 62, 255]), (b'9', [150, 206, 98, 255]), (b'0', [62, 120, 60, 255]),
    (b'T', [164, 184, 84, 255]), (b'Y', [196, 204, 112, 255]),
    (b'J', [66, 118, 64, 255]), (b'Q', [46, 90, 56, 255]), (b'R', [128, 100, 56, 255]),
    (b'u', [156, 150, 132, 255]), (b'U', [110, 104, 96, 255]), (b'v', [196, 190, 172, 255]),
    // bare earth of paths and shores (render/ground.rs)
    (b'}', [188, 160, 120, 255]), (b'|', [148, 122, 88, 255]),
    // generated trees: leaves light to deepest, pine needles, birch bark, dark and mid bark
    (b'E', [134, 200, 86, 255]), (b'F', [86, 158, 70, 255]), (b'M', [50, 112, 66, 255]), (b'P', [30, 74, 60, 255]),
    (b'C', [78, 150, 96, 255]), (b'I', [38, 96, 76, 255]),
    (b'Z', [236, 232, 218, 255]), (b'm', [74, 50, 40, 255]), (b't', [120, 84, 56, 255]),
    // generated buildings (sprites_bld.rs): red roof tiles, wooden shingles (both snowy in winter), plaster shade
    (b'i', [204, 96, 66, 255]), (b'j', [166, 68, 52, 255]), (b'(', [158, 118, 78, 255]), (b')', [122, 88, 58, 255]),
    (b'{', [212, 188, 146, 255]),
    // trees (sprites_tree.rs): sunlit leaf, the crown's rim, blossom light to deep, birch leaves, bark that snow lies on
    (b'!', [186, 216, 104, 255]), (b'*', [22, 56, 56, 255]),
    (b'<', [178, 210, 110, 255]), (b'=', [124, 186, 84, 255]), (b'>', [76, 146, 74, 255]),
    (b'+', [152, 204, 92, 255]), (b'-', [98, 164, 72, 255]), (b'&', [66, 44, 38, 255]),
    // crops (sprites_crop.rs), the same in every season: deep leaf, bright straw
    (b'%', [30, 74, 52, 255]), (b'~', [255, 238, 150, 255]),
    // sunlit roof tile (snowy in winter)
    (b'_', [230, 134, 82, 255]),
    // village slate roofs (snowy in winter)
    (b'[', [108, 118, 140, 255]), (b']', [84, 92, 114, 255]),
];

/// Colours that change with the season: (char, [spring, summer, autumn, winter]). Grass browns in autumn and lies
/// under snow in winter; leaves turn orange and red, then go frosty; pines only get snow on their lit side.
pub const SEASON_PALETTE: &[(u8, [[u8; 3]; 4])] = &[
    (b'7', [[112, 190, 78], [106, 178, 72], [150, 162, 80], [228, 236, 244]]),
    (b'8', [[88, 162, 66], [84, 150, 62], [124, 136, 66], [208, 220, 234]]),
    (b'9', [[160, 216, 104], [150, 206, 98], [188, 186, 96], [246, 250, 253]]),
    (b'0', [[64, 126, 62], [62, 120, 60], [100, 104, 58], [186, 200, 220]]),
    (b'T', [[160, 190, 88], [164, 184, 84], [196, 164, 80], [220, 230, 240]]),
    (b'Y', [[192, 210, 114], [196, 204, 112], [222, 192, 104], [240, 246, 252]]),
    (b'J', [[68, 124, 66], [66, 118, 64], [112, 92, 54], [212, 222, 234]]),
    (b'Q', [[48, 94, 58], [46, 90, 56], [86, 68, 44], [178, 192, 212]]),
    (b'R', [[118, 104, 60], [128, 100, 56], [176, 98, 42], [196, 206, 222]]),
    (b'u', [[156, 150, 132], [156, 150, 132], [150, 142, 124], [206, 210, 218]]),
    (b'v', [[196, 190, 172], [196, 190, 172], [190, 182, 164], [238, 242, 248]]),
    (b'}', [[188, 160, 120], [188, 160, 120], [180, 152, 112], [214, 216, 224]]),
    (b'|', [[148, 122, 88], [148, 122, 88], [142, 116, 82], [176, 172, 180]]),
    (b'E', [[150, 214, 100], [134, 200, 86], [244, 186, 72], [242, 246, 252]]),
    (b'F', [[96, 172, 78], [86, 158, 70], [224, 124, 44], [204, 212, 224]]),
    (b'M', [[56, 122, 70], [50, 112, 66], [176, 74, 38], [132, 128, 130]]),
    (b'P', [[32, 80, 62], [30, 74, 60], [112, 50, 36], [90, 84, 92]]),
    (b'C', [[86, 160, 100], [78, 150, 96], [74, 140, 90], [232, 238, 246]]),
    (b'I', [[40, 102, 78], [38, 96, 76], [36, 90, 72], [44, 92, 80]]),
    (b'!', [[200, 228, 116], [186, 216, 104], [252, 216, 112], [250, 252, 255]]),
    (b'*', [[24, 62, 56], [22, 56, 56], [88, 42, 40], [78, 84, 104]]),
    (b'<', [[255, 226, 232], [178, 210, 110], [240, 132, 82], [250, 252, 255]]),
    (b'=', [[246, 178, 202], [124, 186, 84], [212, 74, 56], [226, 234, 246]]),
    (b'>', [[214, 118, 160], [76, 146, 74], [156, 44, 48], [188, 198, 216]]),
    (b'+', [[164, 216, 104], [152, 204, 92], [250, 208, 84], [236, 242, 250]]),
    (b'-', [[108, 178, 78], [98, 164, 72], [220, 160, 52], [198, 208, 224]]),
    (b'&', [[66, 44, 38], [66, 44, 38], [66, 44, 38], [236, 242, 250]]),
    (b'_', [[230, 134, 82], [230, 134, 82], [222, 128, 78], [250, 252, 255]]),
    (b'i', [[204, 96, 66], [204, 96, 66], [196, 92, 62], [244, 247, 252]]),
    (b'j', [[166, 68, 52], [166, 68, 52], [160, 66, 50], [212, 222, 238]]),
    (b'(', [[158, 118, 78], [158, 118, 78], [152, 112, 74], [244, 247, 252]]),
    (b')', [[122, 88, 58], [122, 88, 58], [118, 84, 56], [212, 222, 238]]),
    (b'[', [[108, 118, 140], [108, 118, 140], [104, 112, 132], [244, 247, 252]]),
    (b']', [[84, 92, 114], [84, 92, 114], [80, 88, 108], [212, 222, 238]]),
];

/// A palette colour as it looks in the given season (0 spring, 1 summer, 2 autumn, 3 winter).
pub fn season_color(c: u8, season: usize) -> [u8; 4] {
    match SEASON_PALETTE.iter().find(|(k, _)| *k == c) {
        Some((_, v)) => { let [r, g, b] = v[season.min(3)]; [r, g, b, 255] }
        None => color_of(c),
    }
}

pub fn color_of(c: u8) -> [u8; 4] {
    PALETTE.iter().find(|(k, _)| *k == c).map(|(_, v)| *v).unwrap_or([0, 0, 0, 0])
}

pub const GRASS: [&str; 16] = [
    "1111111111111111", "1111211111111311", "1111111112111111", "1311111111111111",
    "1111111111111121", "1111112111111111", "1111111111311111", "1121111111111111",
    "1111111111111111", "1111111311111211", "1111111111111111", "1311211111111111",
    "1111111111112111", "1111111111111111", "1111311112111111", "1111111111111131",
];

pub const FLOWER: [&str; 16] = [
    "1111111111111111", "1111211111111311", "111111111p111111", "131111111pfp1111",
    "1111111111p11121", "1111112111g11111", "1111f11111g11111", "112fff1111111111",
    "11111f1111111111", "11111g1311111211", "11111g1111111111", "1311211111111111",
    "1111111111112111", "1111111111111111", "1111311112111111", "1111111111111131",
];

pub const SOIL: [&str; 16] = [
    "4444444444444444", "4556455645564556", "4444444444444444", "4644464446444644",
    "4444444444444444", "4556455645564556", "4444444444444444", "4644464446444644",
    "4444444444444444", "4556455645564556", "4444444444444444", "4644464446444644",
    "4444444444444444", "4556455645564556", "4444444444444444", "4644464446444644",
];

/// Crop growth stages drawn over soil ('.' = transparent).
pub const SPROUT: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "................", ".......olo......",
    "......olgo......", ".......ogo......", "........o.......", "................",
    "................", "................", "................", "................",
];

pub const LEAFY: [&str; 16] = [
    "................", "................", "................", "................",
    "......oo.oo.....", ".....olgoglo....", "......oglGgo....", ".....oolGGoo....",
    "....olggGGgglo..", ".....ooGGGGoo...", ".......oGGo.....", "........oo......",
    "................", "................", "................", "................",
];

pub const CARROT: [&str; 16] = [
    "........oo.oo...", ".......olgoglo..", "........oglGgo..", "......oo.oGGo.oo",
    ".....olggoGGoglo", "......ooGGGGGGo.", ".......ooooo....", "......oLLOOOo...",
    ".....oLOOOODo...", "....oLOODOODo...", "...oLOOOODDo....", "...oOOOODDo.....",
    "..oOODOODo......", "..oOODDo........", ".oDDDo..........", ".ooo............",
];

const FARMER_TOP: [&str; 20] = [
    "................", "......oooo......", ".....oHHHHo.....", "....oHHHHHHo....",
    "...obbbbbbbbo...", ".ooHHHHHHHHHHoo.", "oHHHHHHHHHHHHHHo", ".oohhhhhhhhhhoo.",
    "...owsssssswo...", "...osesssseso...", "...osrssssrso...", "....oSssssSo....",
    ".....oooooo.....", "...occcccccco...", "..occBccccBcco..", ".occcBBBBBBccco.",
    ".occByBBBByBcco.", ".osoBBBBBBBBoso.", "..ooBBBBBBBBoo..", "...oNNNNNNNNo...",
];
const LEGS_IDLE: [&str; 4] = ["...oBBBooBBBo...", "...oBBBooBBBo...", "...onnnoonnno...", "...oooo..oooo..."];
const LEGS_A: [&str; 4] = ["...oBBBooBBBo...", "...oBBBo.onnno..", "...onnno..ooo...", "...oooo........."];
const LEGS_B: [&str; 4] = ["...oBBBooBBBo...", "..onnno.oBBBo...", "...ooo..onnno...", ".........oooo..."];

pub fn farmer(frame: usize) -> Vec<&'static str> {
    let legs = match frame { 1 => &LEGS_A, 2 => &LEGS_B, _ => &LEGS_IDLE };
    FARMER_TOP.iter().chain(legs.iter()).copied().collect()
}

pub const HOUSE_SPRITE: [&str; 16] = [
    "................", "................", "................", "................",
    "......oooo......", "....ookkkkoo....", "..ookkkkkkkkoo..", "okkkkkkkkkkkkkko",
    "oKKKKKKKKKKKKKKo", ".oWWWWWWWWWWWWo.", ".oWVVWWWWWWVVWo.", ".oWVVWWWWWWVVWo.",
    ".oWWWWWnnWWWWWo.", ".oWWWWWnnWWWWWo.", ".oWWWWWnnWWWWWo.", ".oooooooooooooo.",
];

pub const TREE: [&str; 16] = [
    "................", ".....oooooo.....", "...ooggglggoo...", "..oggglllgggGo..",
    "..ogglgggggGGo..", ".oggggggglgggGo.", ".ogglgggggggGGo.", ".oGggggglggGGGo.",
    "..oGGgggggGGGo..", "...ooGGGGGGoo...", ".....oo55oo.....", "......o45o......",
    "......o45o......", "......o45o......", ".....oo44oo.....", "................",
];

pub const ROCK: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "......oooo......", "....ooxxxXoo....", "...oxxxxxXXXo...",
    "..oxxxXxxXXXzo..", "..oxxXXXXXXzzo..", ".oXxXXXXXXzzzzo.", ".oXXXXXzzzzzzzo.",
    "..oozzzzzzzzoo..", "....oooooooo....", "................", "................",
];

pub const CHEST: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "...oooooooooo...", "..o6666666666o..",
    "..o4444444444o..", "..oooooyyooooo..", "..o4444yy4444o..", "..o5555555555o..",
    "..o4444444444o..", "..oooooooooooo..", "................", "................",
];

pub const GREENHOUSE: [&str; 16] = [
    "................", "................", "................", ".......oo.......",
    ".....ooVVoo.....", "...ooVVVVVVoo...", ".ooVVVVVVVVVVoo.", "oVVVVVVooVVVVVVo",
    "oVVVVVVooVVVVVVo", "oVgVgVVooVgVgVVo", "ogggggVooVgggggo", "ogGgGgVooVgGgGgo",
    "oGGGGGGooGGGGGGo", "oooooooooooooooo", "................", "................",
];

pub const POTATO: [&str; 16] = [
    "................", "................", "................", "......oo.oo.....",
    ".....olgoglo....", "....oglGgGglo...", "...ogGGgGGgGo...", "....oGGGGGGo....",
    ".....ooGGoo.....", "....oo..oo.oo...", "...ohHo.ohHo....", "...ohho.ohho....",
    "....oo...oo.....", "................", "................", "................",
];

pub const COOP: [&str; 16] = [
    "................", "................", "................", "................",
    "......oooo......", "....ookkkkoo....", "..ookkkkkkkkoo..", ".okkkkkkkkkkkko.",
    ".oKKKKKKKKKKKKo.", "..o4646464646o..", "..o6464ooo646o..", "..o4646ooo464o..",
    "..o6464ooo646o..", "..oooooooooooo..", ".....ff..f......", "................",
];

pub const CHICKEN: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "................", "........oo......",
    ".......obbo.....", "......oqeqoy....", "..o...oqqqo.....", "..oqooqqqqqo....",
    "..oqqqqqqqqo....", "...oqqqqqqo.....", "....oooooo......", ".....y..y.......",
];

pub const FENCE: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "................", ".o....o....o....",
    "o6o..o6o..o6o...", "o6oooo6oooo6oooo", "o66666666666666o", "o6oooo6oooo6oooo",
    "o66666666666666o", "o4oooo4oooo4oooo", "ooo..ooo..ooo...", "................",
];

pub const WELL: [&str; 16] = [
    "................", "................", "...oooooooooo...", "..okkkkkkkkkko..",
    ".okkkkkkkkkkkko.", "..o6o......o6o..", "..o6o..oo..o6o..", "..o6o.o66o.o6o..",
    "..o6oooooooo6o..", "..oxxxxxxxxxxo..", ".oxXxXxXxXxXxXo.", ".oXxXxXxXxXxXxo.",
    ".oxXxXBBBBXxXxo.", ".oXxXxBBBBxXxXo.", "..oooooooooooo..", "................",
];

pub const WINDMILL: [&str; 16] = [
    "....o........o..", "...oWo......oWo.", "....oWo....oWo..", ".....oWo..oWo...",
    "......oWooWo....", ".......oyyo.....", "......oWooWo....", ".....oWo..oWo...",
    "....oWo.oWWo....", "...oWo.oWWWWo...", "......oWWVWWo...", "......oWWWWWo...",
    ".....oWWWWWWWo..", ".....oWWnnWWWo..", ".....oWWnnWWWo..", ".....oooooooooo.",
];

pub const LANTERN: [&str; 16] = [
    "................", "................", "......oooo......", ".....oyyyyo.....",
    ".....oyLLyo.....", ".....oyLLyo.....", "......oooo......", ".......o6o......",
    ".......o6o......", ".......o6o......", ".......o6o......", ".......o6o......",
    ".......o4o......", "......o44oo.....", "......oooooo....", "................",
];

/// Second windmill frame: blades turned 45 degrees (a plus instead of an X).
pub const WINDMILL_B: [&str; 16] = [
    ".......oWo......", ".......oWo......", ".......oWo......", ".......oWo......",
    ".......oWo......", "oWWWWWWWyyWWWWWo", ".......oWo......", ".......oWo......",
    "........oWWo....", ".......oWWWWo...", "......oWWVWWo...", "......oWWWWWo...",
    ".....oWWWWWWWo..", ".....oWWnnWWWo..", ".....oWWnnWWWo..", ".....oooooooooo.",
];

/// Pond water, two frames so the ripples drift.
pub const WATER: [&str; 16] = [
    "BBBBBBBBBBBBBBBB", "BBBaBBBBBBBBBaBB", "BBaAaBBBBBBBaAaB", "BBBaBBBBBBBBBaBB",
    "BBBBBBBBBaBBBBBB", "BBBBBBBBaAaBBBBB", "BaBBBBBBBaBBBBBB", "aAaBBBBBBBBBBBaB",
    "BaBBBBBBBBBBBaAa", "BBBBBBaBBBBBBBaB", "BBBBBaAaBBBBBBBB", "BBBBBBaBBBBBBBBB",
    "BBaBBBBBBBBBaBBB", "BaAaBBBBBBBaAaBB", "BBaBBBBBBBBBaBBB", "BBBBBBBBBBBBBBBB",
];

pub const WATER_B: [&str; 16] = [
    "BBBBBBBBBBBBBBBB", "BBBBBBBBBBBBBBBB", "BBBBaBBBBBBBBBaB", "BBBaAaBBBBBBBaAa",
    "BBBBaBBBBaBBBBaB", "BBBBBBBBaAaBBBBB", "BBBBBBBBBaBBBBBB", "BaBBBBBBBBBBBBBB",
    "aAaBBBBBBBBBBBaB", "BaBBBBBaBBBBBaAa", "BBBBBBaAaBBBBBaB", "BBBBBBBaBBBBBBBB",
    "BBBaBBBBBBBBBBBB", "BBaAaBBBBBBBaBBB", "BBBaBBBBBBBaAaBB", "BBBBBBBBBBBBBBBB",
];

/// Market stall: striped awning over a counter with goods.
pub const MARKET: [&str; 16] = [
    "................", "................", "...oooooooooooo.", "..obqbqbqbqbqbo.",
    "..obqbqbqbqbqbo.", "..ooooooooooooo.", "..ow........wo..", "..ow..O.cy..wo..",
    "..ow.OOLcyy.wo..", "..owhhhhhhhhhwo.", "..owhHHHHHHhwo..", "..ownnnnnnnnwo..",
    "..ow........wo..", "..ow........wo..", "..oo........oo..", "................",
];

/// House upgrade overlays, drawn over the base house (level 1: flower boxes, 2: porch lamps, 3: gold ridge).
pub const HOUSE_UP1: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "................", "................",
    "................", "................", "................", "................",
    "...bp......bp...", "................", "................", "................",
];
pub const HOUSE_UP2: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", "................", "................",
    "................", "................", "................", "......y..y......",
    "......o..o......", "................", "................", "................",
];
pub const HOUSE_UP3: [&str; 16] = [
    "................", "................", "................", "................",
    "......yyyy......", "....yy....yy....", "................", "................",
    "................", "................", "................", "................",
    "................", "................", "................", "................",
];

/// Straw skep beehive on a stand.
pub const BEEHIVE: [&str; 16] = [
    "................", "................", "................", ".......oo.......",
    ".....oooyyo.....", "....oyyyyyyo....", "...ohhhhhhhho...", "...oyyyyyyyyo...",
    "...ohhhhhhhho...", "...oyyyyoyyyo...", "...ohhhhhhhho...", "....oyyyyyyo....",
    ".....oooooo.....", ".....w....w.....", ".....w....w.....", "................",
];

/// Flower bed laid over grass.
pub const GARDEN: [&str; 16] = [
    "................", "................", "................", "...p...f...p....",
    "..pfp.fqf.pfp...", "..gpg.gfg.gpg.f.", "..Ggg.Ggg.Ggg.g.", "................",
    "................", "................", "...f...p...f....", "..fqf.pfp.fqf...",
    "..gfg.gpg.gfg.p.", "..Ggg.Ggg.Ggg.g.", "................", "................",
];

/// Scarecrow in a straw hat.
pub const SCARECROW: [&str; 16] = [
    "................", "......oooo......", ".....oHHHHo.....", "...ooooooooooo..",
    ".....osssso.....", ".....oesseo.....", "......oSSo......", "..ooookkkkooo...",
    ".yyyoHkkkkHoyyy.", "...o..kkkk..o...", "......okko......", ".......w........",
    ".......w........", ".......w........", ".......w........", "......www.......",
];

/// Cobbled path tile, drawn over grass.
pub const PATH: [&str; 16] = [
    "................", "................", "..xxxXxxxXxx....", ".xXXzxxXXzxxX...",
    ".xxxxXxxxxXxxx..", "..XzxxxXzxxxx...", ".xxxXxxxXxzxxx..", ".xzxxxXxxxXxx...",
    "..xxXxxxzxxxXx..", ".xXxxzxxxXxxxx..", "..xxxXxxxxzxx...", ".xzxxxxXxxxxxx..",
    "..xxXxxxXxxXx...", "................", "................", "................",
];

/// Small brown dog, facing right.
pub const DOG: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "................", ".............oo.", "...........ooHHo",
    "..o.ooooooooHHHo", ".oHooHHHHHHHeHHo", "..oHHHHHHHHHHooo", "...oHHHHHHHHHo..",
    "...oHooHHooHHo..", "...ohoohhoohho..", "...oo.oo.oo.oo..", "................",
];

/// Every sprite in atlas order; the indices are the `S_*` constants in main.rs.
pub const BENCH: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    ".oooooooooooooo.",
    ".owwwwwwwwwwwwo.",
    ".onnnnnnnnnnnno.",
    ".oooooooooooooo.",
    ".owwwwwwwwwwwwo.",
    ".oooooooooooooo.",
    "..on........no..",
    "..on........no..",
    "..on........no..",
    "..oo........oo..",
];

pub const BIRDHOUSE: [&str; 16] = [
    "................",
    "......oooo......",
    ".....okkkko.....",
    "....okkkkkko....",
    "...okkKKKKkko...",
    "..ooooooooooo...",
    "...owwwwwwwo....",
    "...owwoeowwo....",
    "...owwoeowwo....",
    "...owwwwwwwo....",
    "...oooonoooo....",
    ".......n........",
    ".......n........",
    ".......n........",
    "......onno......",
    "......oooo......",
];

pub const FOUNTAIN: [&str; 16] = [
    "................",
    ".......AA.......",
    "......A..A......",
    ".......aa.......",
    ".......xx.......",
    "......oxxo......",
    "....ooxXXxoo....",
    "...oAaaaaaaAo...",
    "..oxAaaaaaaAxo..",
    "..oxxxxxxxxxxo..",
    "..oXXXXXXXXXXo..",
    "...oxxxxxxxxo...",
    "....oXXXXXXo....",
    "....oxxxxxxo....",
    "...ozzzzzzzzo...",
    "...oooooooooo...",
];

pub const STATUE: [&str; 16] = [
    "......oooo......",
    ".....oxxxxo.....",
    ".....oxXxXo.....",
    ".....oxxxxo.....",
    "......oxxo......",
    "....oxxxxxxo....",
    "...oxxXxxXxxo...",
    "...oxoxxxxoxo...",
    "...oo.oxxo.oo...",
    "......oxxo......",
    "......oxxo......",
    ".....oxooxo.....",
    "...ooooooooooo..",
    "...oyyyyyyyyyo..",
    "...oXXXXXXXXXo..",
    "...ooooooooooo..",
];

pub const BARN: [&str; 16] = [
    "......oooo......",
    "....ookkkkoo....",
    "..ookkkkkkkkoo..",
    ".okkkkkkkkkkkko.",
    "okkkkkKKKKkkkkko",
    "oooooooooooooooo",
    ".obbbbbbbbbbbbo.",
    ".obWWbbbbbbWWbo.",
    ".obWWbbbbbbWWbo.",
    ".obbbboooobbbbo.",
    ".obbbboWWobbbbo.",
    ".obbbbowwobbbbo.",
    ".obbbbowwobbbbo.",
    ".obbbbowwobbbbo.",
    ".oooooooooooooo.",
    "................",
];

pub const COW: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..oo............",
    ".oqqo.oooooooo..",
    ".oqeqoqqqqeeqqo.",
    "oqqqqoqeeqqqqqqo",
    "orrqoqqqqqqeeqqo",
    ".oooqqqqqqqqqqqo",
    "....oqeeqqqqqqo.",
    "....oqoooooooqo.",
    "....oqo.....oqo.",
    "....oeo.....oeo.",
    "....ooo.....ooo.",
];

/// Pixel font: 5 wide, 11 rows per glyph ('/' between rows). Rows 0-1 hold accents over capitals,
/// rows 2-8 the letter (baseline under row 8), rows 9-10 descenders and cedillas.
/// Covers printable ASCII plus the Turkish letters, so Turkish lines from old saves still draw.
pub const FONT_W: usize = 5;
pub const FONT_H: usize = 11;
pub const FONT_BASE: usize = 9; // rows above the baseline
pub const FONT: &[(char, &str)] = &[
    (' ', "...../...../...../...../...../...../...../...../...../...../....."),
    ('!', "...../...../..#../..#../..#../..#../..#../...../..#../...../....."),
    ('"', "...../...../.#.#./.#.#./...../...../...../...../...../...../....."),
    ('#', "...../...../.#.#./.#.#./#####/.#.#./#####/.#.#./.#.#./...../....."),
    ('$', "...../...../..#../.####/#.#../.###./..#.#/####./..#../...../....."),
    ('%', "...../...../##.../##..#/...#./..#../.#.../#..##/...##/...../....."),
    ('&', "...../...../.##../#..#./#.#../.#.../#.#.#/#..#./.##.#/...../....."),
    ('\'', "...../...../..#../..#../...../...../...../...../...../...../....."),
    ('(', "...../...../...#./..#../.#.../.#.../.#.../..#../...#./...../....."),
    (')', "...../...../.#.../..#../...#./...#./...#./..#../.#.../...../....."),
    ('*', "...../...../...../..#../#.#.#/.###./#.#.#/..#../...../...../....."),
    ('+', "...../...../...../..#../..#../#####/..#../..#../...../...../....."),
    (',', "...../...../...../...../...../...../...../..#../..#../.#.../....."),
    ('-', "...../...../...../...../...../#####/...../...../...../...../....."),
    ('.', "...../...../...../...../...../...../...../...../..#../...../....."),
    ('/', "...../...../...../....#/...#./..#../.#.../#..../...../...../....."),
    ('0', "...../...../.###./#...#/#..##/#.#.#/##..#/#...#/.###./...../....."),
    ('1', "...../...../..#../.##../..#../..#../..#../..#../.###./...../....."),
    ('2', "...../...../.###./#...#/....#/...#./..#../.#.../#####/...../....."),
    ('3', "...../...../#####/...#./..#../...#./....#/#...#/.###./...../....."),
    ('4', "...../...../...#./..##./.#.#./#..#./#####/...#./...#./...../....."),
    ('5', "...../...../#####/#..../####./....#/....#/#...#/.###./...../....."),
    ('6', "...../...../..##./.#.../#..../####./#...#/#...#/.###./...../....."),
    ('7', "...../...../#####/....#/...#./..#../.#.../.#.../.#.../...../....."),
    ('8', "...../...../.###./#...#/#...#/.###./#...#/#...#/.###./...../....."),
    ('9', "...../...../.###./#...#/#...#/.####/....#/...#./.##../...../....."),
    (':', "...../...../...../...../..#../...../...../..#../...../...../....."),
    (';', "...../...../...../...../..#../...../...../..#../..#../.#.../....."),
    ('<', "...../...../...#./..#../.#.../#..../.#.../..#../...#./...../....."),
    ('=', "...../...../...../...../#####/...../#####/...../...../...../....."),
    ('>', "...../...../.#.../..#../...#./....#/...#./..#../.#.../...../....."),
    ('?', "...../...../.###./#...#/....#/...#./..#../...../..#../...../....."),
    ('@', "...../...../.###./#...#/....#/.##.#/#.#.#/#.#.#/.###./...../....."),
    ('A', "...../...../.###./#...#/#...#/#####/#...#/#...#/#...#/...../....."),
    ('B', "...../...../####./#...#/#...#/####./#...#/#...#/####./...../....."),
    ('C', "...../...../.###./#...#/#..../#..../#..../#...#/.###./...../....."),
    ('D', "...../...../###../#..#./#...#/#...#/#...#/#..#./###../...../....."),
    ('E', "...../...../#####/#..../#..../####./#..../#..../#####/...../....."),
    ('F', "...../...../#####/#..../#..../####./#..../#..../#..../...../....."),
    ('G', "...../...../.###./#...#/#..../#.###/#...#/#...#/.####/...../....."),
    ('H', "...../...../#...#/#...#/#...#/#####/#...#/#...#/#...#/...../....."),
    ('I', "...../...../.###./..#../..#../..#../..#../..#../.###./...../....."),
    ('J', "...../...../..###/...#./...#./...#./...#./#..#./.##../...../....."),
    ('K', "...../...../#...#/#..#./#.#../##.../#.#../#..#./#...#/...../....."),
    ('L', "...../...../#..../#..../#..../#..../#..../#..../#####/...../....."),
    ('M', "...../...../#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#/...../....."),
    ('N', "...../...../#...#/#...#/##..#/#.#.#/#..##/#...#/#...#/...../....."),
    ('O', "...../...../.###./#...#/#...#/#...#/#...#/#...#/.###./...../....."),
    ('P', "...../...../####./#...#/#...#/####./#..../#..../#..../...../....."),
    ('Q', "...../...../.###./#...#/#...#/#...#/#.#.#/#..#./.##.#/...../....."),
    ('R', "...../...../####./#...#/#...#/####./#.#../#..#./#...#/...../....."),
    ('S', "...../...../.####/#..../#..../.###./....#/....#/####./...../....."),
    ('T', "...../...../#####/..#../..#../..#../..#../..#../..#../...../....."),
    ('U', "...../...../#...#/#...#/#...#/#...#/#...#/#...#/.###./...../....."),
    ('V', "...../...../#...#/#...#/#...#/#...#/#...#/.#.#./..#../...../....."),
    ('W', "...../...../#...#/#...#/#...#/#.#.#/#.#.#/#.#.#/.#.#./...../....."),
    ('X', "...../...../#...#/#...#/.#.#./..#../.#.#./#...#/#...#/...../....."),
    ('Y', "...../...../#...#/#...#/.#.#./..#../..#../..#../..#../...../....."),
    ('Z', "...../...../#####/....#/...#./..#../.#.../#..../#####/...../....."),
    ('[', "...../...../.###./.#.../.#.../.#.../.#.../.#.../.###./...../....."),
    ('\\', "...../...../...../#..../.#.../..#../...#./....#/...../...../....."),
    (']', "...../...../.###./...#./...#./...#./...#./...#./.###./...../....."),
    ('^', "...../...../..#../.#.#./#...#/...../...../...../...../...../....."),
    ('_', "...../...../...../...../...../...../...../...../#####/...../....."),
    ('`', "...../...../.#.../..#../...../...../...../...../...../...../....."),
    ('a', "...../...../...../...../.###./....#/.####/#...#/.####/...../....."),
    ('b', "...../...../#..../#..../####./#...#/#...#/#...#/####./...../....."),
    ('c', "...../...../...../...../.###./#..../#..../#...#/.###./...../....."),
    ('d', "...../...../....#/....#/.####/#...#/#...#/#...#/.####/...../....."),
    ('e', "...../...../...../...../.###./#...#/#####/#..../.###./...../....."),
    ('f', "...../...../..##./.#..#/.#.../###../.#.../.#.../.#.../...../....."),
    ('g', "...../...../...../...../.####/#...#/#...#/.####/....#/....#/.###."),
    ('h', "...../...../#..../#..../#.##./##..#/#...#/#...#/#...#/...../....."),
    ('i', "...../...../..#../...../.##../..#../..#../..#../.###./...../....."),
    ('j', "...../...../...#./...../..##./...#./...#./...#./...#./#..#./.##.."),
    ('k', "...../...../#..../#..../#..#./#.#../##.../#.#../#..#./...../....."),
    ('l', "...../...../.##../..#../..#../..#../..#../..#../.###./...../....."),
    ('m', "...../...../...../...../##.#./#.#.#/#.#.#/#.#.#/#.#.#/...../....."),
    ('n', "...../...../...../...../#.##./##..#/#...#/#...#/#...#/...../....."),
    ('o', "...../...../...../...../.###./#...#/#...#/#...#/.###./...../....."),
    ('p', "...../...../...../...../####./#...#/#...#/####./#..../#..../#...."),
    ('q', "...../...../...../...../.####/#...#/#...#/.####/....#/....#/....#"),
    ('r', "...../...../...../...../#.##./##..#/#..../#..../#..../...../....."),
    ('s', "...../...../...../...../.####/#..../.###./....#/####./...../....."),
    ('t', "...../...../.#.../.#.../###../.#.../.#.../.#..#/..##./...../....."),
    ('u', "...../...../...../...../#...#/#...#/#...#/#..##/.##.#/...../....."),
    ('v', "...../...../...../...../#...#/#...#/#...#/.#.#./..#../...../....."),
    ('w', "...../...../...../...../#...#/#...#/#.#.#/#.#.#/.#.#./...../....."),
    ('x', "...../...../...../...../#...#/.#.#./..#../.#.#./#...#/...../....."),
    ('y', "...../...../...../...../#...#/#...#/#...#/.####/....#/....#/.###."),
    ('z', "...../...../...../...../#####/...#./..#../.#.../#####/...../....."),
    ('{', "...../...../...#./..#../..#../.#.../..#../..#../...#./...../....."),
    ('|', "...../...../..#../..#../..#../..#../..#../..#../..#../...../....."),
    ('}', "...../...../.#.../..#../..#../...#./..#../..#../.#.../...../....."),
    ('~', "...../...../...../...../.#.../#.#.#/...#./...../...../...../....."),
    ('ı', "...../...../...../...../.##../..#../..#../..#../.###./...../....."),
    ('Ç', "...../...../.###./#...#/#..../#..../#..../#...#/.###./..#../.#..."),
    ('ç', "...../...../...../...../.###./#..../#..../#...#/.###./..#../.#..."),
    ('Ş', "...../...../.####/#..../#..../.###./....#/....#/####./..#../.#..."),
    ('ş', "...../...../...../...../.####/#..../.###./....#/####./..#../.#..."),
    ('Ö', ".#.#./...../.###./#...#/#...#/#...#/#...#/#...#/.###./...../....."),
    ('ö', "...../...../.#.#./...../.###./#...#/#...#/#...#/.###./...../....."),
    ('Ü', ".#.#./...../#...#/#...#/#...#/#...#/#...#/#...#/.###./...../....."),
    ('ü', "...../...../.#.#./...../#...#/#...#/#...#/#..##/.##.#/...../....."),
    ('İ', "..#../...../.###./..#../..#../..#../..#../..#../.###./...../....."),
    ('Ğ', "#...#/.###./.###./#...#/#..../#.###/#...#/#...#/.####/...../....."),
    ('ğ', "...../...../#...#/.###./.####/#...#/#...#/.####/....#/....#/.###."),
];

/// Every sprite in atlas order: the hand-drawn ones (indices in main.rs), then the generated ones
/// (trees, rocks, ground details, flowers; see render/sheet.rs, S_TREES and on).
pub fn sheet() -> Vec<Vec<String>> {
    use crate::{sprites_gen as g, sprites_tree as t};
    let f = [farmer(0), farmer(1), farmer(2)];
    // slices, not one Vec per picture: each array size used to get its own copy of the conversion code
    let hand: &[&[&str]] = &[
        &GRASS, &FLOWER, &SOIL,
        &SPROUT, &LEAFY, &CARROT, &HOUSE_SPRITE, &TREE, &ROCK, &CHEST, &GREENHOUSE, &POTATO, &COOP, &CHICKEN, &FENCE,
        &f[0], &f[1], &f[2], &WELL, &WINDMILL, &LANTERN, &WINDMILL_B, &WATER, &WATER_B, &MARKET, &HOUSE_UP1, &HOUSE_UP2, &HOUSE_UP3, &BEEHIVE, &GARDEN, &SCARECROW, &[], &[], &[], &PATH, &DOG,
        &BENCH, &BIRDHOUSE, &FOUNTAIN, &STATUE, &BARN, &COW,
    ];
    let mut all: Vec<Vec<String>> = hand.iter().map(|s| s.iter().map(|r| r.to_string()).collect()).collect();
    // the orchard's trees, in the places of the first hand-drawn ones
    (all[31], all[32], all[33]) = (t::sapling(), t::apple(false), t::apple(true));
    let mut wild = Vec::new();
    for k in 0..t::TREE_KINDS { for v in 0..t::TREE_VARIANTS { wild.push(t::tree(k, v as u32)); } }
    all.extend(wild.iter().cloned());
    for v in 0..g::ROCK_VARIANTS { all.push(g::rock(v as u32)); }
    for i in 0..g::DETAILS { all.push(g::detail(i)); }
    all.push(g::flowers(0)); all.push(g::flowers(1));
    all.extend(crate::sprites_bld::all());
    all.extend(crate::sprites_life::all());
    // wind sway frames (crown moves, trunk stays): every tree, then the apple trees
    wild.extend([t::apple(false), t::apple(true)]);
    for w in &wild { for off in g::SWAYS { all.push(g::sway(w, off)); } }
    // bare winter trees
    for k in 0..t::TREE_KINDS { for v in 0..t::TREE_VARIANTS { all.push(t::bare_tree(k, v as u32)); } }
    all.extend(crate::sprites_crop::all());
    all.extend([t::bare_apple(), t::great_oak(false), t::great_oak(true)]);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row is exactly 16 characters wide and uses only palette colours (or '.'), so no pixel silently turns transparent.
    #[test]
    fn sprites_are_16x16_and_use_the_palette() {
        let sheet = sheet();
        assert!(sheet.len() > 30);
        for (i, s) in sheet.iter().enumerate() {
            assert!(s.len() >= TILE && s.len() % 4 == 0, "sprite {i} has {} rows", s.len()); // the farmer is taller than a tile
            for (r, row) in s.iter().enumerate() {
                assert_eq!(row.len(), s[0].len(), "sprite {i} row {r} is {} chars: {row}", row.len());
                assert!(row.len() % TILE == 0, "sprite {i} is not whole tiles wide");
                for c in row.bytes().filter(|c| *c != b'.') {
                    assert!(PALETTE.iter().any(|(k, _)| *k == c), "sprite {i} row {r}: '{}' is not in the palette", c as char);
                }
            }
        }
    }

    /// Writes the pictures `COZY_FROM..COZY_TO` of the sheet, all four seasons one above the other, to /tmp/sheet.ppm for a look.
    #[test]
    #[ignore]
    fn dump_sheet() {
        let n = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let all = sheet();
        let pics = &all[n("COZY_FROM", 0)..n("COZY_TO", all.len()).min(all.len())];
        let (w, h) = (pics.iter().map(|p| p[0].len()).sum::<usize>(), pics.iter().map(Vec::len).max().unwrap_or(0));
        let mut out = format!("P3 {w} {} 255\n", h * 4);
        for season in 0..4 { for y in 0..h { for p in pics { for x in 0..p[0].len() {
            let c = if y >= h - p.len() { p[y + p.len() - h].as_bytes()[x] } else { b'.' };
            let [r, g, b, _] = season_color(if c == b'.' { if p.len() == 16 && p[0].len() == 16 { b'4' } else { b'7' } } else { c }, season);
            out += &format!("{r} {g} {b} ");
        } } } }
        std::fs::write("/tmp/sheet.ppm", out).unwrap();
    }

    /// Palette discipline: every colour has one char and one meaning, no two entries share a char or an exact
    /// colour (a near-copy gets a name of its own or reuses the old one), every season entry recolours a real
    /// palette char, and the palette stays small enough to read as one style.
    #[test]
    fn the_palette_stays_disciplined() {
        let mut chars = std::collections::HashSet::new();
        let mut colours = std::collections::HashSet::new();
        for (c, rgba) in PALETTE {
            assert!(*c != b'.', "'.' is transparent");
            assert!(chars.insert(*c), "'{}' is in the palette twice", *c as char);
            assert!(colours.insert(*rgba), "'{}' repeats the colour {rgba:?}", *c as char);
        }
        for (c, _) in SEASON_PALETTE { assert!(chars.contains(c), "season colour '{}' is not in the palette", *c as char); }
        assert!(PALETTE.len() <= 80, "{} colours: reuse one before adding more", PALETTE.len());
    }

    #[test]
    fn font_has_every_letter_the_game_writes() {
        let mut seen = std::collections::HashSet::new();
        for (c, g) in FONT {
            assert!(seen.insert(*c), "'{c}' twice");
            let rows: Vec<&str> = g.split('/').collect();
            assert_eq!(rows.len(), FONT_H, "'{c}'");
            for r in rows { assert!(r.len() == FONT_W && r.bytes().all(|b| b == b'.' || b == b'#'), "'{c}': {r}"); }
        }
        for c in (32u8..127).map(char::from).chain("çğıöşüÇĞİÖŞÜ".chars()) { assert!(seen.contains(&c), "missing '{c}'"); }
        // every label the HUD shows is drawable
        use crate::sim::*;
        let labels = ALL_ACTS.iter().map(|a| a.label()).chain(ALL_BUILDINGS.iter().map(|b| b.label()))
            .chain([Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow].iter().map(|w| w.label()))
            .chain(TRAITS.iter().copied());
        for l in labels { for c in l.chars() { assert!(seen.contains(&c), "'{c}' in {l}"); } }
    }
}
