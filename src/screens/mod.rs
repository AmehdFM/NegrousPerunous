use crate::game::economy::{Station, StationAction};
use crate::game::gear::Item as GearItem;
use crate::game::waves::{Level, Modifier};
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
    Pause,
    Playing,
    Results,
}
#[derive(Clone, Copy)]
enum Tool {
    Field,
    Gear,
    Throw,
    Build(usize),
    Perks(usize),
    Mutate,
}
#[derive(Clone, Copy)]
enum Action {
    Go(Page),
    Letter(char),
    Erase,
    Save,
    Setting(u8),
    CycleLevel,
    CycleModifier,
    Start(usize),
    Navigate(Page),
    Choose(usize),
    Interact(StationAction),
    Panel(Tool),
    Use(GearItem),
    Construct(usize),
    Repair,
    Switch,
    Retry,
    Skill(bool),
    Unlock(usize, usize),
}
#[derive(Resource)]
pub struct Menu {
    storage: Storage,
    sound: Audio,
    atmosphere: atmosphere::Atmosphere,
    gamepad: gameplay::GamepadHud,
    catalog: Result<GameCatalog, String>,
    sections: Vec<(String, Vec<String>)>,
    history: Vec<MatchResult>,
    profile: Option<PlayerProfile>,
    draft: PlayerProfile,
    page: Page,
    next: Page,
    error: String,
    message: String,
    message_seconds: f32,
    tool: Tool,
    wait_for_aim_release: bool,
    buttons: Vec<(Rect, Action)>,
    previous_size: Vec2,
    arena: Option<Arena>,
    character: usize,
    level: Level,
    modifier: Modifier,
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
            gamepad: Default::default(),
            catalog,
            sections,
            history: vec![],
            profile: None,
            draft: PlayerProfile::new(""),
            page: Page::Loading,
            next: Page::Home,
            error: String::new(),
            message: String::new(),
            message_seconds: 0.,
            tool: Tool::Field,
            wait_for_aim_release: false,
            buttons: vec![],
            previous_size: Vec2::ZERO,
            arena: None,
            character: 0,
            level: Level::Normal,
            modifier: Modifier::Standard,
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
        if !matches!(action, Action::Interact(_)) {
            self.sound.play(Cue::Click, volume);
        }
        self.message_seconds = 2.;
        self.message.clear();
        match action {
            Action::Navigate(page) => {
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
                    .repair_generator()
                    .map(|_| "Generador reparado".into())
                    .unwrap_or_else(|e| e)
            }
            Action::Choose(index) => {
                self.arena
                    .as_mut()
                    .unwrap()
                    .select_mutation(self.catalog.as_ref().unwrap(), index);
                self.tool = Tool::Field;
                self.message = "Mutación adquirida".into();
            }
            Action::Panel(tool) => {
                if matches!(self.tool, Tool::Throw) {
                    self.wait_for_aim_release = true;
                }
                self.tool = tool;
            }
            Action::Use(item) => {
                let result = self.arena.as_mut().unwrap().use_item(item);
                if result.is_ok() {
                    self.wait_for_aim_release = matches!(self.tool, Tool::Throw);
                    self.tool = Tool::Field;
                } else if matches!(item, GearItem::Frag) {
                    self.wait_for_aim_release = true;
                    self.tool = Tool::Gear;
                }
                self.message = result.unwrap_or_else(|reason| reason);
            }
            Action::Construct(index) => {
                let arena = self.arena.as_mut().unwrap();
                let model = &self.catalog.as_ref().unwrap().constructions[index];
                let point = gameplay::build_target(arena);
                self.message = match arena.build(model, point) {
                    Ok(()) => {
                        self.tool = Tool::Field;
                        format!("{} instalada", model.name)
                    }
                    Err(e) => e,
                };
            }
            Action::Interact(action) => {
                let arena = self.arena.as_mut().unwrap();
                let result = arena.interact(self.catalog.as_ref().unwrap(), action);
                self.sound.play(
                    if result.is_ok() {
                        Cue::Purchase
                    } else {
                        Cue::Click
                    },
                    volume,
                );
                self.message = result.unwrap_or_else(|e| e.to_string());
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
                    4 => s.target_fps = if s.target_fps == 60 { 30 } else { 60 },
                    5 => s.graphics_quality = (s.graphics_quality + 1) % 4,
                    6 => s.damage_numbers = !s.damage_numbers,
                    7 => s.show_fps = !s.show_fps,
                    8 => s.dynamic_joysticks = !s.dynamic_joysticks,
                    9 => {
                        s.joystick_size = if s.joystick_size >= 125 {
                            75
                        } else {
                            s.joystick_size + 25
                        }
                    }
                    10 => s.joystick_position = (s.joystick_position + 1) % 3,
                    11 => {
                        s.sensitivity = if s.sensitivity >= 150 {
                            50
                        } else {
                            s.sensitivity + 25
                        }
                    }
                    _ => (),
                }
            }
            Action::CycleLevel => self.level = self.level.next(),
            Action::CycleModifier => self.modifier = self.modifier.next(),
            Action::Start(i) => {
                self.atmosphere = Default::default();
                self.gamepad = Default::default();
                self.wait_for_aim_release = false;
                self.character = i;
                self.elapsed = 0.;
                let catalog = self.catalog.as_ref().unwrap();
                let mut arena = Arena::configured(catalog, i, self.level, self.modifier);
                if let Some(progress) = self.draft.characters.get(&catalog.characters[i].id) {
                    arena.abilities = crate::game::abilities::AbilityKit::with_progress(
                        catalog,
                        &catalog.characters[i].id,
                        progress,
                    )
                    .unwrap();
                }
                self.tool = Tool::Field;
                self.arena = Some(arena);
                self.message.clear();
                self.page = Page::Playing;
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
    time: Res<Time<Real>>,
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
    if let Some(point) = click.map(logical)
        && let Some((_, action)) = menu
            .buttons
            .iter()
            .find(|(bounds, _)| bounds.contains(point))
            .copied()
    {
        menu.act(action);
    }
    if menu.page == Page::Playing {
        let fingers = touches
            .iter()
            .map(|t| (logical(t.start_position()), logical(t.position()), true))
            .chain(
                window
                    .cursor_position()
                    .filter(|_| mouse.pressed(MouseButton::Left) && touches.iter().next().is_none())
                    .map(|p| (logical(p), logical(p), false)),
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

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Fácil",
        Level::Normal => "Normal",
        Level::Hard => "Difícil",
    }
}
