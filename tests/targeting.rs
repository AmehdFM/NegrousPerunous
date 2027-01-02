use negrous_perunous::game::{
    arena::Arena,
    catalog::GameCatalog,
    session::{PlayerCommand, TICKS_PER_SECOND},
};

fn encounter() -> (GameCatalog, Arena) {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    arena.remaining_break_ticks = 0;
    arena.tick(&catalog, PlayerCommand::default());
    arena.enemies.truncate(1);
    arena.enemies[0].id = "walker".into();
    arena.player = [-200., 0.];
    (catalog, arena)
}

#[test]
fn siege_requires_a_clear_route_and_releases_destroyed_defenses() {
    let (catalog, mut arena) = encounter();
    arena.enemies[0].id = "colossus".into();
    arena.enemies[0].position = [160., 50.];
    arena.defenses.structures[0].position = [160., 140.];
    arena.tick(&catalog, PlayerCommand::default());
    assert!(!arena.enemies[0].targeting_structure);
    arena.enemies[0].position = [0., 58.];
    arena.defenses.structures[0].position = [0., 90.];
    let health = arena.defenses.structures[0].health;
    for _ in 0..TICKS_PER_SECOND {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.enemies.iter().any(|e| e.targeting_structure));
    assert!(arena.defenses.structures[0].health < health);
    arena.enemies.retain(|e| e.id == "colossus");
    arena.defenses.structures[0].health = 0;
    arena.tick(&catalog, PlayerCommand::default());
    assert!(!arena.enemies[0].targeting_structure);
    assert!(arena.enemies[0].position[0] < 0.);
}

#[test]
fn gunfire_diverts_the_horde_until_contact_or_expiry() {
    let (catalog, mut arena) = encounter();
    arena.defenses.structures.clear();
    arena.enemies[0].position = [30., 0.];
    let mut leader = arena.enemies[0].clone();
    leader.id = "armored".into();
    leader.position = [75., 55.];
    arena.enemies.push(leader);
    arena.noise.emit([150., 0.], 400.);
    arena.tick(&catalog, PlayerCommand::default());
    assert!(arena.enemies[0].investigating);
    assert!(arena.enemies[0].supported);
    assert!(arena.enemies[0].position[0] > 30.);
    arena.enemies.truncate(1);
    arena.player = [0., 0.];
    arena.tick(&catalog, PlayerCommand::default());
    assert!(!arena.enemies[0].investigating);
    assert!(!arena.enemies[0].supported);
    arena.player = [-200., 0.];
    for _ in 0..2 * TICKS_PER_SECOND {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.enemies.iter().all(|enemy| !enemy.investigating));
}
