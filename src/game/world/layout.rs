use super::{OnceLock, Wall};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Door,
    Crate,
    Barrel,
    Oil,
    Grate,
    Steam,
    Spikes,
    Cache,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Object {
    pub kind: Kind,
    pub bounds: Wall,
    #[serde(default)]
    pub health: u32,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub(crate) stash: Option<[f32; 2]>,
}

impl Object {
    pub fn solid(&self) -> bool {
        self.kind == Kind::Door
            || (matches!(self.kind, Kind::Crate | Kind::Barrel) && self.health > 0)
    }

    pub fn contains(&self, position: [f32; 2], radius: f32) -> bool {
        self.bounds.entry(position, position, radius).is_some()
    }
}

#[derive(Deserialize)]
pub struct Layout {
    pub walls: Vec<Wall>,
    pub objects: Vec<Object>,
}

pub fn industrial() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| {
        ron::from_str(include_str!("../../../data/maps/industrial_07.ron"))
            .expect("valid industrial layout")
    })
}
