use crate::integrations::audio::{Audio, Cue};
use crate::{
    app::storage::{Request, Storage},
    game::{arena::Arena, catalog::GameCatalog, models::*},
    presentation::*,
};
use bevy::prelude::*;
mod gameplay;
mod pages;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Loading,
    Error,
    Name,
    Home,
    Index,
    Category(usize, usize),
    Settings,
    History(usize),
    Select,
    Skills(usize),
    Camp,
    Shop(usize, usize),
    Place(usize),
    Mutation,
    Pause,
    Playing,
    Results,
}
#[derive(Clone, Copy)]
enum Action {
    Go(Page),
    Letter(char),
    Erase,
    Save,
    Setting(u8),
    Start(usize),
    Navigate(Page),
    Choose(usize),
    Trade(usize, usize),
    Repair,
    Switch,
    Resume,
    Retry,
    Skill(bool),
    Unlock(usize, usize),
}
#[derive(Resource)]
pub struct Menu {
    storage: Storage,
    sound: Audio,
    atmosphere: atmosphere::Atmosphere,
    catalog: Result<GameCatalog, String>,
    sections: Vec<(String, Vec<String>)>,
    history: Vec<MatchResult>,
    profile: Option<PlayerProfile>,
    draft: PlayerProfile,
    page: Page,
    next: Page,
    error: String,
    message: String,
    buttons: Vec<(Rect, Action)>,
    previous_size: Vec2,
    arena: Option<Arena>,
    character: usize,
    elapsed: f32,
    dirty: bool,
}
impl Menu {
    pub fn new(catalog: Result<GameCatalog, String>, storage: Storage) -> Self {
        let sections = catalog.as_ref().map(|c| c.sections()).unwrap_or_default();
        let mut menu = Self {
            storage,
            sound: Audio::start(),
            atmosphere: Default::default(),
            catalog,
            sections,
            history: vec![],
            profile: None,
            draft: PlayerProfile::new(""),
            page: Page::Loading,
            next: Page::Home,
            error: String::new(),
            message: String::new(),
            buttons: vec![],
            previous_size: Vec2::ZERO,
            arena: None,
            character: 0,
            elapsed: 0.,
            dirty: true,
        };
        menu.request(Request::Load, Page::Home);
        menu
    }
    fn request(&mut self, request: Request, next: Page) {
        self.next = next;
        self.page = Page::Loading;
        if self.storage.send.send(request).is_err() {
            self.error = "Almacenamiento no disponible".into();
            self.page = Page::Error;
        }
        self.dirty = true;
    }
    fn receive(&mut self) {
        let result = self.storage.receive.lock().unwrap().try_recv();
        match result {
            Ok(Ok((profile, history))) => {
                self.profile = profile;
                self.history = history;
                self.draft = self
                    .profile
                    .clone()
                    .unwrap_or_else(|| PlayerProfile::new(""));
                self.page = if self.profile.is_some() {
                    self.next
                } else {
                    Page::Name
                };
                if let Err(e) = &self.catalog {
                    self.page = Page::Error;
                    self.error = e.clone();
                }
            }
            Ok(Err(e)) => {
                self.page = Page::Error;
                self.error = e;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => {
                self.page = Page::Error;
                self.error = "Servicio de perfil interrumpido".into();
            }
        }
        self.dirty = true;
    }
    fn act(&mut self, action: Action) {
        self.dirty = true;
        let volume = self.draft.settings.effects_volume;
        if !matches!(action, Action::Trade(..) | Action::Resume) {
            self.sound.play(Cue::Click, volume);
        }
        match action {
            Action::Navigate(page) => {
                self.message.clear();
                self.page = page;
            }
            Action::Switch => self
                .arena
                .as_mut()
                .unwrap()
                .switch_weapon(self.catalog.as_ref().unwrap()),
            Action::Repair => {
                self.message = self
                    .arena
                    .as_mut()
                    .unwrap()
                    .defenses
                    .repair_generator()
                    .map(|_| "Generador reparado".into())
                    .unwrap_or_else(|e| e)
            }
            Action::Choose(index) => {
                self.arena
                    .as_mut()
                    .unwrap()
                    .select_mutation(self.catalog.as_ref().unwrap(), index);
                self.page = Page::Camp;
                self.message = "Mutación adquirida".into();
            }
            Action::Trade(category, index) => {
                let outcome = self.arena.as_mut().unwrap().trade(
                    self.catalog.as_ref().unwrap(),
                    category,
                    index,
                );
                self.sound.play(
                    if outcome.is_ok() {
                        Cue::Purchase
                    } else {
                        Cue::Click
                    },
                    volume,
                );
                self.message = outcome.unwrap_or_else(|e| e.to_string());
            }
            Action::Resume => {
                self.sound.play(Cue::Wave, volume);
                self.arena.as_mut().unwrap().resume();
                self.page = Page::Playing;
                self.elapsed = 0.;
                self.message.clear();
            }
            Action::Go(page) => {
                self.page = page;
                if let Some(profile) = &self.profile {
                    self.draft = profile.clone();
                }
                self.arena = None;
            }
            Action::Unlock(i, node) => {
                let tree = SkillTree::for_character(&self.catalog.as_ref().unwrap().characters[i]);
                let id = tree.nodes[node].id.clone();
                self.request(Request::Unlock(tree, id), Page::Skills(i));
            }
            Action::Skill(ultimate) => {
                if let Some(arena) = &mut self.arena {
                    if ultimate {
                        arena.ultimate();
                    } else {
                        arena.active();
                    }
                }
            }
            Action::Retry => self.request(Request::Load, Page::Home),
            Action::Letter(c) => {
                if self.draft.name.chars().count() < 16 {
                    self.draft.name.push(c);
                }
            }
            Action::Erase => {
                self.draft.name.pop();
            }
            Action::Save => {
                self.draft.name = self.draft.name.trim().into();
                if !self.draft.name.is_empty() {
                    self.request(Request::Save(Box::new(self.draft.clone())), Page::Home)
                }
            }
            Action::Setting(index) => {
                let s = &mut self.draft.settings;
                match index {
                    0 => s.music_volume = (s.music_volume + 10) % 110,
                    1 => s.effects_volume = (s.effects_volume + 10) % 110,
                    2 => s.aim_assist = !s.aim_assist,
                    3 => s.reduced_effects = !s.reduced_effects,
                    _ => s.target_fps = if s.target_fps == 60 { 30 } else { 60 },
                }
            }
            Action::Start(i) => {
                self.atmosphere = Default::default();
                self.character = i;
                self.elapsed = 0.;
                let catalog = self.catalog.as_ref().unwrap();
                let mut arena = Arena::new(catalog, i);
                if let Some(progress) = self.draft.characters.get(&catalog.characters[i].id) {
                    arena.abilities = crate::game::abilities::AbilityKit::with_progress(
                        catalog,
                        &catalog.characters[i].id,
                        progress,
                    )
                    .unwrap();
                }
                arena.cash = 1500;
                arena.prepare();
                self.arena = Some(arena);
                self.message.clear();
                self.page = Page::Camp;
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Controls<'w> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    touches: Res<'w, Touches>,
}
pub fn update(
    mut commands: Commands,
    mut menu: ResMut<Menu>,
    window: Single<&Window>,
    controls: Controls,
    art: Res<art::Art>,
    time: Res<Time>,
    mut pool: Local<Pool>,
) {
    let Controls {
        mouse,
        keys,
        touches,
    } = controls;
    let size = Vec2::new(window.width(), window.height());
    let scale = (size.x / 960.).min(size.y / 540.);
    if scale <= 0. {
        return;
    }
    let logical = |p: Vec2| (p - size / 2.) / scale + Vec2::new(480., 270.);
    if menu.page == Page::Loading {
        menu.receive();
    }
    let click = touches
        .iter_just_pressed()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            if mouse.just_pressed(MouseButton::Left) {
                window.cursor_position()
            } else {
                None
            }
        });
    if let Page::Place(index) = menu.page
        && let Some(point) = click.map(logical)
        && (95.0..445.0).contains(&point.y)
    {
        let model = menu.catalog.as_ref().unwrap().constructions[index].clone();
        let a = menu.arena.as_mut().unwrap();
        let result = a
            .defenses
            .place(&model, [point.x - 480., 270. - point.y], a.player);
        if result.is_ok() {
            menu.page = Page::Camp;
        }
        menu.message = result
            .map(|_| format!("{} instalada", model.name))
            .unwrap_or_else(|e| e);
        menu.dirty = true;
    } else if let Some(point) = click.map(logical)
        && let Some((_, action)) = menu
            .buttons
            .iter()
            .find(|(bounds, _)| bounds.contains(point))
            .copied()
    {
        menu.act(action);
    }
    if menu.page == Page::Playing {
        let fingers = touches.iter().map(|t| logical(t.position())).chain(
            window
                .cursor_position()
                .filter(|_| mouse.pressed(MouseButton::Left))
                .map(logical),
        );
        menu.play(
            time.delta_secs(),
            fingers,
            &keys,
            window.cursor_position().map(logical),
        );
    }
    if !menu.dirty && menu.previous_size == size {
        return;
    }
    menu.previous_size = size;
    menu.dirty = false;

    let mut canvas = Canvas {
        pool: &mut pool,
        depth: 0.,
        commands: &mut commands,
        scale,
    };
    menu.draw(&mut canvas, &art);
    pool.finish(&mut commands);
}
