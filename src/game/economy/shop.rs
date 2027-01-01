use super::{SharedScrap, TradeError, Wallet};
use crate::game::{
    catalog::GameCatalog,
    models::{
        Inventory, Price, ProjectileDefinition, WeaponDefinition, WeaponInstance, WeaponModifier,
        WeaponRarity,
    },
};
use rand::{
    Rng, RngExt,
    seq::{IteratorRandom, SliceRandom},
};

pub const ROULETTE_COST: u32 = 950;
pub const SALE_COST: u32 = 10;
pub const UPGRADE_COSTS: [u32; 3] = [5000, 12500, 25000];

pub fn equip_base(model: &WeaponDefinition) -> WeaponInstance {
    WeaponInstance {
        weapon_id: model.id.clone(),
        rarity_id: "common".into(),
        magazine: model.magazine,
        reserve: model.magazine.saturating_mul(3),
        level: 0,
        modifiers: Vec::new(),
    }
}

pub fn buy_upgrade(
    catalog: &GameCatalog,
    wallet: &mut Wallet,
    inventory: &mut Inventory,
    id: &str,
) -> Result<(), TradeError> {
    let upgrade = catalog
        .upgrades
        .iter()
        .find(|u| u.effect.id == id)
        .ok_or(TradeError::Unavailable)?;
    if inventory.items.contains_key(id) {
        return Err(TradeError::Duplicate);
    }
    if catalog
        .upgrades
        .iter()
        .filter(|u| inventory.items.contains_key(&u.effect.id))
        .count()
        >= 4
    {
        return Err(TradeError::Full);
    }
    wallet.spend(upgrade.price)?;
    inventory.items.insert(id.to_owned(), 1);
    Ok(())
}

pub fn upgrade_weapon(wallet: &mut Wallet, weapon: &mut WeaponInstance) -> Result<(), TradeError> {
    let price = UPGRADE_COSTS
        .get(usize::from(weapon.level))
        .ok_or(TradeError::Unavailable)?;
    wallet.spend(*price)?;
    weapon.level += 1;
    Ok(())
}

pub fn rarity_at(rarities: &[WeaponRarity], mut roll: u32) -> Option<&WeaponRarity> {
    for rarity in rarities {
        let weight = u32::from(rarity.weight);
        if roll < weight {
            return Some(rarity);
        }
        roll -= weight;
    }
    None
}

fn roll_modifiers(rarity: &WeaponRarity, rng: &mut impl Rng) -> Vec<WeaponModifier> {
    let mut stats = [
        ("damage", 0.15),
        ("fire_rate", 0.1),
        ("accuracy", 0.2),
        ("mobility", 0.1),
        ("critical_chance", 0.05),
    ];
    stats.shuffle(rng);
    let mut modifiers: Vec<_> = stats
        .iter()
        .take(usize::from(rarity.modifiers))
        .map(|&(effect, magnitude)| WeaponModifier {
            effect_id: effect.into(),
            magnitude,
        })
        .collect();
    if rarity.exclusive {
        modifiers.push(WeaponModifier {
            effect_id: "execution".into(),
            magnitude: 0.4,
        })
    }
    modifiers
}

pub fn spin(
    catalog: &GameCatalog,
    wallet: &mut Wallet,
    sale: bool,
    rng: &mut impl Rng,
) -> Result<WeaponInstance, TradeError> {
    let price = if sale { SALE_COST } else { ROULETTE_COST };
    if wallet.cash < price {
        return Err(TradeError::InsufficientFunds);
    }
    let total: u32 = catalog.rarities.iter().map(|r| u32::from(r.weight)).sum();
    if total == 0 {
        return Err(TradeError::Unavailable);
    }
    let rarity =
        rarity_at(&catalog.rarities, rng.random_range(0..total)).ok_or(TradeError::Unavailable)?;
    let model = catalog
        .weapons
        .iter()
        .filter(|w| w.price == Price::Roulette)
        .choose(rng)
        .ok_or(TradeError::Unavailable)?;
    let mut item = equip_base(model);
    item.rarity_id.clone_from(&rarity.id);
    item.modifiers = roll_modifiers(rarity, rng);
    wallet.spend(price)?;
    Ok(item)
}

pub fn reroll(
    catalog: &GameCatalog,
    scrap: &mut SharedScrap,
    weapon: &mut WeaponInstance,
    rng: &mut impl Rng,
) -> Result<(), TradeError> {
    let rarity = catalog
        .rarities
        .iter()
        .find(|r| r.id == weapon.rarity_id && r.modifiers > 0)
        .ok_or(TradeError::Unavailable)?;
    scrap.spend(5)?;
    weapon.modifiers = roll_modifiers(rarity, rng);
    Ok(())
}

pub fn recycle(
    scrap: &mut SharedScrap,
    inventory: &mut Inventory,
    index: usize,
) -> Result<(), TradeError> {
    let weapon = inventory
        .firearms
        .get(index)
        .ok_or(TradeError::Unavailable)?;
    scrap.collect(5 + u32::from(weapon.level) * 2)?;
    inventory.firearms.remove(index);
    Ok(())
}

pub fn leveled_magazine(base: u16, level: u8) -> u16 {
    if level == 0 {
        base
    } else {
        base.saturating_add(base.div_ceil(4))
    }
}

pub fn apply_level(gun: &mut WeaponDefinition, level: u8) {
    if level == 0 {
        return;
    }
    gun.magazine = leveled_magazine(gun.magazine, level);
    gun.damage = match level {
        1 => gun.damage.saturating_add(gun.damage.div_ceil(2)),
        2 => gun.damage.saturating_mul(2),
        _ => gun.damage.saturating_mul(3),
    };
    if level >= 2 {
        gun.reload_ms = gun.reload_ms.saturating_sub(gun.reload_ms / 4);
    }
    if level >= 3 {
        match &mut gun.projectile {
            ProjectileDefinition::Contact => gun.range *= 1.5,
            ProjectileDefinition::Grenade { radius, .. } => *radius *= 1.5,
            ProjectileDefinition::Hitscan if gun.pellets > 1 => {
                gun.pellets = gun.pellets.saturating_add(3)
            }
            ProjectileDefinition::Hitscan if gun.penetration > 0 => {
                gun.penetration = gun.penetration.saturating_add(3)
            }
            ProjectileDefinition::Hitscan if gun.magazine > 50 => {
                gun.rpm = gun.rpm.saturating_add(gun.rpm / 3)
            }
            ProjectileDefinition::Hitscan => gun.penetration = gun.penetration.saturating_add(1),
        }
    }
}
