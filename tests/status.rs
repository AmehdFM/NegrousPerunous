use negrous_perunous::game::{
    session::TICKS_PER_SECOND,
    status::{Effect, Source, Statuses},
};

#[test]
fn refreshing_damage_preserves_cadence_and_expires_after_the_last_pulse() {
    let mut effects = Statuses::default();
    effects.apply(Effect::Poison, Source::Acid, TICKS_PER_SECOND);
    for _ in 1..TICKS_PER_SECOND {
        assert!(effects.tick().next().is_none());
    }
    for _ in 0..8 {
        effects.apply(Effect::Poison, Source::Skill, TICKS_PER_SECOND + 1);
    }
    assert_eq!(
        effects.iter().next(),
        Some((Effect::Poison, TICKS_PER_SECOND + 1, 3))
    );
    assert_eq!(effects.tick().collect::<Vec<_>>(), [(Source::Skill, 12)]);
    for _ in 1..TICKS_PER_SECOND {
        assert!(effects.tick().next().is_none());
    }
    assert_eq!(effects.tick().collect::<Vec<_>>(), [(Source::Skill, 12)]);
    assert!(!effects.active(Effect::Poison));
}

#[test]
fn freezing_extinguishes_fire_and_amplifies_shock_until_thaw() {
    let mut effects = Statuses::default();
    effects.apply(Effect::Burn, Source::Blast, TICKS_PER_SECOND * 3);
    effects.apply(Effect::Freeze, Source::Pickup, TICKS_PER_SECOND);
    effects.apply(Effect::Shock, Source::Trap, TICKS_PER_SECOND * 2);
    assert!(!effects.active(Effect::Burn));
    assert!(effects.disabled());
    assert_eq!(effects.speed(), 0.);
    let damage: Vec<_> = (0..TICKS_PER_SECOND * 2)
        .flat_map(|_| effects.tick())
        .collect();
    assert_eq!(damage, [(Source::Trap, 6), (Source::Trap, 3)]);
    assert_eq!(effects.speed(), 1.);
    effects.apply(Effect::Stun, Source::Skill, 15);
    effects.clear();
    assert!(!effects.disabled());
    assert!(effects.iter().next().is_none());
}

#[test]
fn periodic_damage_respects_armor_revival_and_invulnerability() {
    use negrous_perunous::game::{arena::Arena, catalog::GameCatalog, session::PlayerCommand};
    let catalog = GameCatalog::load().unwrap();
    let mut a = Arena::new(&catalog, 0);
    a.armor = 3;
    a.health = 3;
    a.perks.ids.push("second_chance".into());
    a.statuses
        .apply(Effect::Poison, Source::Acid, 3 * TICKS_PER_SECOND);
    let pulse = |arena: &mut Arena| {
        for _ in 0..TICKS_PER_SECOND {
            arena.tick(&catalog, PlayerCommand::default());
        }
    };
    pulse(&mut a);
    assert_eq!(
        (a.health, a.armor, a.last_damage),
        (2, 0, Some(Source::Acid))
    );
    pulse(&mut a);
    assert_eq!(a.health, a.max_health.div_ceil(2));
    assert!(a.statuses.iter().next().is_none());
    assert!(!a.perks.has("second_chance"));
    a.statuses
        .apply(Effect::Burn, Source::Blast, TICKS_PER_SECOND);
    pulse(&mut a);
    assert_eq!(a.health, a.max_health.div_ceil(2));
    assert_eq!(a.last_damage, Some(Source::Acid));
}
