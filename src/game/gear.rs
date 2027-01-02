use super::arena::Arena;

#[derive(Clone, Copy, Debug)]
pub enum Item {
    Frag,
    Medkit,
    Plate,
}

#[derive(Clone, Debug)]
pub struct Gear {
    pub grenades: u8,
    pub medkits: u8,
    pub plates: u8,
}

impl Default for Gear {
    fn default() -> Self {
        Self {
            grenades: 2,
            medkits: 1,
            plates: 1,
        }
    }
}
impl Gear {
    pub(crate) fn restock(&mut self, wave: u32) {
        self.grenades = (self.grenades + 1).min(3);
        if wave.is_multiple_of(2) {
            self.plates = (self.plates + 1).min(2);
        } else {
            self.medkits = (self.medkits + 1).min(2);
        }
    }
}
impl Arena {
    pub fn use_item(&mut self, item: Item) -> Result<String, String> {
        if self.outcome.is_some() || self.health == 0 {
            return Err("Jugador incapacitado".into());
        }
        match item {
            Item::Frag => {
                self.gear.grenades = self.gear.grenades.checked_sub(1).ok_or("Sin granadas")?;
                self.throw_frag();
                Ok("Granada lanzada".into())
            }
            Item::Medkit => {
                if self.health >= self.max_health {
                    return Err("Salud completa".into());
                }
                self.gear.medkits = self.gear.medkits.checked_sub(1).ok_or("Sin botiquines")?;
                let amount = 50.min(self.max_health - self.health);
                self.health += amount;
                Ok(format!("+{amount} PV"))
            }
            Item::Plate => {
                let max = self.perks.armor(100);
                if self.armor >= max {
                    return Err("Armadura completa".into());
                }
                self.gear.plates = self.gear.plates.checked_sub(1).ok_or("Sin placas")?;
                let amount = 40.min(max - self.armor);
                self.armor += amount;
                Ok(format!("+{amount} de armadura"))
            }
        }
    }
}
