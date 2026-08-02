# Desktop Cat — notas de setup

Registro completo de como se armo este prototipo: entorno detectado, dependencias
instaladas, decisiones de configuracion de Bevy, problemas encontrados durante el
setup y como se resolvieron. Pensado para poder retomar el proyecto sin tener que
redescubrir todo esto de nuevo.

## 1. Entorno detectado

| Item | Valor |
|---|---|
| Distro | Ubuntu 22.04.5 LTS (Jammy) |
| Sesion grafica | **Wayland** (`XDG_SESSION_TYPE=wayland`) |
| Desktop | GNOME (`XDG_CURRENT_DESKTOP=ubuntu:GNOME`) -> compositor **Mutter** |
| Compositor wlroots | No (Mutter no es wlroots-based) |
| Maquina | ThinkPad t490s, maquina real (no contenedor) |

Este dato importa porque **Wayland en general** (no solo Mutter) limita algunas
cosas que un desktop pet necesita — ver la seccion de limitaciones mas abajo.

## 2. Dependencias del sistema instaladas

```
sudo apt update && sudo apt install -y \
  build-essential pkg-config \
  libasound2-dev libudev-dev \
  libx11-dev libxkbcommon-dev libwayland-dev \
  libxkbcommon-x11-0 \
  mesa-utils
```

La mayoria ya estaban instaladas en el sistema. Los unicos paquetes nuevos fueron
`libasound2-dev` (headers de ALSA, audio) y `libudev-dev` (headers de udev, input).

## 3. Rust

Ya estaba instalado via `rustup`:

- `rustc 1.96.0`, toolchain `stable-x86_64-unknown-linux-gnu` (activo y default).
- `rust-analyzer` ya estaba disponible como componente (`~/.cargo/bin/rust-analyzer`).

No hizo falta instalar rustup ni el toolchain.

## 4. Estructura del proyecto

```
desktop_cat/
├── Cargo.toml
├── Cargo.lock              # versionado (es un binario, no una lib)
├── .gitignore
├── DESKTOP_CAT.md          # este archivo
├── assets/
│   └── sprites/
│       ├── placeholder.png # circulo gris 64x64, generado con PIL
│       └── README.md       # convenciones para el sprite sheet definitivo
└── src/
    └── main.rs
```

Nota: `CARGO_TARGET_DIR` esta seteado globalmente en este equipo a
`~/.cargo-targets`, asi que el directorio `target/` de este proyecto **no** vive
dentro de la carpeta del repo (por eso no lo vas a ver con `ls`).

## 5. Cargo.toml — features de Bevy elegidas

Bevy **0.19.0** reestructuro bastante su sistema de features respecto a versiones
mas viejas (ahora hay meta-features como `2d`/`3d`/`ui`/`audio`), pero las features
"de bajo nivel" siguen existiendo por separado, y son las que se usaron aca con
`default-features = false`:

```toml
bevy = { version = "0.19.0", default-features = false, features = [
    "std", "async_executor", "multi_threaded",   # runtime / task pool
    "bevy_winit", "x11", "wayland",               # ventana / input
    "bevy_asset", "png",                          # carga de assets (PNG)
    "bevy_render", "bevy_core_pipeline",          # motor de render base
    "bevy_sprite", "bevy_sprite_render",          # sprites (datos + renderer, separados en 0.19)
] }
```

Por que cada una:

- **`std`**: habilita la stdlib de Rust (Bevy soporta `no_std`, pero para un
  prototipo de escritorio no hace falta esa complejidad).
- **`async_executor` + `multi_threaded`**: pool de tareas asincronas que usa Bevy
  internamente (carga de assets, scheduler de ECS en varios hilos).
- **`bevy_winit` + `x11` + `wayland`**: crea la ventana del SO y soporta ambos
  backends de sesion grafica (importante porque este equipo corre Wayland pero
  eventualmente se puede probar en X11).
- **`bevy_asset` + `png`**: sistema de carga de assets + decodificador PNG,
  necesario para cargar el sprite del gato.
- **`bevy_render` + `bevy_core_pipeline`**: motor de render (wgpu) y el pipeline
  "core" que hace falta para que una camara 2D dibuje algo.
- **`bevy_sprite` + `bevy_sprite_render`**: en Bevy 0.19 el renderer de sprites se
  separo de los componentes de datos — hacen falta las dos, si falta
  `bevy_sprite_render` el `Sprite` no se dibuja aunque compile bien.

Estas features son "auto-consistentes": por ejemplo `bevy_sprite_render` implica
`bevy_sprite` + `bevy_material` + `bevy_core_pipeline`, y `bevy_render` implica
`bevy_camera` + `bevy_mesh` + `bevy_window`. Se verifico leyendo el
`Cargo.toml` publicado de `bevy_internal` para confirmar que no faltaba nada.

### Perfil de desarrollo

```toml
[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

El propio codigo del proyecto compila rapido (opt-level 1), pero las dependencias
(incluido Bevy) se compilan optimizadas (opt-level 3) para que el juego corra a
velocidad decente en desarrollo. Es la config que recomienda la documentacion
oficial de Bevy.

## 6. assets/sprites/

Por ahora solo esta `placeholder.png`: un circulo gris de 64x64 con canal alfa,
generado con Python + Pillow. Las convenciones esperadas para el sprite sheet
final del gato estan documentadas en `assets/sprites/README.md` (tamano de frame,
organizacion por filas de animacion, nombre de archivo esperado).

## 7. src/main.rs — decisiones de la ventana

El codigo esta comentado en detalle, pero el resumen de las decisiones no obvias:

- **`transparent: true`**: necesario pero **no suficiente** por si solo (ver mas
  abajo, `composite_alpha_mode`).
- **`decorations: false`**: sin barra de titulo ni bordes, para que la ventana
  parezca "solo el gato" y no una app de escritorio comun. Efecto secundario: la
  ventana no se puede arrastrar con el mouse porque no hay de que agarrar (se
  podria implementar drag manual con `window.drag_window()` en el futuro).
- **`window_level: WindowLevel::AlwaysOnTop`**: pedido, pero con la limitacion de
  Wayland descripta abajo.
- **`ClearColor(Color::NONE)`**: color de fondo con alpha 0, para que el "fondo"
  de la escena sea realmente transparente en vez de negro opaco.
- **`composite_alpha_mode: CompositeAlphaMode::PreMultiplied`**: ver la seccion
  de troubleshooting, es el fix al problema de "ventana con fondo negro solido".

## 8. Como correr el proyecto

```
cd ~/lttc/code/Desktop_Cat/desktop_cat
cargo run
```

La primera compilacion tarda varios minutos (Bevy trae muchas dependencias:
wgpu, naga, winit, etc.). Las siguientes son incrementales y mucho mas rapidas
(unos segundos) gracias a la cache de `~/.cargo-targets`.

## 9. Limitaciones conocidas (sesion Wayland / GNOME)

- **`AlwaysOnTop` no funciona en Wayland**. Esto esta confirmado leyendo el
  codigo fuente de `bevy_window` (crate `bevy_window-0.19.0/src/lib.rs`): el
  campo `window_level` esta documentado como *"iOS / Android / Web / Wayland:
  Unsupported"*. No es un tema especifico de GNOME/Mutter — **ningun**
  compositor Wayland lo soporta via winit, ni siquiera los basados en wlroots
  (Hyprland, Sway), porque el protocolo estandar de Wayland no le da esa
  capacidad a los clientes. Para probar el comportamiento real de always-on-top
  hace falta una **sesion X11**.
- **Mover la ventana con el mouse**: no implementado. Sin decoraciones no hay
  barra de titulo para arrastrar; requeriria codigo propio.
- **Transparencia**: funciona, pero no "de fabrica" — ver troubleshooting.

## 10. Troubleshooting / cosas que salieron mal durante el setup

### 10.1 Ventana con fondo negro solido en vez de transparente

Con `transparent: true` + `ClearColor(Color::NONE)` la ventana aparecia con un
fondo negro cuadrado solido en vez de transparente. La causa: Bevy usa por
default `composite_alpha_mode: CompositeAlphaMode::Auto`, que en este sistema
resolvia a `Opaque` (el canal alfa se ignora, tratando el clear color `(0,0,0,0)`
como negro opaco `(0,0,0,1)`).

Se probaron las 4 variantes explicitas de `CompositeAlphaMode`:

| Variante | Resultado en este equipo |
|---|---|
| `Auto` (default) | Compila y corre, pero fondo negro solido (resuelve a `Opaque`) |
| `PostMultiplied` | **Panic al arrancar**: `Surface is not configured for presentation` |
| `Inherit` | **Panic al arrancar**: mismo error |
| `PreMultiplied` | **Funciona** — transparencia real, confirmado visualmente |

La solucion final fue setear `composite_alpha_mode: CompositeAlphaMode::PreMultiplied`
explicitamente en el `Window`. Nota para el futuro: en este modo el compositor
espera que el color RGB ya venga multiplicado por el alfa. Para el placeholder
actual (alfa binario, 0 o 255) no hay diferencia visual, pero si el sprite sheet
final tiene bordes suavizados (alfa intermedio) puede hacer falta revisar que no
se vean mas oscuros de lo esperado en los bordes.

### 10.2 Disco lleno durante la primera compilacion

La primera vez que se corrio `cargo build`, el filesystem raiz (`/`, 96GB) llego
a **100% de uso con ~0 bytes libres**, y el build fallo (no por un error de
compilacion, sino por falta de espacio en disco). El disco ya estaba
practicamente lleno antes de empezar; la descarga de las dependencias de Bevy
(~780MB en `~/.cargo`) alcanzo para terminar de llenarlo.

Se libero espacio con limpieza estandar y no destructiva (no se toco ningun
archivo personal):

```
sudo apt clean                              # cache de .deb (500M)
sudo journalctl --vacuum-size=100M          # logs de systemd (~176M liberados)
sudo apt autoremove --purge -y              # paquetes huerfanos / kernels viejos
snap list --all | awk '/disabled/{print $1, $3}' | while read snapname revision; do
  sudo snap remove "$snapname" --revision="$revision"
done                                          # revisiones viejas de snap, el mayor aporte
docker system prune -f                       # sin efecto (0 imagenes/containers)
```

Esto llevo el disco de ~500KB libres a ~3.3GB libres, suficiente para compilar
Bevy (que con el set de features usado aca — sin PBR, GLTF, UI, texto ni audio —
pesa bastante menos que un proyecto Bevy "default"). **El disco quedo en ~97% de
uso** despues de la limpieza — vale la pena revisarlo de vez en cuando si se
siguen agregando dependencias pesadas.

### 10.3 Push a GitHub fallaba con 403

El primer intento de `git push` con el remote HTTPS
(`https://github.com/A-Lettuce/Desktop-Cat.git`) fallo con `403 Permission
denied`. La causa: el `credential.helper store` de este equipo tenia guardada una
credencial de **otra** cuenta de GitHub (`yi-ke-sheng-cai`, no relacionada con
`A-Lettuce`), y esa cuenta no tiene permiso de escritura sobre este repo.

Se resolvio pasando el remote a SSH usando la clave especifica de la cuenta
correcta (ya existia un alias `github-alettuce` en `~/.ssh/config` apuntando a
`~/.ssh/id_ed25519_alettuce_git`):

```
git remote set-url origin git@github.com:A-Lettuce/Desktop-Cat.git
git config core.sshCommand "ssh -i ~/.ssh/id_ed25519_alettuce_git -o IdentitiesOnly=yes"
```

El `core.sshCommand` quedo configurado **a nivel de este repo unicamente** (no en
la config global de git/ssh), asi que `git push` / `git pull` desde este proyecto
van a usar automaticamente la identidad correcta sin pasos extra, sin afectar
otros repos ni otras cuentas configuradas en esta maquina.

## 11. Proximos pasos sugeridos (no implementado todavia)

- Reemplazar `placeholder.png` por el sprite sheet real del gato (ver
  convenciones en `assets/sprites/README.md`).
- Animacion: cargar el sprite sheet como `TextureAtlasLayout` y ciclar frames en
  un sistema `Update`.
- Movimiento / IA basica del gato (caminar, dormir, reaccionar al mouse).
- Drag manual de la ventana con el mouse (`window.drag_window()` en un handler de
  click).
- Probar `AlwaysOnTop` real en una sesion X11 (en GNOME: logout -> elegir
  "Ubuntu on Xorg" en la pantalla de login).
