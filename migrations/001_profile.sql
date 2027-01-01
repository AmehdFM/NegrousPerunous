CREATE TABLE profiles (
    id INTEGER PRIMARY KEY CHECK(id = 1),
    name TEXT NOT NULL CHECK(length(trim(name)) BETWEEN 1 AND 32),
    experience INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE settings (
    profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
    music_volume INTEGER NOT NULL CHECK(music_volume BETWEEN 0 AND 100),
    effects_volume INTEGER NOT NULL CHECK(effects_volume BETWEEN 0 AND 100),
    aim_assist INTEGER NOT NULL,
    reduced_effects INTEGER NOT NULL,
    target_fps INTEGER NOT NULL CHECK(target_fps IN (30, 60, 0))
);
CREATE TABLE player_statistics (
    profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
    matches INTEGER NOT NULL DEFAULT 0,
    victories INTEGER NOT NULL DEFAULT 0,
    kills INTEGER NOT NULL DEFAULT 0,
    revives INTEGER NOT NULL DEFAULT 0,
    highest_wave INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE character_progress (
    profile_id INTEGER REFERENCES profiles(id) NOT NULL,
    character_id TEXT NOT NULL,
    experience INTEGER NOT NULL,
    PRIMARY KEY(profile_id, character_id)
);
CREATE TABLE unlocked_skills (
    profile_id INTEGER NOT NULL,
    character_id TEXT NOT NULL,
    skill_id TEXT NOT NULL,
    PRIMARY KEY(profile_id, character_id, skill_id),
    FOREIGN KEY(profile_id, character_id) REFERENCES character_progress(profile_id, character_id)
);
CREATE TABLE weapon_mastery (
    profile_id INTEGER REFERENCES profiles(id) NOT NULL,
    weapon_id TEXT NOT NULL,
    experience INTEGER NOT NULL,
    PRIMARY KEY(profile_id, weapon_id)
);
CREATE TABLE achievements (
    profile_id INTEGER REFERENCES profiles(id) NOT NULL,
    achievement_id TEXT NOT NULL,
    PRIMARY KEY(profile_id, achievement_id)
);
CREATE TABLE unlocks (
    profile_id INTEGER REFERENCES profiles(id) NOT NULL,
    unlock_id TEXT NOT NULL,
    PRIMARY KEY(profile_id, unlock_id)
);
CREATE TABLE match_results (
    id TEXT PRIMARY KEY NOT NULL CHECK(length(trim(id)) > 0),
    profile_id INTEGER REFERENCES profiles(id) NOT NULL,
    character_id TEXT NOT NULL CHECK(length(trim(character_id)) > 0),
    weapon_id TEXT NOT NULL CHECK(length(trim(weapon_id)) > 0),
    wave INTEGER NOT NULL CHECK(wave > 0),
    kills INTEGER NOT NULL,
    revives INTEGER NOT NULL,
    victory INTEGER NOT NULL
);
PRAGMA user_version = 1;
