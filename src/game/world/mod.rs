use std::collections::VecDeque;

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

    fn intersects(&self, from: [f32; 2], to: [f32; 2], margin: f32) -> bool {
        let (mut enter, mut exit) = (0.0_f32, 1.0_f32);
        for axis in 0..2 {
            let delta = to[axis] - from[axis];
            let origin = from[axis] - self.center[axis];
            let extent = self.half[axis] + margin;
            if delta.abs() < f32::EPSILON {
                if origin.abs() > extent {
                    return false;
                }
                continue;
            }
            let t1 = (-extent - origin) / delta;
            let t2 = (extent - origin) / delta;
            enter = enter.max(t1.min(t2));
            exit = exit.min(t1.max(t2));
            if enter > exit {
                return false;
            }
        }
        true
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
];

fn corridor(from: [f32; 2], to: [f32; 2], margin: f32) -> bool {
    WALLS.iter().all(|w| !w.intersects(from, to, margin))
}

pub fn clear(from: [f32; 2], to: [f32; 2]) -> bool {
    corridor(from, to, 0.)
}

pub fn fits(position: [f32; 2], radius: f32) -> bool {
    corridor(position, position, radius)
}

pub fn resolve(point: &mut [f32; 2], radius: f32) {
    for wall in WALLS {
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

const COLS: usize = 41;
const ROWS: usize = 16;
const CELLS: usize = COLS * ROWS;
const STEP: f32 = 20.;
const MARGIN: f32 = 19.;

fn center(cell: usize) -> [f32; 2] {
    [
        (cell % COLS) as f32 * STEP - 400.,
        (cell / COLS) as f32 * STEP - 150.,
    ]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn nearby(position: [f32; 2]) -> impl Iterator<Item = usize> {
    let x = ((position[0] + 400.) / STEP).round() as usize;
    let y = ((position[1] + 150.) / STEP).round() as usize;
    (y.saturating_sub(2)..=(y + 2).min(ROWS - 1))
        .flat_map(move |r| (x.saturating_sub(2)..=(x + 2).min(COLS - 1)).map(move |c| r * COLS + c))
}

#[derive(Debug, Clone)]
pub struct FlowField {
    open: Vec<bool>,
    cost: Vec<u16>,
    goal: Option<usize>,
}

impl Default for FlowField {
    fn default() -> Self {
        Self {
            open: (0..CELLS).map(|i| fits(center(i), MARGIN)).collect(),
            cost: vec![u16::MAX; CELLS],
            goal: None,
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
        let mut queue = VecDeque::from([start]);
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
