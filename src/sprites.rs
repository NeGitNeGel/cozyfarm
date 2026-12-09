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
];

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
    "................", "................", "..oooooooooooo..", ".o555555555555o.",
    ".o4p44f44p44f4o.", ".o4g44g44g44g4o.", ".o444444444444o.", ".o4f44p44f44p4o.",
    ".o4g44g44g44g4o.", ".o444444444444o.", ".o4p44f44p44f4o.", ".o4g44g44g44g4o.",
    ".o555555555555o.", "..oooooooooooo..", "................", "................",
];

/// Scarecrow in a straw hat.
pub const SCARECROW: [&str; 16] = [
    "................", "......oooo......", ".....oHHHHo.....", "...ooooooooooo..",
    ".....osssso.....", ".....oesseo.....", "......oSSo......", "..ooookkkkooo...",
    ".yyyoHkkkkHoyyy.", "...o..kkkk..o...", "......okko......", ".......w........",
    ".......w........", ".......w........", ".......w........", "......www.......",
];

/// Young apple tree.
pub const SAPLING: [&str; 16] = [
    "................", "................", "................", "................",
    "................", "......oo.oo.....", ".....olgoglo....", ".....olllgGo....",
    "......ogGGo.....", ".......o4o......", ".......o4o......", ".......o4o......",
    "......oo4oo.....", "................", "................", "................",
];

/// Apple tree without fruit.
pub const APPLE_TREE: [&str; 16] = [
    "................", "....oooooo......", "..ooglllgggoo...", ".oglllgggggGGo..",
    ".ogllgggggggGGo.", "ogglggggglgggGo.", "oggggglgggggGGo.", ".oGgggggggGGGo..",
    "..oGGggggGGGo...", "...ooGGGGGGoo...", ".....oo55oo.....", "......o45o......",
    "......o45o......", "......o45o......", ".....oo44oo.....", "................",
];

/// Apple tree heavy with ripe fruit.
pub const APPLE_RIPE: [&str; 16] = [
    "................", "....oooooo......", "..ooglllgbgoo...", ".ogbllgggggGGo..",
    ".ogllggbggggGGo.", "ogglggggglgbgGo.", "obggggbgggggGGo.", ".oGgggggggbGGo..",
    "..oGGgbggGGGGo..", "...ooGGGGGGoo...", ".....oo55oo.....", "......o45o......",
    "......o45o......", "......o45o......", ".....oo44oo.....", "................",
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

pub fn sheet() -> Vec<Vec<&'static str>> {
    vec![
        GRASS.to_vec(), FLOWER.to_vec(), SOIL.to_vec(),
        SPROUT.to_vec(), LEAFY.to_vec(), CARROT.to_vec(), HOUSE_SPRITE.to_vec(), TREE.to_vec(), ROCK.to_vec(), CHEST.to_vec(), GREENHOUSE.to_vec(), POTATO.to_vec(), COOP.to_vec(), CHICKEN.to_vec(), FENCE.to_vec(),
        farmer(0), farmer(1), farmer(2), WELL.to_vec(), WINDMILL.to_vec(), LANTERN.to_vec(), WINDMILL_B.to_vec(), WATER.to_vec(), WATER_B.to_vec(), MARKET.to_vec(), HOUSE_UP1.to_vec(), HOUSE_UP2.to_vec(), HOUSE_UP3.to_vec(), BEEHIVE.to_vec(), GARDEN.to_vec(), SCARECROW.to_vec(), SAPLING.to_vec(), APPLE_TREE.to_vec(), APPLE_RIPE.to_vec(), PATH.to_vec(), DOG.to_vec(),
        BENCH.to_vec(), BIRDHOUSE.to_vec(), FOUNTAIN.to_vec(), STATUE.to_vec(), BARN.to_vec(), COW.to_vec(),
    ]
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
                assert_eq!(row.len(), TILE, "sprite {i} row {r} is {} chars: {row}", row.len());
                for c in row.bytes().filter(|c| *c != b'.') {
                    assert!(PALETTE.iter().any(|(k, _)| *k == c), "sprite {i} row {r}: '{}' is not in the palette", c as char);
                }
            }
        }
    }
}
