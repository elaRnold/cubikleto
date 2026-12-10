# Cubikleto

Resuelve cubos de Rubik 3×3 y 4×4. El usuario fotografía las 6 caras con la cámara (o sube fotos), la página detecta el color de cada casilla, muestra el cubo en 3D y anima la solución giro a giro.

Solo hay dos vistas: **Resolver** (`/`) y **Escanear** (`/scan`). La interfaz está en español.

## Arquitectura

```
core/      Lógica en Rust, sin dependencias, compilada a WebAssembly
web/       Front en Next.js 16 + React 19 + three.js (@react-three/fiber)
design/    Sistema de diseño: tokens, guía y vistas de referencia
scripts/   Compilación del wasm, sincronización de tokens, runner de tests
```

- **`core/`**: modelo de pegatinas N×N, solucionador Kociemba de dos fases (3×3), método de reducción (4×4: centros, emparejado de aristas, paridades OLL/PLL y luego Kociemba) y detección de color (mediana por casilla, balance de blancos por foto, CIELAB + CIEDE2000, reparto equilibrado con el algoritmo húngaro). Expone una ABI en C (`ck_*`) sin wasm-bindgen.
- **`web/`**: el wasm corre en un Web Worker (`src/lib/core/`), así el cálculo no bloquea la interfaz. Estado en zustand guardado en `localStorage`. Los tokens de `design/sistema/tokens.json` se convierten en `src/styles/tokens.css` y `src/design/tokens.ts`.

## Requisitos

- Node.js 20 o superior.
- Rust (rustup) con los targets `wasm32-unknown-unknown` y `wasm32-wasip1`:

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
```

> **Windows con Smart App Control:** bloquea los ejecutables compilados en local (scripts de build, binarios de test, el enlazador del toolchain GNU). Por eso el crate no tiene dependencias, los tests se compilan a WASI y se ejecutan con Node, y hay que usar el toolchain **MSVC** (`rustup default stable-x86_64-pc-windows-msvc`).

## Desarrollo

```sh
cd web
npm install
npm run dev          # compila el wasm y los tokens, y arranca en http://localhost:3000
npm run dev:https    # igual, con HTTPS: necesario para usar la cámara desde el móvil
npm run typecheck
npm run build        # exportación estática en web/out
```

En la vista Resolver, las flechas <kbd>←</kbd> <kbd>→</kbd> retroceden o avanzan un paso de la solución.

## El .wasm se compila antes de subir

`web/public/wasm/cubikleto_core.wasm` **está en el repositorio**, porque el build de Amplify no tiene Rust. Junto a él va `cubikleto_core.hash`, la huella de las fuentes de `core/` con las que se compiló.

- Si cambias algo en `core/`, ejecuta `cd web && npm run wasm` y sube `web/public/wasm/` **en el mismo commit**.
- `npm run check:wasm` comprueba que el `.wasm` corresponde al código actual. Se ejecuta en `prebuild`, así que `npm run build` (también en Amplify) **falla** si el `.wasm` está desactualizado.
- Para comprobarlo también en cada commit, activa el hook una vez por clon: `git config core.hooksPath .githooks`.

Sin Rust instalado, `npm run wasm` reutiliza el `.wasm` existente.

## Despliegue en AWS Amplify

El front se publica como **sitio estático** (`output: 'export'`): no hace falta servidor, porque el solucionador y la detección corren en el navegador.

- [`amplify.yml`](amplify.yml): monorepo con `appRoot: web`, Node 22, `npm ci` y `npm run build`; publica `web/out`.
- [`customHttp.yml`](customHttp.yml): cabeceras HTTP (permiso de cámara, `nosniff`, `Referrer-Policy`) y `Content-Type: application/wasm`. Con exportación estática no se pueden definir en `next.config.ts`.
- Amplify sirve por HTTPS, así que la cámara funciona también desde el móvil.
- Para probar la exportación en local, sirve `web/out` con cualquier servidor estático.

La cámara solo funciona en contexto seguro (`localhost` o HTTPS). Desde otro dispositivo de la red usa `npm run dev:https`.

## Tests del núcleo

```sh
cd core
cargo test --target wasm32-wasip1
```

El runner (`scripts/wasi-run.mjs`) ejecuta los tests con el WASI de Node. Hay una prueba de estrés del 4×4 desactivada por defecto (300 mezclas):

```sh
cargo test --target wasm32-wasip1 -- --ignored
```

## Escaneo: cómo se decide cada color

1. Se recorta la zona de la guía y se toma la mediana de color del centro de cada casilla.
2. Cada foto recibe un balance de blancos a partir de su casilla clara menos saturada, para que una luz fría no haga ver azul el blanco.
3. En el 3×3 el centro de cada cara es la referencia de su color. En el 4×4 se parte de los colores elegidos en «Colores de tu cubo» y se refinan con k-medias.
4. Con las 6 caras se exige que cada color aparezca exactamente N² veces.
5. Las casillas dudosas parpadean. Al tocar cualquier casilla del esquema se elige su color a mano.
