use bevy::prelude::*;

#[derive(Default)]
pub struct Pool {
    sprites: Vec<Entity>,
    labels: Vec<(Entity, String, Vec3, f32, u32)>,
    next_sprite: usize,
    next_label: usize,
}
impl Pool {
    pub fn sprite(&mut self, commands: &mut Commands, sprite: Sprite, transform: Transform) {
        if let Some(&entity) = self.sprites.get(self.next_sprite) {
            commands.entity(entity).insert((sprite, transform));
        } else {
            self.sprites.push(commands.spawn((sprite, transform)).id());
        }
        self.next_sprite += 1;
    }
    pub fn text(
        &mut self,
        commands: &mut Commands,
        label: String,
        transform: Transform,
        size: f32,
        tint: u32,
    ) {
        let index = self.next_label;
        self.next_label += 1;
        let id = if let Some((id, old, at, px, rgb)) = self.labels.get(index) {
            if *old == label && *at == transform.translation && *px == size && *rgb == tint {
                return;
            }
            *id
        } else {
            commands.spawn_empty().id()
        };
        commands.entity(id).insert((
            Text2d::new(label.clone()),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(super::color(tint)),
            transform,
        ));
        let record = (id, label, transform.translation, size, tint);
        if index < self.labels.len() {
            self.labels[index] = record;
        } else {
            self.labels.push(record);
        }
    }
    pub fn finish(&mut self, commands: &mut Commands) {
        for id in self.sprites.drain(self.next_sprite..) {
            commands.entity(id).despawn();
        }
        for (id, ..) in self.labels.drain(self.next_label..) {
            commands.entity(id).despawn();
        }
        self.next_sprite = 0;
        self.next_label = 0;
    }
}
