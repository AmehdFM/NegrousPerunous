use negrous_perunous::game::{
    arena::Arena, catalog::GameCatalog, construction::Defenses, session::PlayerCommand,
};

#[test]
fn construction_checks_footprints_and_power_before_spending_or_firing() {
    let catalog = GameCatalog::load().unwrap();
    let turret = catalog
        .constructions
        .iter()
        .find(|kind| kind.id == "turret")
        .unwrap();
    let engineer = catalog
        .characters
        .iter()
        .position(|c| c.id == "engineer")
        .unwrap();
    let mut builder = Arena::new(&catalog, engineer);
    builder.defenses.structures[0].health = 0;
    let before = builder.defenses.scrap;
    builder.repair_generator().unwrap();
    assert_eq!(before - builder.defenses.scrap, 8);
    let mut defenses = Defenses::default();
    let player = [0., 0.];
    let initial = defenses.scrap;
    for position in [
        [0., 90.],
        [399., 75.],
        [1260., 160.],
        [441., 75.],
        [0., 0.],
        [f32::NAN, 0.],
    ] {
        assert!(defenses.place(turret, position, player).is_err());
    }
    assert_eq!(defenses.scrap, initial);
    defenses.place(turret, [75., 0.], player).unwrap();
    assert!(defenses.place(turret, [76., 0.], player).is_err());
    assert!(defenses.place(turret, [175., 0.], player).is_err());
    assert_eq!(defenses.scrap, initial - turret.scrap_cost);
    let mut arena = Arena::new(&catalog, 0);
    arena.remaining_break_ticks = 0;
    arena.tick(&catalog, PlayerCommand::default());
    arena.enemies[0].position = [-14., 0.];
    let hp = arena.health;
    let scrap = arena.defenses.scrap;
    assert!(arena.build(turret, [-30., 0.]).is_err());
    arena.build(turret, [44., 0.]).unwrap();
    assert!(arena.build(turret, [44., 0.]).is_err());
    assert_eq!(arena.defenses.scrap, scrap - turret.scrap_cost);
    arena.tick(&catalog, PlayerCommand::default());
    assert!(arena.health < hp);
    let enemy = &mut arena.enemies[0];
    let health = enemy.health;
    enemy.position = [75., 0.];
    defenses.structures[0].health = 0;
    defenses.tick(std::slice::from_mut(enemy));
    assert_eq!(enemy.health, health);
    assert_ne!(enemy.position, [75., 0.]);
    assert!(!defenses.powered());
    defenses.repair_generator().unwrap();
    assert!(defenses.powered());
    assert!(defenses.repair_generator().is_err());
    for _ in 0..6 {
        defenses.tick(std::slice::from_mut(enemy));
    }
    assert!(enemy.health < health);
    defenses.repair_all();
    assert!(defenses.structures.iter().all(|s| s.health == s.max_health));
}

#[test]
fn servicing_is_local_and_transactional_and_power_stops_at_sector_edges() {
    use negrous_perunous::game::construction::Service;
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    let position = [44., 0.];
    let screen = &catalog.constructions[0];
    arena.defenses.rotate_plan();
    arena.check_build(screen, position).unwrap();
    assert_eq!(arena.defenses.scrap, 60);
    arena.build(screen, position).unwrap();
    assert_eq!(arena.defenses.structures[1].direction(), [0., -1.]);
    arena.service(position, Service::Upgrade).unwrap();
    assert_eq!(arena.defenses.structures[1].level, 2);
    arena.service(position, Service::Dismantle).unwrap();
    let balance = 60 - (screen.scrap_cost + 12).div_ceil(2);
    assert_eq!(arena.defenses.scrap, balance);
    assert!(arena.service(position, Service::Dismantle).is_err());
    assert_eq!(arena.defenses.scrap, balance);
    assert!(!arena.defenses.powered_at([840., 0.]));
    arena.defenses.structures[0].fuel = 1;
    for _ in 0..negrous_perunous::game::session::TICKS_PER_SECOND {
        arena.defenses.tick(&mut []);
    }
    assert!(!arena.defenses.powered());
    assert!(arena.service([0., 90.], Service::Refuel).is_err());
    arena.player = [0., 40.];
    arena.service([0., 90.], Service::Refuel).unwrap();
    assert!(arena.defenses.powered());
    assert_eq!(arena.defenses.scrap, balance - 6);
}
