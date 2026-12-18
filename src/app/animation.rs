//! Actualización del escritorio, cadencia y dibujo en el hilo de la ventana.
use super::{events::TICK, App};
use crate::{
    avatar::{
        lounge,
        motion::{self, pose, Pose},
    },
    platform::desktop,
    settings::Mode,
};
use std::{
    io,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    UI::{Shell::*, WindowsAndMessaging::*},
};

fn show_lounge(state: Pose, mode: Mode, folders: Option<&[(i32, i32)]>) -> bool {
    !matches!(state, Pose::Greeting(_))
        && (mode == Mode::Lounge || (mode == Mode::Auto && matches!(folders, Some([]))))
}

impl App {
    unsafe fn set_tick_interval(&mut self, interval: u32) -> Result<(), String> {
        if self.tick_ms != interval {
            if SetTimer(self.hwnd, TICK, interval, None) == 0 {
                return Err("Windows no pudo programar la animación.".into());
            }
            self.tick_ms = interval;
        }
        Ok(())
    }

    pub(super) unsafe fn tick(&mut self) -> Result<(), String> {
        let Some(start) = self.since else {
            return Ok(());
        };
        let now = Instant::now();
        self.refresh_shell(now)?;
        if self.hidden {
            self.set_tick_interval(1000)?;
            if self.visible {
                ShowWindow(self.hwnd, SW_HIDE);
                self.visible = false;
                self.last = None;
            }
            return Ok(());
        }
        self.refresh_folders(now);
        self.paint_frame(now.duration_since(start).as_millis() as u64)
    }

    unsafe fn refresh_shell(&mut self, now: Instant) -> Result<(), String> {
        if self
            .last_shell_check
            .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(1))
        {
            self.last_shell_check = Some(now);
            let mut status = 0;
            SHQueryUserNotificationState(&mut status);
            self.hidden = matches!(
                status,
                QUNS_RUNNING_D3D_FULL_SCREEN
                    | QUNS_PRESENTATION_MODE
                    | QUNS_BUSY
                    | QUNS_NOT_PRESENT
            );
            self.on_desktop = desktop::foreground_is_desktop();
            let old_area = self.area;
            if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut self.area as *mut RECT).cast(), 0)
                == 0
            {
                return Err(io::Error::last_os_error().to_string());
            }
            if (old_area.left, old_area.top, old_area.right, old_area.bottom)
                != (
                    self.area.left,
                    self.area.top,
                    self.area.right,
                    self.area.bottom,
                )
            {
                self.last_scan = None;
            }
        }
        Ok(())
    }

    fn refresh_folders(&mut self, now: Instant) {
        if self.mode != Mode::Lounge
            && self
                .last_scan
                .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(20))
        {
            self.desktop.refresh();
            self.last_scan = Some(now);
        }
        if let Some(result) = self.desktop.latest() {
            let area = self.area;
            self.places = result.map(|mut all| {
                all.retain(|&(x, y)| {
                    x >= area.left && x < area.right && y >= area.top && y < area.bottom
                });
                all
            });
        }
    }

    unsafe fn paint_frame(&mut self, ms: u64) -> Result<(), String> {
        let mut state = pose(ms);
        let area = self.area;
        // Use only folders on the same (primary) work area as the pet.
        let points = self.places.as_deref();
        if show_lounge(state, self.mode, points) {
            let game = self.lounge.get_or_insert_with(|| lounge::Lounge::new(ms));
            state = Pose::Lounge(game.frame(ms));
        } else {
            self.lounge = None;
        }
        let frame = self.art.frame(state);
        let scale = |n: i32| n * self.dpi / 96;
        let left = area.left;
        let top = area.top;
        let right = (area.right - frame.size.cx).max(left);
        let bottom = (area.bottom - frame.size.cy).max(top);
        let corner = ((right - scale(18)).max(left), (bottom - scale(10)).max(top));
        let (x, y) = if let Pose::Sprite { .. } = state {
            let stage = motion::Stage {
                top_left: (left, top),
                bottom_right: (right, bottom),
                corner,
                scale: self.dpi as f64 / 96.0,
            };
            let folders = if self.on_desktop {
                points.unwrap_or_default()
            } else {
                &[]
            };
            let (sprite, location) = self.walker.step(ms, &stage, folders);
            state = sprite;
            location
        } else {
            self.walker = motion::Walker::default();
            corner
        };
        let interval = match state {
            Pose::Greeting(_) => motion::GREETING_MS,
            Pose::Sprite { .. } if self.walker.moving() => motion::WALK_MS,
            _ => lounge::TICK_MS,
        };
        self.set_tick_interval(interval)?;
        let key = (state, x, y);
        if self.last != Some(key) {
            self.art.frame(state).paint(self.hwnd, POINT { x, y })?;
            self.last = Some(key);
        }
        if !self.visible {
            ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            self.visible = true;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_precedes_modes_and_unknown_desktop_is_not_empty() {
        let walking = Pose::Sprite { row: 0, column: 0 };
        assert!(!show_lounge(Pose::Greeting(1), Mode::Lounge, Some(&[])));
        assert!(!show_lounge(walking, Mode::Auto, None));
        assert!(!show_lounge(walking, Mode::Auto, Some(&[(1, 2)])));
        assert!(show_lounge(walking, Mode::Auto, Some(&[])));
        assert!(show_lounge(walking, Mode::Lounge, None));
        assert!(!show_lounge(walking, Mode::Roam, Some(&[])));
    }
}
