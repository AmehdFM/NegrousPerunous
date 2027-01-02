use crate::game::{
    models::*,
    progression::{award_result, level_for},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("Versión de perfil incompatible: {0}")]
    UnsupportedSchema(i64),
    #[error("No existe un perfil local")]
    MissingProfile,
    #[error("El nombre debe tener de 1 a 32 caracteres visibles")]
    InvalidName,
}

pub struct SqliteRepository(Connection);

impl SqliteRepository {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        let mut db = Connection::open(path)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let tx = db.transaction()?;
        let version: i64 = tx.query_one("PRAGMA user_version", [], |row| row.get(0))?;
        if !(0..=2).contains(&version) {
            return Err(StorageError::UnsupportedSchema(version));
        }
        if version == 0 {
            tx.execute_batch(include_str!("../../../migrations/001_profile.sql"))?;
        }
        if version < 2 {
            tx.execute_batch(include_str!("../../../migrations/002_controls.sql"))?;
        }
        tx.commit()?;
        Ok(Self(db))
    }
}

fn read_experience(row: &rusqlite::Row<'_>) -> rusqlite::Result<u64> {
    let value: i64 = row.get(1)?;
    u64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(1, value))
}

fn stored_experience(value: u64) -> rusqlite::Result<i64> {
    i64::try_from(value).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

fn read_profile(db: &Connection) -> rusqlite::Result<Option<PlayerProfile>> {
    let profile = db
        .query_row("SELECT name,experience FROM profiles WHERE id=1", [], |r| {
            let mut profile = PlayerProfile::new(r.get::<_, String>(0)?);
            profile.experience = read_experience(r)?;
            profile.level = level_for(profile.experience);
            Ok(profile)
        })
        .optional()?;
    let Some(mut p) = profile else {
        return Ok(None);
    };
    p.settings = db.query_one(
        "SELECT music_volume, effects_volume, aim_assist, reduced_effects, target_fps,
            damage_numbers, graphics_quality, show_fps, joystick_size, sensitivity,
            joystick_position, dynamic_joysticks
            FROM settings WHERE profile_id=1",
        [],
        |r| {
            Ok(PlayerSettings {
                music_volume: r.get(0)?,
                effects_volume: r.get(1)?,
                aim_assist: r.get(2)?,
                reduced_effects: r.get(3)?,
                target_fps: r.get(4)?,
                damage_numbers: r.get(5)?,
                graphics_quality: r.get(6)?,
                show_fps: r.get(7)?,
                joystick_size: r.get(8)?,
                sensitivity: r.get(9)?,
                joystick_position: r.get(10)?,
                dynamic_joysticks: r.get(11)?,
            })
        },
    )?;
    p.statistics = db.query_one(
        "SELECT matches, victories, kills, revives, highest_wave
            FROM player_statistics WHERE profile_id=1",
        [],
        |r| {
            Ok(PlayerStatistics {
                matches: r.get(0)?,
                victories: r.get(1)?,
                kills: r.get(2)?,
                revives: r.get(3)?,
                highest_wave: r.get(4)?,
            })
        },
    )?;
    let mut characters =
        db.prepare("SELECT character_id,experience FROM character_progress WHERE profile_id=1")?;
    let mut rows = characters.query([])?;
    while let Some(r) = rows.next()? {
        p.characters.entry(r.get(0)?).or_default().experience = read_experience(r)?;
    }
    let mut skills =
        db.prepare("SELECT character_id,skill_id FROM unlocked_skills WHERE profile_id=1")?;
    let mut rows = skills.query([])?;
    while let Some(r) = rows.next()? {
        p.characters
            .entry(r.get(0)?)
            .or_default()
            .skills
            .insert(r.get(1)?);
    }
    p.weapons = db
        .prepare("SELECT weapon_id,experience FROM weapon_mastery WHERE profile_id=1")?
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                WeaponMastery {
                    experience: read_experience(r)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    p.achievements = db
        .prepare("SELECT achievement_id FROM achievements WHERE profile_id=1")?
        .query_map([], |r| Ok(Achievement(r.get(0)?)))?
        .collect::<rusqlite::Result<_>>()?;
    p.unlocks = db
        .prepare("SELECT unlock_id FROM unlocks WHERE profile_id=1")?
        .query_map([], |r| Ok(Unlock(r.get(0)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(p))
}

impl ProfileRepository for SqliteRepository {
    type Error = StorageError;
    fn load(&self) -> Result<Option<PlayerProfile>, StorageError> {
        let tx = self.0.unchecked_transaction()?;
        let profile = read_profile(&tx)?;
        tx.commit()?;
        Ok(profile)
    }

    fn save(&mut self, profile: &PlayerProfile) -> Result<(), StorageError> {
        let name = profile.name.trim();
        if !(1..=32).contains(&name.chars().count()) || name.chars().any(char::is_control) {
            return Err(StorageError::InvalidName);
        }
        let tx = self.0.transaction()?;
        tx.execute(
            "INSERT INTO profiles(id,name)
            VALUES(1,?)
            ON CONFLICT(id)
            DO UPDATE SET name=excluded.name",
            [name],
        )?;
        let s = &profile.settings;
        tx.execute(
            "INSERT OR REPLACE INTO settings(
                profile_id,music_volume,effects_volume,aim_assist,reduced_effects,target_fps,
                damage_numbers,graphics_quality,show_fps,joystick_size,sensitivity,
                joystick_position,dynamic_joysticks
            ) VALUES(1,?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                s.music_volume,
                s.effects_volume,
                s.aim_assist,
                s.reduced_effects,
                s.target_fps,
                s.damage_numbers,
                s.graphics_quality,
                s.show_fps,
                s.joystick_size,
                s.sensitivity,
                s.joystick_position,
                s.dynamic_joysticks
            ],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO player_statistics(profile_id)
            VALUES(1)",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }

    fn record_result(&mut self, result: &MatchResult) -> Result<bool, StorageError> {
        let tx = self.0.transaction()?;
        let inserted=tx.execute("INSERT INTO match_results(id,profile_id,character_id,weapon_id,wave,kills,revives,victory)
            VALUES(?,1,?,?,?,?,?,?)
            ON CONFLICT(id) DO NOTHING",
            params![result.id,result.character_id,result.weapon_id,result.wave,result.kills,result.revives,result.victory])?;
        if inserted == 0 {
            return Ok(false);
        }
        let mut p = read_profile(&tx)?.ok_or(StorageError::MissingProfile)?;
        award_result(&mut p, result);
        let s = &p.statistics;
        tx.execute(
            "UPDATE profiles SET experience=? WHERE id=1",
            [stored_experience(p.experience)?],
        )?;
        tx.execute("UPDATE player_statistics SET matches=?, victories=?, kills=?, revives=?, highest_wave=?
            WHERE profile_id=1",
            params![s.matches,s.victories,s.kills,s.revives,s.highest_wave])?;
        tx.execute(
            "INSERT INTO character_progress(profile_id,character_id,experience)
            VALUES(1,?,?)
            ON CONFLICT(profile_id,character_id)
            DO UPDATE SET experience=excluded.experience",
            params![
                result.character_id,
                stored_experience(p.characters[&result.character_id].experience)?
            ],
        )?;
        tx.execute(
            "INSERT INTO weapon_mastery(profile_id,weapon_id,experience)
            VALUES(1,?,?)
            ON CONFLICT(profile_id,weapon_id)
            DO UPDATE SET experience=excluded.experience",
            params![
                result.weapon_id,
                stored_experience(p.weapons[&result.weapon_id].experience)?
            ],
        )?;
        for achievement in p.achievements {
            tx.execute(
                "INSERT OR IGNORE INTO achievements(profile_id,achievement_id)
            VALUES(1,?)",
                [achievement.0],
            )?;
        }
        for unlock in p.unlocks {
            tx.execute(
                "INSERT OR IGNORE INTO unlocks(profile_id,unlock_id)
            VALUES(1,?)",
                [unlock.0],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    fn history(&self) -> Result<Vec<MatchResult>, StorageError> {
        let mut stmt = self.0.prepare(
            "SELECT id,character_id,weapon_id,wave,kills,revives,victory
            FROM match_results
            WHERE profile_id=1 ORDER BY rowid DESC",
        )?;
        Ok(stmt
            .query_map([], |r| {
                Ok(MatchResult {
                    id: r.get(0)?,
                    character_id: r.get(1)?,
                    weapon_id: r.get(2)?,
                    wave: r.get(3)?,
                    kills: r.get(4)?,
                    revives: r.get(5)?,
                    victory: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    fn unlock_skill(&mut self, tree: &SkillTree, skill: &str) -> Result<bool, StorageError> {
        let tx = self.0.transaction()?;
        let mut profile = read_profile(&tx)?.ok_or(StorageError::MissingProfile)?;
        if !profile
            .characters
            .get_mut(&tree.character_id)
            .is_some_and(|p| p.unlock(tree, skill))
        {
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO unlocked_skills(profile_id,character_id,skill_id)
            VALUES(1,?,?)",
            params![tree.character_id, skill],
        )?;
        tx.commit()?;
        Ok(true)
    }
}
