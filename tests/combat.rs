use negrous_perunous::game::{arena::Arena, catalog::GameCatalog, session::PlayerCommand};

#[test]
fn weapon_reloads_and_terminal_outcomes_stop_the_simulation() {
    let mut catalog = GameCatalog::load().unwrap();
    catalog.waves.truncate(1);
    catalog.waves[0].count = 1;
    catalog.enemies[0].health = 1;
    let mut arena = Arena::new(&catalog, 0);
    let idle = PlayerCommand::default();
    let starting = arena.magazine;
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
    arena.tick(
        &catalog,
        PlayerCommand {
            fire: true,
            aim: arena.enemies[0].position,
            ..idle
        },
    );
    assert_eq!(arena.outcome, Some(true));
    assert_eq!(arena.kills, 1);
    let mut idle_player = Arena::new(&catalog, 0);
    for _ in 0..800 {
        idle_player.tick(&catalog, idle);
        arena.tick(&catalog, idle);
    }
    assert_eq!(idle_player.outcome, Some(false));
    assert_eq!(arena.outcome, Some(true));
    assert_eq!(arena.kills, 1);
}

#[test]
fn acid_warns_before_impact_and_can_be_evaded() {
    let mut catalog = GameCatalog::load().unwrap();
    catalog.enemies.retain(|e| e.id == "spitter");
    catalog.enemies[0].debut = 1;
    catalog.waves[0].count = 1;
    let mut idle = Arena::new(&catalog, 0);
    for _ in 0..90 {
        idle.tick(&catalog, PlayerCommand::default());
        if !idle.acid.is_empty() {
            break;
        }
    }
    assert!(idle.acid[0].airborne());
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
    assert!(idle.health < idle.max_health);
    assert_eq!(moving.health, moving.max_health);
}

#[test]
fn purchases_and_mutations_only_apply_during_their_intermission() {
    let mut catalog = GameCatalog::load().unwrap();
    for wave in &mut catalog.waves {
        wave.count = 1;
    }
    let mut arena = Arena::new(&catalog, 0);
    arena.prepare();
    let index = catalog.weapons.iter().position(|w| w.id == "mp5").unwrap();
    arena.cash = 1199;
    assert!(arena.trade(&catalog, 0, index).is_err());
    assert_eq!((arena.cash, arena.loadout.len()), (1199, 1));
    arena.cash = 1200;
    arena.trade(&catalog, 0, index).unwrap();
    assert_eq!(arena.cash, 0);
    assert_eq!(arena.weapon, "mp5");
    for wave in 1..=3 {
        arena.resume();
        assert!(arena.trade(&catalog, 0, index).is_err());
        arena.tick(&catalog, PlayerCommand::default());
        assert_eq!(arena.wave, wave);
        arena.enemies[0].health = 0;
        arena.tick(&catalog, PlayerCommand::default());
        assert_eq!(arena.wave, wave + 1);
        assert_eq!(arena.weapon, "mp5");
    }
    assert_eq!(arena.choices.len(), 3);
    arena.resume();
    assert!(arena.remaining_break_ticks > 0);
    arena.select_mutation(&catalog, 1);
    arena.select_mutation(&catalog, 0);
    assert_eq!(arena.perks.ids.len(), 1);
    arena.resume();
    assert_eq!(arena.remaining_break_ticks, 0);
}

#[test]
fn ten_rounds_end_on_the_final_boss_and_never_start_an_eleventh() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    for number in 1..=10 {
        assert_eq!(arena.wave, number);
        if !arena.choices.is_empty() {
            arena.select_mutation(&catalog, 0);
        }
        arena.resume();
        let before = arena.kills;
        for _ in 0..2000 {
            arena.tick(&catalog, PlayerCommand::default());
            if arena.outcome.is_some() || arena.wave != number {
                break;
            }
            for enemy in &mut arena.enemies {
                enemy.health = 0;
            }
        }
        if number < 10 {
            assert_eq!(
                arena.kills - before,
                u32::from(catalog.waves[usize::from(number - 1)].count) + u32::from(number == 5)
            );
            assert_eq!(arena.choices.len(), if number % 3 == 0 { 3 } else { 0 });
        }
    }
    assert_eq!(arena.wave, 10);
    assert_eq!(arena.outcome, Some(true));
}
