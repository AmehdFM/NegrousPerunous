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

#[test]
fn sector_entries_are_safe_and_exploration_only_rewards_once() {
    use negrous_perunous::game::world::{DOOR_OFFSETS, SECTORS, door, fits, sector_index};
    let catalog = GameCatalog::load().unwrap();
    let mut arena = Arena::new(&catalog, 0);
    use negrous_perunous::game::economy::{BOXES, FIXED_STATIONS};
    for position in BOXES
        .into_iter()
        .chain(FIXED_STATIONS.into_iter().map(|(_, p)| p))
    {
        assert!(fits(position, 10.), "{position:?}");
    }
    let cash = arena.cash;
    let scrap = arena.defenses.scrap;
    for (index, center) in SECTORS.into_iter().enumerate() {
        assert_eq!(sector_index(center), index);
        for offset in 0..DOOR_OFFSETS.len() {
            let position = door(index, offset);
            assert!(fits(position, 19.), "sector {index} at {position:?}");
            assert_eq!(sector_index(position), index);
        }
        arena.player = door(index, 0);
        arena.tick(&catalog, PlayerCommand::default());
        let mut active = arena.clone();
        active.remaining_break_ticks = 0;
        active.tick(&catalog, PlayerCommand::default());
        assert!(!active.enemies.is_empty());
        for enemy in active.enemies {
            let [x, y] = enemy.position;
            assert!((x - active.player[0]).hypot(y - active.player[1]) > 140.);
            assert_eq!(sector_index(enemy.position), index);
        }
        arena.player = center;
        arena.tick(&catalog, PlayerCommand::default());
    }
    assert!(arena.explored.into_iter().all(|visited| visited));
    assert_eq!(arena.cash, cash + 8 * 250);
    assert_eq!(arena.defenses.scrap, scrap + 8 * 10);
}

#[test]
fn horde_can_pursue_across_sector_boundaries() {
    use negrous_perunous::game::world::SECTORS;
    let mut field = FlowField::default();
    for start in SECTORS {
        let target = [-start[0], -start[1]];
        field.refresh(target);
        let mut position = start;
        for _ in 0..1200 {
            let next = field.waypoint(position, target, 19.);
            let [dx, dy] = [next[0] - position[0], next[1] - position[1]];
            let scale = 3. / dx.hypot(dy).max(3.);
            position = [position[0] + dx * scale, position[1] + dy * scale];
            resolve(&mut position, 19.);
            if position == target {
                break;
            }
        }
        assert!(
            (position[0] - target[0]).hypot(position[1] - target[1]) < 4.,
            "{start:?} → {target:?} stuck {position:?}"
        );
    }
}
