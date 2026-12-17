// One loop stays within a short lane at the edge of the desktop.
pub const CELL_W: usize = 96;
pub const CELL_H: usize = 104;
pub const COUNTS: [usize; 4] = [6, 8, 8, 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Wink,
    Lounge(usize),
    Sprite { row: usize, column: usize, offset: i32 },
}

pub fn pose(elapsed_ms: u64) -> Pose {
    if elapsed_ms < 1_150 {
        return Pose::Wink;
    }
    let t = (elapsed_ms - 1_150) % 26_000;
    let (row, column, offset) = match t {
        8_000..10_000 => (1, ((t - 8_000) / 160) % 8, (t - 8_000) * 112 / 2_000),
        10_000..13_000 => (0, (t / 440) % 6, 112),
        13_000..14_600 => (3, ((t - 13_000) / 200) % 4, 112),
        14_600..16_600 => (2, ((t - 14_600) / 160) % 8, 112 - (t - 14_600) * 112 / 2_000),
        _ => (0, (t / 440) % 6, 0),
    };
    Pose::Sprite { row, column: column as usize, offset: offset as i32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_and_positions_stay_in_their_lane() {
        assert_eq!(pose(0), Pose::Wink);
        assert_ne!(pose(1150), Pose::Wink);
        assert_eq!(pose(1150), pose(27150));
        for t in 1150..27150 {
            match pose(t) {
                Pose::Sprite { row, column, offset } => {
                    assert!(column < COUNTS[row]);
                    assert!((0..=112).contains(&offset));
                }
                _ => panic!("unexpected second wink"),
            }
        }
    }
}
