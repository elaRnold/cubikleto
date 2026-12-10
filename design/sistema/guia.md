# Cubikleto: guía del sistema de diseño

Cubikleto ayuda a resolver un cubo de Rubik: el usuario fotografía su cubo (o copia sus colores a mano), pulsa **Resolver** y ve cada giro en 3D. Admite **3×3** y **4×4**. La estética es **Arcade**: una máquina recreativa de noche, oscura, con magenta y cian de neón.

## Pantallas

- **Pantalla Resolver** (`components/PantallaResolver`): cubo 3D, colores de las caras, pincel por pieza, solución animada paso a paso y acceso al escaneo.
- **Pantalla Escanear** (`components/PantallaEscanear`): fotografía las 6 caras en orden y detecta el color de cada casilla, con corrección manual de las casillas dudosas.

Las dos son prototipos interactivos y sirven de referencia de comportamiento, no solo de aspecto.

## Contenido y voz

- Habla de tú, en español neutro, con frases cortas que empiezan por un verbo: «Arrastra para girar», «Centra la cara Frente en el recuadro», «Toca una pieza para pintarla».
- Celebra con mesura: «¡Resuelto!», «¡Cubo completo!». Sin emojis.
- Escribe en mayúsculas la marca (`display`), los títulos de panel (`title`), los botones principales (`button`) y el estado (`status`). El resto va en minúsculas normales.
- Usa siempre la notación de Singmaster: `R L U D F B`, `'` para el giro antihorario y `2` para el doble, en el estilo `move`. No la traduzcas.
- Nombra las caras como Arriba (U), Abajo (D), Frente (F), Atrás (B), Derecha (R) e Izquierda (L), siempre con su letra.
- Escribe los tamaños como «3×3» y «4×4», con el signo ×.
- La línea de estado dice dónde está el cubo: «Cubo 3×3 · mezclado», «Paso 4 de 14», «Cara 2 de 6», «Casilla corregida».

## Color

- Pinta el fondo con `bg` (azul noche, nunca negro puro), el panel lateral con `surface` y los rellenos suaves con `surface-2`.
- Escribe en `ink` el texto principal y en `ink-muted` el secundario. Los dos superan 6.8:1 sobre `bg`, `surface` y `surface-2`.
- Reserva `accent` (magenta) para la acción principal (Resolver, Tomar foto), la pestaña activa, el movimiento en curso y el progreso. El texto sobre él va en `on-accent`.
- Usa `accent-2` (cian) para el cronómetro, los títulos de panel, el botón reproducir, la guía de la cámara y el anillo de foco. Como texto, solo sobre `bg` o `surface`.
- `face-u` … `face-b` son los colores por defecto del cubo. El usuario los cambia, así que lee siempre los tokens y no uses colores fijos. La detección de la cámara compara con estos mismos valores.
- `cube-body` es el plástico del cubo. Va siempre casi negro para que cualquier pegatina contraste.
- El acento nunca imita una cara del cubo: ni rojo, ni verde, ni azul, ni naranja, ni amarillo, ni blanco puros en la interfaz.

## Tipografía

- Usa Chakra Petch (`--font-display`) para la interfaz y Share Tech Mono (`--font-mono`) para cifras, notación y estado. Las dos están en Google Fonts.
- Estilos: `display` para la marca, `title` para títulos de panel, `button` para los botones principales, `body` y `small` para el texto, `timer` para el cronómetro, `move` para la notación y `status` para la línea de estado.

## Forma, brillo y espacio

- Radios: `radius-sticker` (2px) en pegatinas y muestras, `radius-control` (6px) en botones y chips, `radius-panel` (12px) en tarjetas y en el visor de la cámara.
- El brillo es la firma de la marca, pero se usa con moderación: `shadow-glow-accent` solo en el botón principal de cada pantalla, `shadow-glow-cyan` en el control cian activo y `shadow-panel` en lo que flota. Nunca pongas brillo en texto largo.
- Fondo del escenario: un halo cian suave detrás del cubo, una retícula de suelo en perspectiva en `line` y una trama de líneas de barrido casi invisible sobre toda la pantalla.
- Espaciado en pasos de 4px (`space-1` a `space-12`): márgenes de página `space-8`, relleno de panel `space-6`, separación entre controles `space-2`.
- Estructura: barra superior de 72px, escenario flexible a la izquierda y panel de 372px a la derecha.

## El cubo en 3D

- Vista inicial con Arriba, Frente y Derecha a la vista (−26° de inclinación y −36° de giro). Se gira arrastrando.
- Un giro de capa dura 260 ms (220 ms paso a paso), con curva `cubic-bezier(.4,0,.2,1)`. No animes la cámara mientras gira una capa.
- Tamaño de pieza: 80px en el 3×3 y 62px en el 4×4.

## Escaneo con cámara

- Pide las caras siempre en este orden: Arriba con el Frente hacia el usuario; luego Frente, Derecha, Atrás e Izquierda con Arriba hacia arriba; por último Abajo con el Frente hacia arriba.
- Guía cuadrada con esquinas en `accent-2` y el resto del visor oscurecido.
- Marca las casillas dudosas con un borde `accent` que parpadea, y deja corregir cualquier casilla tocándola en el esquema desplegado.
- Ofrece siempre «Subir foto» además de la cámara.

## Iconografía

Iconos de trazo de 2px con extremos redondeados, en SVG y en `currentColor`: cámara, subir, reiniciar, anterior, siguiente, reproducir y pausa. Para ampliar el set, usa Lucide, que tiene el mismo trazo. Sin emojis.

## Accesibilidad

- Cada cara se identifica por nombre y letra, no solo por su color.
- El foco visible es un anillo de 2px en `accent-2`.
- Ningún texto depende del brillo para leerse.
