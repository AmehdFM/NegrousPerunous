use crate::game::models::{
    Achievement, CharacterDefinition, CharacterProgress, MatchResult, PlayerProfile, SkillNode,
    SkillTree, Unlock,
};

pub fn level_for(experience: u64) -> u32 {
    u32::try_from(1 + experience / 1000).unwrap_or(u32::MAX)
}

impl SkillTree {
    pub fn for_character(character: &CharacterDefinition) -> Self {
        let nodes = character
            .abilities
            .iter()
            .flat_map(|ability| {
                let first = format!("{ability}.training");
                [
                    SkillNode {
                        id: first.clone(),
                        required_level: 2,
                        prerequisite: None,
                    },
                    SkillNode {
                        id: format!("{ability}.mastery"),
                        required_level: 3,
                        prerequisite: Some(first),
                    },
                ]
            })
            .collect();
        Self {
            character_id: character.id.clone(),
            nodes,
        }
    }
}

impl CharacterProgress {
    pub fn level(&self) -> u32 {
        level_for(self.experience)
    }

    pub fn unlock(&mut self, tree: &SkillTree, skill: &str) -> bool {
        let Some(node) = tree.nodes.iter().find(|n| n.id == skill) else {
            return false;
        };
        self.level() >= node.required_level
            && self.skills.len() < self.level().saturating_sub(1) as usize
            && node
                .prerequisite
                .as_ref()
                .is_none_or(|id| self.skills.contains(id))
            && self.skills.insert(skill.to_owned())
    }
}

impl MatchResult {
    pub fn experience(&self) -> u64 {
        20 * u64::from(self.wave)
            + 5 * u64::from(self.kills)
            + 30 * u64::from(self.revives)
            + 250 * u64::from(self.victory)
    }
}

pub fn award_result(profile: &mut PlayerProfile, result: &MatchResult) {
    let xp = result.experience();
    profile.experience = profile.experience.saturating_add(xp);
    profile.level = level_for(profile.experience);
    let character = profile
        .characters
        .entry(result.character_id.clone())
        .or_default();
    character.experience = character.experience.saturating_add(xp);
    let weapon = profile.weapons.entry(result.weapon_id.clone()).or_default();
    weapon.experience = weapon
        .experience
        .saturating_add(5 * u64::from(result.kills));
    let stats = &mut profile.statistics;
    stats.matches = stats.matches.saturating_add(1);
    stats.victories = stats.victories.saturating_add(u32::from(result.victory));
    stats.kills = stats.kills.saturating_add(result.kills);
    stats.revives = stats.revives.saturating_add(result.revives);
    stats.highest_wave = stats.highest_wave.max(result.wave);
    if result.victory {
        profile
            .achievements
            .insert(Achievement("first_victory".into()));
        profile.unlocks.insert(Unlock("skin.veteran".into()));
    }
    if stats.kills >= 100 {
        profile
            .achievements
            .insert(Achievement("hundred_kills".into()));
    }
}
