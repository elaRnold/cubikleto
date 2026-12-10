# Pantalla Resolver

La pantalla principal de Cubikleto: escenario con el cubo en 3D a la izquierda y panel de colores, pincel y solución a la derecha.

**Qué aporta quien la usa:** el tamaño del cubo (3×3 o 4×4), el color de cada cara (por defecto `face-u` … `face-b`), el color de cada pieza pintada y la lista de movimientos de la solución en notación Singmaster.

**Partes**
- Barra superior: marca, navegación (Resolver, Escanear) y selector 3×3 / 4×4. Solo existen estas dos vistas. La pestaña activa va en `accent` con subrayado.
- Escenario: estado del cubo en estilo `status`, cronómetro en `timer` y `accent-2` con brillo, cubo sobre halo cian y retícula en perspectiva, y controles de reproducción.
- Panel: botón secundario «Escanear con la cámara» (borde y texto `accent-2`), que abre la pantalla de escaneo; «Colores de las caras» (seis caras con nombre y letra), «Pincel», botón **Resolver** (`accent`, `shadow-glow-accent`) y «Solución» con los movimientos en chips.

**Sí:** deja que el cubo sea lo más saturado de la pantalla; muestra siempre el nombre y la letra de cada cara; marca el movimiento en curso en `accent`.

**No:** no pongas brillo en textos largos; no uses un color de cara como acento de la interfaz; no animes la cámara mientras gira una capa.

Vistas: `vistas/01` a `vistas/04`.
