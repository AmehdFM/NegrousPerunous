use super::*;
use crate::game::construction::{Service, direction};

#[derive(Clone, Copy)]
pub(super) enum Command {
    Rotate,
    Place(usize),
    Service([f32; 2], Service),
}

impl Menu {
    pub(super) fn apply_build(&mut self, command: Command) {
        let a = self.arena.as_mut().unwrap();
        self.message = match command {
            Command::Rotate => {
                a.defenses.rotate_plan();
                String::new()
            }
            Command::Place(index) => {
                let item = &self.catalog.as_ref().unwrap().constructions[index];
                match a.build(item, gameplay::build_target(a)) {
                    Ok(()) => {
                        self.tool = Tool::Field;
                        self.wait_for_aim_release = true;
                        format!("Instalado · {}", item.name)
                    }
                    Err(e) => e,
                }
            }
            Command::Service(position, action) => a.service(position, action).unwrap_or_else(|e| e),
        };
    }
}

pub(super) fn draw(ui: &mut pages::Layout, a: &Arena, data: &GameCatalog, index: usize) {
    let y = 63.;
    let total = data.constructions.len();
    let item = &data.constructions[index];
    ui.button(66., y, 110., "CERRAR", Action::Panel(Tool::Field));
    for (x, label, i) in [
        (167., "<", (index + total - 1) % total),
        (790., ">", (index + 1) % total),
    ] {
        ui.button(x, y, 72., label, Action::Panel(Tool::Build(i)));
    }
    ui.button(270., y, 114., "GIRAR", Action::Build(Command::Rotate));
    ui.button(
        540.,
        y,
        406.,
        &format!("{} · {} chatarra", item.name, item.scrap_cost),
        Action::Build(Command::Place(index)),
    );
    let point = gameplay::build_target(a);
    let view = View::follow(a.player);
    let blocked = a.check_build(item, point).err();
    let tint = if blocked.is_some() { 0xff6052 } else { MINT };
    if view.visible(point, -20.) {
        let p = view.screen(point);
        for dx in [-15., 15.] {
            for dy in [-15., 15.] {
                ui.canvas.rect(p.x + dx, p.y + dy, 6., 6., tint);
            }
        }
        let [dx, dy] = direction(a.defenses.rotation);
        for i in 0..5 {
            let len = i as f32 * 4.;
            ui.canvas.rect(
                p.x + dx * len,
                p.y - dy * len,
                if i == 4 { 8. } else { 3. },
                if i == 4 { 8. } else { 3. },
                tint,
            );
        }
    }
    let label = blocked.as_deref().unwrap_or_else(|| {
        if item.needs_power && !a.defenses.powered_at(point) {
            "Sin energía · instala un generador"
        } else {
            "Disponible · apunta para colocar"
        }
    });
    ui.canvas.rect(480., 410., 410., 26., PANEL);
    ui.canvas.text(480., 410., label, 15., tint);
    let Some(s) = a.nearby_defense(point) else {
        return;
    };
    let generator = s.id == "generator";
    let name = data
        .constructions
        .iter()
        .find(|item| item.id == s.id || generator && item.id == "generator_kit")
        .map_or("Defensa", |item| item.name.as_str());
    let mut info = format!(
        "{name} · Nv. {} · {}/{} PV",
        s.level, s.health, s.max_health
    );
    if generator {
        info.push_str(&format!(" · {} s", s.fuel));
    }
    ui.canvas.rect(480., 163., 478., 24., PANEL);
    ui.canvas.text(480., 163., info, 15., WHITE);
    let p = view.screen(s.position);
    ui.canvas.rect(p.x, p.y + 24., 22., 3., GOLD);
    let mut button = |x, w, label: &str, service| {
        ui.button(
            x,
            122.,
            w,
            label,
            Action::Build(Command::Service(s.position, service)),
        )
    };
    button(
        199.,
        164.,
        &format!("Reparar {}", a.generator_repair_cost()),
        Service::Repair,
    );
    let label = if s.level < 3 {
        format!("Mejorar {}", s.upgrade_cost())
    } else {
        "Nivel máx.".into()
    };
    button(376., 174., &label, Service::Upgrade);
    if generator {
        button(
            556.,
            170.,
            &format!("Cargar {}", s.refuel_cost()),
            Service::Refuel,
        );
    } else {
        button(556., 170., "Rotar defensa", Service::Rotate);
    }
    if !s.fixed() {
        button(
            752.,
            206.,
            &format!("Desmontar +{}", s.refund()),
            Service::Dismantle,
        );
    }
}
