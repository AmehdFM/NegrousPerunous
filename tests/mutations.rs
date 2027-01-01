use negrous_perunous::game::{catalog::GameCatalog, mutations::Perks};

#[test]
fn mutation_offers_are_distinct_and_repeatable_across_catalog_order() {
    let mut catalog = GameCatalog::load().unwrap();
    let perks = Perks::default();
    let offered = perks.choices(&catalog, 47);
    assert_eq!(offered.len(), 3);
    for (i, id) in offered.iter().enumerate() {
        assert!(catalog.mutations.iter().any(|m| m.effect.id == *id));
        assert!(!offered[..i].contains(id));
    }
    catalog.mutations.reverse();
    assert_eq!(offered, perks.choices(&catalog, 47));
}

#[test]
fn tradeoffs_stack_and_second_chance_is_consumed_once() {
    let catalog = GameCatalog::load().unwrap();
    let weapon = |id: &str| catalog.weapons.iter().find(|w| w.id == id).unwrap();
    let mut perks = Perks {
        ids: [
            "shielding",
            "shielding",
            "tank",
            "glass_cannon",
            "gunslinger",
            "second_chance",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    };
    assert_eq!(perks.max_health(100), 140);
    assert_eq!(perks.speed(100.0), 80.0);
    assert_eq!(perks.armor(30), 90);
    assert_eq!(perks.damage(80, weapon("glock_17"), false, false), 240);
    assert_eq!(perks.damage(80, weapon("ak_47"), false, false), 90);
    assert!(perks.consume_second_chance());
    assert!(!perks.consume_second_chance());
    assert_eq!(perks.stacks("shielding"), 2);
}
