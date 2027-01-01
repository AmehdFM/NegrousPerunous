use super::{GameCatalog, Price, ProjectileDefinition};

fn section<T>(name: &str, rows: &[T], render: impl Fn(&T) -> String) -> (String, Vec<String>) {
    (name.to_owned(), rows.iter().map(render).collect())
}

fn price(value: Price) -> String {
    match value {
        Price::Starting => "Inicial".into(),
        Price::Roulette => "Ruleta".into(),
        Price::Cash(amount) => format!("${amount}"),
    }
}

impl GameCatalog {
    pub fn sections(&self) -> Vec<(String, Vec<String>)> {
        vec![
            section("Personajes", &self.characters, |c| {
                let abilities = c
                    .abilities
                    .iter()
                    .filter_map(|id| self.abilities.iter().find(|a| a.id == *id))
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(" · ");
                format!("{} · {} PV · {abilities}", c.name, c.health)
            }),
            section("Habilidades", &self.abilities, |a| {
                let kind = match a.kind {
                    super::AbilityKind::Active => format!("Activa · {} s", a.cooldown_ms / 1000),
                    super::AbilityKind::Passive => "Pasiva".into(),
                    super::AbilityKind::Ultimate => "Definitiva".into(),
                };
                format!("{} · {kind}", a.name)
            }),
            section("Armas", &self.weapons, |w| {
                let details = if matches!(w.projectile, ProjectileDefinition::Contact) {
                    format!("{} de daño · {} golpes/min", w.damage, w.rpm)
                } else {
                    format!(
                        "{} × {} de daño · {} cartuchos · {} RPM",
                        w.damage, w.pellets, w.magazine, w.rpm
                    )
                };
                format!(
                    "{} · {} · {details} · {}",
                    w.name,
                    w.category,
                    price(w.price)
                )
            }),
            section("Rarezas", &self.rarities, |r| {
                let extra = if r.exclusive {
                    " + efecto exclusivo"
                } else {
                    ""
                };
                format!(
                    "{} · {} % · {} modificadores{extra}",
                    r.name,
                    f32::from(r.weight) / 10.0,
                    r.modifiers
                )
            }),
            section("Equipo", &self.items, |i| {
                format!("{} · {} · {}", i.name, i.category, i.description)
            }),
            section("Potenciadores", &self.powerups, |p| {
                let duration = if p.duration_s == 0 {
                    "Instantáneo".into()
                } else {
                    format!("{} s", p.duration_s)
                };
                format!("{} · {} · {duration}", p.effect.name, p.effect.description)
            }),
            section("Mejoras", &self.upgrades, |u| {
                format!(
                    "{} · {} · ${}",
                    u.effect.name, u.effect.description, u.price
                )
            }),
            section("Mutaciones", &self.mutations, |m| {
                format!(
                    "{} · {} · {}",
                    m.effect.name, m.category, m.effect.description
                )
            }),
            section("Enemigos", &self.enemies, |e| {
                format!(
                    "{} · {} PV · {} de daño · Oleada {} · {}",
                    e.name, e.health, e.damage, e.debut, e.behavior
                )
            }),
            section("Jefes", &self.bosses, |b| {
                format!(
                    "{} · {} PV · {} fases · {}",
                    b.name, b.health, b.phases, b.behavior
                )
            }),
            section("Oleadas", &self.waves, |w| {
                format!(
                    "{} · {} enemigos{} · {}",
                    w.number,
                    w.count,
                    if w.boss.is_some() { " + jefe" } else { "" },
                    w.description
                )
            }),
            section("Construcción", &self.constructions, |c| {
                format!(
                    "{} · {} · {} de chatarra",
                    c.name, c.description, c.scrap_cost
                )
            }),
            section("Máquinas", &self.interactables, |i| {
                format!("{} · {}", i.name, i.description)
            }),
            section("Mapas", &self.maps, |m| {
                format!("{} · {}", m.name, m.description)
            }),
            section("Modos", &self.modes, |m| {
                format!(
                    "{} · {} oleadas · Hasta {} jugadores",
                    m.name, m.waves, m.max_players
                )
            }),
        ]
    }
}
