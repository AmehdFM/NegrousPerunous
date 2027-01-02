use super::*;
use Action::*;
use Page::*;

pub(super) struct Layout<'a, 'b, 'w, 's> {
    pub(super) canvas: &'a mut Canvas<'b, 'w, 's>,
    pub(super) buttons: &'a mut Vec<(Rect, Action)>,
}
impl Layout<'_, '_, '_, '_> {
    pub(super) fn button(&mut self, x: f32, y: f32, w: f32, label: &str, action: Action) {
        let h = 54.;
        self.canvas.rect(x, y, w, h, PANEL);
        self.canvas.rect(
            x - w / 2. + 2.,
            y,
            4.,
            h,
            if matches!(action, Save | Start(_)) {
                GOLD
            } else {
                MINT
            },
        );
        self.canvas.text(
            x,
            y,
            label,
            20f32.min((w - 12.) / (label.chars().count() as f32 * 0.65)),
            WHITE,
        );
        self.buttons.push((
            Rect::from_center_size(Vec2::new(x, y), Vec2::new(w, h)),
            action,
        ));
    }
    fn back(&mut self, page: Page) {
        self.button(134., 484., 202., "< VOLVER", Go(page));
    }
    fn list(&mut self, lines: &[String], page: usize, view: impl Fn(usize) -> Page) {
        for (i, text) in lines.iter().skip(page * 5).take(5).enumerate() {
            let y = 147. + i as f32 * 63.;
            self.canvas.rect(480., y, 890., 58., PANEL);
            let mut words = String::new();
            let mut rows = vec![];
            for word in text.split_whitespace() {
                if words.len() + word.len() > 78 {
                    rows.push(words);
                    words = String::new();
                }
                if !words.is_empty() {
                    words.push(' ');
                }
                words.push_str(word);
            }
            rows.push(words);
            for (j, row) in rows.iter().enumerate() {
                self.canvas.text(
                    480.,
                    y + (j as f32 - (rows.len() - 1) as f32 * 0.5) * 21.,
                    row,
                    17.,
                    WHITE,
                );
            }
        }
        let pages = lines.len().div_ceil(5).max(1);
        self.canvas
            .text(485., 484., format!("{} / {pages}", page + 1), 20., GOLD);
        if page > 0 {
            self.button(335., 484., 142., "ANTERIOR", Go(view(page - 1)));
        }
        if page + 1 < pages {
            self.button(680., 484., 176., "SIGUIENTE", Go(view(page + 1)));
        }
    }
}
impl Menu {
    pub(super) fn draw(&mut self, c: &mut Canvas, art: &art::Art) {
        self.buttons.clear();
        let mut ui = Layout {
            canvas: c,
            buttons: &mut self.buttons,
        };
        let p = &self.draft;
        match self.page {
            Loading => ui
                .canvas
                .banner("NEGROUSPERUNOUS", "Cargando perfil local…"),
            Error => {
                ui.canvas.banner(
                    "NO SE PUDO CARGAR",
                    &self.error.chars().take(75).collect::<String>(),
                );
                ui.button(480., 290., 250., "REINTENTAR", Retry);
            }
            Page::Name => {
                ui.canvas
                    .banner("IDENTIFICACIÓN", "Elige tu nombre de superviviente");
                ui.canvas
                    .text(480., 139., format!("{}_", p.name), 27., GOLD);
                for (i, key) in "ABCDEFGHIJKLMNÑOPQRSTUVWXYZ0123456789".chars().enumerate() {
                    ui.button(
                        68. + (i % 13) as f32 * 68.,
                        210. + (i / 13) as f32 * 68.,
                        60.,
                        &key.to_string(),
                        Letter(key),
                    );
                }
                ui.button(860., 346., 146., "BORRAR", Erase);
                if !p.name.trim().is_empty() {
                    ui.button(689., 460., 342., "GUARDAR PERFIL", Save);
                }
                if self.profile.is_some() {
                    ui.back(Home);
                }
            }
            Home => {
                ui.canvas
                    .image(480., 270., 940., 506., art.floors[4].clone(), -3.);
                ui.canvas.rect(480., 270., 820., 430., 0x0c1a1e);
                ui.canvas.text(304., 127., "NEGROUS", 51., WHITE);
                ui.canvas.text(304., 180., "PERUNOUS", 51., GOLD);
                ui.canvas
                    .text(304., 230., "COMPLEJO INDUSTRIAL 07", 16., MINT);
                ui.canvas
                    .image(304., 326., 139., 139., art.characters[0].clone(), 1.);
                ui.canvas.text(
                    304.,
                    421.,
                    format!(
                        "{}   /   NIV. {}   /   {} XP",
                        p.name, p.level, p.experience
                    ),
                    17.,
                    WHITE,
                );
                for (i, (label, page)) in [
                    ("JUGAR   /   INDIVIDUAL", Select),
                    ("CATÁLOGO", Index),
                    ("MI PERFIL", Page::Name),
                    ("ESTADÍSTICAS Y LOGROS", History(0)),
                    ("AJUSTES", Settings),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.button(690., 127. + i as f32 * 67., 320., label, Go(page));
                }
                ui.button(690., 456., 320., "GUÍA DE CAMPO", Navigate(Guide(0, false)));
            }
            Index => {
                ui.canvas
                    .banner("CATÁLOGO", "Archivo del complejo   /   07");
                for (i, (title, items)) in self.sections.iter().enumerate() {
                    ui.button(
                        179. + (i % 3) as f32 * 301.,
                        147. + (i / 3) as f32 * 64.,
                        286.,
                        &format!("{title}  ·  {}", items.len()),
                        Go(Category(i, 0)),
                    );
                }
                ui.back(Home);
            }
            Category(i, page) => {
                let (title, lines) = &self.sections[i];
                ui.canvas.banner(&title.to_uppercase(), "CATÁLOGO");
                ui.list(lines, page, |n| Category(i, n));
                ui.back(Index);
            }
            Settings => {
                let s = &p.settings;
                ui.canvas
                    .banner("AJUSTES", "Preferencias locales   /   Toca para cambiar");
                let toggle = |on| if on { "Sí" } else { "No" };
                for (i, label) in [
                    format!("Música   {} %", s.music_volume),
                    format!("Sonido   {} %", s.effects_volume),
                    format!("Ayuda de apuntado   {}", toggle(s.aim_assist)),
                    format!("Reducir efectos   {}", toggle(s.reduced_effects)),
                    format!("Objetivo   {} FPS", s.target_fps),
                    format!(
                        "Calidad   {}",
                        ["Baja", "Media", "Alta", "Ultra"][s.graphics_quality as usize]
                    ),
                    format!("Daño flotante   {}", toggle(s.damage_numbers)),
                    format!("Mostrar FPS   {}", toggle(s.show_fps)),
                    format!("Joysticks dinámicos   {}", toggle(s.dynamic_joysticks)),
                    format!("Tamaño   {} %", s.joystick_size),
                    format!(
                        "Posición   {}",
                        ["Exterior", "Centro", "Interior"][s.joystick_position as usize]
                    ),
                    format!("Sensibilidad   {} %", s.sensitivity),
                ]
                .iter()
                .enumerate()
                {
                    ui.button(
                        253. + 454. * (i % 2) as f32,
                        136. + 57. * (i / 2) as f32,
                        438.,
                        label,
                        Setting(i as u8),
                    );
                }
                ui.back(Home);
                ui.button(800., 484., 228., "GUARDAR", Save);
            }
            History(page) => {
                let s = &p.statistics;
                ui.canvas.banner(
                    "REGISTRO",
                    &format!(
                        "Partidas {}    Victorias {}    Bajas {}    Récord {}    Logros {}",
                        s.matches,
                        s.victories,
                        s.kills,
                        s.highest_wave,
                        p.achievements.len()
                    ),
                );
                let mut rows: Vec<_> = p
                    .achievements
                    .iter()
                    .map(|a| format!("Logro  ·  {}", a.0))
                    .collect();
                rows.extend(self.history.iter().map(|m| {
                    format!(
                        "{}   ·   Oleada {}   ·   {} bajas   ·   +{} XP",
                        if m.victory { "Victoria" } else { "Derrota" },
                        m.wave,
                        m.kills,
                        m.experience()
                    )
                }));
                if rows.is_empty() {
                    rows.push("Aún no has completado una partida.".into());
                }
                ui.list(&rows, page, History);
                ui.back(Home);
            }
            Select => {
                let (modifier, description) = match self.modifier {
                    Modifier::Standard => {
                        ("Estándar", "Elige un personaje o ajusta la partida abajo")
                    }
                    Modifier::Frenzy => ("Frenesí", "25 % más enemigos y 15 % más ingresos"),
                    Modifier::Scavenger => {
                        ("Carroñero", "25 % menos ingresos y 10 % menos vida enemiga")
                    }
                };
                ui.canvas.banner("SUPERVIVIENTES", description);
                ui.button(
                    400.,
                    484.,
                    290.,
                    &format!("Dificultad · {}", level_name(self.level)),
                    CycleLevel,
                );
                ui.button(
                    750.,
                    484.,
                    350.,
                    &format!("Modificador · {modifier}"),
                    CycleModifier,
                );
                for (i, character) in self.catalog.as_ref().unwrap().characters.iter().enumerate() {
                    let x = 180. + (i % 3) as f32 * 300.;
                    let y = 161. + (i / 3) as f32 * 161.;
                    ui.canvas
                        .image(x, y, 92., 92., art.characters[i].clone(), 1.);
                    ui.button(
                        x,
                        y + 78.,
                        260.,
                        &format!("{} · {} PV", character.name, character.health),
                        Go(Skills(i)),
                    );
                }
                ui.back(Home);
            }
            Skills(i) => {
                let character = &self.catalog.as_ref().unwrap().characters[i];
                let progress = p.characters.get(&character.id).cloned().unwrap_or_default();
                let tree = SkillTree::for_character(character);
                let points = (progress.level() - 1).saturating_sub(progress.skills.len() as u32);
                ui.canvas.banner(
                    &character.name.to_uppercase(),
                    &format!(
                        "Nivel {}    /    {} XP    /    {} puntos disponibles",
                        progress.level(),
                        progress.experience,
                        points
                    ),
                );
                ui.canvas
                    .image(480., 170., 112., 112., art.characters[i].clone(), 1.);
                for (index, node) in tree.nodes.iter().enumerate() {
                    let x = 172. + 308. * (index / 2) as f32;
                    let y = 274. + 91. * (index % 2) as f32;
                    let ability = self
                        .catalog
                        .as_ref()
                        .unwrap()
                        .abilities
                        .iter()
                        .find(|a| a.id == character.abilities[index / 2])
                        .unwrap();
                    let title = &format!(
                        "{} {}",
                        ability.name,
                        if index % 2 == 0 { "I" } else { "II" }
                    );
                    if progress.clone().unlock(&tree, &node.id) {
                        ui.button(x, y, 282., title, Action::Unlock(i, index));
                    } else {
                        ui.canvas.text(x, y - 10., title, 15., WHITE);
                        let label = if progress.skills.contains(&node.id) {
                            "Activo".into()
                        } else {
                            format!("Nivel {} · 1 punto", node.required_level)
                        };
                        ui.canvas.text(x, y + 15., label, 16., MUTED);
                    }
                }
                ui.back(Select);
                ui.button(717., 484., 346., "COMENZAR", Start(i));
            }
            Guide(index, paused) => {
                let chapters = [
                    (
                        "01   /   SOBREVIVE",
                        [
                            (
                                "MOVIMIENTO",
                                "Izquierda para moverte, estira para correr. Derecha para disparar. ESQUIVAR usa energía.",
                            ),
                            (
                                "EQUIPO",
                                "Elige granada, apunta y pulsa LANZAR. Usa placas y botiquines desde EQUIPO.",
                            ),
                            (
                                "HABILIDADES",
                                "Q se recupera con el tiempo. Consigue bajas para cargar la definitiva E.",
                            ),
                        ],
                    ),
                    (
                        "02   /   EXPLORA",
                        [
                            (
                                "RULETA",
                                "Busca la caja activa. Paga, espera el sorteo y recoge el arma antes del cierre.",
                            ),
                            (
                                "RUTAS",
                                "Acércate a una puerta para pagar el acceso. Rompe cajas para descubrir reservas.",
                            ),
                            (
                                "PELIGROS",
                                "Evita pinchos y vapor. Dispara a los barriles rojos desde lejos para encadenar explosiones.",
                            ),
                        ],
                    ),
                    (
                        "03   /   FORTIFICA",
                        [
                            (
                                "PLANOS",
                                "Pulsa CONSTRUIR, elige con las flechas y apunta. Verde indica un sitio válido.",
                            ),
                            (
                                "DEFENSAS",
                                "Usa GIRAR antes de instalar. Apunta cerca de una defensa para mejorarla o desmontarla.",
                            ),
                            (
                                "ENERGÍA",
                                "Construye un generador por sector y repón combustible con chatarra.",
                            ),
                        ],
                    ),
                ];
                let (title, rows) = chapters[index];
                ui.canvas.banner("GUÍA DE CAMPO", title);
                for (i, (label, body)) in rows.into_iter().enumerate() {
                    let y = 163. + i as f32 * 102.;
                    ui.canvas.rect(480., y + 14., 866., 86., PANEL);
                    ui.canvas.rect(48., y + 14., 4., 86., MINT);
                    ui.canvas.text(480., y, label, 18., GOLD);
                    ui.canvas.text(480., y + 31., body, 15., WHITE);
                }
                ui.button(
                    150.,
                    484.,
                    218.,
                    "CERRAR",
                    Navigate(if paused { Pause } else { Home }),
                );
                if index > 0 {
                    ui.button(
                        480.,
                        484.,
                        210.,
                        "ANTERIOR",
                        Navigate(Guide(index - 1, paused)),
                    );
                }
                if index < 2 {
                    ui.button(
                        810.,
                        484.,
                        218.,
                        "SIGUIENTE",
                        Navigate(Guide(index + 1, paused)),
                    );
                }
            }
            Pause => {
                ui.canvas
                    .banner("PAUSA", "Si abandonas se perderá la partida actual");
                ui.button(480., 215., 380., "CONTINUAR", Navigate(Playing));
                ui.button(480., 298., 380., "GUÍA DE CAMPO", Navigate(Guide(0, true)));
                ui.button(480., 381., 380., "ABANDONAR PARTIDA", Go(Home));
            }
            Playing => {
                super::gameplay::render(
                    ui.canvas,
                    art,
                    self.arena.as_ref().unwrap(),
                    self.character,
                    &p.settings,
                    &self.atmosphere,
                );
                self.gamepad.draw(ui.canvas, &p.settings);
                let energy = self.arena.as_ref().unwrap().stamina.remaining;
                ui.button(853., 506., 174., "ESQUIVAR", Dodge);
                if energy > 0 {
                    let w = 174. * energy as f32 / 120.;
                    ui.canvas.rect(
                        766. + w / 2.,
                        479.,
                        w,
                        4.,
                        if energy >= 40 { MINT } else { GOLD },
                    );
                }
                let kit = &self.arena.as_ref().unwrap().abilities;
                ui.button(
                    280.,
                    489.,
                    136.,
                    &format!("Q · {} s", kit.cooldown_ms().div_ceil(1000)),
                    Skill(false),
                );
                ui.button(
                    680.,
                    489.,
                    136.,
                    &format!("E · {} %", kit.charge()),
                    Skill(true),
                );
                let arena = self.arena.as_ref().unwrap();
                ui.field_controls(arena, self.catalog.as_ref().unwrap(), self.tool);
                if self.message_seconds > 0. && !self.message.is_empty() {
                    let y = if matches!(self.tool, Tool::Build(_)) {
                        194.
                    } else {
                        151.
                    };
                    ui.canvas.rect(480., y, 470., 25., PANEL);
                    ui.canvas.text(
                        480.,
                        y,
                        &self.message,
                        16f32.min(695. / self.message.chars().count() as f32),
                        GOLD,
                    );
                }
            }
            Results => {
                if let Some(m) = self.history.first() {
                    ui.canvas.banner(
                        if m.victory {
                            "VICTORIA"
                        } else {
                            "FIN DE PARTIDA"
                        },
                        "Registro guardado",
                    );
                    ui.canvas.text(
                        480.,
                        155.,
                        format!(
                            "Oleada {}    /    {} bajas    /    +{} XP",
                            m.wave,
                            m.kills,
                            m.experience()
                        ),
                        25.,
                        GOLD,
                    );
                }
                if let Some(a) = &self.arena {
                    let seconds = a.tick_number / crate::game::session::TICKS_PER_SECOND;
                    for (i, (value, label)) in [
                        (format!("{:02}:{:02}", seconds / 60, seconds % 60), "TIEMPO"),
                        (a.total_shots.to_string(), "ATAQUES"),
                        (a.critical_kills.to_string(), "BAJAS CRÍTICAS"),
                        (
                            format!("{}/9", a.explored.iter().filter(|x| **x).count()),
                            "SECTORES",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let x = 171. + i as f32 * 206.;
                        ui.canvas.rect(x, 247., 190., 92., PANEL);
                        ui.canvas.text(x, 232., value, 24., WHITE);
                        ui.canvas.text(x, 267., label, 15., MINT);
                    }
                    ui.canvas.text(480., 337., "ÚLTIMAS BAJAS", 16., MUTED);
                    let recent = a
                        .recent_kills
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join("   /   ");
                    ui.canvas.text(
                        480.,
                        375.,
                        if recent.is_empty() {
                            "Sin bajas"
                        } else {
                            &recent
                        },
                        17.,
                        WHITE,
                    );
                    ui.button(790., 484., 250., "VOLVER A JUGAR", Go(Select));
                }
                ui.back(Home);
            }
        }
    }
}

impl Layout<'_, '_, '_, '_> {
    fn field_controls(&mut self, a: &Arena, data: &GameCatalog, tool: Tool) {
        const Y: f32 = 63.;
        self.button(892., Y, 112., "PAUSA", Navigate(Pause));
        if !matches!(tool, Tool::Field) || a.stations.near(a.player) != Some(Station::Roulette) {
            use crate::game::session::TICKS_PER_SECOND;
            let stations = &a.stations;
            if stations.offer.is_some() {
                let seconds = stations.offer_ticks.div_ceil(TICKS_PER_SECOND);
                self.canvas.text(
                    480.,
                    177.,
                    format!("Recoger en la caja · {seconds} s"),
                    16.,
                    GOLD,
                );
            } else if stations.spin_ticks > 0 {
                let seconds = stations.spin_ticks.div_ceil(TICKS_PER_SECOND);
                self.canvas
                    .text(480., 177., format!("Sorteo · {seconds} s"), 16., GOLD);
            }
        }
        match tool {
            Tool::Field => {
                self.button(30., 245., 56., "EQUIPO", Panel(Tool::Gear));
                self.button(88., Y, 155., "CONSTRUIR", Panel(Tool::Build(0)));
                self.button(236., Y, 124., "CAMBIAR", Switch);
                let pending = !a.choices.is_empty();
                if pending {
                    self.button(745., Y, 154., "MUTACIÓN", Panel(Tool::Mutate));
                }
                let right = if pending { 660. } else { 828. };
                if let Some(price) = a.environment.door_price(a.player) {
                    self.button(
                        (307. + right) * 0.5,
                        Y,
                        right - 307.,
                        &format!("Abrir puerta   ·   ${price}"),
                        OpenDoor,
                    );
                } else {
                    self.contextual(a, data, 307., right);
                }
            }
            Tool::Gear => {
                self.button(66., Y, 110., "CERRAR", Panel(Tool::Field));
                self.button(
                    245.,
                    Y,
                    222.,
                    &format!("Granada  ×{}", a.gear.grenades),
                    Panel(Tool::Throw),
                );
                self.button(
                    477.,
                    Y,
                    222.,
                    &format!("Botiquín  ×{}", a.gear.medkits),
                    Use(GearItem::Medkit),
                );
                self.button(
                    709.,
                    Y,
                    222.,
                    &format!("Placa  ×{}", a.gear.plates),
                    Use(GearItem::Plate),
                );
            }
            Tool::Throw => {
                self.button(91., Y, 160., "CANCELAR", Panel(Tool::Field));
                self.canvas
                    .text(355., Y, "Apunta con el control derecho", 17., WHITE);
                self.button(
                    690.,
                    Y,
                    260.,
                    &format!("LANZAR   ×{}", a.gear.grenades),
                    Use(GearItem::Frag),
                );
                let view = View::follow(a.player);
                let path = a.frag_path();
                for &point in path.iter().step_by(3) {
                    if view.visible(point, -3.) {
                        let p = view.screen(point);
                        self.canvas.rect(p.x, p.y, 5., 5., GOLD);
                    }
                }
                if let Some(&end) = path.last() {
                    let p = view.screen(end);
                    let center = p.clamp(Vec2::new(74., 110.), Vec2::new(886., 430.));
                    if view.visible(end, -14.) {
                        for i in 0..12 {
                            let dot = center
                                + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.) * 11.;
                            self.canvas.rect(dot.x, dot.y, 4., 4., GOLD);
                        }
                    } else {
                        self.canvas.text(center.x, center.y, "!", 22., GOLD);
                    }
                }
            }
            Tool::Build(index) => super::build::draw(self, a, data, index),
            Tool::Perks(index) => {
                let total = data.upgrades.len();
                self.button(66., Y, 110., "CERRAR", Panel(Tool::Field));
                if let Some(upgrade) = data.upgrades.get(index) {
                    self.button(
                        167.,
                        Y,
                        72.,
                        "<",
                        Panel(Tool::Perks((index + total - 1) % total)),
                    );
                    self.button(790., Y, 72., ">", Panel(Tool::Perks((index + 1) % total)));
                    let label = if a.perks.has(&upgrade.effect.id) {
                        format!("{}   ·   En uso", upgrade.effect.name)
                    } else {
                        format!("{}   ·   ${}", upgrade.effect.name, upgrade.price)
                    };
                    self.button(478., Y, 530., &label, Interact(StationAction::Perk(index)));
                    self.canvas
                        .text(480., 105., &upgrade.effect.description, 15., GOLD);
                }
            }
            Tool::Mutate => {
                self.button(66., Y, 110., "CERRAR", Panel(Tool::Field));
                for (i, id) in a.choices.iter().take(3).enumerate() {
                    if let Some(m) = data.mutations.iter().find(|m| m.effect.id == *id) {
                        let x = 244. + 235. * i as f32;
                        self.button(x, Y, 224., &m.effect.name, Choose(i));
                        self.canvas.text(
                            x,
                            105.,
                            &m.effect.description,
                            14f32.min(340. / m.effect.description.chars().count() as f32),
                            GOLD,
                        );
                    }
                }
            }
        }
    }

    fn contextual(&mut self, a: &Arena, data: &GameCatalog, left: f32, right: f32) {
        use crate::game::{
            economy::{AMMO_COST, ARMOR_COST, ROULETTE_COST, SALE_COST, UPGRADE_COSTS},
            session::TICKS_PER_SECOND,
        };
        let x = (left + right) / 2.;
        let width = right - left;
        let current = &a.loadout[a.slot];
        let nearby = a.stations.near(a.player);
        let stations = &a.stations;
        let pickup_seconds = stations.offer_ticks.div_ceil(TICKS_PER_SECOND);
        let spin_seconds = stations.spin_ticks.div_ceil(TICKS_PER_SECOND);
        let (label, action) = match nearby {
            Some(Station::Roulette) => {
                if let Some(item) = &stations.offer {
                    let name = data
                        .weapons
                        .iter()
                        .find(|w| w.id == item.weapon_id)
                        .map_or("Arma", |w| w.name.as_str());
                    let rarity = data
                        .rarities
                        .iter()
                        .find(|r| r.id == item.rarity_id)
                        .map_or("", |r| r.name.as_str());
                    let accept_width = width - 112.;
                    self.button(
                        left + accept_width / 2.,
                        63.,
                        accept_width,
                        &format!("Tomar {name} · {pickup_seconds} s"),
                        Interact(StationAction::Accept),
                    );
                    self.button(
                        right - 52.,
                        63.,
                        104.,
                        "RECHAZAR",
                        Interact(StationAction::Reject),
                    );
                    self.canvas.text(
                        x,
                        105.,
                        format!("{rarity}  ·  {} modificadores", item.modifiers.len()),
                        16.,
                        GOLD,
                    );
                    return;
                }
                if spin_seconds > 0 {
                    self.canvas
                        .text(x, 63., format!("Sorteo · {spin_seconds} s"), 18., GOLD);
                    return;
                }
                let cost = if a.loot.active("clearance") {
                    SALE_COST
                } else {
                    ROULETTE_COST
                };
                (
                    format!("Ruleta  ${cost}  ·  {} tiradas", stations.remaining),
                    Interact(StationAction::Spin),
                )
            }
            Some(Station::Ammo) => (
                format!("Munición   ·   ${AMMO_COST}"),
                Interact(StationAction::Ammo),
            ),
            Some(Station::Armor) => (
                format!("Armadura   ·   ${ARMOR_COST}"),
                Interact(StationAction::Armor),
            ),
            Some(Station::Weapons) => {
                let Some(cost) = UPGRADE_COSTS.get(usize::from(current.level)) else {
                    self.canvas.text(x, 63., "Arma al máximo", 18., MINT);
                    return;
                };
                (
                    format!("Arma nivel {}   ·   ${cost}", current.level + 1),
                    Interact(StationAction::Upgrade),
                )
            }
            Some(Station::Perks) => ("Mejoras personales".to_owned(), Panel(Tool::Perks(0))),
            None => {
                use crate::game::{economy::BOXES, exploration::NAMES, world::sector_index};
                let here = NAMES[sector_index(a.player)];
                let target = NAMES[sector_index(BOXES[stations.active])];
                self.canvas.text(x, 52., here, 17., WHITE);
                let hint = if a.defenses.powered_at(a.player) {
                    format!("Ruleta en {target}")
                } else {
                    "Sin energía · Repara el generador".into()
                };
                self.canvas.text(x, 74., hint, 15., GOLD);
                return;
            }
        };
        self.button(x, 63., width, &label, action);
    }
}
