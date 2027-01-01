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
            Playing => {
                super::gameplay::render(
                    ui.canvas,
                    art,
                    self.arena.as_ref().unwrap(),
                    self.character,
                    p.settings.reduced_effects,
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
                ui.button(874., 39., 144., "SALIR", Go(Home));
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
