# Don’t Sleep · Beca

Beca acompaña tu escritorio de Windows 11 y evita la suspensión automática por inactividad. La pantalla puede apagarse según tu plan de energía. El bloqueo de sesión, la suspensión manual y la acción configurada para cerrar la tapa siguen bajo el control de Windows.

## Descargar para Windows 11 (64 bits)

**[Descargar beca.exe](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/beca.exe)** · [Versión ZIP](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/Beca-Windows-x64.zip) · [Ver la versión publicada](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest)

Guarda `beca.exe` en una carpeta donde quieras conservarlo y ábrelo con doble clic. Si elegiste el ZIP, extrae el ejecutable primero. La aplicación es portable e incluye todos los dibujos.

Al abrir Beca se activa Don’t Sleep. Puedes pausar la función con un clic en el personaje y reactivarla con el icono junto al reloj. Si el icono está oculto, pulsa la flecha **∧** de la barra de tareas.

### Acceso directo e inicio con Windows

- **Abrir a mano desde el escritorio.** Haz clic derecho en `beca.exe` y selecciona **Mostrar más opciones → Enviar a → Escritorio (crear acceso directo)**.
- **Abrir al iniciar sesión (opcional).** Copia el acceso directo, pulsa **Win + R**, escribe `shell:startup` y pega el acceso directo en la carpeta que se abre. Beca se activará en cada inicio de sesión, incluso si la pausaste en la sesión anterior. Para volver al inicio manual, quita ese acceso directo de la carpeta de inicio.

## Controles

- Al abrirla, Beca guiña el ojo y aparece pequeña. Un clic sobre ella libera la solicitud de energía y oculta el personaje. El icono de Beca junto al reloj permite reactivarla con otro clic.
- Con clic derecho en ese icono puedes elegir **Automático**, **Merodear**, **Jugar en el puff** o **Salir**. El modo elegido se guarda en `%LOCALAPPDATA%\Sangster\Beca\modo.txt`.
- En automático, cuando el escritorio está al frente, Beca se acerca a las carpetas visibles de la pantalla principal. Lee sus posiciones a través del Explorador y actualiza el recorrido cada 20 segundos. Con los iconos ocultos o sin carpetas, aparece su rincón de juego. Si Windows todavía no ha informado de las carpetas, Beca espera en la esquina.
- Mientras trabajas en otra ventana, Beca permanece cerca del borde. Sus zonas transparentes dejan pasar los clics. Cuando Windows informa de pantalla completa o de una presentación, oculta el personaje y conserva la solicitud de energía.
- Los dibujos se animan con un temporizador propio. La aplicación no mueve el puntero ni simula pulsaciones. Al desactivarla, detiene ese temporizador. Al salir, Windows vuelve a gestionar la suspensión normalmente.

El script PowerShell original sigue disponible para uso desde terminal y solicita mantener encendidos el sistema y la pantalla hasta pulsar Ctrl+C.


## Para desarrollo

**Code → Download ZIP** descarga el código fuente. Las versiones listas para usar están en [Releases](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest).

Para probar una rama, inicia sesión en GitHub y abre [Actions → Beca para Windows](https://github.com/SangsterPrime/Don-t-Sleep/actions/workflows/beca-windows.yml). Elige la ejecución de la rama con marca verde y descarga **Beca-Windows-x64** desde **Artifacts**.

Para compilar con Rust estable y las herramientas de compilación de Visual Studio para C++, ejecuta `cargo test` y `cargo build --release`. El ejecutable queda en `target/release/beca.exe`.
