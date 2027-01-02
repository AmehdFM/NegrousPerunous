use negrous_perunous::game::{
    arena::Arena,
    catalog::GameCatalog,
    session::{PlayerCommand, TICKS_PER_SECOND},
};

#[test]
fn opening_countdown_allows_actions_and_death_ends_survival() {
    let mut catalog = GameCatalog::load().unwrap();
    catalog.waves[0].count = 1;
    catalog.enemies[0].health = 1;
    let mut arena = Arena::new(&catalog, 0);
    let idle = PlayerCommand::default();
    let starting = arena.magazine;
    assert_eq!(arena.weapon, "glock_17");
    assert_eq!(arena.remaining_break_ticks, 10 * TICKS_PER_SECOND);

    arena.tick(
        &catalog,
        PlayerCommand {
            fire: true,
            aim: [1.0, 0.0],
            ..idle
        },
    );
    assert_eq!(arena.magazine, starting - 1);
    arena.tick(
        &catalog,
        PlayerCommand {
            reload: true,
            ..idle
        },
    );
    assert!(arena.reload_ticks > 0);
    for _ in 0..arena.reload_ticks {
        arena.tick(&catalog, idle);
    }
    assert_eq!(arena.magazine, starting);
    arena.active();
    let cooldown = arena.abilities.cooldown_ms();
    assert!(cooldown > 0);
    while arena.remaining_break_ticks > 1 {
        arena.tick(&catalog, idle);
    }
    assert!(arena.abilities.cooldown_ms() < cooldown);
    assert!(arena.enemies.is_empty());
    arena.tick(&catalog, idle);
    assert_eq!(arena.enemies.len(), 1);
    for _ in 0..1000 {
        arena.tick(&catalog, idle);
    }
    assert_eq!(arena.outcome, Some(false));
    let position = arena.player;
    arena.tick(
        &catalog,
        PlayerCommand {
            movement: [1., 0.],
            fire: true,
            ..idle
        },
    );
    assert_eq!(arena.player, position);
    assert_eq!(arena.total_shots, 1);
}

#[test]
fn acid_warns_before_impact_and_can_be_evaded() {
    let mut catalog = GameCatalog::load().unwrap();
    catalog.enemies.retain(|e| e.id == "spitter");
    catalog.enemies[0].debut = 1;
    catalog.waves[0].count = 1;
    let mut idle = Arena::new(&catalog, 0);
    idle.remaining_break_ticks = 0;
    for _ in 0..90 {
        idle.tick(&catalog, PlayerCommand::default());
        if !idle.acid.is_empty() {
            break;
        }
    }
    assert!(idle.acid[0].airborne());
    idle.enemies[0].health = 0;
    let mut moving = idle.clone();
    for _ in 0..30 {
        idle.tick(&catalog, PlayerCommand::default());
        moving.tick(
            &catalog,
            PlayerCommand {
                movement: [1., 0.],
                ..Default::default()
            },
        );
    }
    assert_eq!(idle.wave, 2);
    assert!(idle.remaining_break_ticks > 0);
    assert!(idle.health < idle.max_health);
    assert_eq!(moving.health, moving.max_health);
}

#[test]
fn survival_continues_past_bosses_with_live_countdowns_and_mutation_offers() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    let idle = PlayerCommand::default();
    for number in 1_u32..=10 {
        assert_eq!(arena.wave, number);
        let seconds = if number == 1 { 10 } else { 20 };
        assert_eq!(arena.remaining_break_ticks, seconds * TICKS_PER_SECOND);
        for _ in 1..seconds * TICKS_PER_SECOND {
            arena.tick(&catalog, idle);
        }
        assert!(arena.enemies.is_empty());
        arena.tick(&catalog, idle);
        assert!(!arena.enemies.is_empty());
        if number == 4 {
            assert_eq!(arena.choices.len(), 3);
            arena.select_mutation(&catalog, 0);
            arena.select_mutation(&catalog, 1);
            assert_eq!(arena.perks.ids.len(), 1);
        }
        let before = arena.kills;
        for _ in 0..2000 {
            for enemy in &mut arena.enemies {
                enemy.health = 0;
            }
            arena.tick(&catalog, idle);
            if arena.wave != number {
                break;
            }
        }
        assert_eq!(arena.wave, number + 1);
        assert_eq!(
            arena.kills - before,
            u32::from(catalog.waves[number as usize - 1].count)
                + u32::from(number.is_multiple_of(5))
        );
        if number.is_multiple_of(3) {
            assert_eq!(arena.choices.len(), 3);
        }
        assert_eq!(arena.outcome, None);
    }
    let before = arena.player;
    arena.tick(
        &catalog,
        PlayerCommand {
            movement: [1., 0.],
            fire: true,
            ..idle
        },
    );
    assert_ne!(arena.player, before);
    assert_eq!(arena.total_shots, 1);
    for _ in 1..20 * TICKS_PER_SECOND {
        arena.tick(&catalog, idle);
    }
    assert_eq!(arena.wave, 11);
    assert!(!arena.enemies.is_empty());
}

#[test]
fn critical_kill_pays_once_and_recoil_recovers() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    arena.remaining_break_ticks = 0;
    arena.tick(&catalog, PlayerCommand::default());
    arena.enemies[0].position = [45., 0.];
    arena.enemies[0].health = 1;
    arena.perks.ids.extend(vec!["keen_eye".to_string(); 6]);
    let cash = arena.cash;
    arena.tick(
        &catalog,
        PlayerCommand {
            aim: [1., 0.],
            fire: true,
            ..Default::default()
        },
    );
    assert_eq!(arena.cash, cash + 70);
    assert!(arena.impacts[0].critical);
    assert_eq!(arena.impacts[0].damage, 1);
    assert!(arena.recoil > 0.);
    for _ in 0..TICKS_PER_SECOND {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.impacts.is_empty());
    assert_eq!(arena.recoil, 0.);
    assert_eq!(arena.cash, cash + 70);
}
