use super::{Difficulty, Spawn};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Level {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Level {
    pub fn difficulty(self) -> Difficulty {
        match self {
            Self::Easy => Difficulty {
                health_multiplier: 0.8,
                damage_multiplier: 0.8,
                count_multiplier: 0.85,
                ..Difficulty::default()
            },
            Self::Normal => Difficulty::default(),
            Self::Hard => Difficulty {
                health_multiplier: 1.2,
                damage_multiplier: 1.2,
                count_multiplier: 1.15,
                income_multiplier: 1.1,
                ..Difficulty::default()
            },
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Easy => Self::Normal,
            Self::Normal => Self::Hard,
            Self::Hard => Self::Easy,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Modifier {
    #[default]
    Standard,
    Frenzy,
    Scavenger,
}

impl Modifier {
    pub fn adjust(self, mut d: Difficulty) -> Difficulty {
        match self {
            Self::Standard => {}
            Self::Frenzy => {
                d.count_multiplier *= 1.25;
                d.income_multiplier *= 1.15;
            }
            Self::Scavenger => {
                d.income_multiplier *= 0.75;
                d.health_multiplier *= 0.9;
            }
        }
        d
    }

    pub fn next(self) -> Self {
        match self {
            Self::Standard => Self::Frenzy,
            Self::Frenzy => Self::Scavenger,
            Self::Scavenger => Self::Standard,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Special {
    Regular,
    Rush,
    Siege,
    Boss,
}

impl Special {
    pub fn for_wave(wave: u32) -> Self {
        if wave == 0 {
            return Self::Regular;
        }
        if wave.is_multiple_of(5) {
            return Self::Boss;
        }
        match wave % 6 {
            3 => Self::Rush,
            0 => Self::Siege,
            _ => Self::Regular,
        }
    }

    pub(super) fn spawn_cycle(self, roster: &[Spawn]) -> Vec<usize> {
        let pattern = match self {
            Self::Rush => Some(["walker", "runner", "crawler", "runner"]),
            Self::Siege => Some(["walker", "armored", "walker", "spitter"]),
            _ => None,
        };
        if let Some(ids) = pattern {
            let indices: Vec<_> = ids
                .iter()
                .filter_map(|id| roster.iter().position(|enemy| enemy.id == *id))
                .collect();
            if !indices.is_empty() {
                return indices;
            }
        }
        if roster.len() == 1 {
            return vec![0];
        }
        (1..roster.len()).flat_map(|index| [0, index]).collect()
    }
}
