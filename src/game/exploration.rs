use super::{arena::Arena, world::sector_index};

pub const NAMES: [&str; 9] = [
    "A1 · Criogenia",
    "A2 · Carga",
    "A3 · Fundición",
    "B1 · Química",
    "B2 · Central",
    "B3 · Turbinas",
    "C1 · Enfermería",
    "C2 · Depósito",
    "C3 · Laboratorio",
];

impl Arena {
    pub(crate) fn discover_sector(&mut self) {
        let sector = sector_index(self.player);
        if self.explored[sector] {
            return;
        }
        self.explored[sector] = true;
        self.cash = self.cash.saturating_add(250);
        self.defenses.scrap = self.defenses.scrap.saturating_add(10);
        self.loot
            .announce(format!("{}   +$250   +10 chatarra", NAMES[sector]));
    }
}
