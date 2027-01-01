use super::*;
use Action::*;
use Page::*;

struct Layout<'a, 'b, 'w, 's> {
    canvas: &'a mut Canvas<'b, 'w, 's>,
    buttons: &'a mut Vec<(Rect, Action)>,
}
impl Layout<'_, '_, '_, '_> {
    fn button(&mut self, x: f32, y: f32, w: f32, label: &str, action: Action) {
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
                    .image(480., 270., 940., 506., art.floor.clone(), -3.);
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
                ui.canvas
                    .text(690., 444., "LAN   ·   Próximamente", 16., MUTED);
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
                ]
                .iter()
                .enumerate()
                {
                    ui.button(480., 147. + 64. * i as f32, 480., label, Setting(i as u8));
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
                ui.canvas.banner(
                    "SUPERVIVIENTES",
                    "Práctica individual   /   Elige un personaje",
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
            Camp => {
                let a = self.arena.as_ref().unwrap();
                let data = self.catalog.as_ref().unwrap();
                let weapon = data.weapons.iter().find(|w| w.id == a.weapon).unwrap();
                ui.canvas.banner(
                    &format!("PREPARACIÓN    /    OLEADA {:02}", a.wave),
                    &format!(
                        "$ {}    ·    {} chatarra    ·    {}    ·    Red {}",
                        a.cash,
                        a.defenses.scrap,
                        weapon.name,
                        if a.defenses.powered() {
                            "activa"
                        } else {
                            "apagada"
                        }
                    ),
                );
                for (i, (label, action)) in [
                    ("ARMERÍA", Navigate(Shop(0, 0))),
                    ("MEJORAS", Navigate(Shop(1, 0))),
                    (
                        if a.loot.active("clearance") {
                            "RULETA   $10"
                        } else {
                            "RULETA   $950"
                        },
                        Trade(2, 0),
                    ),
                    ("CAMBIAR ARMA", Switch),
                ]
                .into_iter()
                .enumerate()
                {
                    ui.button(234., 155. + 69. * i as f32, 360., label, action);
                }
                for (i, kind) in data.constructions.iter().enumerate() {
                    ui.button(
                        699.,
                        155. + 69. * i as f32,
                        404.,
                        &format!("{}   ·   {} chatarra", kind.name, kind.scrap_cost),
                        Navigate(Place(i)),
                    );
                }
                ui.canvas.text(
                    480.,
                    423.,
                    if self.message.is_empty() {
                        "Al llenar los espacios, las compras sustituyen el arma activa."
                    } else {
                        &self.message
                    },
                    17.,
                    GOLD,
                );
                ui.button(120., 488., 165., "SALIR", Navigate(Pause));
                ui.button(406., 488., 356., "Reparar generador · 10", Repair);
                ui.button(757., 488., 286., "INICIAR OLEADA", Resume);
            }
            Shop(category, page) => {
                let a = self.arena.as_ref().unwrap();
                let data = self.catalog.as_ref().unwrap();
                ui.canvas.banner(
                    &format!(
                        "{}   /   $ {}",
                        if category == 0 { "ARMERÍA" } else { "MEJORAS" },
                        a.cash
                    ),
                    if self.message.is_empty() {
                        "Toca una opción para comprarla"
                    } else {
                        &self.message
                    },
                );
                let offers: Vec<_> = if category == 0 {
                    data.weapons
                        .iter()
                        .enumerate()
                        .filter_map(|(i, w)| {
                            if let Price::Cash(price) = w.price {
                                Some((
                                    i,
                                    format!("{}   ·   ${}", w.name, price),
                                    format!(
                                        "Daño {} × {}   /   {} RPM",
                                        w.damage, w.pellets, w.rpm
                                    ),
                                ))
                            } else {
                                None
                            }
                        })
                        .collect()
                } else {
                    data.upgrades
                        .iter()
                        .enumerate()
                        .map(|(i, u)| {
                            (
                                i,
                                format!("{}   ·   ${}", u.effect.name, u.price),
                                u.effect.description.clone(),
                            )
                        })
                        .collect()
                };
                for (j, (index, name, details)) in offers.iter().skip(page * 6).take(6).enumerate()
                {
                    let x = 250. + 460. * (j % 2) as f32;
                    let y = 151. + 108. * (j / 2) as f32;
                    ui.button(x, y, 420., name, Trade(category, *index));
                    ui.canvas.text(
                        x,
                        y + 43.,
                        details,
                        15f32.min(665. / details.chars().count() as f32),
                        MUTED,
                    );
                }
                ui.button(157., 488., 230., "< CAMPAMENTO", Navigate(Camp));
                if page > 0 {
                    ui.button(
                        440.,
                        488.,
                        184.,
                        "ANTERIOR",
                        Navigate(Shop(category, page - 1)),
                    );
                }
                if offers.len() > (page + 1) * 6 {
                    ui.button(
                        761.,
                        488.,
                        230.,
                        "SIGUIENTE",
                        Navigate(Shop(category, page + 1)),
                    );
                }
            }
            Place(index) => {
                let a = self.arena.as_ref().unwrap();
                let kind = &self.catalog.as_ref().unwrap().constructions[index];
                ui.canvas.text(
                    480.,
                    46.,
                    format!("{}    /    Toca el suelo para construir", kind.name),
                    23.,
                    GOLD,
                );
                ui.canvas
                    .image(480., 270., 840., 350., art.floor.clone(), -3.);
                defenses::draw(ui.canvas, &a.defenses);
                ui.canvas.image(
                    480. + a.player[0],
                    270. - a.player[1],
                    42.,
                    42.,
                    art.characters[self.character].clone(),
                    1.,
                );
                ui.button(142., 490., 210., "CANCELAR", Navigate(Camp));
                ui.canvas.text(595., 490., &self.message, 16., WHITE);
            }
            Mutation => {
                let a = self.arena.as_ref().unwrap();
                ui.canvas.banner(
                    "ELIGE UNA MUTACIÓN",
                    "Una mejora gratuita para el resto de la partida",
                );
                for (i, id) in a.choices.iter().enumerate() {
                    let m = self
                        .catalog
                        .as_ref()
                        .unwrap()
                        .mutations
                        .iter()
                        .find(|m| m.effect.id == *id)
                        .unwrap();
                    let y = 164. + 124. * i as f32;
                    ui.button(480., y, 690., &m.effect.name, Choose(i));
                    ui.canvas
                        .text(480., y + 48., &m.effect.description, 17., GOLD);
                }
            }
            Pause => {
                ui.canvas
                    .banner("PAUSA", "Si abandonas se perderá la partida actual");
                let back = if self.arena.as_ref().unwrap().remaining_break_ticks > 0 {
                    Camp
                } else {
                    Playing
                };
                ui.button(480., 215., 380., "CONTINUAR", Navigate(back));
                ui.button(480., 320., 380., "ABANDONAR PARTIDA", Go(Home));
            }
            Playing => {
                super::gameplay::render(
                    ui.canvas,
                    art,
                    self.arena.as_ref().unwrap(),
                    self.character,
                    p.settings.reduced_effects,
                    &self.atmosphere,
                );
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
                ui.button(704., 39., 144., "CAMBIAR", Switch);
                ui.button(874., 39., 144., "PAUSA", Navigate(Pause));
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
                        252.,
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
                ui.back(Home);
            }
        }
    }
}
