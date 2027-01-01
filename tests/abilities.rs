use negrous_perunous::game::{
    abilities::{AbilityKit, SkillAction},
    catalog::GameCatalog,
    models::{Armor, CharacterState, Health, Inventory},
};

#[test]
fn all_loadouts_enforce_cooldowns_and_charge() {
    let catalog = GameCatalog::load().unwrap();
    for character in &catalog.characters {
        let mut kit = AbilityKit::new(&catalog, &character.id).unwrap();
        let active = kit.active().unwrap();
        assert!(kit.active().is_none());
        assert!(kit.ultimate().is_none());
        kit.add_charge(99);
        assert!(kit.ultimate().is_none());
        kit.add_charge(u8::MAX);
        let ultimate = kit.ultimate().unwrap();
        assert_eq!(kit.charge(), 0);
        assert!(kit.ultimate().is_none());
        assert_eq!(kit.running(ultimate), ultimate.duration_ms() > 0);
        kit.tick(kit.cooldown_ms() - 1);
        assert!(kit.active().is_none());
        kit.tick(1);
        assert!(!kit.running(ultimate));
        assert_eq!(kit.active(), Some(active));
    }
}

#[test]
fn healing_and_revival_obey_range_and_downed_state() {
    let mut medic = AbilityKit::new(&GameCatalog::load().unwrap(), "medic").unwrap();
    assert_eq!(medic.tick(999), 0);
    assert_eq!(medic.tick(1), 1);
    let mut ally = CharacterState {
        character_id: "hunter".into(),
        health: Health {
            current: 0,
            maximum: 90,
        },
        armor: Armor(0),
        inventory: Inventory::default(),
        downed_ms: Some(5000),
    };
    assert!(!SkillAction::AreaHeal.affect_ally(&mut ally, 20.0));
    assert!(!SkillAction::MassRevive.affect_ally(&mut ally, 200.0));
    assert_eq!(ally.health.current, 0);
    assert!(SkillAction::MassRevive.affect_ally(&mut ally, 20.0));
    assert_eq!(ally.health.current, 45);
    assert!(ally.downed_ms.is_none());
    assert!(SkillAction::AreaHeal.affect_ally(&mut ally, 20.0));
    assert_eq!(ally.health.current, 85);
}
