pub mod layout;
use std::{collections::VecDeque, sync::OnceLock};

pub const SECTOR_SIZE: [f32; 2] = [840., 350.];
pub const BOUNDS: [f32; 2] = [SECTOR_SIZE[0] * 1.5, SECTOR_SIZE[1] * 1.5];
pub const SECTORS: [[f32; 2]; 9] = [
    [-840., 350.],
    [0., 350.],
    [840., 350.],
    [-840., 0.],
    [0., 0.],
    [840., 0.],
    [-840., -350.],
    [0., -350.],
    [840., -350.],
];

pub fn sector_index([x, y]: [f32; 2]) -> usize {
    let col = ((x + BOUNDS[0]) / SECTOR_SIZE[0]) as usize;
    let row = ((BOUNDS[1] - y) / SECTOR_SIZE[1]) as usize;
    row.min(2) * 3 + col.min(2)
}

pub const DOOR_OFFSETS: [[f32; 2]; 8] = [
    [-399., 75.],
    [399., -75.],
    [-150., -154.],
    [150., 154.],
    [399., 75.],
    [-399., -75.],
    [150., -154.],
    [-150., 154.],
];

pub fn door(sector: usize, index: usize) -> [f32; 2] {
    let [x, y] = SECTORS[sector];
    let [dx, dy] = DOOR_OFFSETS[index];
    [x + dx, y + dy]
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct Wall {
    pub center: [f32; 2],
    pub half: [f32; 2],
}

impl Wall {
    pub(crate) fn resolve(&self, point: &mut [f32; 2], radius: f32) {
        let offset = [point[0] - self.center[0], point[1] - self.center[1]];
        let depth = [
            self.half[0] + radius - offset[0].abs(),
            self.half[1] + radius - offset[1].abs(),
        ];
        if depth[0] > 0. && depth[1] > 0. {
            let axis = usize::from(depth[1] < depth[0]);
            point[axis] += offset[axis].signum() * depth[axis];
        }
    }

    pub(crate) fn entry(&self, from: [f32; 2], to: [f32; 2], margin: f32) -> Option<f32> {
        let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
        for axis in 0..2 {
            let delta = to[axis] - from[axis];
            let origin = from[axis] - self.center[axis];
            let extent = self.half[axis] + margin;
            if delta.abs() < f32::EPSILON {
                if origin.abs() > extent {
                    return None;
                }
                continue;
            }
            let t1 = (-extent - origin) / delta;
            let t2 = (extent - origin) / delta;
            enter = enter.max(t1.min(t2));
            exit = exit.min(t1.max(t2));
            if enter > exit {
                return None;
            }
        }
        Some(enter)
    }
}

pub fn walls() -> &'static [Wall] {
    &layout::industrial().walls
}

fn walls_between(from: [f32; 2], to: [f32; 2], margin: f32) -> impl Iterator<Item = &'static Wall> {
    static INDEX: OnceLock<[Vec<Wall>; 9]> = OnceLock::new();
    let walls = INDEX.get_or_init(|| {
        let mut by_sector: [Vec<Wall>; 9] = std::array::from_fn(|_| Vec::new());
        for wall in walls() {
            by_sector[sector_index(wall.center)].push(*wall);
        }
        by_sector
    });
    let margin = margin + 0.01;
    let first = sector_index([from[0].min(to[0]) - margin, from[1].max(to[1]) + margin]);
    let last = sector_index([from[0].max(to[0]) + margin, from[1].min(to[1]) - margin]);
    (first / 3..=last / 3).flat_map(move |row| {
        walls[row * 3 + first % 3..=row * 3 + last % 3]
            .iter()
            .flatten()
    })
}

fn corridor(from: [f32; 2], to: [f32; 2], margin: f32) -> bool {
    walls_between(from, to, margin).all(|w| w.entry(from, to, margin).is_none())
}

pub fn clear(from: [f32; 2], to: [f32; 2]) -> bool {
    corridor(from, to, 0.)
}

pub fn fits(position: [f32; 2], radius: f32) -> bool {
    position
        .iter()
        .zip(BOUNDS)
        .all(|(v, limit)| v.abs() + radius <= limit)
        && corridor(position, position, radius)
}

pub fn resolve(point: &mut [f32; 2], radius: f32) {
    for wall in walls_between(*point, *point, radius) {
        wall.resolve(point, radius);
    }
}

const COLS: usize = 125;
const ROWS: usize = 51;
const CELLS: usize = COLS * ROWS;
const STEP: f32 = 20.;
const MARGIN: f32 = 19.;
const GRID_X: f32 = (COLS - 1) as f32 * STEP / 2.;
const GRID_Y: f32 = (ROWS - 1) as f32 * STEP / 2.;

fn center(cell: usize) -> [f32; 2] {
    [
        (cell % COLS) as f32 * STEP - GRID_X,
        (cell / COLS) as f32 * STEP - GRID_Y,
    ]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn nearby(position: [f32; 2]) -> impl Iterator<Item = usize> {
    let x = ((position[0] + GRID_X) / STEP).round() as usize;
    let y = ((position[1] + GRID_Y) / STEP).round() as usize;
    (y.saturating_sub(2)..=(y + 2).min(ROWS - 1))
        .flat_map(move |r| (x.saturating_sub(2)..=(x + 2).min(COLS - 1)).map(move |c| r * COLS + c))
}

#[derive(Debug, Clone)]
pub struct FlowField {
    open: Vec<bool>,
    obstacles: Vec<Wall>,
    cost: Vec<u16>,
    goal: Option<usize>,
    queue: VecDeque<usize>,
}

impl Default for FlowField {
    fn default() -> Self {
        Self {
            obstacles: Vec::new(),
            open: (0..CELLS).map(|i| fits(center(i), MARGIN)).collect(),
            cost: vec![u16::MAX; CELLS],
            goal: None,
            queue: VecDeque::with_capacity(COLS * 2),
        }
    }
}

impl FlowField {
    pub(crate) fn set_obstacles(&mut self, obstacles: impl Iterator<Item = Wall>) {
        self.goal = None;
        self.cost.fill(u16::MAX);
        self.obstacles.clear();
        self.obstacles.extend(obstacles);
        for (i, open) in self.open.iter_mut().enumerate() {
            let point = center(i);
            *open = fits(point, MARGIN)
                && self
                    .obstacles
                    .iter()
                    .all(|w| w.entry(point, point, MARGIN).is_none());
        }
    }

    fn clear_path(&self, from: [f32; 2], to: [f32; 2], margin: f32) -> bool {
        corridor(from, to, margin)
            && self
                .obstacles
                .iter()
                .all(|w| w.entry(from, to, margin).is_none())
    }

    pub fn refresh(&mut self, target: [f32; 2]) {
        let goal = nearby(target)
            .filter(|i| self.open[*i] && self.clear_path(target, center(*i), 0.))
            .min_by(|a, b| distance(center(*a), target).total_cmp(&distance(center(*b), target)));
        if goal == self.goal {
            return;
        }
        self.goal = goal;
        self.cost.fill(u16::MAX);
        let Some(start) = goal else { return };
        self.cost[start] = 0;
        let queue = &mut self.queue;
        queue.push_back(start);
        while let Some(i) = queue.pop_front() {
            for next in [i.wrapping_sub(1), i + 1, i.wrapping_sub(COLS), i + COLS] {
                if next >= CELLS
                    || self.cost[next] != u16::MAX
                    || !self.open[next]
                    || (i % COLS).abs_diff(next % COLS) > 1
                {
                    continue;
                }
                self.cost[next] = self.cost[i] + 1;
                queue.push_back(next);
            }
        }
    }

    pub fn waypoint(&self, from: [f32; 2], target: [f32; 2], radius: f32) -> [f32; 2] {
        let margin = radius - 0.1;
        if self.clear_path(from, target, margin) {
            return target;
        }
        let mut best = f32::INFINITY;
        let mut point = target;
        for cell in nearby(from) {
            if self.cost[cell] == u16::MAX {
                continue;
            }
            let candidate = center(cell);
            let value = self.cost[cell] as f32 * STEP + distance(from, candidate) * 0.75;
            if value < best && self.clear_path(from, candidate, margin) {
                best = value;
                point = candidate;
            }
        }
        if distance(from, point) < 0.1 {
            target
        } else {
            point
        }
    }
}

pub fn ray_distance(origin: [f32; 2], direction: [f32; 2], range: f32, margin: f32) -> f32 {
    let mut distance = range;
    for axis in 0..2 {
        let speed = direction[axis];
        if speed.abs() > f32::EPSILON {
            let limit = (BOUNDS[axis] - margin) * speed.signum();
            distance = distance.min(((limit - origin[axis]) / speed).max(0.));
        }
    }
    let end = [
        origin[0] + direction[0] * distance,
        origin[1] + direction[1] * distance,
    ];
    let fraction = walls_between(origin, end, margin)
        .filter_map(|wall| wall.entry(origin, end, margin))
        .fold(1.0_f32, f32::min);
    distance * fraction
}
