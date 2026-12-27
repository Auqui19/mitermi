<p align="center">
  <img src="docs/logo.png" width="132" alt="Logo de mitermi" />
</p>

<h1 align="center">mitermi</h1>

<p align="center">
  Una terminal moderna para Windows, escrita en Rust y pensada para flujos de trabajo con IA.
</p>

<p align="center">
  <a href="https://github.com/Auqui19/mitermi/releases/latest/download/mitermi-setup-0.1.0.exe">
    <strong>Descargar mitermi para Windows (.exe)</strong>
  </a>
  ·
  <a href="https://github.com/Auqui19/mitermi/releases/latest">
    Ver todas las descargas
  </a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-MIT-blue?style=for-the-badge" alt="Licencia MIT" /></a>
  <img src="https://img.shields.io/badge/Rust-edition_2024-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Windows-10_%7C_11-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/UI-egui_%2F_eframe-6E4BFF?style=for-the-badge" alt="egui / eframe" />
  <img src="https://img.shields.io/badge/estado-alfa-yellow?style=for-the-badge" alt="Estado alfa" />
</p>

<p align="center">
  <img src="docs/screenshot.png" width="860" alt="Pantalla inicial de mitermi" />
</p>

---

## ¿Qué es mitermi?

**mitermi** es un emulador de terminal nativo para Windows construido íntegramente en Rust. Combina un
pseudo-terminal real (ConPTY) con un motor de emulación VT y una interfaz propia dibujada con `egui`,
pensada para organizar sesiones de terminal y herramientas de IA en un solo lugar.

- 🦀 **Rust puro** en toda la lógica: PTY, emulación, render e interfaz.
- ⚡ **Ligero y rápido**: sin Electron, sin navegador incrustado.
- 🎨 **Interfaz propia**: sidebar de sesiones y carpetas, ventana sin marcos y tema oscuro.
- 🤖 **Preparada para IA**: cada sesión puede identificarse con el logo de su herramienta
  (PowerShell, Claude, Gemini, OpenAI, OpenCode…).
- 🔓 **Código abierto** bajo licencia MIT.

## Características

### Terminal
- **PTY real con ConPTY** (`portable-pty`): lanza PowerShell 7 (`pwsh`) y usa Windows PowerShell como alternativa.
- **Carga tu `$PROFILE`**: el shell se ejecuta sin `-NoProfile`, por lo que tu prompt, tema y funciones se aplican solos.
- **Emulación VT** con `vt100`: pantalla alternativa, cursor, scrollback del parser y Secuencias CSI/OSC.
- **Color completo**: 16 colores ANSI, 256 colores y **TrueColor** (`38;2` / `48;2`) sin conversiones ni mezclas.
- **Atributos de texto**: `bold`, `dim`, `italic`, `underline`, `inverse` y resets (`SGR 0/22/23/24/27/39/49`).
- **Entrada completa**: texto, Enter, Backspace, Tab, Escape, flechas, Home/End, Insert/Delete, PageUp/PageDown, F1–F12, Ctrl+letra y Alt+letra.
- **Ratón**: reenvío de clic y rueda con codificación SGR cuando la aplicación lo solicita.
- **Pegado con bracketed paste** y respuesta a consultas de terminal (DSR, DA1, OSC 10/11).
- **Redimensionado real**: al cambiar la ventana o plegar el sidebar, el PTY se redimensiona y el shell se entera.

### Interfaz
- **Sidebar de sesiones**: crea sesiones, organízalas en **carpetas**, fíltralas con el buscador, renómbralas con doble clic y arrástralas para reordenarlas o moverlas entre carpetas. Cada sesión muestra debajo de su título la carpeta actual, que se actualiza al hacer `cd`.
- **Folders de trabajo**: agrupa sesiones (nombre, icono y carpeta de proyecto) en un folder; al hacer clic en él se abre como una **carpeta** en la lista principal con todas sus sesiones dentro.
- **Folders de trabajo persistentes en SQLite**: los folders de trabajo y sus sesiones plantilla se guardan en `%APPDATA%\mitermi\mitermi.db`. Las sesiones y carpetas de la lista principal no se guardan: al cerrar la app se descartan y al abrir se empieza con una sesión limpia.
- **Icono por sesión**: elige entre los SVG disponibles en `assets/icons/ai/`; por defecto PowerShell.
- **Sesión activa resaltada** y cierre con `×`; al cerrar la última sesión, la app se cierra.
- **Arranque directo**: al abrir mitermi se crea automáticamente una sesión.
- **Ventana sin bordes nativos**: pestaña superior que baja al acercar el cursor al borde, con minimizar, maximizar y cerrar; arrastre y doble clic para maximizar.
- **Marco nativo de Windows 11**: sombra y esquinas redondeadas gestionadas por DWM.
- **Redimensionado por los bordes** y **barra de título** propia.
- **Icono de aplicación** incrustado en el `.exe` y en la ventana.

## Arquitectura

mitermi separa claramente el **motor de terminal**, la **interfaz** y el **estado de la aplicación**:

```text
src/
├─ main.rs              Arranque: ventana, icono, tema y fuentes
├─ app.rs               Estado (MitermiApp), eframe::App y lógica de sesiones
├─ models.rs            Session, Folder, KindIcon
├─ theme.rs             Paleta de colores y constantes de layout
├─ icons.rs             Iconos vectoriales (lupa, carpeta, +, ×…)
├─ fonts.rs             Carga de fuentes del sistema (Cascadia Mono / Fira Code NF)
├─ assets.rs            Iconos SVG de IA, degradado aurora y utilidades de dibujo
├─ branding.rs          Icono de ventana y marco nativo DWM
├─ terminal/
│  ├─ mod.rs            Terminal: PTY, lectura/escritura, resize y ciclo de vida
│  ├─ render.rs         Dibujo de la rejilla y del cursor en egui
│  ├─ input.rs          Teclado, ratón (SGR), pegado y respuestas al shell
│  └─ colors.rs         SGR 16/256/TrueColor y atributos de texto
└─ ui/
   ├─ sidebar.rs        Sesiones, carpetas, buscador y acciones
   ├─ session_row.rs    Fila de sesión
   ├─ panel.rs          Panel de la terminal activa
   ├─ titlebar.rs       Pestaña de ventana, botones y arrastre
   ├─ dialogs.rs        Nueva carpeta, renombrar sesión y menú de iconos
   ├─ resize.rs         Zonas de redimensionado en los bordes
   └─ widgets.rs        Botones de icono
```

| Capa | Responsabilidad | Crates |
|---|---|---|
| `terminal/` | PTY, emulación VT, colores, entrada y render de la rejilla | `portable-pty`, `vt100` |
| `ui/` | Sidebar, panel, pestaña de ventana, diálogos y widgets | `eframe` / `egui` |
| `app.rs` | Estado de sesiones y carpetas, coordinación entre capas | `eframe` |
| `storage.rs` | Persistencia de folders de trabajo y sus sesiones plantilla | `rusqlite` (SQLite embebido) |
| `assets.rs` / `icons.rs` | SVG incrustados y rasterizados con `resvg`, iconos vectoriales propios | `resvg`, `image` |

Empaquetado: `installer/mitermi.iss` (instalador Inno Setup), `scripts/build-installer.ps1`
(compila y genera el instalador en `dist/`) y `.github/workflows/release.yml` (release automática
con instalador y ZIP portable).

## Empezando

### Instalar en Windows (instalador)

1. Descarga el instalador `mitermi-setup-<versión>.exe` desde [Releases](https://github.com/Auqui19/mitermi/releases).
2. Ejecútalo y sigue el asistente.
3. Abre **mitermi** desde el menú Inicio (opcionalmente marca el acceso directo del escritorio).

- Se instala por usuario en `%LOCALAPPDATA%\Programs\mitermi`, **sin pedir administrador**.
- Añade **«Abrir en mitermi»** al menú contextual de carpetas y unidades (casilla marcada por
  defecto en el instalador). En Windows 11 aparece en **Mostrar más opciones**.
- Se desinstala como cualquier app: **Configuración → Aplicaciones → Aplicaciones instaladas**.
- También se publica un **ZIP portable**: un único `mitermi.exe` autocontenido, ya que los
  iconos SVG de IA y de la interfaz van incrustados en el binario.

> **Nota:** el instalador no está firmado con un certificado de código, así que SmartScreen puede
> avisar la primera vez: pulsa **Más información → Ejecutar de todas formas**.

### Requisitos (para compilar)

- **Windows 10 u 11**
- **Rust** (edición 2024; recomendado 1.85 o superior) con el toolchain `x86_64-pc-windows-msvc`
- **Visual Studio Build Tools** con *Desktop development with C++* (enlazador de MSVC y Windows SDK)
- Opcional: **PowerShell 7** (`pwsh`) para usar tu perfil moderno
- Opcional: fuentes **Cascadia Mono** (incluida en Windows 11) y **FiraCode Nerd Font Mono**

### Clonar y ejecutar

```powershell
git clone https://github.com/Auqui19/mitermi.git
cd mitermi
cargo run --release
```

El binario queda en `target\release\mitermi.exe` y funciona por sí solo (sin carpeta `assets`).

### Crear el instalador

Instala [Inno Setup 6](https://jrsoftware.org/isdl.php) (`winget install --id JRSoftware.InnoSetup -e`) y ejecuta:

```powershell
.\scripts\build-installer.ps1
```

El script compila en release, elimina instaladores antiguos de `dist\` y genera
`dist\mitermi-setup-<versión>.exe`, tomando la versión de `Cargo.toml`. El workflow
`.github/workflows/release.yml` hace lo mismo al subir un tag `v*` y publica en GitHub Releases
el instalador y el ZIP portable. Recuerda subir la versión de `Cargo.toml` antes de crear un tag.

> **Iconos extra:** los SVG de `assets/icons/ai/` (logos de IA) y `assets/icons/ui/` (iconos de la
> interfaz) van incrustados en el ejecutable. Si quieres añadir o sobrescribir iconos sin
> recompilar, crea esa misma carpeta junto al `.exe` y se cargarán encima.

## Configuración

### Shell

mitermi intenta lanzar `pwsh.exe` (PowerShell 7). Si no está instalado, usa `powershell.exe`.
En ambos casos se cargan los perfiles del usuario, así que verás tu prompt y tu tema habituales.

### Fuentes

Al arrancar se cargan desde `C:\Windows\Fonts`:

1. **Cascadia Mono** como fuente principal de la terminal.
2. **FiraCode Nerd Font Mono** como respaldo para glifos Nerd Font (iconos del prompt).

Si no están instaladas, se usa la fuente monoespaciada por defecto de egui.

### Datos guardados

La app guarda automáticamente en `%APPDATA%\mitermi\mitermi.db` (SQLite embebido en el `.exe`)
**solo los folders de trabajo** y sus sesiones plantilla (nombre, icono y carpeta). Las sesiones y
carpetas de la lista principal viven en memoria: al cerrar mitermi se descartan y la próxima vez se
empieza con una sesión nueva. Para borrar también los folders de trabajo, cierra la app y elimina
ese archivo.

### Iconos de IA y de interfaz

- **IA:** añade tus SVG en `assets/icons/ai/` (por ejemplo `claude.svg`, `gemini.svg`,
  `opencode-dark.svg`). Aparecerán automáticamente en el menú que se abre al hacer clic en el
  icono de una sesión.
- **Interfaz:** los SVG de `assets/icons/ui/` (por ejemplo `edit.svg`, `folder-plus.svg`) se usan
  para los botones y se tiñen con el color de cada estado. Si falta uno, se dibuja el icono
  vectorial de respaldo.

## Uso

| Acción | Cómo |
|---|---|
| Crear sesión | Botón **Nueva sesión** |
| Crear carpeta | Botón de carpeta junto a *Nueva sesión* |
| Añadir sesión a una carpeta | `+` que aparece al pasar el ratón por la carpeta |
| Renombrar sesión | **Doble clic** sobre la sesión |
| Renombrar carpeta | **Doble clic** sobre el nombre de la carpeta |
| Eliminar carpeta | `×` en la cabecera de la carpeta → confirmar (cierra también sus sesiones) |
| Reordenar sesiones | Arrastra una sesión y suéltala en otra posición |
| Mover sesión a una carpeta | Arrastra la sesión y suéltala sobre la carpeta |
| Folders de trabajo | Botón **Folder de trabajo** al final del sidebar → crear/editar y hacer clic para abrir sus sesiones |
| Cambiar icono de sesión | Clic en el icono de la sesión |
| Cerrar sesión | `×` al pasar el ratón por la sesión |
| Plegar el sidebar | Icono de sidebar arriba a la izquierda |
| Controles de ventana | Acerca el cursor al borde superior |
| Enfocar la terminal | Clic dentro del panel |
| Abrir mitermi en una carpeta | Clic derecho sobre la carpeta → **Abrir en mitermi** (Windows 11: *Mostrar más opciones*) |

## Roadmap

- [x] PTY real con ConPTY y PowerShell 7
- [x] Emulación VT con 16/256/TrueColor y atributos de texto
- [x] Ratón (SGR) y bracketed paste
- [x] Sidebar con sesiones, carpetas, búsqueda y renombrado
- [x] Iconos SVG por sesión
- [x] Ventana sin bordes con pestaña de controles
- [x] Icono de aplicación e icono del `.exe`
- [x] Instalador de Windows (Inno Setup) y assets incrustados en el binario
- [ ] Scrollback con rueda del ratón
- [ ] Selección de texto y copiar/pegar con el ratón
- [ ] Icono de sesión → comando (`claude`, `opencode`, `gemini`…)
- [x] Persistencia en SQLite de folders de trabajo y sus sesiones plantilla
- [ ] Persistencia de ajustes (ventana, tema)
- [ ] Temas y configuración de apariencia

## Contribuir

Las contribuciones son bienvenidas:

1. Abre un *issue* para reportar errores o proponer ideas.
2. Haz un *fork* del repositorio.
3. Crea una rama: `git checkout -b feat/mi-mejora`.
4. Ejecuta `cargo fmt` y `cargo clippy` antes de abrir el *pull request*.
5. Describe claramente el cambio y, si aplica, añade capturas.

## Licencia

Distribuido bajo la licencia **MIT**. Consulta el archivo [LICENSE](LICENSE) para más información.

---

<p align="center">
  Hecho con 🦀 Rust y ☕ por <a href="https://github.com/Auqui19">Auqui19</a>
</p>
