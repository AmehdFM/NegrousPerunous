use super::{TradeError, Wallet, buy_upgrade, leveled_magazine, spin, upgrade_weapon};
use crate::game::{
    arena::Arena,
    catalog::GameCatalog,
    models::{Inventory, WeaponInstance},
    session::TICKS_PER_SECOND,
    world,
};

pub const AMMO_COST: u32 = 250;
pub const ARMOR_COST: u32 = 500;
pub const BOXES: [[f32; 2]; 6] = [
    [-330., 112.],
    [330., -112.],
    [-840., 350.],
    [840., 350.],
    [-840., -350.],
    [840., -350.],
];
pub const FIXED_STATIONS: [(Station, [f32; 2]); 10] = [
    (Station::Ammo, [-110., 0.]),
    (Station::Armor, [110., 0.]),
    (Station::Weapons, [0., -118.]),
    (Station::Perks, [0., 144.]),
    (Station::Ammo, [-840., 0.]),
    (Station::Ammo, [840., 0.]),
    (Station::Armor, [0., 350.]),
    (Station::Perks, [0., -350.]),
    (Station::Weapons, [-840., -350. + 118.]),
    (Station::Weapons, [840., 350. - 118.]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    Roulette,
    Ammo,
    Armor,
    Weapons,
    Perks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationAction {
    Spin,
    Accept,
    Reject,
    Ammo,
    Armor,
    Upgrade,
    Perk(usize),
}

impl StationAction {
    fn station(self) -> Station {
        match self {
            Self::Spin | Self::Accept | Self::Reject => Station::Roulette,
            Self::Ammo => Station::Ammo,
            Self::Armor => Station::Armor,
            Self::Upgrade => Station::Weapons,
            Self::Perk(_) => Station::Perks,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Stations {
    pub active: usize,
    pub remaining: u8,
    pub spin_ticks: u32,
    pub offer_ticks: u32,
    pub offer: Option<WeaponInstance>,
    pending: Option<WeaponInstance>,
}

impl Default for Stations {
    fn default() -> Self {
        Self {
            active: rand::random_range(0..2),
            remaining: rand::random_range(5..=10),
            spin_ticks: 0,
            offer_ticks: 0,
            offer: None,
            pending: None,
        }
    }
}

impl Stations {
    pub fn positions(&self) -> impl Iterator<Item = (Station, [f32; 2])> {
        std::iter::once((Station::Roulette, BOXES[self.active])).chain(FIXED_STATIONS)
    }
    pub fn near(&self, player: [f32; 2]) -> Option<Station> {
        self.positions().find_map(|(station, point)| {
            let distance = (point[0] - player[0]).hypot(point[1] - player[1]);
            (distance <= 48. && world::clear(point, player)).then_some(station)
        })
    }

    pub fn tick(&mut self) {
        if self.spin_ticks > 0 {
            self.spin_ticks -= 1;
            if self.spin_ticks == 0 {
                self.offer = self.pending.take();
                self.offer_ticks = 10 * TICKS_PER_SECOND;
            }
        } else if self.offer_ticks > 0 {
            self.offer_ticks -= 1;
            if self.offer_ticks == 0 {
                self.resolve();
            }
        }
    }

    fn resolve(&mut self) -> Option<WeaponInstance> {
        let item = self.offer.take()?;
        self.offer_ticks = 0;
        if self.remaining == 0 {
            self.active = (self.active + rand::random_range(1..BOXES.len())) % BOXES.len();
            self.remaining = rand::random_range(5..=10);
        }
        Some(item)
    }

    fn start_spin(
        &mut self,
        catalog: &GameCatalog,
        wallet: &mut Wallet,
        sale: bool,
    ) -> Result<(), TradeError> {
        if self.offer.is_some() || self.pending.is_some() || self.remaining == 0 {
            return Err(TradeError::Unavailable);
        }
        self.pending = Some(spin(catalog, wallet, sale, &mut rand::rng())?);
        self.spin_ticks = 3 * TICKS_PER_SECOND;
        self.remaining -= 1;
        Ok(())
    }
}

impl Arena {
    pub fn reserve_capacity(&self, catalog: &GameCatalog) -> u16 {
        let item = &self.loadout[self.slot];
        catalog
            .weapons
            .iter()
            .find(|w| w.id == item.weapon_id)
            .map_or(0, |gun| {
                self.perks
                    .reserve(leveled_magazine(gun.magazine, item.level).saturating_mul(9))
            })
    }

    pub fn interact(
        &mut self,
        catalog: &GameCatalog,
        action: StationAction,
    ) -> Result<String, TradeError> {
        if self.outcome.is_some()
            || self.health == 0
            || self.stations.near(self.player) != Some(action.station())
        {
            return Err(TradeError::Unavailable);
        }
        let mut wallet = Wallet { cash: self.cash };
        let message = match action {
            StationAction::Spin => {
                self.stations
                    .start_spin(catalog, &mut wallet, self.loot.active("clearance"))?;
                "Girando…".into()
            }
            StationAction::Accept => {
                let item = self.stations.resolve().ok_or(TradeError::Unavailable)?;
                self.equip(catalog, item);
                "Arma equipada".into()
            }
            StationAction::Reject => {
                self.stations.resolve().ok_or(TradeError::Unavailable)?;
                "Oferta rechazada".into()
            }
            StationAction::Ammo => {
                let capacity = self.reserve_capacity(catalog);
                let reserve = &mut self.loadout[self.slot].reserve;
                if *reserve >= capacity {
                    return Err(TradeError::Full);
                }
                wallet.spend(AMMO_COST)?;
                *reserve = capacity;
                "Reserva completa".into()
            }
            StationAction::Armor => {
                let limit = self.perks.armor(100);
                if self.armor >= limit {
                    return Err(TradeError::Full);
                }
                wallet.spend(ARMOR_COST)?;
                self.armor = limit;
                "Armadura completa".into()
            }
            StationAction::Upgrade => {
                upgrade_weapon(&mut wallet, &mut self.loadout[self.slot])?;
                let previous = self.magazine;
                self.refill(catalog);
                self.magazine = previous;
                self.loadout[self.slot].magazine = previous;
                format!("Arma mejorada · Nivel {}", self.loadout[self.slot].level)
            }
            StationAction::Perk(index) => {
                let upgrade = catalog.upgrades.get(index).ok_or(TradeError::Unavailable)?;
                let mut inventory = Inventory {
                    items: self.perks.ids.iter().map(|id| (id.clone(), 1)).collect(),
                    ..Default::default()
                };
                buy_upgrade(catalog, &mut wallet, &mut inventory, &upgrade.effect.id)?;
                self.add_perk(catalog, upgrade.effect.id.clone());
                upgrade.effect.name.clone()
            }
        };
        self.cash = wallet.cash;
        Ok(message)
    }
}
