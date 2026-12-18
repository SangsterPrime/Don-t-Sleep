pub const CELL_W: usize = 96;
pub const CELL_H: usize = 104;
pub const COUNTS: [usize; 7] = [6, 8, 8, 4, 8, 8, 8];
pub const WALK_MS: u32 = 33;
pub const GREETING_MS: u32 = 80;

// Smile, raise the hand, salute, wink, lower the hand, then settle into the corner.
// The last three indices reuse the resting portrait at successively smaller sizes.
const GREETING: &[usize] = &[
    0, 0, 0, 5, 1, 2, 2, 3, 3, 3, 3, 2, 4, 4, 5, 0, 0, 0, 6, 7, 8,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Greeting(usize),
    Lounge(usize),
    Sprite { row: usize, column: usize },
}

type Point = (i32, i32);

pub fn pose(elapsed_ms: u64) -> Pose {
    let index = elapsed_ms / GREETING_MS as u64;
    if let Some(&frame) = GREETING.get(index as usize) {
        Pose::Greeting(frame)
    } else {
        Pose::Sprite {
            row: 0,
            column: (elapsed_ms / 420 % 6) as usize,
        }
    }
}

pub struct Stage {
    pub top_left: Point,
    pub bottom_right: Point,
    pub corner: Point,
    pub scale: f64,
}

impl Stage {
    fn px(&self, value: i32) -> i32 {
        (value as f64 * self.scale).round() as i32
    }

    fn beside(&self, folder: Point) -> Point {
        let right = folder.0 + self.px(58);
        let left = folder.0 - self.px(106);
        let x = if right <= self.bottom_right.0 {
            right
        } else {
            left
        };
        (
            x.clamp(self.top_left.0, self.bottom_right.0),
            (folder.1 - self.px(23)).clamp(self.top_left.1, self.bottom_right.1),
        )
    }
}

#[derive(Default)]
pub struct Walker {
    position: Option<(f64, f64)>,
    last_ms: u64,
    speed: f64,
    distance: f64,
    arrived: Option<u64>,
    stop: usize,
    visiting: bool,
    facing_left: bool,
}

impl Walker {
    pub fn moving(&self) -> bool {
        self.speed > 0.0
    }

    // The desk is only traversed when it has focus. In other apps, stay near the edge.
    pub fn step(&mut self, ms: u64, stage: &Stage, folders: &[Point]) -> (Pose, Point) {
        let visiting = !folders.is_empty();
        if self.visiting != visiting {
            self.stop = 0;
            self.arrived = None;
            self.visiting = visiting;
            if !visiting {
                self.position = None;
            }
        }
        let elapsed = ms.saturating_sub(self.last_ms).min(80) as f64 / 1000.0;
        self.last_ms = ms;
        let wait = if visiting { 4800 } else { 6500 };
        if self.arrived.is_some_and(|at| ms - at >= wait) {
            self.stop += 1;
            self.arrived = None;
        }

        let target = if visiting {
            stage.beside(folders[self.stop % folders.len()])
        } else if self.stop.is_multiple_of(2) {
            stage.corner
        } else {
            (
                (stage.corner.0 - stage.px(112)).max(stage.top_left.0),
                stage.corner.1,
            )
        };
        let (x, y) = self
            .position
            .unwrap_or((stage.corner.0 as f64, stage.corner.1 as f64));
        let dx = target.0 as f64 - x;
        let dy = target.1 as f64 - y;
        let remaining = dx.hypot(dy) / stage.scale;
        if remaining < 0.6 {
            self.position = Some((target.0 as f64, target.1 as f64));
            self.speed = 0.0;
            self.distance = 0.0;
            let at = *self.arrived.get_or_insert(ms);
            let rested = ms - at;
            let state = if visiting {
                inspect(rested, folders[self.stop % folders.len()].0 < target.0)
            } else if (3000..4200).contains(&rested) {
                Pose::Sprite {
                    row: 3,
                    column: ((rested - 3000) / 150 % 4) as usize,
                }
            } else {
                pose(ms)
            };
            return (state, target);
        }

        self.arrived = None;
        if dx.abs() > 1.0 {
            self.facing_left = dx < 0.0;
        }
        // Scale the stride by distance travelled, so slowing down also slows the feet.
        // v² = 2ad bounds the speed for a soft stop at the current destination.
        let acceleration = 440.0;
        let braking = (2.0 * acceleration * remaining).sqrt();
        self.speed = (self.speed + acceleration * elapsed)
            .min(122.0)
            .min(braking);
        let advance = (self.speed * elapsed).min(remaining);
        self.distance += advance;
        let fraction = advance / remaining;
        let next_x =
            (x + dx * fraction).clamp(stage.top_left.0 as f64, stage.bottom_right.0 as f64);
        let next_y =
            (y + dy * fraction).clamp(stage.top_left.1 as f64, stage.bottom_right.1 as f64);
        self.position = Some((next_x, next_y));
        let row = if self.facing_left { 1 } else { 2 };
        let column = ((self.distance / 10.0) as usize + 2) % 8;
        let state = Pose::Sprite { row, column };
        (state, (next_x.round() as i32, next_y.round() as i32))
    }
}

fn inspect(ms: u64, left: bool) -> Pose {
    // Turn towards the icon, follow its edge, then tilt the head with a question mark.
    if (840..1960).contains(&ms) {
        let phase = ((ms - 840) / 140) as usize;
        let column = [0, 1, 2, 2, 2, 2, 3, 0][phase] + if left { 4 } else { 0 };
        return Pose::Sprite { row: 6, column };
    }
    let direction = match ms {
        0..280 | 2520..2940 => 4,
        280..560 | 1960..2240 => 5,
        560..840 | 2240..2520 => 6,
        2940..3360 => 3,
        _ => {
            return Pose::Sprite {
                row: 0,
                column: (ms / 420 % 6) as usize,
            }
        }
    };
    let index = if left { 16 - direction } else { direction };
    Pose::Sprite {
        row: 4 + index / 8,
        column: index % 8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage() -> Stage {
        Stage {
            top_left: (0, 0),
            bottom_right: (1824, 936),
            corner: (1806, 926),
            scale: 1.0,
        }
    }

    #[test]
    fn greeting_returns_to_rest_before_the_desktop_scene() {
        for (i, &index) in GREETING.iter().enumerate() {
            assert_eq!(pose(i as u64 * GREETING_MS as u64), Pose::Greeting(index));
        }
        assert_eq!(pose(800), Pose::Greeting(3));
        assert_eq!(pose(1280), Pose::Greeting(0));
        assert!(matches!(pose(1680), Pose::Sprite { .. }));
        assert!(matches!(pose(60000), Pose::Sprite { .. }));
    }

    #[test]
    fn visits_both_edges_and_looks_back_at_each_folder() {
        let mut pet = Walker::default();
        let desk = stage();
        let folders = [(0, 0), (1860, 700)];
        let mut seen = [false; 2];
        let mut previous = desk.corner;
        for ms in (1200..46000).step_by(WALK_MS as usize) {
            let (state, point) = pet.step(ms, &desk, &folders);
            assert!((point.0 - previous.0).abs() <= 5 && (point.1 - previous.1).abs() <= 5);
            previous = point;
            if let Pose::Sprite { row, column } = state {
                assert!(column < COUNTS[row]);
                if row == 6 {
                    let i = if column >= 4 { 0 } else { 1 };
                    assert_eq!(point, desk.beside(folders[i]));
                    seen[i] = true;
                }
            }
        }
        assert_eq!(seen, [true, true]);
        assert_eq!(pet.step(47000, &desk, &[]).1, desk.corner);
    }

    #[test]
    fn a_long_gap_and_a_change_of_folder_do_not_teleport_the_pet() {
        let mut pet = Walker::default();
        let desk = stage();
        pet.step(1200, &desk, &[(200, 0)]);
        let (_, before) = pet.step(1266, &desk, &[(200, 0)]);
        let (_, after) = pet.step(50000, &desk, &[(50, 900)]);
        assert!((before.0 - after.0).abs() <= 10);
        assert!((before.1 - after.1).abs() <= 10);
    }
}
