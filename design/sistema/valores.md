# Cubikleto: valores del sistema

Los mismos valores que `tokens.json`, en tablas para leer. Si cambias uno, cámbialo en los dos sitios o vuelve a exportar desde el sistema de diseño.

## Colores

| Nombre | Valor | Uso |
|---|---|---|
| `bg` | `#0b0b1a` | Fondo de la página y del escenario del cubo. Azul noche, nunca negro puro. |
| `surface` | `#14142b` | Panel lateral, botones secundarios y tarjetas sobre bg. |
| `surface-2` | `#20203f` | Relleno sutil: selector 3×3/4×4, chips de movimiento, pista de progreso. |
| `ink` | `#f1f0ff` | Texto principal sobre bg, surface y surface-2 (13.9:1 o más). |
| `ink-muted` | `#a9a7d0` | Texto secundario, pistas y contadores sobre bg, surface y surface-2 (6.8:1 o más). |
| `line` | `#33316a` | Bordes de controles, separadores y la retícula del suelo. |
| `accent` | `#ff2e88` | Magenta neón: botón Resolver, pestaña activa, movimiento en curso y barra de progreso. Texto sobre él en on-accent. |
| `on-accent` | `#0b0b1a` | Texto e iconos sobre accent (5.6:1). |
| `accent-2` | `#2de2e6` | Cian neón: cronómetro, títulos de panel, botón reproducir y anillo de foco. Como texto, solo sobre bg o surface (12:1). |
| `on-accent-2` | `#0b0b1a` | Texto e iconos sobre accent-2. |
| `cube-body` | `#05050d` | Plástico del cubo: el cuerpo entre pegatinas. |
| `face-u` | `#f5f5ff` | Color por defecto de la cara de Arriba (U). El usuario lo puede cambiar. |
| `face-r` | `#ff3b5c` | Color por defecto de la cara Derecha (R). |
| `face-f` | `#39ff88` | Color por defecto de la cara de Frente (F). |
| `face-d` | `#ffe93b` | Color por defecto de la cara de Abajo (D). |
| `face-l` | `#ff9b2f` | Color por defecto de la cara Izquierda (L). |
| `face-b` | `#3b8bff` | Color por defecto de la cara de Atrás (B). |

## Tipografía

- **Chakra Petch** (`display`): interfaz. Google Fonts, pesos 400, 500, 600 y 700.
- **Share Tech Mono** (`mono`): cifras, notación y estado. Google Fonts, peso 400.

| Estilo | Fuente | Tamaño / interlineado | Peso | Espaciado | Uso |
|---|---|---|---|---|---|
| `display` | display | 40px / 44px | 700 | 0.04em | Marca y titulares; siempre en mayúsculas. |
| `title` | display | 14px / 20px | 600 | 0.14em | Títulos de panel en mayúsculas, color accent-2. |
| `button` | display | 17px / 20px | 600 | 0.16em | Botón principal, en mayúsculas. |
| `body` | display | 15px / 22px | 500 | 0 | Texto de interfaz y navegación. |
| `small` | display | 13px / 18px | 500 | 0 | Pistas, nombres de cara y textos de ayuda, en ink-muted. |
| `timer` | mono | 38px / 40px | 400 | 0 | Cronómetro, en accent-2 con brillo. |
| `move` | mono | 15px / 20px | 400 | 0 | Notación de movimientos y letras de cara. |
| `status` | mono | 12px / 16px | 400 | 0.08em | Estado del cubo, en mayúsculas y ink-muted. |

## Espaciado

| Nombre | Valor | Uso |
|---|---|---|
| `space-1` | `4px` | Separación mínima: entre chips de movimiento. |
| `space-2` | `8px` | Entre controles relacionados. |
| `space-3` | `12px` | Relleno interno de controles. |
| `space-4` | `16px` | Relleno de tarjetas pequeñas. |
| `space-6` | `24px` | Relleno de paneles y del escenario. |
| `space-8` | `32px` | Márgenes laterales de la página. |
| `space-12` | `48px` | Separación entre bloques grandes. |

## Radios

| Nombre | Valor | Uso |
|---|---|---|
| `radius-sticker` | `2px` | Esquina de cada pegatina del cubo y de las muestras de color. |
| `radius-control` | `6px` | Botones, campos, chips de movimiento y selector de tamaño. |
| `radius-panel` | `12px` | Tarjetas y diálogos que floten sobre el escenario. |

## Brillos y sombras

| Nombre | Valor | Uso |
|---|---|---|
| `shadow-panel` | `0 0 0 1px rgba(255,46,136,0.35), 0 0 28px rgba(255,46,136,0.25)` | Elemento activo del selector y tarjetas flotantes. |
| `shadow-glow-accent` | `0 0 0 2px #0b0b1a, 0 0 0 3px #ff2e88, 0 0 28px rgba(255,46,136,0.55)` | Botón Resolver: doble anillo magenta con halo. |
| `shadow-glow-cyan` | `0 0 16px rgba(45,226,230,0.5)` | Botón reproducir y otros controles cian activos. |

## Movimiento

- Giro de una capa: 260 ms; 220 ms en modo paso a paso.
- Curva: `cubic-bezier(.4,0,.2,1)`.
- La cámara y una capa nunca se animan a la vez.
