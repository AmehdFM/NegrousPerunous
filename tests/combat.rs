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
