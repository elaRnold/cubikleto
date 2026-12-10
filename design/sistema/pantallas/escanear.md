# Pantalla Escanear

La pantalla de escaneo: el usuario fotografía las seis caras de su cubo y Cubikleto detecta el color de cada casilla, para no tener que pintarlas una a una.

**Flujo**
1. Se abre desde «Escanear con la cámara» en la pantalla Resolver, con el tamaño (3×3 o 4×4) ya elegido.
2. Pide las caras en orden fijo: Arriba (U) con el Frente hacia el usuario; luego Frente, Derecha, Atrás e Izquierda con Arriba hacia arriba; por último Abajo (D) con el Frente hacia arriba. Así la orientación de cada foto es conocida.
3. Con cada «Tomar foto» se toma el centro de cada casilla de la guía, se promedia su color y se asigna a la cara cuyo color (`face-u` … `face-b`) está más cerca en espacio CIELAB. En el 3×3 la casilla central fija el color de la cara.
4. Las casillas dudosas (dos colores casi igual de cerca) parpadean con borde `accent`. Tocar una casilla del esquema la selecciona y muestra los 6 colores para elegir el correcto. El panel incluye «Colores de tu cubo» para ajustar la paleta a las pegatinas reales. Antes de clasificar, cada foto pasa por un balance de blancos para que la luz fría no haga ver azul el blanco.
5. Con las 6 caras, «Ver en 3D y resolver» lleva el estado a la pantalla Resolver.

**Fuentes de imagen:** «Usar cámara» (trasera en el móvil), «Subir foto» (una imagen de la galería) y, sin ninguna de las dos, un cubo de ejemplo para probar el flujo.

**Qué aporta quien la usa:** el tamaño del cubo y la paleta de caras actual; si el usuario cambió los colores de su cubo, la detección compara con esos colores.

**Estilo:** guía cuadrada con esquinas en `accent-2` y `shadow-glow-cyan`; el resto del visor se oscurece. Esquema del cubo desplegado en cruz, con la cara actual en `accent-2`. Botón «Tomar foto» con `shadow-glow-accent`.

**Sí:** di siempre qué cara toca y cómo orientar el cubo; deja corregir cualquier casilla antes de resolver.

**No:** no resuelvas un escaneo con casillas dudosas sin mostrarlas; no exijas la cámara: subir una foto debe funcionar igual.

Vistas: `vistas/05` a `vistas/07`.
