// Desktop Cat — prototipo de "desktop pet" con Bevy.
//
// Objetivo de este archivo: abrir una ventana sin bordes, transparente y
// "always on top", y dibujar un sprite placeholder (un circulo gris) en el
// centro. Todavia no hay animacion ni logica de IA/movimiento: es la base
// sobre la que se va a construir el gato.

use bevy::prelude::*;
use bevy::window::{CompositeAlphaMode, WindowLevel};

fn main() {
    App::new()
        // `DefaultPlugins` agrupa los plugins "de siempre" de Bevy (ventana,
        // render, input, assets, etc). Como en Cargo.toml usamos
        // `default-features = false`, esta struct solo termina incluyendo
        // los plugins cuyas features activamos a mano (ver comentarios en
        // Cargo.toml). Aca lo unico que customizamos es el `WindowPlugin`,
        // que controla como se crea la ventana principal.
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            // `primary_window: Some(Window { .. })` le dice a Bevy que cree
            // UNA ventana con esta configuracion. Si fuera `None`, la app
            // arrancaria sin ventana (util para herramientas headless).
            primary_window: Some(Window {
                title: "Desktop Cat".into(),

                // Tamano inicial de la ventana. Para un desktop pet chico
                // conviene algo bastante mas pequeno que el default de Bevy
                // (que es 1280x720). Lo podes ajustar cuando tengas el
                // sprite sheet real.
                resolution: (200, 200).into(),

                // Sin esto la ventana se veria como un rectangulo gris:
                // `transparent: true` le pide al compositor que respete el
                // canal alfa de lo que dibujemos, y mas abajo usamos un
                // `ClearColor` con alpha 0 para que el "fondo" de la escena
                // sea realmente transparente (y no negro u opaco).
                transparent: true,

                // `transparent: true` no alcanza por si solo: por default Bevy
                // usa `CompositeAlphaMode::Auto`, que en este sistema termino
                // resolviendo a `Opaque` (fondo negro solido en vez de
                // transparente, porque el canal alfa se ignora en ese modo).
                // Se probaron las 4 variantes explicitas a mano: `PostMultiplied`
                // e `Inherit` causaron panic al arrancar ("Surface is not
                // configured for presentation" - no soportadas por este
                // driver Vulkan/Wayland), y `PreMultiplied` es la que
                // efectivamente funciona en este hardware/compositor.
                //
                // Nota para el futuro: en modo `PreMultiplied` el compositor
                // espera que el color RGB ya venga multiplicado por el alfa.
                // Para sprites con alfa binario (0 o 255, como el placeholder
                // actual) esto no genera diferencia visual, pero si el sprite
                // sheet final tiene bordes suavizados (alfa intermedio), puede
                // hacer falta revisar que no se vean mas oscuros/opacos de lo
                // esperado en los bordes.
                composite_alpha_mode: CompositeAlphaMode::PreMultiplied,

                // Sin barra de titulo ni bordes del window manager: queremos
                // que la ventana parezca "solo el gato" flotando, no una
                // ventana de aplicacion normal.
                decorations: false,

                // Pide que la ventana quede por encima de las demas.
                //
                // IMPORTANTE (leer el resumen final del setup): esto
                // funciona en X11, pero segun la propia documentacion de
                // `bevy_window`, `window_level` NO esta soportado en
                // Wayland (ninguna sesion Wayland, sea GNOME/Mutter,
                // KDE/KWin o un compositor wlroots como Hyprland/Sway,
                // porque el protocolo estandar de Wayland no expone esta
                // capacidad a los clientes). En una sesion Wayland esta
                // linea se ignora silenciosamente: la ventana se crea igual
                // pero puede quedar detras de otras.
                window_level: WindowLevel::AlwaysOnTop,

                // Un desktop pet no necesita que el usuario lo redimensione
                // arrastrando el borde.
                resizable: false,

                ..default()
            }),
            ..default()
        }))
        // `ClearColor` es el color de fondo que Bevy pinta antes de dibujar
        // cualquier sprite, cada frame. `Color::NONE` es (0, 0, 0, alpha=0):
        // negro totalmente transparente. Sin este recurso, el fondo de la
        // ventana se veria opaco aunque `transparent: true` este activado
        // en la ventana.
        .insert_resource(ClearColor(Color::NONE))
        // `Startup` es un schedule que corre una sola vez, al arrancar la
        // app (a diferencia de `Update`, que corre en cada frame).
        .add_systems(Startup, setup)
        .run();
}

/// Sistema de arranque: crea la camara 2D y el sprite placeholder.
///
/// `Commands` es el mecanismo para pedirle al ECS de Bevy que cree
/// (`spawn`) o destruya entidades. `Res<AssetServer>` es un recurso global
/// que sirve para cargar archivos de `assets/` (imagenes, sonidos, etc).
fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Camara 2D: sin una camara en la escena, Bevy no tiene "desde donde"
    // renderizar, y la ventana quedaria vacia. `Camera2d` es un componente
    // "marcador": al agregarlo, Bevy inserta automaticamente los demas
    // componentes que una camara 2D necesita (transform, proyeccion
    // ortografica, etc).
    commands.spawn(Camera2d);

    // `asset_server.load(...)` busca el archivo relativo a la carpeta
    // `assets/` del proyecto (por eso NO se escribe "assets/sprites/...").
    // Devuelve un `Handle<Image>` de inmediato: la imagen se decodifica en
    // segundo plano y Bevy la muestra en cuanto termina de cargar, sin que
    // el `setup` tenga que esperarla.
    let placeholder = asset_server.load("sprites/placeholder.png");

    // `Sprite::from_image` arma un sprite a partir del handle de textura.
    // Como no le pasamos ningun `Transform` explicito, la entidad queda en
    // la posicion default (0, 0, 0) que, con la camara 2D default, es
    // justo el centro de la ventana.
    commands.spawn(Sprite::from_image(placeholder));
}
