use super::*;
use crate::game::{
    arena::Arena,
    economy::BOXES,
    world::{BOUNDS, SECTOR_SIZE, SECTORS, sector_index},
};

#[derive(Clone, Copy)]
pub struct View {
    center: Vec2,
}

impl View {
    pub fn offset(mut self, v: Vec2) -> Self {
        self.center += v;
        self
    }
    pub fn follow(player: [f32; 2]) -> Self {
        let edge = Vec2::from(BOUNDS) - Vec2::from(SECTOR_SIZE) / 2.;
        Self {
            center: Vec2::from(player).clamp(-edge, edge),
        }
    }

    pub fn screen(self, position: [f32; 2]) -> Vec2 {
        let delta = Vec2::from(position) - self.center;
        Vec2::new(480. + delta.x, 270. - delta.y)
    }

    pub fn visible(self, position: [f32; 2], margin: f32) -> bool {
        let delta = (Vec2::from(position) - self.center).abs();
        delta.x <= 420. + margin && delta.y <= 175. + margin
    }

    pub fn terrain(self, c: &mut Canvas, art: &art::Art) {
        for (sector, center) in SECTORS.into_iter().enumerate() {
            let point = self.screen(center);
            if (point.x - 480.).abs() < 840. && (point.y - 270.).abs() < 350. {
                c.image(
                    point.x,
                    point.y,
                    840.,
                    350.,
                    art.floors[sector].clone(),
                    -3.,
                );
            }
        }
    }

    pub fn overlay(self, c: &mut Canvas, a: &Arena) {
        c.depth = 3.;
        for y in [-405., 945.] {
            c.rect(480., y, 4000., 1000., 0x081216);
        }
        for x in [-940., 1900.] {
            c.rect(x, 270., 2000., 350., 0x081216);
        }
        let grid = |i: usize| {
            Vec2::new(30., 134.)
                + Vec2::new(16. * ((i % 3) as f32 - 1.), 13. * ((i / 3) as f32 - 1.))
        };
        for (i, seen) in a.explored.iter().enumerate() {
            let p = grid(i);
            c.rect(p.x, p.y, 14., 11., if *seen { 0x28675f } else { PANEL });
        }
        let goal = BOXES[a.stations.active];
        let target = grid(sector_index(goal));
        c.rect(target.x, target.y, 8., 7., GOLD);
        let current = grid(sector_index(a.player));
        c.rect(current.x, current.y, 5., 5., WHITE);
        c.text(30., 171., "CAJA", 13., GOLD);
        c.text(
            30.,
            192.,
            format!("{}/9", a.explored.iter().filter(|v| **v).count()),
            14.,
            MINT,
        );
        if !self.visible(goal, -14.) {
            let delta = self.screen(goal) - Vec2::new(480., 270.);
            let arrow =
                delta / (delta.x.abs() / 397.).max(delta.y.abs() / 152.) + Vec2::new(480., 270.);
            c.rect(arrow.x, arrow.y, 25., 25., 0x352613);
            c.text(arrow.x, arrow.y, "?", 19., GOLD);
        }
    }
}
