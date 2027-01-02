use super::session::TICKS_PER_SECOND;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EventKind {
    #[default]
    None,
    Overdrive,
    Salvage,
    HoldGround,
}

#[derive(Debug, Clone, Default)]
pub struct WaveEvent {
    pub kind: EventKind,
    ticks: u32,
}

impl WaveEvent {
    pub fn for_wave(wave: u32, roll: u32) -> Self {
        if !wave.is_multiple_of(2) {
            return Self::default();
        }
        let kind = match roll % 3 {
            0 => EventKind::Overdrive,
            1 => EventKind::Salvage,
            _ => EventKind::HoldGround,
        };
        Self {
            kind,
            ticks: 15 * TICKS_PER_SECOND,
        }
    }
    pub fn remaining_seconds(&self) -> u32 {
        self.ticks.div_ceil(TICKS_PER_SECOND)
    }
    pub fn interrupt_challenge(&mut self) -> bool {
        if self.kind != EventKind::HoldGround {
            return false;
        }
        *self = Self::default();
        true
    }
    pub fn advance(&mut self, cleared: bool) -> u32 {
        self.ticks = self.ticks.saturating_sub(1);
        if self.ticks > 0 && !cleared {
            return 0;
        }
        let reward = if self.kind == EventKind::HoldGround {
            500
        } else {
            0
        };
        *self = Self::default();
        reward
    }
}
