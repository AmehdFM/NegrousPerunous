use negrous_perunous::game::catalog::GameCatalog;

#[test]
fn initial_catalog_is_complete_and_rejects_broken_references() {
    let mut catalog = GameCatalog::load().unwrap();
    assert_eq!(catalog.characters.len(), 6);
    assert_eq!(catalog.abilities.len(), 18);
    assert_eq!(catalog.weapons.len(), 23);
    assert_eq!(catalog.items.len(), 8);
    assert_eq!(catalog.enemies.len(), 8);
    assert_eq!(catalog.bosses.len(), 2);
    assert_eq!(catalog.waves.len(), 10);
    assert_eq!(catalog.powerups.len(), 10);
    assert_eq!(catalog.upgrades.len(), 12);
    assert_eq!(catalog.mutations.len(), 20);
    assert_eq!(
        catalog.constructions.len() + catalog.interactables.len(),
        15
    );
    assert_eq!(catalog.maps.len(), 1);
    assert_eq!(catalog.modes.len(), 1);
    assert!(
        catalog
            .sections()
            .iter()
            .all(|(_, entries)| !entries.is_empty())
    );
    catalog.waves[4].boss = Some("missing".into());
    assert!(catalog.validate().is_err());
}
