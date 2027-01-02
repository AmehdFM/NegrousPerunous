use negrous_perunous::game::{
    arena::Arena,
    catalog::GameCatalog,
    economy::equip_base,
    gear::Item,
    models::ProjectileDefinition,
    session::{PlayerCommand, TICKS_PER_SECOND},
    world,
};

#[test]
fn frag_preview_matches_bounce_and_timed_detonation() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    arena.player = [140., 0.];
    arena.aim = [0., 1.];
    let path = arena.frag_path();
    assert!(path.windows(2).any(|points| points[1][1] < points[0][1]));
    assert!(
        path.iter()
            .all(|point| point[1] < 88. && world::fits(*point, 1.))
    );
    arena.use_item(Item::Frag).unwrap();
    for _ in 1..TICKS_PER_SECOND * 3 / 2 {
        arena.tick(&catalog, PlayerCommand::default());
        assert!(arena.ordnance.blasts.is_empty());
    }
    arena.tick(&catalog, PlayerCommand::default());
    assert!(arena.ordnance.rounds.is_empty());
    assert_eq!(arena.ordnance.blasts.len(), 1);
    assert_eq!(arena.ordnance.blasts[0].position, *path.last().unwrap());
}

#[test]
fn swept_shell_stops_at_first_surface_and_blast_respects_cover() {
    let mut catalog = GameCatalog::load().unwrap();
    let launcher = catalog.weapons.iter_mut().find(|g| g.id == "m79").unwrap();
    launcher.spread_degrees = 0.;
    launcher.projectile = ProjectileDefinition::Grenade {
        speed: 6000.,
        radius: 90.,
    };
    let item = equip_base(launcher);
    let mut arena = Arena::new(&catalog, 0);
    arena.loadout[0] = item;
    arena.refill(&catalog);
    arena.remaining_break_ticks = 0;
    arena.tick(&catalog, PlayerCommand::default());
    arena.player = [140., 0.];
    arena.enemies.truncate(3);
    for (enemy, position) in arena
        .enemies
        .iter_mut()
        .zip([[165., 62.], [200., 58.], [140., 120.]])
    {
        enemy.position = position;
        enemy.health = 4000;
    }
    let mut direct = arena.clone();
    direct.enemies[0].position = [140., 45.];
    for state in [&mut arena, &mut direct] {
        state.tick(
            &catalog,
            PlayerCommand {
                aim: [0., 1.],
                fire: true,
                ..Default::default()
            },
        );
        if state.ordnance.blasts.is_empty() {
            state.tick(&catalog, PlayerCommand::default());
        }
        assert_eq!(state.ordnance.blasts.len(), 1);
    }
    assert!((83.0..88.0).contains(&arena.ordnance.blasts[0].position[1]));
    assert!(direct.ordnance.blasts[0].position[1] < 45.);
    arena
        .enemies
        .sort_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    let [covered, near, far] = arena.enemies.as_slice() else {
        panic!("expected three surviving targets")
    };
    assert!(near.health < far.health);
    assert!(far.health < 4000);
    assert_eq!(covered.health, 4000);
    assert!(near.position[0] > 165.);
}

#[test]
fn quick_items_only_spend_when_they_help() {
    let catalog = GameCatalog::load().unwrap();
    let mut a = Arena::new(&catalog, 0);
    assert!(a.use_item(Item::Medkit).is_err());
    assert_eq!(a.gear.medkits, 1);
    a.health -= 5;
    a.use_item(Item::Medkit).unwrap();
    assert_eq!(a.health, a.max_health);
    assert_eq!(a.gear.medkits, 0);
    a.use_item(Item::Plate).unwrap();
    assert!(a.use_item(Item::Plate).is_err());
    assert_eq!(a.armor, 40);
}
