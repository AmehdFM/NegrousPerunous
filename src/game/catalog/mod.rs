use super::models::*;
use std::collections::HashSet;
mod sections;

macro_rules! catalog {
    ($($field:ident: $item:ty),+ $(,)?) => {
        #[derive(Debug, Clone)]
        pub struct GameCatalog {
            $(pub $field: Vec<$item>),+
        }

        impl GameCatalog {
            pub fn load() -> Result<Self, String> {
                let catalog = Self {
                    $($field: ron::from_str(include_str!(concat!("../../../data/", stringify!($field), ".ron")))
                        .map_err(|error|format!("{}.ron · {error}", stringify!($field)))?),+
                };
                catalog.validate()?;
                Ok(catalog)
            }
        }
    };
}

catalog! {
    characters: CharacterDefinition,
    abilities: AbilityDefinition,
    weapons: WeaponDefinition,
    rarities: WeaponRarity,
    items: ItemDefinition,
    powerups: PowerupDefinition,
    upgrades: UpgradeDefinition,
    mutations: MutationDefinition,
    enemies: EnemyDefinition,
    bosses: BossDefinition,
    waves: WaveDefinition,
    constructions: ConstructionDefinition,
    interactables: InteractableDefinition,
    maps: MapDefinition,
    modes: GameModeDefinition,
}

impl GameCatalog {
    pub fn validate(&self) -> Result<(), String> {
        if self.characters.is_empty()
            || self.weapons.is_empty()
            || self.waves.is_empty()
            || self.modes.is_empty()
        {
            return Err("Faltan personajes, armas, oleadas o modos de juego".into());
        }
        let mut ids = HashSet::new();
        let mut check_id = |id: &str| {
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
                || !ids.insert(id.to_owned())
            {
                return Err(format!("Identificador inválido o duplicado «{id}»"));
            }
            Ok(())
        };
        macro_rules! check_ids {
            ($($field:ident),+) => {
                $(for item in &self.$field { check_id(&item.id)?; })+
            }
        }
        check_ids!(
            characters,
            abilities,
            weapons,
            rarities,
            items,
            enemies,
            bosses,
            constructions,
            interactables,
            maps,
            modes
        );
        for effect in self
            .powerups
            .iter()
            .map(|x| &x.effect)
            .chain(self.mutations.iter().map(|x| &x.effect))
            .chain(self.upgrades.iter().map(|x| &x.effect))
        {
            check_id(&effect.id)?;
        }
        for character in &self.characters {
            if character.health == 0 {
                return Err(format!("Salud inválida para {}", character.id));
            }
            let slots = [
                AbilityKind::Passive,
                AbilityKind::Active,
                AbilityKind::Ultimate,
            ];
            for (id, kind) in character.abilities.iter().zip(slots) {
                if !self.abilities.iter().any(|a| a.id == *id && a.kind == kind) {
                    return Err(format!("Habilidad {id} incompatible con {}", character.id));
                }
            }
        }
        if self
            .rarities
            .iter()
            .map(|r| u32::from(r.weight))
            .sum::<u32>()
            != 1000
        {
            return Err("La suma de probabilidades de rareza debe ser 100 %".into());
        }
        for weapon in &self.weapons {
            if weapon.rpm == 0
                || weapon.pellets == 0
                || (!matches!(weapon.projectile, ProjectileDefinition::Contact)
                    && weapon.magazine == 0)
            {
                return Err(format!("Parámetros de arma inválidos en {}", weapon.id));
            }
        }
        for enemy in &self.enemies {
            if enemy.health == 0
                || enemy.debut == 0
                || !enemy.speed.is_finite()
                || enemy.speed <= 0.0
            {
                return Err(format!("Parámetros inválidos para {}", enemy.id));
            }
        }
        for (i, wave) in self.waves.iter().enumerate() {
            if i + 1 != usize::from(wave.number)
                || wave.count == 0
                || !self.enemies.iter().any(|e| e.debut <= wave.number)
                || wave
                    .boss
                    .as_ref()
                    .is_some_and(|id| !self.bosses.iter().any(|boss| boss.id == *id))
            {
                return Err(format!("Oleada inválida en la posición {}", i + 1));
            }
        }
        for map in &self.maps {
            for id in &map.interactables {
                if !self.interactables.iter().any(|x| x.id == *id) {
                    return Err(format!("El mapa {} requiere {id}", map.id));
                }
            }
        }
        for mode in &self.modes {
            if mode.map_ids.is_empty()
                || mode.max_players == 0
                || mode.opening_waves == 0
                || usize::from(mode.opening_waves) > self.waves.len()
                || mode
                    .map_ids
                    .iter()
                    .any(|id| !self.maps.iter().any(|x| x.id == *id))
            {
                return Err(format!("Modo incompatible {}", mode.id));
            }
        }
        Ok(())
    }
}
