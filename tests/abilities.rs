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

#[test]
fn engineer_summons_follow_their_own_lifetimes_and_medic_cleanses() {
    use negrous_perunous::game::{
        arena::Arena,
        session::{PlayerCommand, TICKS_PER_SECOND},
        status::{Effect, Source},
    };
    let catalog = GameCatalog::load().unwrap();
    let character = |id: &str| {
        catalog
            .characters
            .iter()
            .position(|profile| profile.id == id)
            .unwrap()
    };
    let mut arena = Arena::new(&catalog, character("engineer"));
    arena.remaining_break_ticks = 25 * TICKS_PER_SECOND;
    arena.active();
    arena.abilities.add_charge(100);
    arena.ultimate();
    assert_eq!(arena.summons.len(), 2);
    assert!(
        arena
            .summons
            .iter()
            .all(|unit| unit.owner == arena.player_id)
    );
    arena.player = [42., 0.];
    for _ in 0..12 * TICKS_PER_SECOND - 1 {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert_eq!(arena.summons[0].position, [0., 0.]);
    assert_eq!(arena.summons[1].position, arena.player);
    arena.tick(&catalog, PlayerCommand::default());
    assert_eq!(arena.summons.len(), 1);
    assert_eq!(arena.summons[0].action, SkillAction::CombatDrone);
    for _ in 0..8 * TICKS_PER_SECOND {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.summons.is_empty());
    let mut medic = Arena::new(&catalog, character("medic"));
    medic
        .statuses
        .apply(Effect::Poison, Source::Acid, 3 * TICKS_PER_SECOND);
    medic.health -= 60;
    medic.active();
    assert_eq!(medic.health, medic.max_health - 10);
    assert!(!medic.statuses.active(Effect::Poison));
}
