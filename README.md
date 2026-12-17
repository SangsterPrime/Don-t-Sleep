<div align="center">

<br>

<img src="assets/saludo.gif" width="132" alt="Beca sonríe, saluda con la mano y guiña un ojo">

# Don’t Sleep

**Beca mantiene tu PC despierto mientras tú te tomas un descanso.**  
Una compañera de escritorio para Windows 11 x64, hecha en Rust.

**[Descargar beca.exe](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/beca.exe)** &nbsp; · &nbsp; [ZIP portable](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/Beca-Windows-x64.zip) &nbsp; · &nbsp; [Versiones](https://github.com/SangsterPrime/Don-t-Sleep/releases)

[Primeros pasos](#primeros-pasos) &nbsp; · &nbsp; [Controles](#controles) &nbsp; · &nbsp; [Actualizaciones](#actualizaciones) &nbsp; · &nbsp; [Desarrollo](#desarrollo)

</div>

---

Dejas una descarga en marcha, una compilación a medias o el PC listo para conectarte desde el teléfono. Cuando la activas, Beca sonríe, levanta la mano y te guiña un ojo. Después baja la mano y se hace pequeña en una esquina. La pantalla puede apagarse mientras el equipo sigue despierto.

<p align="center">
  <img src="assets/merodear.gif" width="210" alt="Beca frena y mira la carpeta con curiosidad">
  <img src="assets/puff.gif" width="200" alt="Beca juega, reacciona a la partida y se queda dormida en el puff">
</p>

En el escritorio, Beca pasea entre las carpetas que ve en la pantalla principal. Se detiene al lado de cada una, inclina la cabeza y la mira con curiosidad. Si encuentra el escritorio despejado, se acomoda en su puff. Cuando vuelves a trabajar en una ventana, se aparta hacia el borde.

En **Jugar en el puff**, Beca mueve el mando, mira hacia ti, da una calada y reacciona a las carreras de su pantalla. Después de unas partidas bosteza, se queda dormida y vuelve a jugar. Aunque Beca se duerma, el PC sigue despierto.

**Haz clic sobre Beca cuando termines.** Desaparecerá y Windows retomará sus tiempos normales de suspensión.

## Primeros pasos

| Para Windows 11 de 64 bits | Cómo abrir Beca |
| --- | --- |
| **[beca.exe](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/beca.exe)** | Guarda el archivo en una carpeta propia y haz doble clic. |
| [Beca-Windows-x64.zip](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/Beca-Windows-x64.zip) | Extrae el mismo ejecutable y ábrelo. |

Elige una descarga. Los dibujos vienen dentro del ejecutable y la aplicación funciona con una cuenta normal de Windows. Una carpeta con permisos de escritura, como `%LOCALAPPDATA%\Programs\Beca`, permite actualizarla en el mismo lugar.

## Controles

Busca el icono del guiño junto al reloj. Si está oculto, pulsa la flecha **∧**.

| Gesto | Resultado |
| --- | --- |
| Clic en el personaje | Pausa Don’t Sleep y oculta a Beca. |
| Clic en el icono junto al reloj | Alterna entre activar y pausar. |
| Clic derecho en el icono | Abre los modos, el inicio con Windows y las actualizaciones. |
| **Salir** | Cierra Beca y libera su solicitud de energía. |

Puedes dejar el modo **Automático** o elegir **Merodear** y **Jugar en el puff**. Beca consulta al Explorador las posiciones de las carpetas cada 20 segundos en los modos de paseo. El movimiento se anima con un temporizador y los clics atraviesan las zonas transparentes.

### Iniciar con Windows

Activa **Iniciar con Windows** en el menú para que Beca aparezca al iniciar sesión con tu cuenta. La opción viene desmarcada. Puedes pausarla por el resto de la sesión con un clic. La próxima vez que inicies sesión volverá a estar activa.

La casilla administra su propio acceso directo en la carpeta de inicio. Si creaste uno manualmente en `shell:startup` con una versión anterior, retíralo para controlar el inicio únicamente desde el menú.

## Actualizaciones

**¿Vienes de la v0.1.0?** Elige **Salir**, [descarga la nueva versión](https://github.com/SangsterPrime/Don-t-Sleep/releases/latest/download/beca.exe), sustituye el archivo anterior en la misma carpeta y ábrelo. Tu modo de escritorio se conserva.

Desde la v0.2.0, Beca consulta la última versión estable de GitHub al abrirse y cada 24 horas. También puedes elegir **Buscar actualizaciones** desde el icono.

- **Aviso predeterminado.** Cuando haya una nueva versión, abre el menú y pulsa **Actualizar a v…**. La opción queda visible aunque Windows silencie la notificación.
- **Actualizar automáticamente.** Marca esta casilla para que Beca descargue e instale las versiones nuevas y vuelva a abrirse. La pausa se conserva durante el reinicio de la aplicación.

Antes de sustituir el archivo, Beca comprueba el tamaño y la huella SHA-256 de la descarga con los datos de GitHub Releases. Las preferencias se guardan en `%LOCALAPPDATA%\Sangster\Beca`.

## Preguntas frecuentes

<details>
<summary>¿Qué pasa si bloqueo el equipo o cierro la tapa?</summary>

Beca evita la suspensión por inactividad mediante la API de energía de Windows. Puedes bloquear la sesión o suspender el equipo manualmente. Al cerrar la tapa se aplica la acción configurada en Windows.

</details>

<details>
<summary>¿Qué ocurre durante una presentación o un juego?</summary>

Cuando Windows informa de una presentación o de una aplicación a pantalla completa, Beca se oculta y mantiene la solicitud de energía activa. Puedes pausarla desde la bandeja.

</details>

<details>
<summary>¿Cómo quito Beca del equipo?</summary>

Desmarca **Iniciar con Windows**, selecciona **Salir** y elimina el ejecutable. Si quieres borrar también las preferencias, elimina la carpeta `%LOCALAPPDATA%\Sangster\Beca`.

</details>

## Desarrollo

Para compilar en Windows, usa Rust estable con la cadena MSVC, las herramientas de compilación de Visual Studio para C++ y el SDK de Windows.

```powershell
cargo test
cargo build --release
```

El ejecutable queda en `target\release\beca.exe`. El script PowerShell original sigue disponible para mantener también la pantalla encendida desde la terminal.

| Recurso | Uso |
| --- | --- |
| [Releases](https://github.com/SangsterPrime/Don-t-Sleep/releases) | Versiones publicadas y descargas portables. |
| [Actions](https://github.com/SangsterPrime/Don-t-Sleep/actions/workflows/beca-windows.yml) | Pruebas y compilaciones por rama. Abre una ejecución correcta y busca **Artifacts → Beca-Windows-x64** con tu sesión iniciada. |
| **Code → Download ZIP** | Código fuente del repositorio. |

[Informar de un problema](https://github.com/SangsterPrime/Don-t-Sleep/issues) · [SangsterPrime](https://github.com/SangsterPrime)
