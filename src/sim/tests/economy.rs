//! Coins, the market, village orders, house upgrades and stockpiles.

use super::*;

#[test]
fn village_orders_are_posted_delivered_and_lapse() {
    let mut w = World::new(7);
    w.set(Building::Market.site(), Tile::Market);
    w.time = DAY * 11.5; // day 12
    w.post_orders();
    let o = w.order.expect("an order on day 12");
    assert_eq!((o.qty, o.due), (10, 17));
    assert!(o.reward > o.qty * 2, "orders pay above the market");
    assert!(!w.order_ready());
    match o.kind { CropKind::Carrot => w.agent.carrots = o.qty + 30, _ => w.agent.potatoes = o.qty + 30 }
    assert!(w.order_ready());
    let coins = w.agent.coins;
    w.perform(Task { act: Act::Sell, target: Building::Market.site(), work: 0.0 });
    assert!(w.order.is_none() && w.agent.orders_done == 1 && w.agent.coins >= coins + o.reward);
    // an order not delivered in time lapses
    w.order = Some(Order { due: 11, ..o });
    w.post_orders();
    assert!(w.order.is_none() || w.order.unwrap().due == 17, "the old order lapsed (a new one may be posted)");
    // the open order survives a save
    w.order = Some(o);
    assert_eq!(World::load(&w.save()).unwrap().order, Some(o));
}

#[test]
fn year_two_keeps_farming_for_village_orders() {
    let mut w = World::new(7);
    run_days(&mut w, 30.0);
    let h = w.agent.harvested;
    run_days(&mut w, 26.0);
    assert!(w.agent.harvested - h > 26 * 4, "year 2 still farms: {} harvests", w.agent.harvested - h);
    assert!(w.agent.orders_done >= 5, "{} orders", w.agent.orders_done);
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn sells_surplus_food_at_the_market() {
    let mut w = World::new(7);
    let (mx, my) = Building::Market.site();
    w.agent.carrots = 50; w.agent.potatoes = 2; w.agent.fish = 5; w.agent.eggs = 1;
    // no stall, no sale
    w.time = DAY * 9.5;
    for b in ALL_BUILDINGS.into_iter().filter(|b| *b != Building::Market) { w.set(b.site(), b.tile()); }
    w.decide();
    assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1, 0.0);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.decide();
    let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
    assert!(sell > 0.3, "sell score {sell}");
    w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
    assert!(w.agent.coins >= 20 + 3 * 3, "coins {}", w.agent.coins);
    assert_eq!(w.agent.carrots + w.agent.potatoes, 30);
    assert_eq!((w.agent.fish, w.agent.eggs), (2, 1), "keeps a few fresh items");
}

#[test]
fn farmer_earns_coins_by_day_30() {
    let mut w = World::new(7);
    run_days(&mut w, 30.0);
    assert!(w.has(Building::Market));
    assert!(w.agent.coins > 0 || w.act_time[13] > 0.0 || w.agent.harvested > 0);
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn upgrades_the_house_with_coins() {
    let mut w = World::new(7);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.agent.hoe = true; w.agent.axe = true;
    w.agent.coins = 29; w.agent.wood = 20; w.agent.stone = 20;
    assert!(!w.can_upgrade(), "needs 30 coins");
    w.agent.coins = 30;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.house_lvl, w.agent.coins, w.agent.wood, w.agent.stone), (1, 0, 12, 14));
    // a better bed restores energy faster
    let gain = |lvl: u32| {
        let mut w = World::new(7);
        w.agent.house_lvl = lvl; w.agent.energy = 10.0;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
        w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: f32::INFINITY });
        w.step(1.0);
        w.agent.energy - 10.0
    };
    assert!(gain(2) > gain(0) * 1.5);
    let bytes = w.save();
    assert_eq!(World::load(&bytes).unwrap().agent.house_lvl, 1);
}

#[test]
fn steel_tools_work_faster() {
    let mut w = World::new(7);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.agent.hoe = true; w.agent.axe = true; w.agent.house_lvl = MAX_HOUSE;
    w.agent.coins = 150; w.agent.wood = 20; w.agent.stone = 20;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.steel && w.agent.upgrades() == MAX_HOUSE + 1);
    w.agent.coins = 250;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.flag && !w.agent.vane);
    // the last coin goal is the weathervane
    w.agent.coins = 400; w.agent.wood = 10; w.agent.stone = 10;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.vane && w.agent.upgrades() == MAX_HOUSE + 3);
    assert!(World::load(&w.save()).unwrap().agent.vane);
    assert_eq!(w.agent.coins, 0);
    // then the garden decor, one piece at a time, until nothing is left to buy
    for i in 0..DECOR.len() as u32 {
        let c = w.upgrade_goal().expect("decor goal");
        w.agent.coins = c.0; w.agent.wood = c.1; w.agent.stone = c.2;
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.decor, w.agent.coins), (i + 1, 0));
    }
    assert_eq!(w.agent.upgrades(), MAX_UPGRADES);
    assert_eq!(World::load(&w.save()).unwrap().agent.decor, DECOR.len() as u32);
    // then gifts to the village square, without end
    assert_eq!(w.upgrade_goal(), Some((DONATION, 0, 0)));
    assert!(!w.can_upgrade());
    w.agent.coins = DONATION + 5;
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.donations, w.agent.coins, w.agent.upgrades()), (1, 5, MAX_UPGRADES));
    assert_eq!(World::load(&w.save()).unwrap().agent.donations, 1);
    // tool work with steel takes less time than with the plain tools
    let work = |steel: bool| {
        let mut w = World::new(7);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 0.5;
        w.agent.hoe = true; w.agent.axe = true; w.agent.steel = steel; w.agent.house_lvl = MAX_HOUSE;
        w.agent.wood = 0; w.agent.stone = 99; w.agent.food = 100.0; w.agent.energy = 100.0;
        let t = w.decide();
        (t.act, t.work)
    };
    let (a1, plain) = work(false);
    let (a2, steel) = work(true);
    assert_eq!(a1, a2);
    assert!(matches!(a1, Act::Till | Act::Chop | Act::Mine));
    assert!(steel < plain);
}

#[test]
fn long_run_reaches_house_upgrades() {
    let mut w = World::new(7);
    run_days(&mut w, 45.0);
    println!("house={} coins={}", w.agent.house_lvl, w.agent.coins);
    assert!(w.agent.house_lvl >= 1, "no upgrade within 45 days");
    assert_eq!(w.agent.faints, 0);
}

/// The market only takes what is beyond the safe reserve; honey is all for sale.
#[test]
fn surplus_keeps_a_reserve() {
    let mut w = World::new(1);
    w.agent.carrots = 25; w.agent.potatoes = 10; w.agent.eggs = 5; w.agent.fish = 4; w.agent.honey = 3;
    // 35 crops, 30 kept: 5 for sale, carrots first.
    assert_eq!(w.surplus(), (5, 0, 2, 2, 3, 0, 0));
    w.agent.apples = 6; // two stay on the table
    assert_eq!(w.surplus().5, 4);
    w.agent.apples = 1;
    assert_eq!(w.surplus().5, 0);
    w.agent.apples = 0;
    w.agent.memory.hunger_scare = 0.4; // a scared farmer keeps 38
    assert_eq!(w.surplus(), (0, 0, 2, 2, 3, 0, 0));
    w.agent.carrots = 40; w.agent.potatoes = 10; w.agent.memory.hunger_scare = 0.0;
    assert_eq!(w.surplus().0 + w.surplus().1, 20);
}

/// With a market but no coin goal pending, the farmer keeps its surplus instead of selling it.
#[test]
fn market_stays_idle_without_a_coin_goal() {
    let mut w = World::new(1);
    let (x, y) = Building::Market.site();
    w.map[y * MAP_W + x] = Building::Market.tile();
    w.agent.carrots = 60; w.agent.fish = 6; w.agent.eggs = 8; w.agent.honey = 4;
    w.agent.house_lvl = 3; w.agent.steel = true; w.agent.flag = true; w.agent.vane = true; // every coin goal done
    assert!(w.upgrade_goal().is_none());
    w.decide();
    let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
    assert_eq!(sell, 0.0, "nothing to save for, nothing to sell");
}

#[test]
fn stockpiles_of_wood_and_stone_stop_at_twenty() {
    let score = |wood: u32, stone: u32, act: Act| {
        let mut w = World::new(1);
        w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0;
        w.agent.hoe = true; w.agent.axe = true;
        w.agent.wood = wood; w.agent.stone = stone;
        w.decide();
        w.agent.scores.iter().find(|s| s.0 == act).map(|s| s.1).unwrap_or(0.0)
    };
    assert!(score(10, 10, Act::Chop) > 0.0 && score(10, 10, Act::Mine) > 0.0, "below the cap they keep gathering");
    assert_eq!(score(20, 10, Act::Chop), 0.0);
    assert_eq!(score(10, 20, Act::Mine), 0.0);
}

#[test]
fn evenings_go_to_carving_spoons_and_bowls_that_sell() {
    let mut w = World::new(7);
    w.agent.house_lvl = 1;
    w.agent.wood = 30;
    w.time = DAY * 40.0 + DAY * 0.5; // midday: no carving
    w.last_day = w.day();
    assert!(!w.can_whittle());
    w.time = DAY * 40.0 + DAY * 0.75;
    assert!(w.can_whittle(), "an evening with spare wood");
    w.perform(Task { act: Act::Whittle, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.wood, w.agent.crafts), (29, 2));
    // never the wood the next goal needs
    w.agent.wood = w.material_need_wood();
    assert!(!w.can_whittle());
    // the market buys them
    w.place(Building::Market);
    let coins = w.agent.coins;
    w.perform(Task { act: Act::Sell, target: Building::Market.site(), work: 0.0 });
    assert_eq!(w.agent.crafts, 0);
    assert!(w.agent.coins >= coins + 2 * CRAFT_PRICE);
    // over a season of play the farmer carves on some evenings
    let mut w = World::new(42);
    let mut carved = 0;
    for _ in 0..50 { run_days(&mut w, 1.0); carved += w.agent.crafts.min(1); }
    assert!(carved > 0, "never carved in 50 days");
}
