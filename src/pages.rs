//! What the panels say: the resource chips, the character sheet of whoever was tapped, the farm book and the diary.
//! Reads the world only; every number and line here is one the sim already has.

use crate::hud::{clock, top_scores};
use crate::render::look_of;
use crate::sim::story::{Who, FLAG_APPRENTICE, FLAG_GAUGE, FLAG_MILL_OPEN};
use crate::sim::*;
use crate::sprites_life as l;
use crate::ui::*;
use macroquad::prelude::*;

/// Someone on the map who can be tapped.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Person {
    /// Wren (the farmer), Biscuit (the dog) or one of the valley's named people
    Named(Who),
    /// a passer-by from the village, by their look
    Villager(usize),
}

/// One store: its HUD icon, count, name, and colour of the count.
pub struct Store { pub icon: usize, pub text: String, pub name: &'static str, pub color: Color }

/// All stores, the most telling first (a phone shows as many as fit; the farm book lists them all).
pub fn stores(world: &World) -> Vec<Store> {
    let a = &world.agent;
    let ready = if world.goal_ready() { GOOD } else { CREAM };
    let cold = world.season() == Season::Winter && a.wood == 0;
    let s = |icon, text: String, name| Store { icon, text, name, color: CREAM };
    vec![
        Store { color: if a.coins > 0 { GOLD_TEXT } else { CREAM }, ..s(l::ICON_COIN, a.coins.to_string(), "coins") },
        Store { color: if cold { HEALTH } else { ready }, ..s(l::ICON_WOOD, a.wood.to_string(), if cold { "wood, stove out!" } else { "wood" }) },
        Store { color: ready, ..s(l::ICON_STONE, a.stone.to_string(), "stone") },
        s(l::ICON_CARROT, a.carrots.to_string(), "carrots"), s(l::ICON_POTATO, a.potatoes.to_string(), "potatoes"),
        s(l::ICON_MEAL, a.meals.to_string(), "meals"), s(l::ICON_FISH, a.fish.to_string(), "fish"),
        s(l::ICON_SEED, format!("{}/{}", a.seeds, a.potato_seeds), "seeds"), s(l::ICON_WHEAT, format!("{}/{}", a.wheat, a.flour), "wheat/flour"),
        s(l::ICON_PUMPKIN, a.pumpkins.to_string(), "pumpkins"), s(l::ICON_HONEY, a.honey.to_string(), "honey"), s(l::ICON_CRAFT, a.crafts.to_string(), "crafts"),
        s(l::ICON_BASKET, a.harvested.to_string(), "harvested"), s(l::ICON_FIELD, format!("{}/{}", world.field_size(), world.field_goal()), "field"),
        s(l::ICON_HOUSE, a.house_lvl.to_string(), "house"), s(l::ICON_ROT, world.withered.to_string(), "withered"),
    ]
}

/// What is special about today, if anything.
pub fn event_tag(world: &World) -> Option<(&'static str, Color)> {
    if world.heat_wave() { Some(("Heat wave", FOOD)) } else if world.festival_today() { Some(("Harvest Festival", GOLD_TEXT)) }
    else if world.fishing_festival_today() { Some(("Fishing contest", ENERGY)) } else if world.flower_festival_today() { Some(("Flower Festival", PINK)) }
    else if world.trader_today() && world.has(Building::Market) && !world.is_night() { Some(("Traveling trader", ENERGY)) } else { None }
}

/// The long goal the farmer saves for.
fn goal(world: &World) -> String {
    let a = &world.agent;
    if let Some(b) = world.next_building() { return format!("Goal: {} ({} wood, {} stone)", b.label(), b.cost().0, b.cost().1); }
    if a.upgrades() < MAX_UPGRADES {
        let c = upgrade_cost(a.upgrades());
        let what = if a.house_lvl < MAX_HOUSE { format!("house {}", a.house_lvl + 1) } else if !a.steel { "steel tools".into() } else if !a.flag { "flag".into() }
            else if !a.vane { "weather vane".into() } else { DECOR[a.decor as usize].to_string() };
        return format!("Goal: {what} ({} coins, {} wood, {} stone)", c.0, c.1, c.2);
    }
    format!("Goal: donate to the village square ({DONATION} coins, given {} times)", a.donations)
}

/// The goal, how far the coins for it have come, and the village's order.
fn goal_rows(world: &World) -> Vec<Row> {
    let a = &world.agent;
    let mut rows = vec![Row::Text(goal(world), if world.goal_ready() { GOOD } else { CREAM })];
    if let Some((price, ..)) = world.upgrade_goal() {
        rows.push(Row::Meter("Coins", a.coins as f32 / price as f32 * 100.0, GOLD_TEXT, a.coins.to_string(), false));
    }
    if let Some(o) = world.order {
        let what = if o.kind == CropKind::Carrot { "carrots" } else { "potatoes" };
        let left = match o.due.saturating_sub(world.day()) { 0 => "today".into(), 1 => "1 day".into(), n => format!("{n} days") };
        rows.push(Row::Text(format!("Order: {} {what} ({}/{}), {left}, {} coins", o.qty, a.crop(o.kind).min(o.qty), o.qty, o.reward), if world.order_ready() { GOOD } else { ENERGY }));
    }
    rows
}

fn log_rows(world: &World, n: usize) -> Vec<Row> {
    world.log.iter().take(n).enumerate().map(|(i, s)| Row::Text(s.clone(), if i == 0 { CREAM } else { MUTED })).collect()
}

/// The name on someone's tag and sheet, and what they are to the valley.
pub fn name_role(world: &World, p: Person) -> (&'static str, String) {
    let Person::Named(who) = p else { return ("Villager", "From Millbrook".into()) };
    let (name, role) = match who {
        Who::Wren => return (if world.story.on { "Wren" } else { "The farmer" }, format!("Farmer: {}", trait_names(world.agent.traits))),
        Who::Biscuit => (if world.story.on { "Biscuit" } else { "The dog" }, if !world.story.on || world.biscuit_follows() { "Goes where the farmer goes" } else { "Waits by the bench" }),
        Who::Ezra => ("Ezra", "Postman and archivist"), Who::Bea => ("Bea", "Keeps the Kettle"), Who::Rosalind => ("Rosalind", "Baker at the Warm Crust"),
        Who::Pip => ("Pip", if world.story.flag(FLAG_APPRENTICE) { "Hollis's apprentice" } else { "Often at the bakery" }),
        Who::Hollis => ("Hollis", if world.story.flag(FLAG_MILL_OPEN) { "The Whistler's miller" } else { "Used to work the mill" }), Who::Nell => ("Nell", "At Stillwater dock"), Who::Marisol => ("Marisol", "Lodges at the Kettle"),
        Who::Tobias => ("Tobias", "Neighbour, farms next door"), Who::Agnes => ("Agnes Thorne", "From over the river"), Who::June => ("June", "At Stillwater dock"),
        Who::Pell => ("Pell", "Cart driver"), Who::Theo => ("Theo", "Pip's dad"), Who::Card | Who::Act => ("", ""),
    };
    (name, role.into())
}

/// What the farmer is doing or saying right now.
pub fn intent(world: &World, asleep: bool) -> &'static str {
    if asleep { "Zzz..." } else { world.agent.task.map_or("Thinking", |t| t.act.label()) }
}

/// With a capital first letter.
fn sentence(s: &str) -> String { s.get(..1).map_or(String::new(), |c| c.to_ascii_uppercase() + &s[1..]) }

fn bond_row(n: u8) -> Row { Row::Meter("Bond", n as f32 * 10.0, HEALTH, format!("{n}/10"), false) }

/// The character sheet's text for `p`.
pub fn person_page(world: &World, p: Person, width: f32) -> Page {
    let a = &world.agent;
    // the line they are saying in a scene (or Wren's musing), if any
    let said = world.story.showing().filter(|(who, _)| p == Person::Named(*who)).map(|s| s.1.to_string());
    let sections = match p {
        Person::Named(Who::Wren) => {
            let mut plan = if world.story.today.is_empty() { Vec::new() } else { vec![text(sentence(world.story.today.trim_start_matches("Today: ")))] };
            plan.extend(goal_rows(world));
            // why this job: the best-scoring choices of the last decision
            let why = top_scores(&a.scores).iter().flatten().take(3).enumerate()
                .map(|(i, (act, s))| Row::Meter(act.label(), s * 100.0, if i == 0 { GOLD_TEXT } else { MUTED }, format!("{s:.2}"), false)).collect();
            let need = |n, v: f32, c| Row::Meter(n, v, c, format!("{v:.0}"), true);
            vec![
                section("Thought", vec![text(said.unwrap_or_else(|| intent(world, matches!(a.task, Some(Task { act: Act::Sleep, .. })) && !a.moving).into()))]),
                section("Needs", vec![need("Food", a.food, FOOD), need("Energy", a.energy, ENERGY), need("Health", a.health, HEALTH)]),
                section("Today's plan", plan),
                section("Decision scores", why),
                section("Lately", log_rows(world, 3)),
            ]
        }
        Person::Named(Who::Biscuit) => {
            let mut v = Vec::new();
            if let Some(s) = said { v.push(section("Now", vec![text(s)])); }
            if world.story.on { v.push(section("Bond with Wren", vec![bond_row(world.story.bond)])); }
            v.push(section("Today's plan", vec![text(if !world.story.on || world.biscuit_follows() { "Keep close to the farmer, and sleep by the door." } else { "Sit on the bench and watch the road." })]));
            v
        }
        Person::Named(who) => {
            let bond = if who == Who::Tobias { Some(world.story.tobias) } else { story::FOLK.contains(&who).then(|| world.story.friend(who)) };
            let mill_day = world.story.flag(FLAG_APPRENTICE) && world.day_of_year().is_multiple_of(7);
            // the same day spots as `World::folk_xy` and friends
            let plan = match who {
                Who::Ezra => "The post office by day, home at dusk.", Who::Bea | Who::Marisol => "The Kettle by day, indoors at dusk.",
                Who::Pip if mill_day => "Learning the mill at the Whistler today.", Who::Rosalind | Who::Pip => "The Warm Crust by day, home at dusk.",
                Who::Hollis => "Up at the Whistler by day, home at dusk.", Who::Nell | Who::June => "Stillwater dock by day, home at dusk.",
                Who::Tobias => "In the field by day, home at dusk.", Who::Agnes => "On the far bank by day, home at dusk.", _ => "On the road.",
            };
            let mut v = vec![section("Now", vec![text(said.unwrap_or_else(|| if world.story_has(who) { "Here to see Wren.".into() } else { "Going about the day.".into() }))])];
            if let Some(b) = bond { v.push(section("Bond with Wren", vec![bond_row(b)])); }
            v.push(section("Today's plan", vec![text(plan)]));
            v
        }
        Person::Villager(_) => vec![section("Today's plan", vec![text("Down the road to the farm's market stall and back, home before dark.")])],
    };
    Page::new(sections, width, 1)
}

/// The farm book: everything the old top panel listed, in sections.
pub fn farm_page(world: &World, width: f32) -> Page {
    let a = &world.agent;
    let (fname, fdays) = next_festival(world.day());
    // wind in words, roughly on the Beaufort scale
    let wind = match world.wind { w if w < 0.12 => "calm", w if w < 0.3 => "light wind", w if w < 0.5 => "breezy", w if w < 0.75 => "windy", _ => "gale" };
    let mut today = vec![
        text(format!("Year {}, day {}, {}", world.year(), world.day(), clock(world))),
        text(format!("{}, {} days left", world.season().label(), season_days_left(world.day()))),
        text(format!("{}, {}C, {wind}", world.weather.label(), world.temperature().round() as i32)),
        text(format!("Festival: {fname}, in {fdays} days")),
    ];
    if let Some((t, c)) = event_tag(world) { today.push(Row::Text(t.into(), c)); }
    let skill = |n, xp: f32| Row::Meter(n, level(xp) as f32 / MAX_LEVEL as f32 * 100.0, GOLD_TEXT, format!("{}/{MAX_LEVEL}", level(xp)), false);
    let tools = match (a.hoe, a.axe) { (true, true) => "hoe, axe", (true, false) => "hoe", (false, true) => "axe", _ => "none" };
    let m = a.memory;
    let mut v = vec![
        section("Today", today),
        section("Stores", stores(world).into_iter().map(|s| Row::Store(s.icon, s.text, s.name)).collect()),
        section("Goal", { let mut r = goal_rows(world); if let Some(Row::Text(t, _)) = r.first_mut() { *t = sentence(t.trim_start_matches("Goal: ")); } r }),
        section("Skills", vec![skill("Farming", a.farm_xp), skill("Wood", a.wood_xp), skill("Fishing", a.fish_xp), text(format!("Tools: {tools}"))]),
        section("Farm", vec![
            text(format!("Chickens: {}  Eggs: {}", world.chickens, a.eggs)), text(format!("Garden beds: {}/{MAX_BEDS}", a.beds)),
            text(format!("Fruit trees: {}/{MAX_TREES}  Apples: {}", a.trees, a.apples)), text(format!("Path: {}/{PATH_LEN}", a.paved)), text(format!("Lost to crows: {}", world.crow_losses)),
        ]),
    ];
    // Marisol's wind gauge, once she has come, and the Whistler's gears (story)
    if world.story.on && world.story.flag(FLAG_GAUGE) {
        let mut rows = vec![text(format!("Wind gauge: {:.0}%", world.wind * 100.0)), text(format!("Gears: {}/5", world.story.gears))];
        if world.story.wool > 0 { rows.push(text(format!("Wool: {}", world.story.wool))); }
        v.push(section("The Whistler", rows));
    }
    v.push(section("The farmer", vec![
        text(format!("Traits: {}", trait_names(a.traits))),
        text(format!("Lessons: hunger {:.1}, rot {}, fox {}, crow {}", m.hunger_scare, m.rot_lessons, m.fox_lessons, m.crow_lessons)),
    ]));
    v.push(section("Log", log_rows(world, 6)));
    Page::new(v, width, (((width + 20.0) / 320.0) as usize).clamp(1, 3))
}

/// The diary, newest day first.
pub fn diary_page(world: &World, width: f32) -> Page {
    let mut v: Vec<Section> = world.diary.iter().rev().map(|d| section("", vec![text(d.clone())])).collect();
    if v.is_empty() { v.push(section("", vec![text("Nothing written yet. Wait for the end of the first day.")])); }
    Page::new(v, width, 1)
}

/// The atlas picture of someone, for their sheet and the dialogue box (none for voices never seen on the map).
pub fn face(p: Person) -> Option<usize> {
    use crate::render::{folk_pic, S_ANIMAL};
    match p {
        Person::Named(Who::Biscuit) => Some(S_ANIMAL + crate::sprites_animal::DOG_SITS),
        Person::Named(Who::Wren) => Some(folk_pic(crate::sprites_folk::LOOK_WREN, 0, 0)),
        Person::Named(who) => look_of(who).map(|k| folk_pic(k, 0, 0)),
        Person::Villager(k) => Some(folk_pic(k, 0, 0)),
    }
}
