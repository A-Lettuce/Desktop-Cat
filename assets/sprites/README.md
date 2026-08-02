# Sprites del gato

Esta carpeta guarda los sprite sheets del "desktop pet". Por ahora solo hay un
`placeholder.png` (un círculo gris) generado automáticamente para que el
prototipo compile y corra sin necesidad de arte final.

## Formato esperado para el sprite sheet definitivo

Cuando reemplaces el placeholder por el sprite sheet real del gato, seguí
estas convenciones (son las más cómodas para trabajar con
`TextureAtlasLayout` de Bevy):

- **Formato de archivo**: PNG con canal alfa (transparencia real, sin fondo
  de color sólido).
- **Grilla uniforme**: todos los frames del mismo tamaño, organizados en
  filas/columnas sin espaciado irregular. Tamaño recomendado por frame:
  **32x32 px** o **64x64 px** (múltiplos de 8 para que escale bien con
  pixel-art).
- **Una fila por animación** (convención sugerida, no obligatoria):
  - Fila 0: `idle` (parado/respirando)
  - Fila 1: `walk` (caminando)
  - Fila 2: `sleep` (durmiendo)
  - Fila 3: `sit` / otras animaciones futuras
- **Nombre de archivo**: `cat_spritesheet.png` (así el código de carga solo
  hay que apuntarlo a ese nombre en vez de `placeholder.png`).
- **Sin padding entre frames** si es posible; si el software de export
  agrega márgenes, hay que ajustar `TextureAtlasLayout::from_grid` con el
  tamaño de celda correcto en `src/main.rs`.

Este documento es un placeholder de las convenciones: ajustalo cuando
definas el sprite sheet real (cantidad de frames por animación, FPS de
reproducción, etc.).
