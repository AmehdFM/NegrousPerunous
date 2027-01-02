use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TICKS_PER_SECOND: u32 = 30;
pub type PlayerId = u64;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct PlayerCommand {
    pub movement: [f32; 2],
    #[serde(default)]
    pub sprint: bool,
    pub aim: [f32; 2],
    pub fire: bool,
    pub reload: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum GameEvent {
    Joined(PlayerId),
    Fired(PlayerId),
    WaveStarted(u32),
    Finished { victory: bool },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Survivor {
    pub character_id: String,
    pub position: [f32; 2],
    pub health: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub tick: u64,
    pub players: BTreeMap<PlayerId, Survivor>,
    pub wave: u32,
}

#[derive(Default)]
pub struct GameSession {
    state: SessionSnapshot,
    inputs: BTreeMap<PlayerId, PlayerCommand>,
}

impl GameSession {
    pub fn snapshot(&self) -> &SessionSnapshot {
        &self.state
    }

    pub fn join(
        &mut self,
        id: PlayerId,
        character: &super::models::CharacterDefinition,
    ) -> Option<GameEvent> {
        if self.state.players.len() >= 4 || self.state.players.contains_key(&id) {
            return None;
        }
        self.state.players.insert(
            id,
            Survivor {
                character_id: character.id.clone(),
                position: [0., 0.],
                health: character.health,
            },
        );
        Some(GameEvent::Joined(id))
    }

    pub fn submit(&mut self, id: PlayerId, input: PlayerCommand) -> bool {
        if !self.state.players.contains_key(&id)
            || !input
                .movement
                .iter()
                .chain(&input.aim)
                .all(|v| v.is_finite() && v.abs() <= 1.0)
        {
            return false;
        }
        self.inputs.insert(id, input);
        true
    }

    pub fn step(&mut self) {
        self.state.tick += 1;
        for (id, input) in std::mem::take(&mut self.inputs) {
            let [x, y] = input.movement;
            let distance = 150.0 / TICKS_PER_SECOND as f32 / x.hypot(y).max(1.);
            if let Some(player) = self.state.players.get_mut(&id) {
                player.position[0] += x * distance;
                player.position[1] += y * distance;
            }
        }
    }
}
