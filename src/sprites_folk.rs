//! The people: Wren, the villagers and the story's folk, drawn tall and slim (the "Boylu" look Leo picked from the look
//! trial). Everyone is 16x28 px, seen from the front, from behind and from the side (facing right; the renderer
//! mirrors it). A person is a `Look`: a head from the front and the side, a front, and colours; the rest is shared.
//! Clothes use no colour that changes with the season (a test checks it), so nobody's coat turns to snow in winter.

use crate::sprites_gen::Grid;

/// What someone wears below the waist: how the legs are drawn.
#[derive(Clone, Copy, PartialEq)]
enum Legs { Trousers, Skirt, Apron, Coat }

#[derive(Clone, Copy, PartialEq)]
enum Stick { None, Cane, Staff }

/// One person. Rows 0-11 are the head, 12-18 the body, 19-27 the legs.
struct Look {
    front: [&'static str; 12],
    side: [&'static str; 12],
    torso: [&'static str; 7],
    /// Hair and its strands; from behind it covers the head from row `hair_from` down.
    hair: [u8; 2],
    hair_from: usize,
    /// The hat from behind, and the body from behind: colours swapped for others.
    hat: [&'static [u8]; 2],
    back: [&'static [u8]; 2],
    /// From the side: the back, the shade under the arm, the sleeve, the front.
    body: [u8; 4],
    skin: u8,
    legs: Legs,
    /// Cloth of the legs, its shade, and the apron's front.
    cloth: [u8; 3],
    boots: [u8; 2],
    /// Hair falls down the back.
    long: bool,
    /// Apron strings tied behind (`.` for none).
    bow: u8,
    /// Leg rows left out (a child).
    short: usize,
    stick: Stick,
}

/// Millbrook's four villagers (`sim::village`) wear looks 0-3; the story's people follow.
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
pub const LOOK_WREN: usize = 14;
pub const PEOPLE: usize = 15;

const LOOKS: [Look; PEOPLE] = [
    // a villager: brown hair, green dress, cream shawl
    Look {
        front: [
            "................", ".....oooooo.....", "....onnwnnno....", "...onwnnnnnno...", "...onnnnnwnno...",
            "...onnssnnnno...", "...onssssssno...", "...onsessesno...", "...onsessesno...", "..onnrssssrnno..",
            "..onnossssonno..", "..onnoSSSSonno..",
        ],
        side: [
            "................", "....oooooo......", "...onnwnnno.....", "...onwnnnnno....", "...onnnnwnno....",
            "...onnnnssno....", "...onwnnssso....", "...onnnsseso....", "...onwSssesso...", "..onnnnsrsso....",
            "..onwnossso.....", "..onnnoSSo......",
        ],
        torso: [
            "..oWWWWWWWWWWo..", ".oWWWWWWWWWWWWo.", ".ogWWWWWWWWWWgo.", ".ogogWWWWWWgogo.", ".osogggWWgggoso.",
            ".ossggggggggsso.", "..ooGGGGGGGGoo..",
        ],
        hair: *b"nw", hair_from: 6, hat: [b"", b""], back: [b"", b""],
        body: *b"gGWW", skin: b's', legs: Legs::Skirt, cloth: *b"gGg", boots: *b"mm",
        long: true, bow: b'.', short: 0, stick: Stick::None,
    },
    // a villager: red knit beanie, blue jumper
    Look {
        front: [
            "................", ".....oooooo.....", "....obbcbbco....", "...obcbbcbbbo...", "...obbbcbbcbo...",
            "...oKKKKKKKKo...", "...oesssssseo...", "...ossessesso...", "...ossessesso...", "...osssssssso...",
            "....osssssso....", ".....oSSSSo.....",
        ],
        side: [
            "................", "....oooooo......", "...obbcbbco.....", "...obcbbcbbo....", "...obbbcbbbo....",
            "...oKKKKKKKo....", "...oeeesssso....", "...oeessseso....", "...oeSsssesso...", "...oeesssSso....",
            "....oesssso.....", ".....oSSSo......",
        ],
        torso: [
            "..oaaaaaaaaaao..", ".oaaaaaaaaaaaao.", ".oaoAAAAAAAAoao.", ".oaoaAaAaAaAoao.", ".osoaaaaaaaaoso.",
            ".ossaaaaaaaasso.", "..ooBBBBBBBBoo..",
        ],
        hair: *b"em", hair_from: 6, hat: [b"", b""], back: [b"", b""],
        body: *b"aBaa", skin: b's', legs: Legs::Trousers, cloth: *b"454", boots: *b"ee",
        long: false, bow: b'.', short: 0, stick: Stick::None,
    },
    // a villager: white hair, pink shawl over a grey dress, a basket on the arm
    Look {
        front: [
            "................", ".....oooooo.....", "....oZZqZZZo....", "...oZqZZZZZZo...", "...oZZZZqZZZo...",
            "...oZZssssZZo...", "...oZssssssZo...", "...ossessesso...", "...ossessesso...", "...osrssssrso...",
            "....osssSsso....", ".....oSSSSo.....",
        ],
        side: [
            "................", "....oooooo......", "...oZZqZZZo.....", "..oZqZZZZZZo....", "..oZZZZqZZZo....",
            "..oqZZZZssso....", "...oZZZsssso....", "...oZZssseso....", "...oZSsssesso...", "...oZZssrsso....",
            "....oZsssso.....", ".....oSSSo......",
        ],
        torso: [
            "..oppppppppppo..", ".oppppppppppppo.", ".oxppppppppppxo.", ".oxoxppppppxoxo.", ".osoxxxppxxxoso.",
            ".ossxxxx6446sso.", "..ooxxxx4664oo..",
        ],
        hair: *b"Zq", hair_from: 6, hat: [b"", b""], back: [b"64", b"xx"],
        body: *b"xXpp", skin: b's', legs: Legs::Skirt, cloth: *b"xXx", boots: *b"mm",
        long: false, bow: b'.', short: 0, stick: Stick::None,
    },
    // a villager: peaked cap, sandy stubble, green waistcoat, red neckerchief
    Look {
        front: [
            "................", ".....oooooo.....", "....o666666o....", "...o66466466o...", "...o66666666o...",
            "..o4444444444o..", "...oHssssssHo...", "...ossessesso...", "...ossessesso...", "...oSssssssSo...",
            "....oShhhhSo....", ".....obbbbo.....",
        ],
        side: [
            "................", "....oooooo......", "...o666666o.....", "...o6646646o....", "...o6666666o....",
            "...o4444444444o.", "...oHHHsssso....", "...oHHssseso....", "...oHSsssesso...", "...oHhssssSo....",
            "....ohhhhso.....", ".....obbbo......",
        ],
        torso: [
            "..oWGGbbbbGGWo..", ".oWWGGGbbGGGWWo.", ".oWoGGGWWGGGoWo.", ".oWoGGGyGGGGoWo.", ".osoGGGGGGGGoso.",
            ".ossGGGyGGGGsso.", "..oo%%%%%%%%oo..",
        ],
        hair: *b"Hh", hair_from: 6, hat: [b"", b""], back: [b"Wyb", b"WGG"],
        body: *b"G%WG", skin: b's', legs: Legs::Trousers, cloth: *b"wnw", boots: *b"mm",
        long: false, bow: b'.', short: 0, stick: Stick::None,
    },
    // Tobias, 74: green tweed cap and waistcoat, grey hair, white beard, walking stick
    Look {
        front: [
            "................", ".....oooooo.....", "....oGgGGgGo....", "...oGGGgGGgGo...", "...oGgGGGgGGo...",
            "...o%%%%%%%%o...", "...oxsssssSxo...", "...oxsessesxo...", "...ossessesso...", "...osqqqqqqso...",
            "....oqqkkqqo....", ".....oqqqqo.....",
        ],
        side: [
            "................", ".....ooooo......", "....oGgGGgo.....", "...oGGgGGGGo....", "...oGGGGgGGGoo..",
            "...o%%%%%%%%%o..", "...oxxxsssso....", "...oxxssseso....", "...oxSsssesso...", "...oxxsqqqqo....",
            "....oxqqqqqo....", ".....oSqqqo.....",
        ],
        torso: [
            "..oqGGqqqqGGqo..", ".oqqGGGqqGGGqqo.", ".oqoGGGqqGGGoqo.", ".oqoGGGyGGGGoqo.", ".osoGGGGGGGGoso.",
            ".ossGGGyGGGGsso.", "..oo%%%%%%%%oo..",
        ],
        hair: *b"xX", hair_from: 6, hat: [b"", b""], back: [b"y", b"G"],
        body: *b"G%qG", skin: b's', legs: Legs::Trousers, cloth: *b"wnw", boots: *b"mm",
        long: false, bow: b'.', short: 0, stick: Stick::Cane,
    },
    // Ezra, the postman: navy cap with a brass badge, round glasses, mail bag
    Look {
        front: [
            "................", ".....oooooo.....", "....oNNNNNNo....", "...oNNNyyNNNo...", "...oNNNNNNNNo...",
            "..oeeeeeeeeeeo..", "...onssssssno...", "...onxexxexno...", "...osxxssxxso...", "...osrssssrso...",
            "....ossSSsso....", ".....oSSSSo.....",
        ],
        side: [
            "................", "....oooooo......", "...oNNNNNNo.....", "...oNNNNNyNo....", "...oNNNNNNNo....",
            "...oeeeeeeeeeo..", "...onnnsssso....", "...onnsxxexo....", "...onSssxxsso...", "...onnssrsso....",
            "....onsssso.....", ".....oSSSo......",
        ],
        torso: [
            "..oNNNWWWWNNNo..", ".oNNnNNWWNNNNNo.", ".oNoNnNNyNNNoNo.", ".oNoNNnNNNNNoNo.", ".osoNNNnyNNNoso.",
            ".ossNNNNn664oso.", "..ooeeeee444o...",
        ],
        hair: *b"nm", hair_from: 6, hat: [b"y", b"N"], back: [b"Wy64", b"NNNN"],
        body: *b"NeNN", skin: b's', legs: Legs::Trousers, cloth: *b"zez", boots: *b"mm",
        long: false, bow: b'.', short: 0, stick: Stick::None,
    },
    // Bea of the Crooked Kettle: big grey bun, rosy cheeks, brick dress, white apron
    Look {
        front: [
            "......oooo......", ".....oxXxxo.....", ".....oxxXxo.....", "....ooxxxxoo....", "...oxxXxxXxxo...",
            "...oxxxxxxxxo...", "...oxXssssXxo...", "...oxsessesxo...", "...ossessesso...", "...orrssssrro...",
            "....ossppsso....", ".....oSSSSo.....",
        ],
        side: [
            ".....oooo.......", "....oxXxxo......", "....oxxXxo......", "....ooxxooo.....", "...oxxXxxxxo....",
            "...oxXxxxxxo....", "...oxxxXssso....", "...oxXxsseso....", "...oxxSssesso...", "...oXxssrrso....",
            "....oxsssso.....", ".....oSSSo......",
        ],
        torso: [
            "..okkqqkkqqkko..", ".okkkqqqqqqkkko.", ".okokqqqqqqkoko.", ".okokqqqqqqkoko.", ".osokqqqqqqkoso.",
            ".osskqWqqWqksso.", "..ookqqqqqqkoo..",
        ],
        hair: *b"xX", hair_from: 6, hat: [b"", b""], back: [b"qW", b"kk"],
        body: *b"kKkq", skin: b's', legs: Legs::Skirt, cloth: *b"kKq", boots: *b"mm",
        long: false, bow: b'q', short: 0, stick: Stick::None,
    },
    // Rosalind, the baker: spotted red kerchief, plum dress, cream apron, a basket of loaves
    Look {
        front: [
            ".......oo.......", ".....ooKKoo.....", "....okkqkkko....", "...okqkkkkqko...", "...okkkkqkkko...",
            "...oKKKKKKKKo...", "...onnssssnno...", "...onsessesno...", "...ossessesso...", "...osrssssrso...",
            "....ossccsso....", ".....oSSSSo.....",
        ],
        side: [
            "................", "....oooooo......", "...okkqkkko.....", "...okkkkqkko....", "..okqkkkkkko....",
            "..oKKKKKKKKo....", "...onnnsssso....", "...onnnsseso....", "...onnSssesso...", "...onnnsrsso....",
            "....onSssso.....", ".....oSSSo......",
        ],
        torso: [
            "..o222W22W222o..", ".o222222222222o.", ".o2o2L~LL~L2o2o.", ".o2oHLHHLHLHo2o.", ".ossntntntntsso.",
            ".ossotntntnosso.", "..oo2WWWWWW2oo..",
        ],
        hair: *b"nm", hair_from: 6, hat: [b"", b""], back: [b"WL~Hnto", b"222222o"],
        body: *b"232W", skin: b's', legs: Legs::Skirt, cloth: *b"23W", boots: *b"nn",
        long: false, bow: b'W', short: 0, stick: Stick::None,
    },
    // Pip, 9: small, messy ginger hair, yellow jumper with red stripes, red boots
    Look {
        front: [
            "................", "................", "......oo.oo.....", "....ooOOoOOo....", "...oOODOOOODo...",
            "...oODOOODOOo...", "...oODSSOSDOo...", "...oDSeSSeSDo...", "...oSSeSSeSSo...", "...oSpSSSSpSo...",
            "....oSSccSSo....", ".....o6666o.....",
        ],
        side: [
            "................", "................", ".....oo.oo......", "....oOOoOOo.....", "...oOODOOOOo....",
            "...oODOOODOo....", "...oOODOSSSo....", "...oODOSSeSo....", "...oOD6SSeSSo...", "...oDOSSpSSo....",
            "....oDSSSSo.....", ".....o666o......",
        ],
        torso: [
            "...oyyccccyyo...", "..oyyyyyyyyyyo..", "..oyoccccccoyo..", "..oyoyyyyyyoyo..", "..oSoccccccoSo..",
            "..oSSyyyyyySSo..", "...ooHHHHHHoo...",
        ],
        hair: *b"OD", hair_from: 6, hat: [b"", b""], back: [b"", b""],
        body: *b"yHyc", skin: b'S', legs: Legs::Trousers, cloth: *b"1%1", boots: *b"bK",
        long: false, bow: b'.', short: 4, stick: Stick::None,
    },
    // Hollis, the millwright: bald, big brown beard, leather apron, broad
    Look {
        front: [
            "................", ".....oooooo.....", "....osssqsso....", "...osssssssso...", "...osssssssso...",
            "...onssssssno...", "...onmmssmmno...", "...onsessesno...", "...onsessesno...", "...onnsssSnno...",
            "...onnnccnnno...", "....onnnnnno....",
        ],
        side: [
            "................", "....oooooo......", "...ossssqso.....", "...ossssssso....", "...onsssssso....",
            "...onnssssso....", "...onnnssmmo....", "...onnnsseso....", "...onSnssesso...", "...onnnnnsso....",
            "....onnnnnno....", ".....onnnno.....",
        ],
        torso: [
            ".oBBB6nnnn6BBBo.", "oBBBB6nnnn6BBBBo", "oBNo66666666oNBo", "osso66xxx666osso", "osso666x6666osso",
            "osso66666666osso", ".ooo66666666ooo.",
        ],
        hair: *b"nm", hair_from: 6, hat: [b"", b""], back: [b"6xn", b"BBB"],
        body: *b"BNB6", skin: b's', legs: Legs::Apron, cloth: *b"nm6", boots: *b"mm",
        long: false, bow: b'n', short: 0, stick: Stick::None,
    },
    // Nell, the fisher: yellow oilskin and hat, dark braid, green boots, a fish in hand
    Look {
        front: [
            "................", "......oooo......", ".....oyyyyo.....", "....oyyOyyyo....", "...oyyyyyyyyo...",
            "..oyyyyyyyyyyo..", "..oOOOOOOOOOOo..", "...oeSeSSeSeo...", "...oeSeSSeSeo...", "...oSpSSSSpSo...",
            "....oSSccSSo....", "....eo6666oe....",
        ],
        side: [
            "................", ".....oooo.......", "....oyyyyo......", "...oyyyOyyo.....", "...oyyyyyyyo....",
            ".ooyyyyyyyyyo...", ".oOOOOOOOOOOo...", "...oeeeSSeSo....", "...oeee6SeSSo...", "...oeeeSpSSo....",
            "...oeeSSSSo.....", "...oeoo666o.....",
        ],
        torso: [
            "..oyyyyyyyyyyo..", ".oyyyyynyyyyyyo.", ".oyoyyyyyyyyoyo.", ".oyoyyynyyyyoyo.", "ooSoyyyyyyyyoSo.",
            "oASSyyynyyyySSo.", "oaaoyyyyyyyyoo..",
        ],
        hair: *b"em", hair_from: 6, hat: [b"", b""], back: [b"n", b"y"],
        body: *b"yHyy", skin: b'S', legs: Legs::Coat, cloth: *b"yHy", boots: *b"G%",
        long: true, bow: b'.', short: 0, stick: Stick::None,
    },
    // Marisol, who measures wind: dark curls, brass goggles, red scarf, teal coat, a satchel
    Look {
        front: [
            "................", ".....oooooo.....", "....oeeNeeeo....", "...oeNeeeeNeo...", "...oyAAyyAAyo...",
            "...oyVAyyVAyo...", "..oee666666eeo..", "..oe66e66e66eo..", "..oe66e66e66eo..", "..oee6c66c6eeo..",
            "..oeNo6bb6oNeo..", "..oeeobbbboeeo..",
        ],
        side: [
            "................", "....oooooo......", "...oeeNeeeo.....", "...oeNeeeeeo....", "...onnnyyAAyo...",
            "...onnnyyVAyo...", "..oeeee6666o....", "..oeNee66e6o....", "..oeee466e66o...", "..oeNee6c66o....",
            "..oeeeo6666o....", "..obbbbbbbo.....",
        ],
        torso: [
            "..o11bbbbbb11o..", ".o111n1bb11111o.", ".o1o11nWWb11o1o.", ".o1o111nWW11o1o.", ".o6o111WWnwwo6o.",
            ".o66111WWwww66o.", "..oo111WW111oo..",
        ],
        hair: *b"eN", hair_from: 6, hat: [b"yAV", b"nnn"], back: [b"Wbwn", b"111n"],
        body: *b"1%11", skin: b'6', legs: Legs::Coat, cloth: *b"1%1", boots: *b"wn",
        long: true, bow: b'.', short: 0, stick: Stick::None,
    },
    // Agnes Thorne: iron-grey braids, a slate cloak with a wool collar, a shepherd's staff
    Look {
        front: [
            "................", ".....oooooo.....", "....oXxxxxXo....", "...oXxxxxxxXo...", "...oXXxXXxXXo...",
            "...oXxssssxXo...", "...oxsssssSxo...", "...oxsessesxo...", "..oXssessessXo..", "..oxXssssssXxo..",
            "..oXxosccsoxXo..", "..oxXoSSSSoXxo..",
        ],
        side: [
            "................", "....oooooo......", "...oXxxxxXo.....", "...oxXxxxxXo....", "...oXxXxxXXo....",
            "...oxXxxsSso....", "...oXxxsssso....", "...oxXxsseso....", "...oXxSssesso...", "...oxXxssSso....",
            "...oXxSssso.....", "...oxXoSSo......",
        ],
        torso: [
            "..ozWWWyyWWWzo..", ".ozzzWWWWWWzzzo.", ".ozzzXzzzzXzzzo.", ".ozzzXzzzzXzzzo.", ".oszzXzzzzXzzso.",
            ".osszXzzzzXzsso.", "..oozzzzzzzzoo..",
        ],
        hair: *b"xX", hair_from: 6, hat: [b"", b""], back: [b"y", b"W"],
        body: *b"zXzz", skin: b's', legs: Legs::Skirt, cloth: *b"zXz", boots: *b"mm",
        long: true, bow: b'.', short: 0, stick: Stick::Staff,
    },
    // June: long dark hair, yellow coat with a blue collar, a shoulder bag
    Look {
        front: [
            "................", ".....oooooo.....", "....oennnneo....", "...oennnnnneo...", "...onnennenno...",
            "...oennsssneo...", "..oenssssssneo..", "..oensessesneo..", "..oensessesneo..", "..oenrssssrneo..",
            "..oeeosccsoeeo..", "..oenoSSSSoneo..",
        ],
        side: [
            "................", "....oooooo......", "...oennnneo.....", "...oennnnnno....", "..oenennnnno....",
            "..oennnnssso....", "..oenennssso....", "..oennnsseso....", "..oenenSsesso...", "..oennnsrsso....",
            "..oenenSsso.....", "..oeennoSSo.....",
        ],
        torso: [
            "..oyBBBqqBBByo..", ".oyyyBBqqBByyyo.", ".oyoyynyyyhyoyo.", ".oyoyynyyhyyoyo.", ".osoyyyyhwwwoso.",
            ".ossyyyyywwwsso.", "..ooHHHHHHHHoo..",
        ],
        hair: *b"ne", hair_from: 6, hat: [b"", b""], back: [b"qwn", b"Byy"],
        body: *b"yHyy", skin: b's', legs: Legs::Trousers, cloth: *b"BNB", boots: *b"mm",
        long: true, bow: b'.', short: 0, stick: Stick::None,
    },
    // Wren: straw hat with a red band, long copper hair, red shirt, blue overalls
    Look {
        front: [
            ".....oooooo.....", "....oyyyyy~o....", "....oHyyyyyo....", "....obbbbbbo....", ".oooHyyyyyyHooo.",
            ".oHyyyyyyyyyyHo.", "..ohhhhhhhhhho..", "...oDsessesDo...", "...oOsessesOo...", "...oDrssssrDo...",
            "..oODosssSoDOo..", "..oDODoSSoDODo..",
        ],
        side: [
            "....oooooo......", "...oyyyyy~o.....", "...oHyyyyyo.....", "...obbbbbbo.....", ".oooyyyyyyooo...",
            "oHyyyyyyyyyyHo..", ".ohhhhhhhhhho...", "...oDODsseso....", "...oDDOssesso...", "...oODOsrsso....",
            "...oDODSsso.....", "...oDOoSSo......",
        ],
        torso: [
            "..ocOBccccBOco..", ".occDBccccBDcco.", ".ocoOByBByBOoco.", ".ocoBBBBBBBBoco.", ".osoBBBBBBBBoso.",
            ".ossBBNNNNBBsso.", "..ooBBBBBBBBoo..",
        ],
        hair: *b"OD", hair_from: 7, hat: [b"", b""], back: [b"y", b"B"],
        body: *b"BNcB", skin: b's', legs: Legs::Trousers, cloth: *b"BNB", boots: *b"nm",
        long: true, bow: b'.', short: 0, stick: Stick::None,
    },
];

// ---- shared bodies: `P` cloth, `p` its shade, `Q` apron, `K` boots, `k` their shade ----

/// From the front: hips and thighs per kind of clothes (rows 19-24).
const HIPS: [[&str; 6]; 4] = [
    ["...oPPPPPPPPo...", "...oPPPppPPPo...", "....oPPppPPo....", "....oPPppPPo....", "....oPPppPPo....", "....oPPppPPo...."],
    ["...oPQQQQQQPo...", "...oPQQQQQQPo...", "..oPpQQQQQQpPo..", "..oPpQQQQQQpPo..", "..oPpQQQQQQpPo..", "..oppPPPPPPppo.."],
    ["...oQQQQQQQQo...", "...oQQQQQQQQo...", "...oQQQQQQQQo...", "...oQQQQQQQQo...", "....oPPppPPo....", "....oPPppPPo...."],
    ["...oPPPPPPPPo...", "...oPPPPpPPPo...", "...oPPPPpPPPo...", "...oppppppppo...", "....oKKkkKKo....", "....oKKkkKKo...."],
];
/// The feet (rows 24-27) under trousers and under a skirt: standing, and stepping out on the left foot.
const FEET: [[[&str; 4]; 2]; 2] = [
    [["....oPPppPPo....", "....oKKkkKKo....", "...oKKKkkKKKo...", "...oooooooooo..."],
     ["....oPPppKKo....", "....oKKkKKKKo...", "...oKKKkoooo....", "...ooooo........"]],
    [["..oppPPPPPPppo..", "...ooKKooKKoo...", "...oKKKooKKKo...", "...oooo..oooo..."],
     ["..oppPPPPPPppo..", "...ooKKooKKoo...", "...oKKKoooo.....", "...oooo........."]],
];

/// From the side, rows 12-18: `M` back, `F` front, `A` sleeve, `a` the shade under it, `s` hand. The arm hangs, swings
/// back, swings forward, or is left off (`reach` draws it).
const SIDE: [[&str; 7]; 4] = [
    ["....ooAAAoo.....", "....oMAAaFo.....", "....oMAAaFo.....", "....oMAAaFo.....", "....oMAAaFo.....", "....oMAssFo.....", "....oMMssFo....."],
    ["....ooAAAoo.....", "....oAAaMFo.....", "...oAAaMMFo.....", "..oAAaMMMFo.....", "..ossoMMMFo.....", "...oooMMMFo.....", "....oMMMMFo....."],
    ["....ooAAAoo.....", "....oMAAAFo.....", "....oMMAAaoo....", "....oMMMAAaso...", "....oMMMMFoso...", "....oMMMMFoo....", "....oMMMMFo....."],
    ["....ooAAAoo.....", "....oMAAAFo.....", "....oMMMMFo.....", "....oMMMMFo.....", "....oMMMMFo.....", "....oMMMMFo.....", "....oMMMMFo....."],
];
/// Legs from the side (rows 19-27), trousers then skirt: standing, and in stride with the near leg in front.
const SIDE_LEGS: [[[&str; 9]; 2]; 2] = [
    [["....oPPPPPo.....", "....oPPPPpo.....", ".....oPPPpo.....", ".....oPPPpo.....", ".....oPPPpo.....", ".....oPPPpo.....",
      ".....oKKKko.....", ".....oKKKKKo....", ".....ooooooo...."],
     ["....oPPPPPo.....", "....oppPPPo.....", "....oppPPPPo....", "...oppooPPPo....", "...oppo.oPPPo...", "..okkpo..oPPo...",
      "..okkko..oKKKo..", "...okko..oKKKKo.", "....oo...oooooo."]],
    [["....oPPPQQo.....", "....oPPpQQo.....", "...oPPPpQQQo....", "...oPPPpQQQo....", "...oPPPpQQQo....", "...opppppppo....",
      "....ooKKKo......", ".....oKKKKo.....", ".....oooooo....."],
     ["....oPPPQQo.....", "....oPPpQQo.....", "...oPPPpQQQo....", "...oPPPpQQQo....", "...oPPPpQQQo....", "...opppppppo....",
      "...okkoooKKo....", "...okkko.oKKKo..", "...ooooo.ooooo.."]],
];

/// How someone is seen, as offsets into their pictures: three frames each (standing, one foot, the other).
pub const FRONT: usize = 0;
pub const BACK: usize = 3;
pub const SIDEWAYS: usize = 6;
/// Standing with the eyes shut.
pub const BLINK: usize = 9;
/// Pictures per person.
pub const VIEWS: usize = 10;
/// Rows of a picture.
pub const TALL: usize = 28;

fn swap(c: u8, [from, to]: [&[u8]; 2]) -> u8 { from.iter().position(|f| *f == c).map_or(c, |i| to[i]) }

fn mirrored(r: &str) -> String { r.chars().rev().collect() }

impl Look {
    /// A shared row in this person's colours; `far` swaps the near leg for the far one.
    fn dye(&self, r: &str, far: bool) -> String {
        r.bytes().map(|c| {
            let c = if far { swap(c, [b"PpKk", b"pPkK"]) } else { c };
            (match c {
                b'P' => self.cloth[0], b'p' => self.cloth[1], b'Q' => self.cloth[2], b'K' => self.boots[0], b'k' => self.boots[1],
                b'M' => self.body[0], b'a' => self.body[1], b'A' => self.body[2], b'F' => self.body[3], b's' => self.skin, _ => c,
            }) as char
        }).collect()
    }

    fn legs_front(&self, frame: usize) -> Vec<String> {
        let feet = &FEET[usize::from(self.legs == Legs::Skirt)][frame.min(1)];
        let mut hips = HIPS[self.legs as usize].map(String::from).to_vec();
        // a coat shows the boots from row 23 on: its feet lift like everyone's
        if self.legs != Legs::Coat || frame > 0 { hips.pop(); hips.push(if self.legs == Legs::Coat { feet[0].replace('P', "K").replace('p', "k") } else { feet[0].into() }); }
        hips.extend(feet[1..].iter().map(|r| r.to_string()));
        if frame == 2 { hips.iter_mut().skip(5).for_each(|r| *r = mirrored(r)); }
        hips.iter().map(|r| self.dye(r, false)).collect()
    }

    fn legs_side(&self, frame: usize) -> Vec<String> {
        let mut rows: Vec<String> = SIDE_LEGS[usize::from(self.legs == Legs::Skirt)][frame.min(1)].iter().map(|r| self.dye(r, frame == 2)).collect();
        // coats and long aprons hang straight to the knee
        if matches!(self.legs, Legs::Coat | Legs::Apron) {
            let long = if self.legs == Legs::Coat { "....oPPPPPo....." } else { "....oPPQQQo....." };
            for r in &mut rows[..3] { *r = self.dye(long, false); }
            // and a coat's shins are boots
            if self.legs == Legs::Coat { for (r, l) in rows.iter_mut().zip(SIDE_LEGS[0][frame.min(1)]).skip(4) { *r = self.dye(&l.replace('P', "K").replace('p', "k"), frame == 2); } }
        }
        rows
    }

    /// The whole picture from its three parts, a child's legs shortened, the head and body moved down.
    fn whole(&self, head: Vec<String>, torso: Vec<String>, mut legs: Vec<String>) -> Grid {
        legs.drain(1..1 + self.short);
        let mut g = Grid::new(16, TALL, b'.');
        for (y, r) in head.iter().chain(&torso).chain(&legs).enumerate() {
            for (x, c) in r.bytes().enumerate() { g.set(x as i32, (y + self.short) as i32, c); }
        }
        g
    }

    /// From the front, or from behind: the same outline with hair over the face and the clothes' back.
    fn upright(&self, back: bool, frame: usize) -> Grid {
        let head = self.front.iter().enumerate().map(|(y, r)| {
            r.bytes().enumerate().map(|(x, c)| {
                // (an outline inside the head, a chin or a lock of hair, goes under the hair too)
                let edge = c == b'.' || c == b'o' && (&r[x - 1..x] == "." || &r[x + 1..=x + 1] == ".");
                let c = if !back { c } else if y < self.hair_from || y > 10 || edge { swap(c, self.hat) }
                    else { self.hair[usize::from((x + y / 3) % 3 == 0)] };
                c as char
            }).collect()
        }).collect();
        let torso = self.torso.iter().map(|r| r.bytes().map(|c| if back { swap(c, self.back) } else { c } as char).collect::<String>())
            .map(|r| if back { mirrored(&r) } else { r }).collect();
        let mut g = self.whole(head, torso, self.legs_front(frame));
        let top = self.short as i32;
        if back {
            if self.long { for y in 11..15 { for x in if y < 14 { 5..11 } else { 6..10 } { g.set(x, y, self.hair[usize::from((x + y / 3) % 3 == 0)]); } } }
            if self.bow != b'.' { for (x, y) in [(6, 16), (7, 16), (8, 16), (9, 16), (5, 17), (7, 17), (8, 18), (10, 17), (7, 18)] { g.set(x, y + top, self.bow); } }
        }
        // the stick stands by the same hand, so from behind it is on the other side
        let hand = |x: i32| if back { 15 - x } else { x };
        if self.stick != Stick::None {
            for y in if self.stick == Stick::Cane { 17 } else { 9 }..27 { g.set(hand(14), y, b'w'); g.set(hand(15), y, b'o'); if y > 17 { g.set(hand(13), y, b'o'); } }
            for x in 13..16 { g.set(hand(x), 27, b'o'); }
            if self.stick == Stick::Staff { for (x, y, c) in [(14, 8, b'o'), (15, 8, b'w'), (15, 7, b'o')] { g.set(hand(x), y, c); } }
        }
        g
    }

    /// From the side, facing right, the arm as in `SIDE`.
    fn sideways(&self, arm: usize, frame: usize) -> Grid {
        let mut g = self.whole(self.side.map(String::from).to_vec(), SIDE[arm].iter().map(|r| self.dye(r, false)).collect(), self.legs_side(frame));
        if self.long { for y in 12..15 { g.set(3, y, b'o'); g.set(4, y, self.hair[y as usize % 2]); if y < 14 { g.set(5, y, self.hair[0]); } } }
        // (at work the cane is put down for the tool)
        if self.stick != Stick::None && arm < 3 { for y in 18..27 { g.set(8, y, b'w'); } }
        g
    }
}

/// Every picture of one person, in the order of the view offsets.
fn person(look: usize) -> Vec<Grid> {
    let l = &LOOKS[look];
    let mut v: Vec<Grid> = (0..6).map(|k| l.upright(k >= BACK, k % 3)).collect();
    // arms swing against the legs
    v.extend((0..3).map(|f| l.sideways(f, f)));
    let mut shut = l.upright(false, 0);
    let y = 7 + l.short as i32;
    let skin = shut.get(7, y);
    let lid = swap(skin, [b"sS6x", b"S64S"]);
    for x in [6, 9] { shut.set(x, y, skin); shut.set(x, y + 1, lid); }
    v.push(shut);
    v
}

// ---- Wren at work: from the side, one arm out ----

/// Arm raised, held out, down to the ground; then walking with the arm held out (two frames), and winding a reel.
pub const ARM_UP: usize = 0;
pub const ARM_OUT: usize = 1;
pub const ARM_DOWN: usize = 2;
pub const CARRY: usize = 3;
pub const REEL: usize = 5;
pub const WORK: usize = 6;
/// Where the hand is in each of them, px from the picture's top-left.
pub const HAND: [(f32, f32); WORK] = [(13.5, 10.0), (12.5, 15.0), (11.5, 17.5), (12.5, 15.0), (12.5, 15.0), (11.5, 14.0)];
/// The hand that holds a tool from the front (from behind it is on the other side).
pub const FRONT_HAND: (f32, f32) = (13.0, 17.0);

fn work(look: usize, i: usize) -> Grid {
    let l = &LOOKS[look];
    let mut g = l.sideways(3, if i == CARRY { 1 } else if i == CARRY + 1 { 2 } else { 0 });
    // sleeve, its shade, hand
    let arm: [&[(i32, i32)]; 3] = match i {
        ARM_UP => [&[(8, 12), (8, 13), (9, 12), (9, 13), (10, 12), (10, 11), (11, 11)], &[(10, 13), (11, 12)], &[(12, 10), (13, 10), (12, 11), (13, 9)]],
        ARM_DOWN => [&[(7, 13), (8, 13), (8, 14), (9, 14), (9, 15), (10, 15)], &[(7, 14), (8, 15), (9, 16)], &[(10, 16), (11, 16), (11, 17), (10, 17)]],
        REEL => [&[(7, 13), (8, 13), (8, 14), (9, 13), (9, 14)], &[(8, 15), (9, 15)], &[(10, 13), (11, 13), (11, 14), (10, 14)]],
        _ => [&[(7, 13), (8, 13), (8, 14), (9, 14), (10, 14)], &[(8, 15), (9, 15), (10, 15)], &[(11, 14), (12, 14), (12, 15), (11, 15)]],
    };
    for (pts, c) in arm.iter().zip([l.body[2], l.body[1], l.skin]) { for &(x, y) in *pts { g.set(x, y, c); } }
    for &(x, y) in arm.iter().copied().flatten() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if g.get(x + dx, y + dy) == b'.' { g.set(x + dx, y + dy, b'o'); } }
    }
    g
}

/// The others who are seen working: the gardener, the woodcutter, the road keeper, Tobias, Hollis and Nell. Three arms each.
pub const WORKERS: [usize; 6] = [0, 1, 3, LOOK_TOBIAS, LOOK_HOLLIS, LOOK_NELL];
pub const ARMS: usize = 3;

/// Everyone (look * VIEWS + view), then Wren at work, then the `WORKERS`.
pub const WREN_WORK: usize = PEOPLE * VIEWS;
pub const FOLK_WORK: usize = WREN_WORK + WORK;
pub const COUNT: usize = FOLK_WORK + WORKERS.len() * ARMS;

pub fn all() -> Vec<Vec<String>> {
    (0..PEOPLE).flat_map(person).chain((0..WORK).map(|i| work(LOOK_WREN, i))).chain(WORKERS.into_iter().flat_map(|l| (0..ARMS).map(move |i| work(l, i)))).map(Grid::rows).collect()
}

/// The frame of someone walking, `steps` steps in: a foot out, feet together, the other foot out, together; and how
/// far (px) the body rises between steps.
pub fn gait(steps: f32) -> (usize, f32) {
    match (steps * 2.0).rem_euclid(4.0) as usize { 0 => (1, 0.0), 2 => (2, 0.0), _ => (0, 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::SEASON_PALETTE;

    #[test]
    fn everyone_is_drawn_whole_and_keeps_their_colours_all_year() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, s) in all.iter().enumerate() {
            assert!(s.len() == TALL && s.iter().all(|r| r.len() == 16), "picture {i}");
            assert!(s[TALL - 1].bytes().any(|c| c != b'.'), "picture {i} floats: the feet are not on the last row");
            for c in s.iter().flat_map(|r| r.bytes()) { assert!(!SEASON_PALETTE.iter().any(|(k, _)| *k == c), "picture {i}: '{}' changes with the season", c as char); }
        }
    }

    #[test]
    fn views_differ_and_eyes_shut_only_in_the_blink() {
        let all = all();
        for p in all[..WREN_WORK].chunks(VIEWS) {
            for (a, b) in [(FRONT, BACK), (FRONT, SIDEWAYS), (FRONT, FRONT + 1), (FRONT + 1, FRONT + 2), (SIDEWAYS, SIDEWAYS + 1), (SIDEWAYS + 1, SIDEWAYS + 2), (FRONT, BLINK)] {
                assert!(p[a] != p[b], "views {a} and {b} look the same");
            }
        }
    }

    #[test]
    fn a_walk_goes_through_both_feet() {
        let frames: Vec<usize> = (0..4).map(|k| gait(k as f32 / 2.0 + 0.1).0).collect();
        assert_eq!(frames, [1, 0, 2, 0]);
    }

    /// Writes everyone in every view, Wren at work and the animals to /tmp/folk.ppm for a look.
    #[test]
    #[ignore]
    fn dump_folk() {
        let folk = all();
        let mut rows: Vec<Vec<Vec<String>>> = folk[..WREN_WORK].chunks(2 * VIEWS).map(<[_]>::to_vec).collect();
        rows.push(folk[WREN_WORK..].to_vec());
        rows.extend(crate::sprites_animal::all().chunks(10).map(<[_]>::to_vec));
        let (w, h) = (20 * 17, rows.len() * 33);
        let mut px = vec![crate::sprites::season_color(b'7', 1); w * h];
        for (r, pics) in rows.iter().enumerate() {
            let mut left = 0;
            for p in pics {
                for (y, row) in p.iter().enumerate() { for (x, c) in row.bytes().enumerate() { if c != b'.' { px[(r * 33 + 32 - p.len() + y) * w + left + x] = crate::sprites::season_color(c, 1); } } }
                left += p[0].len() + 1;
            }
        }
        let body: Vec<String> = px.iter().map(|[r, g, b, _]| format!("{r} {g} {b}")).collect();
        std::fs::write("/tmp/folk.ppm", format!("P3 {w} {h} 255\n{}", body.join("\n"))).unwrap();
    }
}
