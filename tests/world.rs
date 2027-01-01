use negrous_perunous::game::{
    arena::Arena,
    catalog::GameCatalog,
    construction::Defenses,
    session::PlayerCommand,
    world::{FlowField, clear, resolve},
};

#[test]
fn industrial_walls_block_shots_and_construction_but_allow_routes() {
    let start = [-150., -154.];
    let target = [0., 0.];
    assert!(!clear(start, target));
    assert!(clear([-399., 75.], target));
    let catalog = GameCatalog::load().unwrap();
    let mut defenses = Defenses::default();
    assert!(
        defenses
            .place(&catalog.constructions[0], [-150., -95.], target)
            .is_err()
    );
    let mut field = FlowField::default();
    field.refresh(target);
    let mut position = start;
    for _ in 0..300 {
        let next = field.waypoint(position, target, 19.);
        let [dx, dy] = [next[0] - position[0], next[1] - position[1]];
        let scale = 2.0 / dx.hypot(dy).max(2.0);
        let old = position;
        position = [position[0] + dx * scale, position[1] + dy * scale];
        resolve(&mut position, 19.);
        assert!(clear(old, position));
    }
    assert!(position[0].hypot(position[1]) < 2.);
    let mut arena = Arena::new(&catalog, 0);
    arena.remaining_break_ticks = 0;
    arena.tick(&catalog, PlayerCommand::default());
    arena.enemies.truncate(1);
    arena.enemies[0].position = start;
    let before = arena.enemies[0].health;
    arena.tick(
        &catalog,
        PlayerCommand {
            aim: start,
            fire: true,
            ..Default::default()
        },
    );
    assert_eq!(arena.enemies[0].health, before);
}
