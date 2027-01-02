use super::{
    Arena, Source, TICKS_PER_SECOND, ballistics, displacement, length, move_along, ordnance::Blast,
    world,
};
pub use world::layout::{Kind, Object};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Environment {
    pub objects: Vec<Object>,
    #[serde(skip, default = "invalidate_paths")]
    dirty: bool,
}

fn invalidate_paths() -> bool {
    true
}

impl Default for Environment {
    fn default() -> Self {
        Self::new(world::layout::industrial())
    }
}

impl Environment {
    pub fn new(layout: &world::layout::Layout) -> Self {
        Self {
            objects: layout.objects.clone(),
            dirty: true,
        }
    }

    pub fn blocked(&self, position: [f32; 2], radius: f32) -> bool {
        self.objects
            .iter()
            .any(|o| o.solid() && o.contains(position, radius))
    }

    pub fn resolve(&self, position: &mut [f32; 2], radius: f32) {
        for object in self.objects.iter().filter(|o| o.solid()) {
            object.bounds.resolve(position, radius);
        }
    }

    pub fn clear(&self, from: [f32; 2], to: [f32; 2]) -> bool {
        world::clear(from, to)
            && self
                .objects
                .iter()
                .all(|o| !o.solid() || o.bounds.entry(from, to, 0.).is_none())
    }

    pub fn surface(&self, position: [f32; 2]) -> &'static str {
        for object in &self.objects {
            if matches!(object.kind, Kind::Oil | Kind::Grate) && object.contains(position, 0.) {
                return if object.kind == Kind::Oil {
                    "oil"
                } else {
                    "metal"
                };
            }
        }
        "concrete"
    }

    pub fn speed(&self, position: [f32; 2]) -> f32 {
        if self.surface(position) == "oil" {
            0.65
        } else {
            1.
        }
    }

    fn first_hit(
        &self,
        from: [f32; 2],
        direction: [f32; 2],
        range: f32,
        margin: f32,
    ) -> Option<(usize, f32)> {
        let mut end = from;
        move_along(&mut end, direction, range);
        self.objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.solid())
            .filter_map(|(i, o)| o.bounds.entry(from, end, margin).map(|t| (i, t * range)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn ray_distance(
        &self,
        from: [f32; 2],
        direction: [f32; 2],
        range: f32,
        margin: f32,
    ) -> f32 {
        let reach = world::ray_distance(from, direction, range, margin);
        self.first_hit(from, direction, reach, margin)
            .map_or(reach, |(_, distance)| distance)
    }

    pub fn strike(&mut self, from: [f32; 2], direction: [f32; 2], reach: f32, damage: u32) {
        if let Some((index, _)) = self.first_hit(from, direction, reach + 0.01, 0.) {
            let object = &mut self.objects[index];
            object.health = object.health.saturating_sub(damage);
        }
    }

    fn nearby_door(&self, player: [f32; 2]) -> Option<usize> {
        self.objects.iter().position(|o| {
            o.kind == Kind::Door && o.contains(player, 38.) && world::clear(player, o.bounds.center)
        })
    }

    pub fn door_price(&self, player: [f32; 2]) -> Option<u32> {
        self.nearby_door(player).map(|i| self.objects[i].price)
    }

    fn remove_obstacle(&mut self, index: usize) -> Object {
        self.dirty = true;
        let object = self.objects.remove(index);
        if let Some(center) = object.stash {
            self.objects.push(Object {
                kind: Kind::Cache,
                bounds: world::Wall {
                    center,
                    half: [11., 9.],
                },
                active: true,
                health: 0,
                price: 0,
                stash: None,
            });
        }
        object
    }

    fn blast(&mut self, center: [f32; 2], radius: f32) {
        for i in 0..self.objects.len() {
            let target = &self.objects[i];
            if !target.solid() || target.kind == Kind::Door {
                continue;
            }
            let point = target.bounds.center;
            let range = length(displacement(center, point));
            if range >= radius
                || !world::clear(center, point)
                || self.objects.iter().enumerate().any(|(j, o)| {
                    i != j && o.solid() && o.bounds.entry(center, point, 0.).is_some()
                })
            {
                continue;
            }
            let damage = (220. * (1. - range / radius)) as u32;
            self.objects[i].health = self.objects[i].health.saturating_sub(damage);
        }
    }
}

impl Arena {
    pub fn open_door(&mut self) {
        if self.outcome.is_some() || self.health == 0 {
            return;
        }
        let Some(i) = self.environment.nearby_door(self.player) else {
            return;
        };
        let price = self.environment.objects[i].price;
        if self.cash < price {
            self.loot.announce(format!("Necesitas ${price}"));
            return;
        }
        self.cash -= price;
        let door = self.environment.remove_obstacle(i);
        self.loot.announce(if door.stash.is_some() {
            "Depósito abierto".into()
        } else {
            "Atajo abierto".into()
        });
    }

    fn detonate_barrels(&mut self) {
        for blast in self.ordnance.blasts.iter().filter(|b| b.age == 0) {
            self.environment.blast(blast.position, blast.radius);
        }
        while let Some(i) = self
            .environment
            .objects
            .iter()
            .position(|o| matches!(o.kind, Kind::Crate | Kind::Barrel) && o.health == 0)
        {
            let object = self.environment.remove_obstacle(i);
            if object.kind != Kind::Barrel {
                continue;
            }
            let position = object.bounds.center;
            let radius = 99.;
            self.ordnance.blasts.push(Blast {
                position,
                radius,
                age: 0,
            });
            self.noise.emit(position, 650.);
            for enemy in self.enemies.iter_mut().filter(|e| e.health > 0) {
                let distance =
                    (length(displacement(position, enemy.position)) - enemy.radius()).max(0.);
                if distance < radius && self.environment.clear(position, enemy.position) {
                    let dealt = enemy.inflict(
                        (250. * (1. - distance / radius)).ceil() as u32,
                        Source::Blast,
                    );
                    ballistics::record(&mut self.impacts, enemy.position, dealt, false);
                }
            }
            let distance = length(displacement(position, self.player));
            if distance < radius
                && self.environment.clear(position, self.player)
                && self.receive(
                    (45. * (1. - distance / radius)).ceil() as u32,
                    Source::Blast,
                    false,
                )
            {
                self.last_damage_position = Some(position);
            }
            self.environment.blast(position, radius);
        }
    }

    fn tick_hazards(&mut self) {
        let pulse = self.tick_number.is_multiple_of(TICKS_PER_SECOND / 2);
        let steam = self.tick_number % (TICKS_PER_SECOND * 12) >= TICKS_PER_SECOND * 9;
        let spikes = self.tick_number % (TICKS_PER_SECOND * 4) >= TICKS_PER_SECOND * 3;
        let mut incoming = 0;
        let mut origin = None;
        for object in &mut self.environment.objects {
            let (active, damage) = match object.kind {
                Kind::Steam => (steam, 7),
                Kind::Spikes => (spikes, 12),
                _ => continue,
            };
            if active
                && !object.active
                && object.kind == Kind::Steam
                && world::sector_index(object.bounds.center) == world::sector_index(self.player)
            {
                self.loot.announce("Fuga de vapor".into());
            }
            object.active = active;
            if !active || !pulse {
                continue;
            }
            if object.contains(self.player, 0.) {
                incoming += damage;
                origin = Some(object.bounds.center);
            }
            for enemy in &mut self.enemies {
                if object.contains(enemy.position, 0.) {
                    enemy.inflict(damage * 3, Source::Trap);
                }
            }
        }
        if self.receive(incoming, Source::Trap, false) {
            self.last_damage_position = origin;
        }
    }

    pub(super) fn tick_environment(&mut self) {
        self.detonate_barrels();
        self.tick_hazards();
        if self.health > 0
            && let Some(i) = self
                .environment
                .objects
                .iter()
                .position(|o| o.kind == Kind::Cache && o.contains(self.player, 12.))
        {
            self.environment.objects.remove(i);
            self.defenses.scrap = self.defenses.scrap.saturating_add(45);
            self.loot.announce("Reserva secreta +45 chatarra".into());
        }
        if self.environment.dirty {
            self.navigation.set_obstacles(
                self.environment
                    .objects
                    .iter()
                    .filter(|o| o.solid())
                    .map(|o| o.bounds),
            );
            self.environment.dirty = false;
        }
        self.navigation.refresh(self.player);
    }
}
