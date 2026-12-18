<div align="center">

<br>

<img src="assets/saludo.gif" width="132" alt="Beca sonríe, saluda con la mano y guiña un ojo">

# Don’t Sleep

**Beca mantiene tu PC despierto mientras tú te tomas un descanso.**  
Una compañera de escritorio para Windows 11 x64, hecha en Rust.

**Versión de desarrollo en revisión de seguridad. Las descargas y la publicación están suspendidas en esta rama.**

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

Esta rama se revisa en Windows 11 x64. Si Defender aisló una copia anterior, mantenla en cuarentena.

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

Beca consulta la versión estable al abrirse y cada 24 horas. También puedes elegir **Buscar actualizaciones** en la bandeja. Esta rama solo avisa. La preferencia antigua de instalación automática se ignora y el programa no descarga, sustituye ni ejecuta archivos de una publicación.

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

[Ver las comprobaciones en Windows](https://github.com/SangsterPrime/Don-t-Sleep/actions/workflows/beca-windows.yml)

### Dónde hacer cambios

| Ruta | Responsabilidad |
| --- | --- |
| [src/main.rs](src/main.rs) | Arranque de la aplicación. |
| [src/app](src/app) | Ciclo de vida de la ventana, energía, temporizadores, eventos y avisos de bandeja. |
| [src/avatar](src/avatar) | Movimiento, poses, animación del puff y dibujo de fotogramas. |
| [src/platform](src/platform) | Integración con el Explorador, la bandeja de Windows y el acceso directo de inicio. |
| [src/settings.rs](src/settings.rs) | Lectura y guardado del modo de escritorio. |
| [src/updates](src/updates) | Consulta de la versión estable de GitHub por HTTPS y validación del número de versión. |
| [assets](assets) | Imágenes, icono y vistas previas. |

El hilo de la ventana coordina los eventos y la solicitud de energía. Las consultas de carpetas y de versiones se ejecutan en hilos separados. La bandeja recibe el texto y el estado de cada opción. El avatar recibe coordenadas y tiempos, sin decidir cuándo usar la red o guardar preferencias.

### Antes de integrar un cambio

Trabaja en una rama desde `dev`, abre la revisión hacia `dev` y reserva la integración en `main` para una versión aprobada. Mantén `Cargo.lock` en el repositorio y revisa los cambios de dependencias junto con su manifiesto.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Las pruebas del acceso directo utilizan una carpeta temporal. Las de versiones usan respuestas locales. Las pruebas nativas de ventana y energía requieren un escritorio de Windows. Durante la revisión de seguridad, el flujo de esta rama carece de permisos de publicación y no distribuye ejecutables.
