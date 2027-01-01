use negrous_perunous::game::{
    arena::Arena, catalog::GameCatalog, economy::*, models::Inventory, session::TICKS_PER_SECOND,
};

#[test]
fn transfers_and_purchases_are_atomic() {
    let catalog = GameCatalog::load().unwrap();
    let mut wallet = Wallet { cash: 2500 };
    let mut other = Wallet { cash: u32::MAX };
    let mut bag = Inventory::default();
    assert_eq!(
        wallet.transfer_to(&mut other, 100),
        Err(TradeError::Overflow)
    );
    buy_upgrade(&catalog, &mut wallet, &mut bag, "steel_heart").unwrap();
    assert_eq!(wallet.cash, 0);
    assert_eq!(
        buy_upgrade(&catalog, &mut wallet, &mut bag, "steel_heart"),
        Err(TradeError::Duplicate)
    );
}

#[test]
fn rarity_bands_match_catalog_and_sale_is_charged_once() {
    let catalog = GameCatalog::load().unwrap();
    for rarity in &catalog.rarities {
        let count = (0..1000)
            .filter(|&number| rarity_at(&catalog.rarities, number).unwrap().id == rarity.id)
            .count();
        assert_eq!(count, usize::from(rarity.weight));
    }
    let mut wallet = Wallet { cash: 10 };
    assert!(spin(&catalog, &mut wallet, false, &mut rand::rng()).is_err());
    let item = spin(&catalog, &mut wallet, true, &mut rand::rng()).unwrap();
    assert_eq!(wallet.cash, 0);
    let rarity = catalog
        .rarities
        .iter()
        .find(|r| r.id == item.rarity_id)
        .unwrap();
    assert_eq!(
        item.modifiers.len(),
        usize::from(rarity.modifiers) + usize::from(rarity.exclusive)
    );
}

#[test]
fn last_spin_rotates_only_when_the_offer_is_resolved() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    let first = arena.stations.active;
    arena.player = BOXES[first];
    arena.cash = ROULETTE_COST * 2;
    arena.stations.remaining = 1;
    arena.interact(&catalog, StationAction::Spin).unwrap();
    assert!(arena.interact(&catalog, StationAction::Spin).is_err());
    assert_eq!(arena.cash, ROULETTE_COST);
    assert!(arena.interact(&catalog, StationAction::Accept).is_err());
    for _ in 0..3 * TICKS_PER_SECOND {
        arena.stations.tick();
    }
    assert_eq!(arena.weapon, "glock_17");
    assert_eq!(arena.stations.active, first);
    let weapon = arena.stations.offer.as_ref().unwrap().weapon_id.clone();
    let mut expired = arena.clone();
    for _ in 0..10 * TICKS_PER_SECOND {
        expired.stations.tick();
    }
    assert!(expired.stations.offer.is_none());
    assert_ne!(expired.stations.active, first);
    assert_eq!(expired.weapon, "glock_17");
    arena.interact(&catalog, StationAction::Accept).unwrap();
    assert_eq!(arena.weapon, weapon);
    assert_ne!(arena.stations.active, first);
    assert_eq!(arena.cash, ROULETTE_COST);
}

#[test]
fn stations_require_proximity_and_never_sell_full_reserves_or_a_fourth_level() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    arena.cash = 100000;
    arena.loadout[0].reserve = 0;
    assert!(arena.interact(&catalog, StationAction::Ammo).is_err());
    let position = |station| {
        FIXED_STATIONS
            .into_iter()
            .find(|(kind, _)| *kind == station)
            .unwrap()
            .1
    };
    arena.player = position(Station::Ammo);
    arena.interact(&catalog, StationAction::Ammo).unwrap();
    assert!(arena.interact(&catalog, StationAction::Ammo).is_err());
    assert_eq!(arena.cash, 100000 - AMMO_COST);
    arena.player = position(Station::Armor);
    arena.interact(&catalog, StationAction::Armor).unwrap();
    assert!(arena.interact(&catalog, StationAction::Armor).is_err());
    arena.player = position(Station::Weapons);
    for level in 1..=3 {
        arena.interact(&catalog, StationAction::Upgrade).unwrap();
        assert_eq!(arena.loadout[0].level, level);
    }
    assert!(arena.interact(&catalog, StationAction::Upgrade).is_err());
    assert_eq!(
        arena.cash,
        100000 - AMMO_COST - ARMOR_COST - UPGRADE_COSTS.iter().sum::<u32>()
    );
}
