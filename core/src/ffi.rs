//! Interfaz con JavaScript: una ABI en C mínima, sin dependencias.
//!
//! Protocolo:
//! - JS reserva memoria con `ck_alloc`, copia ahí los datos de entrada y los
//!   libera con `ck_free` cuando termina.
//! - Cada función devuelve `0` si todo fue bien o `1` si hubo un error.
//! - El resultado (o el mensaje de error en UTF-8) queda en un búfer interno
//!   que JS lee con `ck_result_ptr` y `ck_result_len` antes de la siguiente llamada.
//!
//! El «glue» correspondiente está en `web/src/lib/core/wasm.ts`.

use crate::{color, cube, kociemba, reduction};
use std::cell::RefCell;

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn ok(bytes: Vec<u8>) -> u32 {
    RESULT.with(|r| *r.borrow_mut() = bytes);
    0
}

fn err(msg: impl Into<String>) -> u32 {
    RESULT.with(|r| *r.borrow_mut() = msg.into().into_bytes());
    1
}

/// # Safety
/// `ptr` debe apuntar a `len` bytes válidos reservados con `ck_alloc`.
unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 { &[] } else { unsafe { std::slice::from_raw_parts(ptr, len) } }
}

fn check_size(n: u32) -> Result<usize, String> {
    match n {
        3 | 4 => Ok(n as usize),
        _ => Err(format!("Tamaño de cubo no admitido: {n}×{n}.")),
    }
}

const FACE_NAMES: [&str; 6] = ["Arriba", "Derecha", "Frente", "Abajo", "Izquierda", "Atrás"];

/// Comprueba tamaño, valores y que cada color aparezca N² veces.
pub fn validate_state(n: usize, state: &[u8]) -> Result<(), String> {
    let nn = n * n;
    if state.len() != 6 * nn {
        return Err(format!("Se esperaban {} pegatinas y llegaron {}.", 6 * nn, state.len()));
    }
    let mut counts = [0usize; 6];
    for &c in state {
        if c >= 6 {
            return Err("Algunas pegatinas aún no tienen color.".into());
        }
        counts[c as usize] += 1;
    }
    for (k, &c) in counts.iter().enumerate() {
        if c != nn {
            return Err(format!(
                "El color de {} aparece {c} veces; cada color debe aparecer exactamente {nn}.",
                FACE_NAMES[k]
            ));
        }
    }
    Ok(())
}

pub fn solve_state(n: usize, state: &[u8]) -> Result<Vec<cube::Move>, String> {
    validate_state(n, state)?;
    if n == 3 { kociemba::solve_facelets(state) } else { reduction::solve(state) }
}

#[unsafe(no_mangle)]
pub extern "C" fn ck_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` y `len` deben venir de una llamada previa a `ck_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ck_free(ptr: *mut u8, len: usize) {
    unsafe { drop(Vec::from_raw_parts(ptr, 0, len.max(1))) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ck_result_ptr() -> *const u8 {
    RESULT.with(|r| r.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn ck_result_len() -> usize {
    RESULT.with(|r| r.borrow().len())
}

/// Genera las tablas del solver de ese tamaño por adelantado.
#[unsafe(no_mangle)]
pub extern "C" fn ck_warm_up(n: u32) -> u32 {
    kociemba::warm_up();
    if n == 4 {
        reduction::warm_up();
    }
    ok(Vec::new())
}

/// Resuelve un estado. Resultado: giros separados por espacios.
///
/// # Safety
/// `state` debe apuntar a `len` bytes válidos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ck_solve(n: u32, state: *const u8, len: usize) -> u32 {
    let state = unsafe { bytes(state, len) };
    match check_size(n).and_then(|n| solve_state(n, state)) {
        Ok(moves) => ok(cube::format_moves(&moves).join(" ").into_bytes()),
        Err(e) => err(e),
    }
}

/// Aplica giros a un estado. Resultado: el nuevo estado (un byte por pegatina).
///
/// # Safety
/// Los punteros deben apuntar a buffers válidos de las longitudes indicadas.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ck_apply(n: u32, state: *const u8, len: usize, moves: *const u8, moves_len: usize) -> u32 {
    let state = unsafe { bytes(state, len) };
    let text = String::from_utf8_lossy(unsafe { bytes(moves, moves_len) }).into_owned();
    let run = || -> Result<Vec<u8>, String> {
        let n = check_size(n)?;
        if state.len() != 6 * n * n {
            return Err("Número de pegatinas incorrecto.".into());
        }
        let moves = cube::parse_moves(&text)?;
        let mut s = state.to_vec();
        cube::geometry(n).apply_all(&mut s, &moves);
        Ok(s)
    };
    match run() {
        Ok(s) => ok(s),
        Err(e) => err(e),
    }
}

/// Mezcla aleatoria. Resultado: giros separados por espacios.
#[unsafe(no_mangle)]
pub extern "C" fn ck_scramble(n: u32, seed: u32) -> u32 {
    match check_size(n) {
        Ok(n) => ok(cube::format_moves(&cube::scramble(n, seed)).join(" ").into_bytes()),
        Err(e) => err(e),
    }
}

/// Muestrea las casillas de una imagen RGBA. Resultado: `n*n*3` f32 (little endian).
///
/// # Safety
/// `rgba` debe apuntar a `len` bytes válidos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ck_sample(rgba: *const u8, len: usize, width: u32, height: u32, n: u32) -> u32 {
    let data = unsafe { bytes(rgba, len) };
    match check_size(n) {
        Ok(n) => {
            let s = color::sample_face(data, width as usize, height as usize, n);
            ok(s.iter().flat_map(|v| v.to_le_bytes()).collect())
        }
        Err(e) => err(e),
    }
}

/// Clasifica las casillas escaneadas.
/// Resultado: `k*n*n` colores seguidos de `k*n*n` marcas de duda (0/1).
///
/// # Safety
/// `samples` es un buffer de bytes con f32 little endian (`k*n*n*3` valores);
/// `faces` tiene `k` bytes y `palette` 18 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ck_classify(
    n: u32,
    faces: *const u8,
    faces_len: usize,
    samples: *const u8,
    samples_len: usize,
    palette: *const u8,
) -> u32 {
    let faces = unsafe { bytes(faces, faces_len) };
    let raw = unsafe { bytes(samples, samples_len) };
    let palette = unsafe { bytes(palette, 18) };
    let n = match check_size(n) {
        Ok(n) => n,
        Err(e) => return err(e),
    };
    let floats: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    if floats.len() != faces.len() * n * n * 3 || faces.iter().any(|&f| f >= 6) {
        return err("Datos de escaneo no válidos.");
    }
    let res = color::classify(n, faces, &floats, palette);
    let mut out = res.labels;
    out.extend(res.doubtful.iter().map(|&d| d as u8));
    ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_messages() {
        let mut s = cube::solved(3);
        assert!(validate_state(3, &s).is_ok());
        s[0] = 2;
        let e = validate_state(3, &s).unwrap_err();
        assert!(e.contains("El color de Arriba aparece 8 veces"), "{e}");
    }

    #[test]
    fn ffi_roundtrip() {
        let mut s = cube::solved(3);
        cube::geometry(3).apply_all(&mut s, &cube::parse_moves("R U F' D2").unwrap());
        let status = unsafe { ck_solve(3, s.as_ptr(), s.len()) };
        assert_eq!(status, 0);
        let len = ck_result_len();
        let text = String::from_utf8(unsafe { bytes(ck_result_ptr(), len) }.to_vec()).unwrap();
        let mut t = s.clone();
        cube::geometry(3).apply_all(&mut t, &cube::parse_moves(&text).unwrap());
        assert!(cube::is_solved(3, &t));
    }
}
