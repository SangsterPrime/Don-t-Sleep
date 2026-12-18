//! Temporizador y avisos. La consulta HTTP se ejecuta en otro hilo.
use super::{error_message, events::POLL, App};
use crate::updates;
use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

impl App {
    pub(super) unsafe fn begin_update(&mut self, manual: bool) {
        if self.updates.busy() {
            return;
        }
        if SetTimer(self.hwnd, POLL, 400, None) == 0 {
            if manual {
                error_message("No se pudo iniciar la búsqueda de versiones.");
            }
            return;
        }
        self.updates.start(manual);
    }

    pub(super) unsafe fn finish_update(&mut self) {
        let Some((manual, result)) = self.updates.poll() else {
            return;
        };
        KillTimer(self.hwnd, POLL);
        match result {
            Ok(Some(version)) => self.tray.notify(
                &format!("Beca v{version} disponible"),
                "Consulta las notas de la versión en GitHub. Beca solo muestra avisos.",
            ),
            Ok(None) if manual => self.tray.notify(
                "Beca está al día",
                &format!("Tienes la versión {}.", updates::CURRENT),
            ),
            Err(e) if manual => self.tray.notify("Error al buscar versiones", &e),
            _ => (),
        }
    }
}
