use negrous_perunous::game::{catalog::GameCatalog, economy::*, models::Inventory};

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
    assert_eq!(
        buy_weapon(&catalog, &mut wallet, &mut bag, "m4a1"),
        Err(TradeError::InsufficientFunds)
    );
    assert_eq!(
        buy_weapon(&catalog, &mut wallet, &mut bag, "m79"),
        Err(TradeError::Unavailable)
    );
    assert_eq!(wallet.cash, 2500);
    assert!(bag.firearms.is_empty());
    buy_weapon(&catalog, &mut wallet, &mut bag, "ak_47").unwrap();
    wallet.credit(2500).unwrap();
    assert_eq!(
        buy_weapon(&catalog, &mut wallet, &mut bag, "ak_47"),
        Err(TradeError::Duplicate)
    );
    assert_eq!(wallet.cash, 2500);
    assert_eq!(bag.firearms.len(), 1);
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
