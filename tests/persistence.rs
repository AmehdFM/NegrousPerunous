use negrous_perunous::{game::models::*, integrations::persistence::SqliteRepository};

#[test]
fn profile_changes_and_unique_rewards_survive_reopening() {
    let path = std::env::temp_dir().join(format!(
        "negrous-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut db = SqliteRepository::open(&path).unwrap();
    assert_eq!(db.load().unwrap(), None);
    let mut player = PlayerProfile::new("Ámbar");
    db.save(&player).unwrap();
    let result = MatchResult {
        id: "first".into(),
        character_id: "soldier".into(),
        weapon_id: "ak_47".into(),
        wave: 10,
        kills: 120,
        revives: 2,
        victory: true,
    };
    assert!(db.record_result(&result).unwrap());
    let tree = SkillTree::for_character(
        &negrous_perunous::game::catalog::GameCatalog::load()
            .unwrap()
            .characters
            .into_iter()
            .find(|c| c.id == "soldier")
            .unwrap(),
    );
    let choice = &tree.nodes[0].id;
    assert!(db.unlock_skill(&tree, choice).unwrap());
    player.settings.effects_volume = 25;
    db.save(&player).unwrap();
    player.name = "Invalid".into();
    player.settings.effects_volume = 101;
    assert!(db.save(&player).is_err());
    drop(db);
    let mut db = SqliteRepository::open(&path).unwrap();
    assert!(!db.record_result(&result).unwrap());
    let p = db.load().unwrap().unwrap();
    assert_eq!(p.name, "Ámbar");
    assert_eq!(p.settings.effects_volume, 25);
    assert_eq!(p.experience, result.experience());
    assert_eq!(p.characters["soldier"].level(), 2);
    assert!(p.characters["soldier"].skills.contains(choice));
    assert_eq!(p.weapons["ak_47"].experience, 600);
    assert_eq!(p.statistics.victories, 1);
    assert_eq!(db.history().unwrap(), vec![result]);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn newer_schema_is_preserved() {
    let db = std::env::temp_dir().join(format!("negrous-future-{}.db", std::process::id()));
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute_batch("PRAGMA user_version=42;").unwrap();
    assert!(SqliteRepository::open(&db).is_err());
    assert_eq!(
        conn.query_one("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        42
    );
    drop(conn);
    std::fs::remove_file(db).unwrap();
}

#[test]
fn existing_profile_migrates_with_visible_damage_and_persistent_controls() {
    let path = std::env::temp_dir().join(format!("negrous-controls-{}.db", std::process::id()));
    let legacy = rusqlite::Connection::open(&path).unwrap();
    legacy
        .execute_batch(include_str!("../migrations/001_profile.sql"))
        .unwrap();
    legacy
        .execute_batch(
            "INSERT INTO profiles VALUES(1,'Ana',2500);
        INSERT INTO settings VALUES(1,20,50,0,1,30);
        INSERT INTO player_statistics(profile_id,kills) VALUES(1,97);",
        )
        .unwrap();
    drop(legacy);
    let mut db = SqliteRepository::open(&path).unwrap();
    let mut player = db.load().unwrap().unwrap();
    assert_eq!(player.experience, 2500);
    assert_eq!(player.statistics.kills, 97);
    assert_eq!(player.settings.target_fps, 30);
    assert!(player.settings.damage_numbers);
    assert!(player.settings.dynamic_joysticks);
    player.settings.damage_numbers = false;
    player.settings.dynamic_joysticks = false;
    player.settings.sensitivity = 125;
    player.settings.joystick_size = 75;
    player.settings.joystick_position = 2;
    player.settings.show_fps = true;
    player.settings.graphics_quality = 3;
    db.save(&player).unwrap();
    drop(db);
    let db = SqliteRepository::open(&path).unwrap();
    assert_eq!(db.load().unwrap().unwrap(), player);
    drop(db);
    std::fs::remove_file(path).unwrap();
}
