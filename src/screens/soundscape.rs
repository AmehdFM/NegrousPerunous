use super::*;

pub(super) fn update(sound: &Audio, a: &Arena, settings: &PlayerSettings, moved: bool) {
    let tick = a.tick_number;
    let volume = settings.effects_volume;
    for blast in a.ordnance.blasts.iter().filter(|b| b.age == 0).take(3) {
        sound.spatial(Cue::Explosion, volume, a.player, blast.position);
    }
    if let Some(trace) = a.traces.iter().find(|t| t.wall) {
        sound.spatial(Cue::Ricochet, volume / 2, a.player, trace.end);
    }
    if moved && tick.is_multiple_of(10) {
        sound.play(
            match a.environment.surface(a.player) {
                "oil" => Cue::Slosh,
                "metal" => Cue::Clang,
                _ => Cue::Step,
            },
            volume / 3,
        );
    }
    if tick.is_multiple_of(45) {
        sound.play(Cue::Vent, volume / 5);
        if let Some(enemy) = a
            .enemies
            .iter()
            .min_by_key(|e| Vec2::from(e.position).distance_squared(a.player.into()) as u32)
        {
            sound.spatial(Cue::Growl, volume * 2 / 3, a.player, enemy.position);
        }
    }
    if tick.is_multiple_of(15) {
        let beat = (tick / 15) as usize % 8;
        let pressure = a.enemies.len();
        if beat.is_multiple_of(2) || pressure >= 8 {
            let bass = [49, 98, 49, 73, 58, 116, 55, 82][beat];
            sound.play(Cue::Pulse(bass), settings.music_volume / 5);
        }
        if pressure >= 15 || a.enemies.iter().any(|e| e.boss) {
            sound.play(
                Cue::Pulse([147, 196, 147, 220, 174, 233, 165, 123][beat]),
                settings.music_volume / 8,
            );
        }
    }
}
