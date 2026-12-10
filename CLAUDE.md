# Cubikleto — reglas del proyecto

## El .wasm se compila antes de subir

`web/public/wasm/cubikleto_core.wasm` (y su huella `cubikleto_core.hash`) **se sube al repositorio**, porque el build de AWS Amplify no tiene Rust.

- Cualquier cambio en `core/` (fuentes, `Cargo.toml`, `Cargo.lock`) exige recompilar **antes de commitear/subir**: `cd web && npm run wasm`, y añadir `web/public/wasm/` al mismo commit.
- `npm run check:wasm` compara la huella de las fuentes con la del `.wasm`. Se ejecuta en `prebuild`, así que **el build (también en Amplify) falla** si el `.wasm` está desactualizado.
- Hook de git opcional que lo comprueba en cada commit: `git config core.hooksPath .githooks` (una vez por clon).

## Otras reglas

- **Commits y PRs sin coautoría de IA**: nunca añadir `Co-Authored-By` de agentes de IA ni líneas tipo «Generated with Claude Code».

- Interfaz de usuario en español; comentarios y documentación también en español.
- Solo dos vistas: Resolver (`/`) y Escanear (`/scan`).
- Tests del núcleo: `cd core && cargo test --target wasm32-wasip1` (Smart App Control impide ejecutar tests nativos en Windows; toolchain MSVC).
- El front se publica como exportación estática (`web/out`); ver `amplify.yml`.
