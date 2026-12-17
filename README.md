# Don’t Sleep · Beca

Beca acompaña tu escritorio de Windows 11 y evita la suspensión automática por inactividad. La pantalla puede apagarse según tu plan de energía. El bloqueo de sesión, la suspensión manual y la acción configurada para cerrar la tapa siguen bajo el control de Windows.

## Abrir en Windows

En GitHub, entra en **Actions → Beca para Windows**, abre una ejecución correcta de la rama que quieras probar y descarga **Beca-Windows-x64** en *Artifacts* con tu sesión iniciada. Extrae el ZIP y abre **beca.exe**. El ejecutable es portable, contiene los dibujos y funciona con una cuenta normal.

Para compilar desde el repositorio con Rust estable y las herramientas de compilación de Visual Studio para C++, ejecuta `cargo test` y `cargo build --release`. El ejecutable queda en `target/release/beca.exe`.

## Controles

- Al abrirla, Beca guiña el ojo y aparece pequeña. Un clic sobre ella libera la solicitud de energía y oculta el personaje. El icono de Beca junto al reloj permite reactivarla con otro clic.
- Con clic derecho en ese icono puedes elegir **Automático**, **Merodear**, **Jugar en el puff** o **Salir**. El modo elegido se guarda en `%LOCALAPPDATA%\Sangster\Beca\modo.txt`.
- En automático, cuando el escritorio está al frente, Beca se acerca a las carpetas visibles de la pantalla principal. Lee sus posiciones a través del Explorador y actualiza el recorrido cada 20 segundos. Con los iconos ocultos o sin carpetas, aparece su rincón de juego. Si Windows todavía no ha informado de las carpetas, Beca espera en la esquina.
- Mientras trabajas en otra ventana, Beca permanece cerca del borde. Sus zonas transparentes dejan pasar los clics. Cuando Windows informa de pantalla completa o de una presentación, oculta el personaje y conserva la solicitud de energía.
- Los dibujos se animan con un temporizador propio. La aplicación no mueve el puntero ni simula pulsaciones. Al desactivarla, detiene ese temporizador. Al salir, Windows vuelve a gestionar la suspensión normalmente.

El script PowerShell original sigue disponible para uso desde terminal y solicita mantener encendidos el sistema y la pantalla hasta pulsar Ctrl+C.
