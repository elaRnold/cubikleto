# Cubikleto: sistema de diseño

Esta carpeta es el sistema de diseño de Cubikleto (variante **Arcade**) listo para guardar dentro del proyecto. No contiene código: solo la guía, los valores y las vistas de referencia.

## Qué hay dentro

| Carpeta o archivo | Para qué sirve |
|---|---|
| `sistema/guia.md` | La guía completa: voz, color, tipografía, forma, el cubo en 3D, el escaneo, iconos y accesibilidad. Empieza aquí. |
| `sistema/valores.md` | Todos los colores, estilos de texto, espacios, radios y brillos en tablas. |
| `sistema/tokens.json` | Los mismos valores en un formato que leen las herramientas de diseño y desarrollo. |
| `sistema/pantallas/resolver.md` | Qué hace y cómo se comporta la pantalla principal. |
| `sistema/pantallas/escanear.md` | El flujo de escaneo con cámara, paso a paso. |
| `vistas/` | Imágenes de cada pantalla y de sus estados principales, a doble resolución. |

## Vistas

- `00 Portada`: la marca y la paleta.
- `01` a `04`: pantalla Resolver: cubo mezclado, solución en curso, cubo resuelto y cubo 4×4.
- `05` a `07`: pantalla Escanear: primera cara, a mitad del escaneo y cubo completo.

## Cómo usarla en el proyecto

1. Copia esta carpeta en la raíz del proyecto, por ejemplo como `design/`.
2. Si trabajas con un asistente de código (como Claude Code), dile que lea `design/sistema/guia.md` antes de construir cualquier pantalla. También puedes añadir esa indicación al archivo de instrucciones del proyecto.
3. Las pantallas deben parecerse a las imágenes de `vistas/` y comportarse como describen los archivos de `sistema/pantallas/`.

## Fuente original

La versión viva, con las pantallas interactivas, está en el sistema de diseño de Cubikleto en Claude. Si cambias algo allí, vuelve a exportar esta carpeta.
