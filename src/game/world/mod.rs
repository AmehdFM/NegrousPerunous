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

#[derive(Debug, Clone, Copy)]
pub struct Wall {
    pub center: [f32; 2],
    pub half: [f32; 2],
}

impl Wall {
    const fn new(x: f32, y: f32, half_width: f32, half_height: f32) -> Self {
        Self {
            center: [x, y],
            half: [half_width, half_height],
        }
    }

    const fn local(sector: usize, x: f32, y: f32, hw: f32, hh: f32) -> Self {
        Self::new(SECTORS[sector][0] + x, SECTORS[sector][1] + y, hw, hh)
    }

    fn entry(&self, from: [f32; 2], to: [f32; 2], margin: f32) -> Option<f32> {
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

pub const WALLS: &[Wall] = &[
    Wall::new(-230., 135., 7., 40.),
    Wall::new(230., 135., 7., 40.),
    Wall::new(-230., -135., 7., 40.),
    Wall::new(230., -135., 7., 40.),
    Wall::new(-160., 95., 77., 7.),
    Wall::new(160., 95., 77., 7.),
    Wall::new(-160., -95., 77., 7.),
    Wall::new(160., -95., 77., 7.),
    Wall::new(-360., 0., 60., 7.),
    Wall::new(360., 0., 60., 7.),
    Wall::local(0, -255., 35., 8., 82.),
    Wall::local(0, -175., -47., 88., 8.),
    Wall::local(0, 110., 65., 108., 8.),
    Wall::local(0, 247., -64., 8., 67.),
    Wall::local(1, -235., -60., 90., 8.),
    Wall::local(1, 235., 60., 90., 8.),
    Wall::local(1, -63., 73., 8., 55.),
    Wall::local(1, 63., -73., 8., 55.),
    Wall::local(2, -240., 0., 10., 98.),
    Wall::local(2, 240., 0., 10., 98.),
    Wall::local(2, 0., 63., 96., 8.),
    Wall::local(2, 0., -63., 96., 8.),
    Wall::local(3, -180., 81., 135., 9.),
    Wall::local(3, 180., -81., 135., 9.),
    Wall::local(3, -245., -55., 8., 58.),
    Wall::local(3, 245., 55., 8., 58.),
    Wall::local(5, -242., 0., 8., 88.),
    Wall::local(5, 242., 0., 8., 88.),
    Wall::local(5, -165., 88., 85., 8.),
    Wall::local(5, 165., -88., 85., 8.),
    Wall::local(6, -215., 0., 68., 12.),
    Wall::local(6, 215., 0., 68., 12.),
    Wall::local(6, 0., 83., 98., 8.),
    Wall::local(6, 0., -83., 98., 8.),
    Wall::local(7, -215., -40., 9., 85.),
    Wall::local(7, 215., 40., 9., 85.),
    Wall::local(7, -75., 60., 103., 8.),
    Wall::local(7, 75., -60., 103., 8.),
    Wall::local(8, -240., 52., 87., 8.),
    Wall::local(8, 240., -52., 87., 8.),
    Wall::local(8, 60., 62., 8., 62.),
    Wall::local(8, -60., -62., 8., 62.),
];

fn walls_between(from: [f32; 2], to: [f32; 2], margin: f32) -> impl Iterator<Item = &'static Wall> {
    static INDEX: OnceLock<[Vec<Wall>; 9]> = OnceLock::new();
    let walls = INDEX.get_or_init(|| {
        let mut by_sector: [Vec<Wall>; 9] = std::array::from_fn(|_| Vec::new());
        for wall in WALLS {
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
        let offset = [point[0] - wall.center[0], point[1] - wall.center[1]];
        let depth = [
            wall.half[0] + radius - offset[0].abs(),
            wall.half[1] + radius - offset[1].abs(),
        ];
        if depth[0] > 0. && depth[1] > 0. {
            let axis = usize::from(depth[1] < depth[0]);
            point[axis] += offset[axis].signum() * depth[axis];
        }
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
    cost: Vec<u16>,
    goal: Option<usize>,
    queue: VecDeque<usize>,
}

impl Default for FlowField {
    fn default() -> Self {
        Self {
            open: (0..CELLS).map(|i| fits(center(i), MARGIN)).collect(),
            cost: vec![u16::MAX; CELLS],
            goal: None,
            queue: VecDeque::with_capacity(COLS * 2),
        }
    }
}

impl FlowField {
    pub fn refresh(&mut self, target: [f32; 2]) {
        let goal = nearby(target)
            .filter(|i| self.open[*i] && clear(target, center(*i)))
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
        if corridor(from, target, margin) {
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
            if value < best && corridor(from, candidate, margin) {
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
