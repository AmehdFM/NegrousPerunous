mod view;
use bevy::prelude::*;
pub use view::View;
pub const GOLD: u32 = 0xffb449;
pub const MINT: u32 = 0x50dfc3;
pub const WHITE: u32 = 0xf6efd7;
pub const PANEL: u32 = 0x172d32;
pub const MUTED: u32 = 0x95b6b6;

fn color(hex: u32) -> Color {
    Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

mod pool;
pub use pool::Pool;
pub mod atmosphere;
pub struct Canvas<'a, 'w, 's> {
    pub pool: &'a mut Pool,
    pub commands: &'a mut Commands<'w, 's>,
    pub scale: f32,
    pub depth: f32,
}
impl Canvas<'_, '_, '_> {
    fn at(&self, x: f32, y: f32, z: f32) -> Transform {
        Transform::from_xyz((x - 480.) * self.scale, (270. - y) * self.scale, z)
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, tint: u32) {
        self.depth += 0.001;
        let transform = self.at(x, y, self.depth);
        self.pool.sprite(
            self.commands,
            Sprite::from_color(color(tint), Vec2::new(w, h) * self.scale),
            transform,
        );
    }
    pub fn text(&mut self, x: f32, y: f32, label: impl ToString, size: f32, tint: u32) {
        let transform = self.at(x, y, if self.depth >= 3. { 5. } else { 2. });
        self.pool.text(
            self.commands,
            label.to_string(),
            transform,
            size * self.scale,
            tint,
        );
    }
    pub fn banner(&mut self, title: &str, sub: &str) {
        self.rect(480., 22., 910., 3., MINT);
        self.text(480., 58., title, 30., WHITE);
        self.text(480., 94., sub, 17., MINT);
    }
}
pub mod art;
impl Canvas<'_, '_, '_> {
    pub fn image(&mut self, x: f32, y: f32, w: f32, h: f32, texture: Handle<Image>, z: f32) {
        let transform = self.at(x, y, z);
        self.pool.sprite(
            self.commands,
            Sprite {
                image: texture,
                custom_size: Some(Vec2::new(w.abs(), h) * self.scale),
                flip_x: w < 0.,
                ..default()
            },
            transform,
        );
    }
}
pub mod combat;
pub mod defenses;
pub mod ordnance;
pub mod status;
