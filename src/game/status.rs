use super::session::TICKS_PER_SECOND;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Bleed,
    Burn,
    Poison,
    Freeze,
    Shock,
    Stun,
    Slow,
}

impl Effect {
    fn damage(self) -> u32 {
        match self {
            Self::Bleed => 5,
            Self::Burn => 6,
            Self::Poison => 4,
            Self::Shock => 3,
            Self::Freeze | Self::Stun | Self::Slow => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Weapon,
    Trap,
    Skill,
    Blast,
    Acid,
    Claw,
    Pickup,
}

#[derive(Clone, Copy, Debug)]
struct Status {
    effect: Effect,
    source: Source,
    remaining: u32,
    next_damage: u32,
    stacks: u8,
}

const EFFECT_COUNT: usize = Effect::Slow as usize + 1;
const STACK_LIMIT: u8 = 3;

#[derive(Clone, Debug, Default)]
pub struct Statuses {
    slots: [Option<Status>; EFFECT_COUNT],
}

impl Statuses {
    pub fn apply(&mut self, effect: Effect, source: Source, ticks: u32) {
        if ticks == 0 {
            return;
        }
        match effect {
            Effect::Burn => self.slots[Effect::Freeze as usize] = None,
            Effect::Freeze => self.slots[Effect::Burn as usize] = None,
            _ => {}
        }
        let slot = &mut self.slots[effect as usize];
        if let Some(status) = slot {
            status.source = source;
            status.remaining = status.remaining.max(ticks);
            if effect.damage() > 0 {
                status.stacks = (status.stacks + 1).min(STACK_LIMIT);
            }
        } else {
            *slot = Some(Status {
                effect,
                source,
                remaining: ticks,
                next_damage: TICKS_PER_SECOND,
                stacks: 1,
            });
        }
    }

    pub fn tick(&mut self) -> impl Iterator<Item = (Source, u32)> + use<> {
        let frozen = self.active(Effect::Freeze);
        let mut damage = [None; EFFECT_COUNT];
        for (slot, event) in self.slots.iter_mut().zip(&mut damage) {
            let Some(status) = slot else { continue };
            status.remaining -= 1;
            status.next_damage -= 1;
            if status.next_damage == 0 {
                status.next_damage = TICKS_PER_SECOND;
                let mut amount = status.effect.damage() * u32::from(status.stacks);
                if frozen && status.effect == Effect::Shock {
                    amount *= 2;
                }
                if amount > 0 {
                    *event = Some((status.source, amount));
                }
            }
            if status.remaining == 0 {
                *slot = None;
            }
        }
        damage.into_iter().flatten()
    }

    pub fn clear(&mut self) {
        self.slots.fill(None);
    }

    pub fn active(&self, effect: Effect) -> bool {
        self.slots[effect as usize].is_some()
    }

    pub fn speed(&self) -> f32 {
        if self.disabled() {
            return 0.;
        }
        let mut factor = 1.;
        if self.active(Effect::Slow) {
            factor *= 0.60;
        }
        if self.active(Effect::Shock) {
            factor *= 0.75;
        }
        factor
    }

    pub fn disabled(&self) -> bool {
        self.active(Effect::Freeze) || self.active(Effect::Stun)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Effect, u32, u8)> {
        self.slots
            .iter()
            .flatten()
            .map(|s| (s.effect, s.remaining, s.stacks))
    }
}
