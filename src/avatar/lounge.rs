//! Animation on the beanbag uses its own clock, independent of mouse activity.
pub const WIDTH: usize = 200;
pub const HEIGHT: usize = 144;
pub const COLUMNS: usize = 8;
pub const FRAMES: usize = 56;
pub const TICK_MS: u32 = 140;

const PLAY: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7];
const BLINK: &[usize] = &[8, 9];
const LOOK: &[usize] = &[10, 10, 11, 11, 12, 13, 14, 14, 15, 15];
const SHIFT: &[usize] = &[16, 16, 17, 17, 17, 18, 19];
const WIN: &[usize] = &[20, 20, 21, 22, 23, 24, 25, 26, 27, 27];
const LOSE: &[usize] = &[28, 29, 30, 31, 32, 33, 34, 35, 35, 35];
const SMOKE: &[usize] = &[
    36, 36, 37, 38, 38, 39, 39, 40, 41, 42, 43, 43, 44, 44, 45, 45,
];
const YAWN: &[usize] = &[46, 46, 47, 47, 47, 46];
const SLEEP: &[usize] = &[48, 49, 50, 51, 52, 53, 54, 55];

const REACTIONS: [&[usize]; 5] = [SMOKE, LOOK, SHIFT, WIN, LOSE];

pub struct Lounge {
    random: fastrand::Rng,
    last_ms: u64,
    tick: u64,
    reactions: [&'static [usize]; 5],
    next: usize,
    next_reaction: u64,
    next_blink: u64,
    next_nap: u64,
    clip: &'static [usize],
    start: u64,
    nap_ticks: u64,
}

impl Lounge {
    pub fn new(ms: u64) -> Self {
        let mut random = fastrand::Rng::new();
        let mut reactions = REACTIONS;
        // The first puff is easy to find. Shuffle the remaining reactions.
        random.shuffle(&mut reactions[1..]);
        Self {
            next_nap: random.u64(660..980),
            random,
            last_ms: ms,
            tick: 0,
            reactions,
            next: 0,
            next_reaction: 28,
            next_blink: 18,
            clip: PLAY,
            start: 0,
            nap_ticks: 0,
        }
    }

    fn reaction(&mut self) -> &'static [usize] {
        if self.next == self.reactions.len() {
            let last = self.reactions[self.next - 1];
            self.random.shuffle(&mut self.reactions);
            if self.reactions[0] == last {
                self.reactions.swap(0, 1);
            }
            self.next = 0;
        }
        let clip = self.reactions[self.next];
        self.next += 1;
        self.next_reaction = self.tick + clip.len() as u64 + self.random.u64(27..62);
        clip
    }

    fn choose_clip(&mut self) -> &'static [usize] {
        if self.clip == YAWN && self.nap_ticks > 0 {
            return SLEEP;
        }
        if self.clip == SLEEP {
            self.nap_ticks = 0;
            self.next_nap = self.tick + self.random.u64(660..980);
            self.next_reaction = self.tick + 36;
            self.next_blink = self.tick + 20;
            return YAWN;
        }
        if self.tick >= self.next_nap {
            self.nap_ticks = self.random.u64(7..13) * SLEEP.len() as u64;
            return YAWN;
        }
        if self.tick >= self.next_reaction {
            self.next_blink = self.tick + self.random.u64(20..36);
            return self.reaction();
        }
        if self.tick >= self.next_blink {
            self.next_blink = self.tick + self.random.u64(19..37);
            return BLINK;
        }
        PLAY
    }

    pub fn frame(&mut self, ms: u64) -> usize {
        // Extra menu events must not advance the timeline. Skip long gaps while hidden.
        let step_ms = TICK_MS as u64;
        let steps = ms.saturating_sub(self.last_ms) / step_ms;
        self.tick += steps.min(2);
        self.last_ms += steps * step_ms;
        let elapsed = self.tick - self.start;
        let done = if self.clip == SLEEP {
            elapsed >= self.nap_ticks
        } else if self.clip == PLAY {
            self.tick >= self.next_blink
                || self.tick >= self.next_reaction
                || self.tick >= self.next_nap
        } else {
            elapsed >= self.clip.len() as u64
        };
        if done {
            self.clip = self.choose_clip();
            self.start = self.tick;
        }
        self.clip[((self.tick - self.start) % self.clip.len() as u64) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_frames_play_and_the_pet_wakes_up() {
        let mut pet = Lounge::new(0);
        let mut seen = [false; FRAMES];
        let mut woke = false;
        for tick in 0..2200 {
            let ms = tick * TICK_MS as u64;
            let frame = pet.frame(ms);
            seen[frame] = true;
            assert_eq!(pet.frame(ms), frame);
            if seen[48] && PLAY.contains(&frame) {
                woke = true;
            }
        }
        assert!(seen.iter().all(|shown| *shown));
        assert!(woke);
    }

    #[test]
    fn the_first_puff_plays_in_order_even_after_a_long_pause() {
        let mut pet = Lounge::new(0);
        for tick in 0..=28 {
            pet.frame(tick * TICK_MS as u64);
        }
        assert_eq!(pet.frame(28 * TICK_MS as u64), SMOKE[0]);
        for (i, &frame) in SMOKE.iter().enumerate().skip(2) {
            assert_eq!(pet.frame((1000 + i as u64) * TICK_MS as u64), frame);
        }
    }
}
