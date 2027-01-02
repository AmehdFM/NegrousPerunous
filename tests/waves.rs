use negrous_perunous::game::{
    catalog::GameCatalog,
    models::Difficulty,
    waves::{ACTIVE_LIMIT, WaveScheduler},
};

#[test]
fn late_hordes_scale_and_refill_in_batches_without_backlog() {
    let catalog = GameCatalog::load().unwrap();
    let wave = |number| WaveScheduler::new(number, &catalog, Difficulty::default(), 1).unwrap();
    let first = wave(1).advance(0, 0).remove(0);
    let mut late = wave(9);
    assert!(late.advance(60_000, ACTIVE_LIMIT).is_empty());
    let group = late.advance(0, ACTIVE_LIMIT - 2);
    assert_eq!(group.len(), 2);
    assert_eq!(group[0].id, first.id);
    assert!(group[0].health > first.health && group[0].damage > first.damage);
    assert!(late.advance(1, 0).is_empty());
    let mut total = group.len();
    for _ in 0..120 {
        let batch = late.advance(60_000, 0);
        assert!(batch.len() <= 4);
        total += batch.len();
    }
    assert_eq!(total, 120);
    assert!(!late.complete(1));
    assert!(late.complete(0));
    let mut last = wave(10);
    assert!(last.advance(0, 0)[0].boss);
    assert!(!last.complete(0));
    while !last.advance(1200, 0).is_empty() {}
    assert!(!last.complete(3));
    assert!(last.complete(0));
    let eleventh = wave(11).advance(0, 0).remove(0);
    assert!(eleventh.health > group[0].health && eleventh.damage > group[0].damage);
    for (number, boss) in [
        (11, None),
        (15, Some("executioner")),
        (20, Some("abomination")),
        (256, None),
        (260, Some("abomination")),
    ] {
        let group = wave(number).advance(0, 0);
        assert_eq!(group.iter().find(|e| e.boss).map(|e| e.id.as_str()), boss);
    }
}

#[test]
fn explosive_locks_its_warning_and_can_be_evaded() {
    use negrous_perunous::game::{arena::Arena, session::PlayerCommand};
    let mut catalog = GameCatalog::load().unwrap();
    catalog.enemies.retain(|enemy| enemy.id == "explosive");
    catalog.enemies[0].debut = 1;
    catalog.waves[0].count = 1;
    let mut arena = Arena::new(&catalog, 0);
    arena.remaining_break_ticks = 0;
    let idle = PlayerCommand::default();
    arena.tick(&catalog, idle);
    arena.enemies[0].position = [-35., 0.];
    arena.tick(&catalog, idle);
    let warning = arena.enemies[0].warning.unwrap();
    let mut moving = arena.clone();
    for _ in 1..warning.ticks {
        arena.tick(&catalog, idle);
        moving.tick(
            &catalog,
            PlayerCommand {
                movement: [1., 0.],
                ..idle
            },
        );
    }
    assert_eq!(arena.health, arena.max_health);
    assert_eq!(moving.enemies[0].warning.unwrap().center, warning.center);
    arena.tick(&catalog, idle);
    moving.tick(&catalog, idle);
    assert!(arena.health < arena.max_health);
    assert_eq!(moving.health, moving.max_health);
    assert!(arena.enemies.is_empty() && moving.enemies.is_empty());
}

#[test]
fn special_waves_keep_their_composition_during_adaptive_refills() {
    use negrous_perunous::game::waves::{Level, Modifier, Special};
    let catalog = GameCatalog::load().unwrap();
    let difficulty = Modifier::Frenzy.adjust(Level::Normal.difficulty());
    assert_eq!(Special::for_wave(15), Special::Boss);
    for (number, expected) in [
        (12, ["walker", "armored", "walker", "spitter"]),
        (21, ["walker", "runner", "crawler", "runner"]),
    ] {
        let mut wave = WaveScheduler::new(number, &catalog, difficulty, 1).unwrap();
        let mut group = wave.advance_adaptive(0, 0, 0.2);
        assert_eq!(group.len(), 2);
        assert!(wave.advance_adaptive(1799, 0, 1.0).is_empty());
        group.extend(wave.advance_adaptive(1, 18, 1.0));
        assert_eq!(
            group.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(wave.advance_adaptive(1800, 0, 1.0).len(), 4);
        assert_eq!(wave.advance_adaptive(900, 0, 1.0).len(), 4);
    }
}
