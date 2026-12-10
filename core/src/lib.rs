//! Núcleo de Cubikleto.
//!
//! - [`cube`]: modelo de pegatinas N×N, giros y notación.
//! - [`kociemba`]: solver 3×3 de dos fases.
//! - [`reduction`]: solver 4×4 por reducción a 3×3.
//! - [`color`]: muestreo de fotos y detección de colores (CIELAB / CIEDE2000).
//! - [`ffi`]: funciones exportadas a JavaScript al compilar a WebAssembly.

pub mod color;
pub mod cube;
pub mod ffi;
pub mod kociemba;
pub mod reduction;
