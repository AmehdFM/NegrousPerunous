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
