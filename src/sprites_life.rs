//! Phase C pictures: the farmer seen from behind, tools in hand, more crop stages, wild animals, villagers,
//! village houses and gate, and the small HUD icons. Same char grids and palette as the rest; render-only.

use crate::sprites::{farmer, CARROT, POTATO};
use crate::sprites_gen::Grid;

fn grid(rows: &[&str]) -> Vec<String> { rows.iter().map(|r| r.to_string()).collect() }

/// Swaps palette chars (`from[i]` -> `to[i]`) in a picture.
fn recolor(rows: &[String], from: &[u8], to: &[u8]) -> Vec<String> {
    rows.iter().map(|r| r.bytes().map(|c| from.iter().position(|f| *f == c).map_or(c, |i| to[i]) as char).collect()).collect()
}

// ---- farmer from behind (walking up) ----

const BACK_TOP: [&str; 20] = [
    "................", "......oooo......", ".....oHHHHo.....", "....oHHHHHHo....",
    "...obbbbbbbbo...", ".ooHHHHHHHHHHoo.", "oHHHHHHHHHHHHHHo", ".oohhhhhhhhhhoo.",
    "...ohhhhhhhho...", "...ohhhhhhhho...", "...oShhhhhhSo...", "....oSSSSSSo....",
    ".....oooooo.....", "...occcccccco...", "..occBccccBcco..", ".occcBccccBccco.",
    ".occcBBBBBBccco.", ".osoBBBBBBBBoso.", "..ooBBBBBBBBoo..", "...oNNNNNNNNo...",
];

/// The farmer seen from behind: 0 standing, 1-2 walking (same legs as the front view).
pub fn farmer_back(frame: usize) -> Vec<String> {
    let front = farmer(frame);
    BACK_TOP.iter().map(|r| r.to_string()).chain(front[20..].iter().map(|r| r.to_string())).collect()
}

// ---- fishing poses: the front view with the arms redrawn ----

/// Rod raised back over the shoulder, ready to cast.
pub const CAST_BACK: usize = 0;
/// Arm thrown forward as the line flies out.
pub const CAST_OUT: usize = 1;
/// Both hands on the reel, winding (two frames).
pub const REEL: usize = 2;
pub const FISH_POSES: usize = 4;
/// Where the rod's grip sits in each pose, px from the picture's top-left (the walking frames hold it at (13, 17)).
pub const FISH_HAND: [(f32, f32); FISH_POSES] = [(14.0, 10.0), (14.0, 14.0), (8.5, 16.0), (9.5, 16.0)];

/// The front-view farmer with the arms in a fishing pose (`CAST_BACK`, `CAST_OUT`, `REEL`, `REEL + 1`).
pub fn fishing_pose(pose: usize) -> Vec<String> {
    // the right arm no longer hangs at the side
    const SIDE: [(usize, &str); 4] = [(15, ".occcBBBBBBco..."), (16, ".occByBBBByBo..."), (17, ".osoBBBBBBBBo..."), (18, "..ooBBBBBBBBo...")];
    let rows: &[(usize, &str)] = match pose {
        CAST_BACK => &[(8, "...owsssssswooo."), (9, "...osessssesosso"), (10, "...osrssssrsosso"), (11, "....oSssssSoocco"),
            (12, ".....ooooooocco."), (13, "...occcccccccco.")],
        CAST_OUT => &[(13, "...occccccccooo."), (14, "..occBccccBcccso"), (15, ".occcBBBBBBcooo.")],
        REEL => &[(15, ".occccBBBBcccco."), (16, "..ooccssssccoo.."), (17, "..oBBBooooBBBo.."), (18, "..ooBBBBBBBBoo..")],
        _ => &[(15, ".occccBBBBcccco."), (16, "..oocccsssscoo.."), (17, "..oBBBBooooBBo.."), (18, "..ooBBBBBBBBoo..")],
    };
    let mut g: Vec<String> = farmer(0).iter().map(|r| r.to_string()).collect();
    if pose <= CAST_OUT { for (y, r) in SIDE { g[y] = r.to_string(); } }
    for &(y, r) in rows { g[y] = r.to_string(); }
    g
}

// ---- tools: drawn turning round the grip, which sits at (3, 13) ----

/// Tools in sheet order.
pub const HOE: usize = 0;
pub const AXE: usize = 1;
pub const PICK: usize = 2;
pub const ROD: usize = 3;
pub const SEEDS: usize = 4;
pub const BASKET: usize = 5;
pub const HAMMER: usize = 6;
pub const CAN: usize = 7;
pub const TOOLS: usize = 8;
/// Where the hand holds each tool, px from the picture's top-left.
pub const GRIP: (f32, f32) = (3.0, 13.0);

pub fn tool(i: usize) -> Vec<String> {
    let rows: [&str; 16] = match i {
        HOE => [
            "................", "................", "........oooooo..", "........oxxxxzo.",
            "........ooooxzo.", "..........oxo...", ".........ono....", "........ono.....",
            ".......ono......", "......ono.......", ".....ono........", "....ono.........",
            "...ono..........", "..ono...........", "..oo............", "................",
        ],
        AXE => [
            "................", "..........ooo...", ".........oxxzo..", "........oxxxzzo.",
            "........oxxnzzo.", "........ooonzo..", "..........ono...", ".........ono....",
            "........ono.....", ".......ono......", "......ono.......", ".....ono........",
            "....ono.........", "...ono..........", "..oo............", "................",
        ],
        PICK => [
            "................", "......oooo......", "....ooxxxxoo....", "...oxzooooxxo...",
            "..oxzo.ono.oxo..", "..ozo..ono..ozo.", "...o..ono....o..", "......ono.......",
            ".....ono........", ".....ono........", "....ono.........", "....ono.........",
            "...ono..........", "...ono..........", "..oo............", "................",
        ],
        ROD => [
            ".............oo.", "............ono.", "...........ono..", "..........ono...",
            ".........ono....", "........ono.....", ".......ono......", "......ono.......",
            ".....ono........", "....ono.........", "...owwo.........", "...owwo.........",
            "...owwo.........", "..onno..........", "..oo............", "................",
        ],
        SEEDS => [
            "................", "................", "................", "................",
            "................", "......ooo.......", ".....oHHHo......", "....oHnnnHo.....",
            "...oHHHHHHHo....", "...oHHhHHhHo....", "...oHhHHhHHo....", "...oHHHhHHHo....",
            "...ohHHHHHho....", "....ohhhhho.....", ".....ooooo......", "................",
        ],
        BASKET => [
            "................", "................", "................", "................",
            ".....oooooo.....", "....on....no....", "...on......no...", "..oOLODOgOLOo...",
            "..owtwtwtwtwo...", "..otwtwtwtwto...", "...owtwtwtwo....", "...otwtwtwto....",
            "....oooooooo....", "................", "................", "................",
        ],
        HAMMER => [
            "................", "................", "................", "........oooooo..",
            ".......oxxxxxzo.", ".......ozzzzzzo.", "........oonoo...", ".........ono....",
            "........ono.....", ".......ono......", "......ono.......", ".....ono........",
            "....ono.........", "...ono..........", "..oo............", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            "................", "......ooooo.....", ".....oBBBBBo.ooo", "..oo.oBBBBBooBo.",
            ".oBBooBNBBBBBo..", "..ooBBBNBBBBBo..", ".....oBBBBBBo...", ".....oBBBBBBo...",
            ".....oNNNNNNo...", "......oooooo....", "................", "................",
        ],
    };
    grid(&rows)
}

// ---- crops: two early stages, and wilted ripe crops ----

/// Seeds just sown: a little mound with seeds in it.
pub fn crop_seeds() -> Vec<String> {
    grid(&[
        "................", "................", "................", "................",
        "................", "................", "................", "................",
        "................", ".....oooooo.....", "....o566656o....", "...o56H655H65o..",
        "...o5555H5555o..", "....oooooooo....", "................", "................",
    ])
}

/// A young plant between the sprout and the leafy stage.
pub fn crop_small() -> Vec<String> {
    grid(&[
        "................", "................", "................", "................",
        "................", "................", "........oo......", ".......olgo.....",
        "....oo..ogo.....", "...olgoogGo.oo..", "....ogGogGoolgo.", ".....ooGGGgGgo..",
        ".......oGGGoo...", "........oo......", "................", "................",
    ])
}

/// A ripe crop left too long: the leaves yellow and droop.
pub fn crop_wilted(potato: bool) -> Vec<String> {
    let src: Vec<String> = if potato { grid(&POTATO) } else { grid(&CARROT) };
    recolor(&src, b"glG", b"TYR")
}

/// Wheat left standing too long: grey-brown and flattened by its own weight.
pub fn wheat_wilted() -> Vec<String> {
    recolor(&wheat(), b"yHh", b"YTR")
}

/// A pumpkin left too long: pale, mottled, the vine dried.
pub fn pumpkin_wilted() -> Vec<String> {
    recolor(&pumpkin(), b"LODglG", b"YTRTYR")
}

/// Ripe wheat: golden ears nodding on straw stalks.
pub fn wheat() -> Vec<String> {
    grid(&[
        "................", "................", "...o.....o......", "..oyo...oyo..o..",
        "..oHyo.oyHo.oyo.", "..oHHo.oHHooHyo.", "...oHo.oHo.oHHo.", "...oho..ho.oHo..",
        "..o.ho.oh..oho..", ".oyo.h.oh.o.h...", ".oHHoh..hoyo.h..", "..oHhh..hoHHoh..",
        "...ohh.hh.ohhh..", "....ohhhhhhho...", ".....ohhhhho....", "................",
    ])
}

/// A ripe pumpkin on its vine.
pub fn pumpkin() -> Vec<String> {
    grid(&[
        "................", "................", "................", "................",
        "......oo........", ".....oGo..oo....", "...oo.oGooglo...", "..oglooooGgoo...",
        "..ooooLOOoOLoo..", ".oOLOOOLOOOOLOo.", ".oOLOODOLOODOOo.", "oOLOODOLOODOOOOo",
        "oOOOODOOOODOODDo", ".oDOODDOODDODDo.", "..ooDDDDDDDDoo..", "....oooooooo....",
    ])
}

/// A ripe crop by kind: carrot, potato, wheat, pumpkin; the renderer's index into `WILT`.
pub fn wilt_index(kind: crate::sim::CropKind) -> usize { kind as usize }

// ---- wild animals (two frames each) ----

pub fn rabbit(frame: usize) -> Vec<String> {
    let mut r = grid(&[
        "................", "................", "................", "................",
        "................", "................", "....oo.oo.......", "...ovvovvo......",
        "...ovvovvo......", "....ovvvvoo.....", "...ovvvevvvo....", "...ovvvvvvvvoo..",
        "....ovvvvvvvvvo.", "....ovvvvvvvvZo.", ".....ooovvooZo..", "........oo..o...",
    ]);
    if frame == 1 {
        r[14] = "....ovoooooovvo.".into();
        r[15] = "...oo.....oooo..".into();
    }
    r
}

/// Deer, 32x32: brown with a pale belly and white spots on the back; frame 1 has its head down to graze.
pub fn deer(frame: usize) -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    let fill = |g: &mut Grid, x0: i32, y0: i32, w: i32, h: i32, c: u8| { for y in y0..y0 + h { for x in x0..x0 + w { g.set(x, y, c); } } };
    // body
    fill(&mut g, 8, 13, 16, 7, b'h');
    fill(&mut g, 9, 12, 14, 1, b'h');
    fill(&mut g, 9, 19, 14, 2, b'H');
    for (x, y) in [(11, 14), (15, 13), (19, 15), (13, 16), (17, 16)] { g.set(x, y, b'Z'); }
    fill(&mut g, 7, 13, 2, 2, b'Z'); // tail
    // legs
    for x in [10, 12, 20, 22] { fill(&mut g, x, 21, 1, 8, b'n'); }
    // neck and head
    if frame == 0 {
        fill(&mut g, 21, 7, 3, 7, b'h');
        fill(&mut g, 21, 4, 5, 4, b'h');
        fill(&mut g, 26, 6, 2, 2, b'H');
        g.set(24, 5, b'e');
        for (x, y) in [(21, 3), (21, 2), (20, 1), (22, 1), (23, 2), (24, 1), (24, 0)] { g.set(x, y, b'n'); }
    } else {
        fill(&mut g, 22, 13, 3, 6, b'h');
        fill(&mut g, 23, 18, 4, 4, b'h');
        fill(&mut g, 26, 21, 2, 2, b'H');
        g.set(25, 19, b'e');
        for (x, y) in [(23, 17), (22, 16), (21, 15), (24, 16), (25, 15)] { g.set(x, y, b'n'); }
    }
    g.outline(b'o');
    g.rows()
}

pub fn duck(frame: usize) -> Vec<String> {
    let mut r = grid(&[
        "................", "................", "................", "................",
        "................", "................", "........ooo.....", ".......oGGGo....",
        ".......oGeGoo...", "........oGGyyo..", "..oo...oqGo.....", "..oqooovqqqoo...",
        "..oqvqqvvvqqqo..", "...oqqqqqqqqo...", "....oooooooo....", "................",
    ]);
    if frame == 1 { r[14] = "...aoooooooo.a..".into(); r[15] = "....a......a....".into(); }
    r
}

pub fn fox(frame: usize) -> Vec<String> {
    let mut r = grid(&[
        "................", "................", "................", "................",
        "................", "................", "..........o..o..", ".........oDooDo.",
        "..oo.....oDDDDo.", ".oDDo...oDDeDDqo", ".oDqo.ooDDDDDqo.", "..oDooDDDDDDoo..",
        "...oDDDDDDDDo...", "...oDDqqqqDDo...", "...oDoo..oDo....", "...oo.....oo....",
    ]);
    if frame == 1 { r[14] = "....oDo..oDo....".into(); r[15] = "....oo....oo....".into(); }
    r
}

// ---- people: everyone has their own look (only Wren wears the big straw hat) ----

/// One person's picture: the top 20 rows from the front (head 0-12, body 13-19), the head from behind, the body
/// from behind when it differs (an apron's ties, a braid), and the legs.
pub struct Look {
    front: [&'static str; 20],
    back: [&'static str; 13],
    back_torso: Option<[&'static str; 7]>,
    /// 0 trousers, 1 a skirt (stockings show below the hem), 2 a child's short legs
    legs: u8,
    pants: u8,
    boots: u8,
    /// a walking stick down to the ground by the right foot (front only)
    cane: bool,
}

/// Legs for each `Look::legs`, three frames each (standing, walking A, walking B); `P` trousers or stockings, `K` shoes.
const LEGS: [[[&str; 4]; 3]; 3] = [
    [["...oPPPooPPPo...", "...oPPPooPPPo...", "...oKKKooKKKo...", "...oooo..oooo..."],
     ["...oPPPooPPPo...", "...oPPPo.oKKKo..", "...oKKKo..ooo...", "...oooo........."],
     ["...oPPPooPPPo...", "..oKKKo.oPPPo...", "...ooo..oKKKo...", ".........oooo..."]],
    [["....oPPooPPo....", "....oPPooPPo....", "...oKKKooKKKo...", "...oooo..oooo..."],
     ["....oPPooPPo....", "....oPPo.oKKKo..", "...oKKKo..ooo...", "...oooo........."],
     ["....oPPooPPo....", "...oKKKo.oPPo...", "...ooo..oKKKo...", ".........oooo..."]],
    [["....oPPooPPo....", "....oKKooKKo....", "....ooo..ooo....", "................"],
     ["....oPPo.oKKo...", "....oKKo..oo....", "....ooo.........", "................"],
     ["...oKKo.oPPo....", "....oo..oKKo....", "........ooo.....", "................"]],
];

/// Villagers walking to the market wear looks 0..VILLAGER_LOOKS; the story's people follow.
pub const VILLAGER_LOOKS: usize = 4;
pub const LOOK_TOBIAS: usize = 4;
pub const LOOK_EZRA: usize = 5;
pub const LOOK_BEA: usize = 6;
pub const LOOK_ROSALIND: usize = 7;
pub const LOOK_PIP: usize = 8;
pub const LOOK_HOLLIS: usize = 9;
pub const LOOK_NELL: usize = 10;
pub const LOOK_MARISOL: usize = 11;
pub const LOOK_AGNES: usize = 12;
pub const LOOK_JUNE: usize = 13;
pub const PEOPLE: usize = 14;

const LOOKS: [Look; PEOPLE] = [
    // a villager: brown hair, green dress, cream shawl
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....onnnnnno....",
            "...onnwnnnnno...",
            "...onnnnnnnno...",
            "...onsssssssno..",
            "...onsssssssno..",
            "...osesssseso...",
            "...osrssssrso...",
            "...nnoSssSonn...",
            "...nnooooooonn..",
            "....oWWWWWWo....",
            "...oWWWWWWWWo...",
            "..oFWWWWWWWWFo..",
            ".oFFFWWWWWWFFFo.",
            ".oFFFFFWWFFFFFo.",
            ".osoFFFFFFFFoso.",
            "..ooFFFFFFFFoo..",
            "..oFFMMMMMMFFo..",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....onnnnnno....",
            "...onnwnnnnno...",
            "...onnnnnnnno...",
            "...onnnnnnnnno..",
            "...onnnnwnnnno..",
            "...onnnnnnnnno..",
            "...onnnnnnnnno..",
            "...nnnnnnnnnnn..",
            "...nnoooooooonn.",
            "....oWWWWWWo....",
        ],
        back_torso: None,
        legs: 1, pants: b'w', boots: b'm', cane: false,
    },
    // a villager: red knit beanie, blue jumper
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....obbbbbbo....",
            "...obbcbbcbbo...",
            "...okkkkkkkko...",
            "...oessssssseo..",
            "...osssssssso...",
            "...osesssseso...",
            "...osssssssso...",
            "....oSssssSo....",
            ".....oSSSSo.....",
            ".....oooooo.....",
            "...oaaaaaaaao...",
            "..oaaaAaaAaaao..",
            ".oaaaaaaaaaaaao.",
            ".oaaaaaaaaaaaao.",
            ".osoaaaaaaaaoso.",
            "..ooaaaaaaaaoo..",
            "...o44444444o...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....obbbbbbo....",
            "...obbcbbcbbo...",
            "...okkkkkkkko...",
            "...oeeeeeeeeo...",
            "...oeeeeeeeeo...",
            "...oeeeeeeeeo...",
            "...oSeeeeeeSo...",
            "....oSSSSSSo....",
            ".....oSSSSo.....",
            ".....oooooo.....",
        ],
        back_torso: None,
        legs: 0, pants: b'4', boots: b'e', cane: false,
    },
    // a villager: white hair, lilac shawl, a basket on the arm
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....oZZZZZZo....",
            "...oZZqZZZZZo...",
            "...oZZZZZZZZo...",
            "...oZsssssssZo..",
            "...osesssseso...",
            "...osssssssso...",
            "...osrssssrso...",
            "....oSssssSo....",
            ".....oSSSSo.....",
            "....oooooooo....",
            "...opppppppp6o..",
            "..opppppppp646o.",
            ".oxxxxxxxxxx44o.",
            ".oxxxxxxxxxxsoo.",
            ".osoxxxxxxxxoo..",
            "..ooxxxxxxxxo...",
            "..oxxXXXXXXxxo..",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....oZZZZZZo....",
            "...oZZqZZZZZo...",
            "...oZZZZZZZZo...",
            "...oZZZZZZZZo...",
            "...oZZZZqZZZo...",
            "...oZZZZZZZZo...",
            "....oZZZZZZo....",
            ".....oZZZZo.....",
            ".....oSSSSo.....",
            "....oooooooo....",
        ],
        back_torso: None,
        legs: 1, pants: b'z', boots: b'm', cane: false,
    },
    // a villager: peaked cap, sandy stubble, green waistcoat, red neckerchief
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....o666666o....",
            "...o66666666o...",
            "...oo4444444ooo.",
            "...oHssssssHo...",
            "...osesssseso...",
            "...osssssssso...",
            "...oShsssshSo...",
            "....ohhhhhho....",
            ".....ohhhho.....",
            ".....obbbbo.....",
            "...oWJJbbJJWo...",
            "..oWWJJJJJJWWo..",
            ".oWWWJJJJJJWWWo.",
            ".oWWWJyJJyJWWWo.",
            ".osoWJJJJJJWoso.",
            "..ooWJJJJJJWoo..",
            "...o((((((((o...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....o666666o....",
            "...o66666666o...",
            "...o44444444o...",
            "...oHHHHHHHHo...",
            "...oHHHHHHHHo...",
            "...oHHHHHHHHo...",
            "...oSHHHHHHSo...",
            "....oSSSSSSo....",
            ".....oSSSSo.....",
            ".....obbbbo.....",
        ],
        back_torso: None,
        legs: 0, pants: b'(', boots: b'n', cane: false,
    },
    // Tobias, 74: tweed flat cap, white hair and moustache, brown waistcoat, walking stick
    Look {
        front: [
            "................",
            "................",
            "................",
            ".....oooooo.....",
            "....ouuuuuuo....",
            "...ouUuuuuUuo...",
            "..oUUUUUUUUUUo..",
            "...oZssssssZo...",
            "...oZseSSesZo...",
            "...osSssssSso...",
            "...oSZZZZZZSo...",
            "....oSZssZSo....",
            ".....oooooo.....",
            "...oWwwWWwwWo...",
            "..oWwwwWWwwwWo..",
            ".oWWwwwWWwwwWWo.",
            ".oWWwwyWWywwWWo.",
            ".osowwwWWwwwosno",
            "..oowwwwwwwwoono",
            "...o))))))))o.no",
        ],
        back: [
            "................",
            "................",
            "................",
            ".....oooooo.....",
            "....ouuuuuuo....",
            "...ouuuuuuuuo...",
            "...oUUUUUUUUo...",
            "...oZZZZZZZZo...",
            "...oZZZZZZZZo...",
            "...oSZZZZZZSo...",
            "....oSSSSSSo....",
            ".....oSSSSo.....",
            ".....oooooo.....",
        ],
        back_torso: None,
        legs: 0, pants: b')', boots: b'm', cane: true,
    },
    // Ezra, the postman: navy cap with a brass badge, round glasses, satchel and mail bag
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....oNNNNNNo....",
            "...oNNNyyNNNo...",
            "...oNNNNNNNNo...",
            "..ooooooooooooo.",
            "...onnnnnnnnno..",
            "...oxXxsSxXxso..",
            "...oxexsSxexso..",
            "...osxsssxssso..",
            "....oSssssSo....",
            ".....oooooo.....",
            "...oNNNNNnNNo...",
            "..oNNNNNnNNNNo..",
            ".oNNNNNnNNNNNNo.",
            ".oNNNynNNNyNNNo.",
            ".osoNnNNNNNNo6o.",
            "..oonNNNNNNNo64o",
            "...o]]]]]]]]o44o",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....oNNNNNNo....",
            "...oNNNNNNNNo...",
            "...oNNNNNNNNo...",
            "...oooooooooo...",
            "...onnnnnnnnno..",
            "...onnnnnnnno...",
            "...onnnnnnnno...",
            "....oSnnnnSo....",
            ".....oSSSSo.....",
            ".....oooooo.....",
        ],
        back_torso: None,
        legs: 0, pants: b']', boots: b'e', cane: false,
    },
    // Bea of the Crooked Kettle: big grey bun, rosy cheeks, plum dress, white apron
    Look {
        front: [
            "................",
            ".....oooooo.....",
            "....oxxxxxxo....",
            "....oxXxxXxo....",
            "...ooxxxxxxoo...",
            "..oxxxxxxxxxxo..",
            "..oxXssssssXxo..",
            "..oxsssssssssxo.",
            "...osesssseso...",
            "...orsssssssro..",
            "...osrsppssrso..",
            "....oSssssSo....",
            "....oooooooo....",
            "..okkqqqqqqkko..",
            ".okkkqqqqqqkkko.",
            "okkkkqqqqqqkkkko",
            "okkkkqqqqqqkkkko",
            "osskkqqqqqqkksso",
            ".ookkqqqqqqkkoo.",
            "..okkKqqqqKkko..",
        ],
        back: [
            "................",
            ".....oooooo.....",
            "....oxxxxxxo....",
            "....oxXxxXxo....",
            "...ooxxxxxxoo...",
            "..oxxxxxxxxxxo..",
            "..oxxxxxxxxxxo..",
            "..oxxXxxxxXxxo..",
            "...oxxxxxxxxo...",
            "...oxxxxxxxxo...",
            "....oxxxxxxo....",
            ".....oSSSSo.....",
            "....oooooooo....",
        ],
        back_torso: Some([
            "..okkkkkkkkkko..",
            ".okkkkqkkqkkkko.",
            "okkkkkkqqkkkkkko",
            "okkkkkkkkkkkkkko",
            "osskkkkkkkkkksso",
            ".ookkkkkkkkkkoo.",
            "..okkKkkkkKkko..",
        ]),
        legs: 1, pants: b'z', boots: b'm', cane: false,
    },
    // Rosalind, the baker: ginger bun under a white kerchief, flour-dusted apron
    Look {
        front: [
            "................",
            "................",
            "......oooo......",
            ".....oDDDDo.....",
            "....oqqqqqqo....",
            "...oqqqqqqqqo...",
            "...oDDqqqqDDo...",
            "...oDsssssssDo..",
            "...osesssseso...",
            "...osrssssrso...",
            "....oSsrrsSo....",
            "....oDSsssSo....",
            ".....oooooo.....",
            "...oiiqqqqiio...",
            "..oiiiqqqqiiio..",
            ".osiiqqqqqqiiso.",
            ".osiiqqvqqqiiso.",
            ".osoiqqqqvqqoso.",
            "..ooiqqqqqqioo..",
            "..oiijjjjjjiio..",
        ],
        back: [
            "................",
            "................",
            "......oooo......",
            ".....oDDDDo.....",
            "....oqqqqqqo....",
            "...oqqqqqqqqo...",
            "...oDDDqqDDDo...",
            "...oDDDDDDDDo...",
            "...oDDDODDDDo...",
            "...oDDDDDDDDo...",
            "....oDDDDDDo....",
            ".....oSSSSo.....",
            ".....oooooo.....",
        ],
        back_torso: Some([
            "...oiiiiiiiio...",
            "..oiiiqiiqiiio..",
            ".osiiiiqqiiiiso.",
            ".osiiiiiiiiiiso.",
            ".osoiiiiiiiioso.",
            "..ooiiiiiiiioo..",
            "..oiijjjjjjiio..",
        ]),
        legs: 1, pants: b'S', boots: b'n', cane: false,
    },
    // Pip, 9: small, messy ginger hair, freckles, red-and-white stripes
    Look {
        front: [
            "................",
            "................",
            "................",
            "................",
            ".......oo.......",
            ".....ooDDoo.....",
            "....oDDODDDo....",
            "....oDDDDDDDo...",
            "....oDsssssDo...",
            "....osessesso...",
            "....osDssDsso...",
            ".....oSssSo.....",
            "......oooo......",
            "....obbbbbbo....",
            "...osqqqqqqso...",
            "...osbbbbbbso...",
            "...ooqqqqqqoo...",
            "....oBBBBBBo....",
            "....oBBBBBBo....",
            "....oBBooBBo....",
        ],
        back: [
            "................",
            "................",
            "................",
            "................",
            ".......oo.......",
            ".....ooDDoo.....",
            "....oDDODDDo....",
            "....oDDDDDDDo...",
            "....oDDDDDDDo...",
            "....oDDODDDDo...",
            "....oDDDDDDo....",
            ".....oSSSSo.....",
            "......oooo......",
        ],
        back_torso: None,
        legs: 2, pants: b'B', boots: b'n', cane: false,
    },
    // Hollis, the millwright: bald, grey fringe and beard, leather apron, broad
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....osssssso....",
            "...osssssSsso...",
            "...oSssssssSo...",
            "...oXssssssXo...",
            "...oXseSSesXo...",
            "...oXssSSssXo...",
            "...oXXXssXXXo...",
            "...oXXXXXXXXo...",
            "....oXXXXXXo....",
            ".....oXXXXo.....",
            "..oxxtXXXXtxxo..",
            ".oxxxttttttxxxo.",
            "osssxttttttxssso",
            "osssxttyyttxssso",
            "ooosxttttttxsooo",
            "..ooxttttttxoo..",
            "...oUttttttUo...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....osssssso....",
            "...osssssSsso...",
            "...oSssssssSo...",
            "...oXssssssXo...",
            "...oXXssssXXo...",
            "...oXXXXXXXXo...",
            "...oSXXXXXXSo...",
            "....oSSSSSSo....",
            ".....oSSSSo.....",
            "....oooooooo....",
        ],
        back_torso: Some([
            "..oxxxxxxxxxxo..",
            ".oxxxxtxxtxxxxo.",
            "osssxxxttxxxssso",
            "osssxxxxxxxxssso",
            "ooosxxxxxxxxsooo",
            "..ooxxxxxxxxoo..",
            "...oUUUUUUUUo...",
        ]),
        legs: 0, pants: b'U', boots: b'm', cane: false,
    },
    // Nell, the fisher: yellow sou'wester and oilskin, dark braid, green boots
    Look {
        front: [
            "................",
            "................",
            "......oooo......",
            ".....oyyyyo.....",
            "....oyyyyyyo....",
            "...oyyyyyyyyo...",
            ".ooLLLLLLLLLLoo.",
            "...oesssssseo...",
            "...osesssseso...",
            "...osssssssso...",
            "...osSsrrsSso...",
            "...eoSssssSo....",
            "...eeoooooo.....",
            "...oyyyyyyyyo...",
            "..oyyyyoyyyyyo..",
            ".oyyyyyoyyyyyyo.",
            ".oyyyyyoyyyyyyo.",
            ".osoyyyoyyyyoso.",
            "..ooyyyoyyyyoo..",
            "...oLLLLLLLLo...",
        ],
        back: [
            "................",
            "................",
            "......oooo......",
            ".....oyyyyo.....",
            "....oyyyyyyo....",
            "...oyyyyyyyyo...",
            ".ooLLLLLLLLLLoo.",
            "...oeeeeeeeeo...",
            "...oeeeeeeeeo...",
            "...oeeeeeeeeo...",
            "....oeeeeeeo....",
            ".....oeeeeo.....",
            ".....ooeeoo.....",
        ],
        back_torso: Some([
            "...oyyyeeyyyo...",
            "..oyyyyeeyyyyo..",
            ".oyyyyyyeyyyyyo.",
            ".oyyyyyyyyyyyyo.",
            ".osoyyyyyyyyoso.",
            "..ooyyyyyyyyoo..",
            "...oLLLLLLLLo...",
        ]),
        legs: 0, pants: b'M', boots: b'P', cane: false,
    },
    // Marisol, who measures wind: auburn curls, brass goggles up on her brow, a kite-red scarf, teal coat, satchel of tubes
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....oKiiiiKo....",
            "...oKiiiiiiKo...",
            "...oKhhhhhhKo...",
            "..oKihAAhAAhiKo.",
            "..oKiesssseiKo..",
            "..oKisssssssKo..",
            "...oiSsrrsSio...",
            "...oKossssoKo...",
            "....obbbbbbo....",
            "...obyybbyybo...",
            "..oCCCbbCCnCCo..",
            ".oCCCCbCCnCCCCo.",
            ".oCCCCCCnCCCCCo.",
            ".oCCCCCnXXXCCCo.",
            ".osoCCnnXXXnoso.",
            "..ooCCCnnnnnoo..",
            "...oCCCCCCCCo...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....oKiiiiKo....",
            "...oKiiiiiiKo...",
            "...oKhhhhhhKo...",
            "..oKiiiiiiiiKo..",
            "..oKiKiiiiKiKo..",
            "..oKiiiiiiiiKo..",
            "...oKiKiiKiKo...",
            "...oKiiiiiiKo...",
            "....obbbbbbo....",
            "...obbbbbbbbo...",
        ],
        back_torso: Some([
            "..oCCnCCCCCCo...",
            ".oCCCCnCCCCCCo..",
            ".oCCCCCnCCCCCCo.",
            ".oCCCCCCnCCCCCo.",
            ".osoCCCCCnCCoso.",
            "..ooCCCCCCCCoo..",
            "...oCCCCCCCCo...",
        ]),
        legs: 0, pants: b'w', boots: b'm', cane: false,
    },
    // Agnes Thorne: iron-grey braids, a slate wool cloak she spun herself, a shepherd's crook
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....oXxxxxXo....",
            "...oXxxxxxxXo...",
            "...oXXXXXXXXo...",
            "..oXxXxxXxxXxXo.",
            "..oXxessssexXo..",
            "..oXxsssssssXo..",
            "...oxSsrrsSxo...",
            "...oXossssoXo...",
            "....o]]]]]]o....",
            "...o]WW]]WW]o...",
            "..o[[[]][[][[o..",
            ".o[[[[][[][[[[o.",
            ".o[[[[[[][[[[[o.",
            ".o[[[[[]XXX[[[o.",
            ".oso[[]]XXX]oso.",
            "..oo[[[]]]]]oo..",
            "...o[[[[[[[[o...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....oXxxxxXo....",
            "...oXxxxxxxXo...",
            "...oXXXXXXXXo...",
            "..oXxxxxxxxxXo..",
            "..oXxXxxxxXxXo..",
            "..oXxxxxxxxxXo..",
            "...oXxXxxXxXo...",
            "...oXxxxxxxXo...",
            "....o]]]]]]o....",
            "...o]]]]]]]]o...",
        ],
        back_torso: Some([
            "..o[[][[[[[[o...",
            ".o[[[[][[[[[[o..",
            ".o[[[[[][[[[[[o.",
            ".o[[[[[[][[[[[o.",
            ".oso[[[[[][[oso.",
            "..oo[[[[[[[[oo..",
            "...o[[[[[[[[o...",
        ]),
        legs: 0, pants: b'w', boots: b'm', cane: true,
    },
    // June, Abe's granddaughter: dark brown hair, a fisher's mustard coat, a blue scarf, a travelling bag
    Look {
        front: [
            "................",
            "................",
            ".....oooooo.....",
            "....oennnneo....",
            "...oennnnnneo...",
            "...oennnnnneo...",
            "..oennnnnnnnneo.",
            "..oenesssseneo..",
            "..oenssssssseo..",
            "...onSsrrsSno...",
            "...oeossssoeo...",
            "....oBBBBBBo....",
            "...oBNNBBNNBo...",
            "..oyyyBByyhyyo..",
            ".oyyyyByyhyyyyo.",
            ".oyyyyyyhyyyyyo.",
            ".oyyyyyhwwwyyyo.",
            ".osoyyhhwwwhoso.",
            "..ooyyyhhhhhoo..",
            "...oyyyyyyyyo...",
        ],
        back: [
            "................",
            "................",
            ".....oooooo.....",
            "....oennnneo....",
            "...oennnnnneo...",
            "...oennnnnneo...",
            "..oennnnnnnneo..",
            "..oenennnneneo..",
            "..oennnnnnnneo..",
            "...oenenneneo...",
            "...oennnnnneo...",
            "....oBBBBBBo....",
            "...oBBBBBBBBo...",
        ],
        back_torso: Some([
            "..oyyhyyyyyyo...",
            ".oyyyyhyyyyyyo..",
            ".oyyyyyhyyyyyyo.",
            ".oyyyyyyhyyyyyo.",
            ".osoyyyyyhyyoso.",
            "..ooyyyyyyyyoo..",
            "...oyyyyyyyyo...",
        ]),
        legs: 0, pants: b'N', boots: b'm', cane: false,
    },
];

/// Person `look` (see the LOOK_ consts), facing front or back, walking frame 0-2.
pub fn villager(look: usize, back: bool, frame: usize) -> Vec<String> {
    let l = &LOOKS[look % PEOPLE];
    let torso = if back { l.back_torso.unwrap_or_else(|| l.front[13..].try_into().unwrap()) } else { l.front[13..].try_into().unwrap() };
    let head: &[&str] = if back { &l.back } else { &l.front[..13] };
    let mut rows: Vec<String> = head.iter().chain(torso.iter()).map(|r| r.to_string()).collect();
    rows.extend(LEGS[l.legs as usize][frame % 3].iter().map(|r| r.bytes().map(|c| match c { b'P' => l.pants, b'K' => l.boots, _ => c } as char).collect::<String>()));
    if l.cane && !back {
        for (y, end) in [(20, "no"), (21, "no"), (22, "no"), (23, "oo")] { rows[y].replace_range(14.., end); }
    }
    rows
}

// ---- the village at the end of the road ----

/// A village cottage, 48x48: house level 0 with a slate (`[`/`]`) or wooden roof and other wall colours.
pub fn village_house(v: usize) -> Vec<String> {
    let base = crate::sprites_bld::house(if v == 0 { 0 } else { 1 });
    match v {
        0 => recolor(&base, b"ijK{W", b"[]zuv"),
        _ => recolor(&base, b"ijKB{", b"()nGH"),
    }
}

/// A signpost by the road, 16x32: a post with a board (the renderer writes the name on it).
pub fn signpost() -> Vec<String> {
    let mut g = Grid::new(16, 32, b'.');
    for y in 10..31 { g.set(7, y, b'n'); g.set(8, y, b't'); }
    for y in 4..12 { for x in 1..15 { g.set(x, y, if y == 4 || y == 11 { b'w' } else { b'H' }); } }
    for x in 2..14 { g.set(x, 10, b'h'); }
    for x in 5..11 { g.set(x, 30, b'R'); }
    g.outline(b'o');
    g.rows()
}

// ---- HUD icons, drawn small next to the counts ----

pub const ICON_SEED: usize = 0;
pub const ICON_CARROT: usize = 1;
pub const ICON_POTATO: usize = 2;
pub const ICON_FISH: usize = 3;
pub const ICON_HONEY: usize = 4;
pub const ICON_MEAL: usize = 5;
pub const ICON_COIN: usize = 6;
pub const ICON_HOUSE: usize = 7;
pub const ICON_BASKET: usize = 8;
pub const ICON_ROT: usize = 9;
pub const ICON_FIELD: usize = 10;
pub const ICON_WOOD: usize = 11;
pub const ICON_STONE: usize = 12;
pub const ICON_WHEAT: usize = 13;
pub const ICON_PUMPKIN: usize = 14;
pub const ICON_CRAFT: usize = 15;
pub const ICONS: usize = 16;

pub fn icon(i: usize) -> Vec<String> {
    let rows: [&str; 16] = match i {
        ICON_SEED => tool_rows(SEEDS),
        ICON_CARROT => [
            "................", "..........oo.oo.", ".........oglogo.", "..........ogGo..",
            ".........oooo...", "........oLOOo...", ".......oLOOOo...", "......oLOODOo...",
            ".....oLOOOOo....", "....oLOODOo.....", "...oOOODOo......", "...oOODDo.......",
            "..oODDOo........", "..oDDoo.........", "..ooo...........", "................",
        ],
        ICON_POTATO => [
            "................", "................", "................", "......oooo......",
            "....oohHHhoo....", "...ohHHHHHHho...", "..ohHHhHHHHHho..", "..ohHHHHHhHHHo..",
            "..ohHhHHHHHHho..", "..ohHHHHHhHHho..", "...ohHHHHHHho...", "....oohhhhoo....",
            "......oooo......", "................", "................", "................",
        ],
        ICON_FISH => [
            "................", "................", "................", "................",
            ".......oooo.....", ".....ooAAAAoo.oo", "...ooAAaAAAAAoAo", "..oAAeAAaAAAAAAo",
            "..oAAAAAaAAAAAo.", "...oaaaaaaaaaoAo", ".....ooaaaaoo.oo", ".......oooo.....",
            "................", "................", "................", "................",
        ],
        ICON_HONEY => [
            "................", "................", ".....oooooo.....", ".....onnnno.....",
            "....oooooooo....", "...oyyyyyyyyo...", "...oyLyyyyyyo...", "...oyLoooooyo...",
            "...oyLoHHHoyo...", "...oyyoooooyo...", "...oyyyyyyyyo...", "...oOyyyyyyOo...",
            "....oOOOOOOo....", ".....oooooo.....", "................", "................",
        ],
        ICON_MEAL => [
            "................", "................", ".....o..o..o....", "......o..o..o...",
            ".....o..o..o....", "................", "...oooooooooo...", "..oOLgOODgOLOo..",
            "..oqqqqqqqqqqo..", "...oqqqqqqqqo...", "....oqqqqqqo....", ".....oooooo.....",
            "................", "................", "................", "................",
        ],
        ICON_COIN => [
            "................", "................", "................", ".....oooooo.....",
            "....oyyyyyyo....", "...oyLLyyyyyo...", "..oyLyyOOyyyyo..", "..oyLyOyyyyyyo..",
            "..oyyyyOOyyyyo..", "..oyyyyyyOyyyo..", "..oyyyyOOyyyyo..", "...oyyyyyyyyo...",
            "....oOyyyyOo....", ".....oooooo.....", "................", "................",
        ],
        ICON_HOUSE => [
            "................", "................", ".......oo.......", "......oiio..oo..",
            ".....oiijjo.oxo.", "....oiijjjjooxo.", "...oiijjjjjjoxo.", "..oiijjjjjjjjoo.",
            ".oKKKKKKKKKKKKo.", "..oWWWWWWWWWWo..", "..oWVVWWnnWVVo..", "..oWVVWWnnWVVo..",
            "..oWWWWWnnWWWo..", "..oooooooooooo..", "................", "................",
        ],
        ICON_BASKET => tool_rows(BASKET),
        ICON_PUMPKIN => {
            let mut p = pumpkin();
            p.rotate_left(3);
            return p;
        }
        ICON_CRAFT => [
            "................", "................", "...........oo...", "..........o6o...",
            ".........o6o....", "........o6o.....", ".......o6o......", "..oooooo4oooooo.",
            "..o6666464666o..", "..o4444444444o..", "...o54444445o...", "....o554455o....",
            ".....oooooo.....", "................", "................", "................",
        ],
        ICON_WHEAT => [
            "................", "....o..o..o.....", "...oyooyooyo....", "...oHyoHyoHyo...",
            "....oHooHooHo...", ".....oh.h.ho....", "......ohhho.....", ".....oyyyyyo....",
            "......ohhho.....", ".....oh.h.ho....", "....oh..h..ho...", "....oo..o..oo...",
            "................", "................", "................", "................",
        ],
        ICON_ROT => [
            "................", "................", "........oo......", ".......oRYo.....",
            "....oo.oRRo.oo..", "...oTRooRooTRo..", "....oTRoRoRTo...", ".....ooRRRoo....",
            ".......oRo......", "......o545o.....", ".....o54545o....", "....oooooooo....",
            "................", "................", "................", "................",
        ],
        ICON_FIELD => [
            "................", "................", "................", "...oooooooooo...",
            "..o4444444444o..", "..o5656565656o..", "..o4444444444o..", "..o5656565656o..",
            "..o4444444444o..", "..o5656565656o..", "..o4444444444o..", "...oooooooooo...",
            "................", "................", "................", "................",
        ],
        ICON_WOOD => [
            "................", "................", "................", "................",
            "...oooooooooo...", "..owwwwwwwwwRo..", ".otwwtwwwwwRtRo.", ".owwwwwwtwwRRRo.",
            ".owtwwwwwwwRtRo.", "..ownnnnnnnnRo..", "...oooooooooo...", "................",
            "................", "................", "................", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            "......oooo......", "....ooxxxXoo....", "...oxxxxxXXXo...", "..oxxxXxxXXXzo..",
            "..oxxXXXXXXzzo..", ".oXxXXXXXXzzzzo.", ".oXXXXXzzzzzzzo.", "..oooooooooooo..",
            "................", "................", "................", "................",
        ],
    };
    grid(&rows)
}

fn tool_rows(i: usize) -> [&'static str; 16] {
    match i {
        SEEDS => [
            "................", "................", "................", "......ooo.......",
            ".....oHHHo......", "....oHnnnHo.....", "...oHHHHHHHo....", "...oHHhHHhHo....",
            "...oHhHHhHHo....", "...oHHHhHHHo....", "...oHHHHHHHo....", "...ohHHHHHho....",
            "....ohhhhho.....", ".....ooooo......", "................", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            ".....oooooo.....", "....on....no....", "...on......no...", "..oOLODOgOLOo...",
            "..owtwtwtwtwo...", "..otwtwtwtwto...", "...owtwtwtwo....", "...otwtwtwto....",
            "....oooooooo....", "................", "................", "................",
        ],
    }
}

// ---- sheet ----

/// Offsets of each group in `all()`.
pub const BACK: usize = 0; // 3 frames
pub const TOOL: usize = BACK + 3;
pub const CROP_SEEDS: usize = TOOL + TOOLS;
pub const CROP_SMALL: usize = CROP_SEEDS + 1;
pub const WILT: usize = CROP_SMALL + 1; // carrot, potato, wheat, pumpkin
pub const WHEAT: usize = WILT + 4;
pub const PUMPKIN: usize = WHEAT + 1;
pub const RABBIT: usize = PUMPKIN + 1;
pub const DEER: usize = RABBIT + 2;
pub const DUCK: usize = DEER + 2;
pub const FOX: usize = DUCK + 2;
/// Villagers: look * 6 + back * 3 + frame.
pub const VILLAGER: usize = FOX + 2;
pub const VHOUSE: usize = VILLAGER + PEOPLE * 6;
pub const SIGN: usize = VHOUSE + 2;
pub const ICON: usize = SIGN + 1;
#[allow(dead_code)] // the sheet tests check it
pub const FISHING: usize = ICON + ICONS; // 4 poses, see fishing_pose
pub const COUNT: usize = FISHING + FISH_POSES;

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = (0..3).map(farmer_back).collect();
    v.extend((0..TOOLS).map(tool));
    v.push(crop_seeds());
    v.push(crop_small());
    v.push(crop_wilted(false));
    v.push(crop_wilted(true));
    v.push(wheat_wilted());
    v.push(pumpkin_wilted());
    v.push(wheat());
    v.push(pumpkin());
    for f in 0..2 { v.push(rabbit(f)); }
    for f in 0..2 { v.push(deer(f)); }
    for f in 0..2 { v.push(duck(f)); }
    for f in 0..2 { v.push(fox(f)); }
    for look in 0..PEOPLE { for back in [false, true] { for f in 0..3 { v.push(villager(look, back, f)); } } }
    v.push(village_house(0));
    v.push(village_house(1));
    v.push(signpost());
    v.extend((0..ICONS).map(icon));
    v.extend((0..FISH_POSES).map(fishing_pose));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::PALETTE;

    #[test]
    fn life_pictures_are_whole_tiles_wide_and_use_the_palette() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, s) in all.iter().enumerate() {
            let w = s[0].len();
            assert!(w % 16 == 0 && !s.is_empty(), "picture {i} is {w} px wide");
            for row in s {
                assert_eq!(row.len(), w, "picture {i} has ragged rows: {row}");
                for c in row.bytes().filter(|c| *c != b'.') {
                    assert!(PALETTE.iter().any(|(k, _)| *k == c), "picture {i}: '{}' is not in the palette", c as char);
                }
            }
        }
    }

    /// Writes every picture to /tmp/life_*.ppm for a look.
    #[test]
    #[ignore]
    fn dump_life() {
        for (i, s) in all().iter().enumerate() {
            let (w, h) = (s[0].len(), s.len());
            let mut out = format!("P3 {w} {h} 255\n");
            for row in s { for c in row.bytes() {
                let [r, g, b, a] = crate::sprites::season_color(c, 1);
                let (r, g, b) = if a == 0 { (255, 0, 255) } else { (r, g, b) };
                out += &format!("{r} {g} {b} ");
            } }
            std::fs::write(format!("/tmp/life_{i}.ppm"), out).unwrap();
        }
    }
}
