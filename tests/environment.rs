use negrous_perunous::game::{
    arena::{Arena, environment::Environment},
    catalog::GameCatalog,
    session::PlayerCommand,
    world,
};

#[test]
fn depot_unlocks_once_and_preserves_spawn_access() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    for sector in 0..world::SECTORS.len() {
        for i in 0..world::DOOR_OFFSETS.len() {
            assert!(!arena.environment.blocked(world::door(sector, i), 19.));
        }
    }
    let inside = [314., 471.];
    arena.player = [235., 471.];
    let price = arena.environment.door_price(arena.player).unwrap();
    arena.cash = price - 1;
    arena.open_door();
    assert_eq!(arena.cash, price - 1);
    assert!(!arena.environment.clear(arena.player, inside));
    arena.cash = 2 * price;
    arena.open_door();
    arena.open_door();
    assert_eq!(arena.cash, price);
    assert!(arena.environment.clear(arena.player, inside));
    arena.tick(&catalog, PlayerCommand::default());
    let scrap = arena.defenses.scrap;
    arena.player = inside;
    arena.tick(&catalog, PlayerCommand::default());
    arena.tick(&catalog, PlayerCommand::default());
    assert_eq!(arena.defenses.scrap, scrap + 45);
}

#[test]
fn chain_detonation_removes_cover_once_and_round_trips() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    let from = [-200., -50.];
    let towards = [-1., 0.];
    let distance = arena.environment.ray_distance(from, towards, 180., 0.);
    assert!((distance - 61.).abs() < 0.01);
    arena.environment.strike(from, towards, distance, 100);
    arena.tick(&catalog, PlayerCommand::default());
    assert_eq!(arena.ordnance.blasts.len(), 2);
    arena.tick(&catalog, PlayerCommand::default());
    assert_eq!(arena.ordnance.blasts.len(), 2);
    let snapshot = ron::to_string(&arena.environment).unwrap();
    let restored: Environment = ron::from_str(&snapshot).unwrap();
    assert!(restored.clear(from, [-322., -68.]));
}

#[test]
fn dodge_stops_at_locked_door_and_stamina_recovers() {
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    arena.player = [235., 471.];
    arena.dodge([1., 0.]);
    arena.dodge([1., 0.]);
    assert_eq!(arena.stamina.remaining, 80);
    for _ in 0..6 {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.player[0] <= 251.01);
    assert!(!arena.environment.clear(arena.player, [314., 471.]));
    for _ in 0..75 {
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert_eq!(arena.stamina.remaining, 120);
}
