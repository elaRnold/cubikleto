//! Modelo de cubo N×N basado en pegatinas («facelets»).
//!
//! Convención de índices (la misma que usa Kociemba para el 3×3):
//! las caras van en el orden U, R, F, D, L, B y cada cara tiene N×N
//! pegatinas en orden fila a fila, vistas de frente:
//!
//! - U: mirando desde arriba, con B en el borde superior (F abajo).
//! - R, F, B, L: con U hacia arriba.
//! - D: mirando desde abajo, con F en el borde superior.
//!
//! Es exactamente la orientación en la que el usuario fotografía cada cara,
//! así que la cuadrícula escaneada se copia tal cual al estado.
//!
//! Las coordenadas 3D se guardan «dobladas» (enteros): el centro de cada
//! cubito está en `2i - (N-1)` y el plano de cada cara en `±N`.

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

pub const U: usize = 0;
pub const R: usize = 1;
pub const F: usize = 2;
pub const D: usize = 3;
pub const L: usize = 4;
pub const B: usize = 5;

pub const FACE_CHARS: [char; 6] = ['U', 'R', 'F', 'D', 'L', 'B'];

/// Normal exterior de cada cara (x → R, y → U, z → F).
pub const NORMALS: [[i32; 3]; 6] = [
    [0, 1, 0],
    [1, 0, 0],
    [0, 0, 1],
    [0, -1, 0],
    [-1, 0, 0],
    [0, 0, -1],
];

/// Un giro: cara, si es ancho (dos capas, notación `Rw`) y número de
/// cuartos de vuelta en sentido horario (1, 2 o 3 = antihorario).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub face: u8,
    pub wide: bool,
    pub turns: u8,
}

impl Move {
    pub const fn new(face: usize, wide: bool, turns: u8) -> Self {
        Move { face: face as u8, wide, turns }
    }

    pub const fn outer(face: usize, turns: u8) -> Self {
        Move::new(face, false, turns)
    }

    pub fn inverse(self) -> Self {
        Move { turns: 4 - self.turns, ..self }
    }

    /// Índice compacto 0..36: los 18 giros exteriores y luego los 18 anchos.
    pub fn index(self) -> usize {
        (if self.wide { 18 } else { 0 }) + self.face as usize * 3 + self.turns as usize - 1
    }

    pub fn from_index(i: usize) -> Self {
        Move { face: ((i % 18) / 3) as u8, wide: i >= 18, turns: (i % 3) as u8 + 1 }
    }

    pub fn axis(self) -> usize {
        self.face as usize % 3
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suffix = match self.turns {
            1 => "",
            2 => "2",
            _ => "'",
        };
        let w = if self.wide { "w" } else { "" };
        write!(f, "{}{}{}", FACE_CHARS[self.face as usize], w, suffix)
    }
}

pub fn format_moves(moves: &[Move]) -> Vec<String> {
    moves.iter().map(|m| m.to_string()).collect()
}

/// Interpreta una secuencia en notación Singmaster/WCA.
///
/// Acepta `R`, `R'`, `R2`, `Rw`, `Rw'`, `Rw2` y, solo para uso interno de
/// algoritmos, las capas interiores en minúscula (`r` = `Rw R'`).
pub fn parse_moves(text: &str) -> Result<Vec<Move>, String> {
    let mut out = Vec::new();
    for token in text.split_whitespace() {
        let mut chars = token.chars().peekable();
        let head = chars.next().ok_or_else(|| "Empty move".to_string())?;
        let face = FACE_CHARS
            .iter()
            .position(|&c| c == head.to_ascii_uppercase())
            .ok_or_else(|| format!("Unknown move \"{token}\""))?;
        let inner = head.is_ascii_lowercase();
        let mut wide = false;
        if chars.peek() == Some(&'w') {
            wide = true;
            chars.next();
        }
        let rest: String = chars.collect();
        let turns = match rest.as_str() {
            "" => 1,
            "2" | "2'" => 2,
            "'" => 3,
            _ => return Err(format!("Unknown move \"{token}\"")),
        };
        if inner {
            // Capa interior sola = giro ancho deshecho en la capa exterior.
            out.push(Move::new(face, true, turns));
            out.push(Move::new(face, false, 4 - turns));
        } else {
            out.push(Move::new(face, wide, turns));
        }
    }
    Ok(out)
}

/// Junta giros consecutivos de la misma cara y tipo (`R R` → `R2`, `R R'` → nada).
pub fn simplify(moves: &[Move]) -> Vec<Move> {
    let mut out: Vec<Move> = Vec::with_capacity(moves.len());
    for &m in moves {
        if let Some(last) = out.last_mut() {
            if last.face == m.face && last.wide == m.wide {
                let t = (last.turns + m.turns) % 4;
                if t == 0 {
                    out.pop();
                } else {
                    last.turns = t;
                }
                continue;
            }
        }
        out.push(m);
    }
    out
}

/// Posición (coordenadas dobladas) y normal de la pegatina `idx` de un cubo N×N.
pub fn sticker_geometry(n: usize, idx: usize) -> ([i32; 3], [i32; 3]) {
    let nn = n * n;
    let face = idx / nn;
    let r = ((idx % nn) / n) as i32;
    let c = (idx % n) as i32;
    let ni = n as i32;
    let cc = 2 * c - (ni - 1);
    let rr = 2 * r - (ni - 1);
    let pos = match face {
        U => [cc, ni, rr],
        R => [ni, -rr, -cc],
        F => [cc, -rr, ni],
        D => [cc, -ni, -rr],
        L => [-ni, -rr, cc],
        _ => [-cc, -rr, -ni],
    };
    (pos, NORMALS[face])
}

fn dot(a: [i32; 3], b: [i32; 3]) -> i32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// Cuarto de vuelta horario (mirando la cara desde fuera) alrededor del eje `a`.
fn rotate_cw(a: [i32; 3], v: [i32; 3]) -> [i32; 3] {
    let c = cross(a, v);
    let d = dot(a, v);
    [-c[0] + a[0] * d, -c[1] + a[1] * d, -c[2] + a[2] * d]
}

/// Permutaciones de pegatinas para todos los giros de un tamaño concreto.
///
/// `perm[j] = i` significa que tras el giro la pegatina `j` muestra lo que
/// antes había en `i`.
pub struct Geometry {
    pub n: usize,
    perms: Vec<Vec<u16>>,
}

impl Geometry {
    fn build(n: usize) -> Self {
        let total = 6 * n * n;
        let mut lookup: HashMap<([i32; 3], [i32; 3]), usize> = HashMap::with_capacity(total);
        let geo: Vec<_> = (0..total).map(|i| sticker_geometry(n, i)).collect();
        for (i, g) in geo.iter().enumerate() {
            lookup.insert(*g, i);
        }
        let ni = n as i32;
        let mut perms = vec![Vec::new(); 36];
        for wide in [false, true] {
            let depth = if wide { 2 } else { 1 };
            for face in 0..6 {
                let axis = NORMALS[face];
                let threshold = ni + 1 - 2 * depth;
                let mut quarter: Vec<u16> = (0..total as u16).collect();
                for (i, &(pos, normal)) in geo.iter().enumerate() {
                    if dot(pos, axis) >= threshold {
                        let target = (rotate_cw(axis, pos), rotate_cw(axis, normal));
                        let j = lookup[&target];
                        quarter[j] = i as u16;
                    }
                }
                let half: Vec<u16> = (0..total).map(|j| quarter[quarter[j] as usize]).collect();
                let three: Vec<u16> = (0..total).map(|j| quarter[half[j] as usize]).collect();
                let base = (if wide { 18 } else { 0 }) + face * 3;
                perms[base] = quarter;
                perms[base + 1] = half;
                perms[base + 2] = three;
            }
        }
        Geometry { n, perms }
    }

    pub fn perm(&self, m: Move) -> &[u16] {
        &self.perms[m.index()]
    }

    pub fn apply(&self, state: &mut [u8], m: Move) {
        let p = self.perm(m);
        let old = state.to_vec();
        for (j, &src) in p.iter().enumerate() {
            state[j] = old[src as usize];
        }
    }

    pub fn apply_all(&self, state: &mut [u8], moves: &[Move]) {
        for &m in moves {
            self.apply(state, m);
        }
    }

    /// Compone una secuencia en una sola permutación.
    pub fn compose(&self, moves: &[Move]) -> Vec<u16> {
        let total = 6 * self.n * self.n;
        let mut acc: Vec<u16> = (0..total as u16).collect();
        for &m in moves {
            let p = self.perm(m);
            acc = p.iter().map(|&src| acc[src as usize]).collect();
        }
        acc
    }
}

/// Geometría cacheada para 3×3 o 4×4.
pub fn geometry(n: usize) -> &'static Geometry {
    static G3: OnceLock<Geometry> = OnceLock::new();
    static G4: OnceLock<Geometry> = OnceLock::new();
    match n {
        3 => G3.get_or_init(|| Geometry::build(3)),
        4 => G4.get_or_init(|| Geometry::build(4)),
        _ => panic!("unsupported cube size {n}"),
    }
}

pub fn solved(n: usize) -> Vec<u8> {
    (0..6 * n * n).map(|i| (i / (n * n)) as u8).collect()
}

pub fn is_solved(n: usize, state: &[u8]) -> bool {
    let nn = n * n;
    (0..6).all(|f| state[f * nn..(f + 1) * nn].iter().all(|&c| c == state[f * nn]))
}

/// Generador pseudoaleatorio pequeño y determinista (xorshift32).
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9 } else { seed })
    }
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// Mezcla por giros aleatorios, sin repetir eje dos veces seguidas.
pub fn scramble(n: usize, seed: u32) -> Vec<Move> {
    let mut rng = Rng::new(seed);
    let length = if n == 3 { 25 } else { 40 };
    let mut out: Vec<Move> = Vec::with_capacity(length);
    while out.len() < length {
        let face = rng.below(6) as usize;
        let wide = n == 4 && rng.below(3) == 0;
        let turns = rng.below(3) as u8 + 1;
        let m = Move::new(face, wide, turns);
        if let Some(last) = out.last() {
            if last.axis() == m.axis() {
                continue;
            }
        }
        out.push(m);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_quarters_is_identity() {
        for n in [3, 4] {
            let g = geometry(n);
            for i in 0..36 {
                let m = Move::from_index(i);
                let mut s = solved(n);
                for _ in 0..4 {
                    g.apply(&mut s, Move { turns: 1, ..m });
                }
                assert_eq!(s, solved(n), "{m} ^4 != id");
            }
        }
    }

    #[test]
    fn move_then_inverse_is_identity() {
        let g = geometry(4);
        let moves = scramble(4, 42);
        let mut s = solved(4);
        g.apply_all(&mut s, &moves);
        let inv: Vec<Move> = moves.iter().rev().map(|m| m.inverse()).collect();
        g.apply_all(&mut s, &inv);
        assert_eq!(s, solved(4));
    }

    #[test]
    fn u_moves_front_to_left() {
        // Tras U, la fila superior de L muestra lo que había en F.
        let g = geometry(3);
        let mut s = solved(3);
        g.apply(&mut s, Move::outer(U, 1));
        assert_eq!(&s[L * 9..L * 9 + 3], &[F as u8; 3]);
        // Tras R, la columna derecha de U muestra lo que había en F.
        let mut s = solved(3);
        g.apply(&mut s, Move::outer(R, 1));
        assert_eq!([s[2], s[5], s[8]], [F as u8; 3]);
    }

    #[test]
    fn parse_and_format_roundtrip() {
        let m = parse_moves("R U2 F' Rw Uw2 Dw'").unwrap();
        assert_eq!(format_moves(&m).join(" "), "R U2 F' Rw Uw2 Dw'");
        assert_eq!(format_moves(&simplify(&parse_moves("R R U U' F2 F2 L").unwrap())), ["R2", "L"]);
    }
}
