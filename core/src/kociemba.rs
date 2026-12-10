//! Solver 3×3 de dos fases (algoritmo de Herbert Kociemba).
//!
//! - Fase 1: lleva el cubo al subgrupo G1 = <U, D, R2, F2, L2, B2>
//!   (esquinas y aristas orientadas, aristas del ecuador en su capa).
//! - Fase 2: resuelve dentro de G1 usando solo esos giros.
//!
//! Las coordenadas y tablas siguen la implementación clásica en Java de
//! Kociemba (sin reducción por simetrías), que cabe holgadamente en memoria
//! (~5 MB) y se genera en torno a un segundo la primera vez.
//!
//! Índice de giro `m = 3 * eje + (cuartos - 1)` con ejes U R F D L B.

use crate::cube::{self, Move};
use std::sync::OnceLock;

// Esquinas: URF UFL ULB UBR DFR DLF DBL DRB
// Aristas:  UR UF UL UB DR DF DL DB FR FL BL BR
const DRB: u8 = 7;
const DB: u8 = 7;
const BR: u8 = 11;

/// Pegatinas (índices 0..54) de cada esquina, empezando por la de U/D.
const CORNER_FACELET: [[usize; 3]; 8] = [
    [8, 9, 20],
    [6, 18, 38],
    [0, 36, 47],
    [2, 45, 11],
    [29, 26, 15],
    [27, 44, 24],
    [33, 53, 42],
    [35, 17, 51],
];

const EDGE_FACELET: [[usize; 2]; 12] = [
    [5, 10],
    [7, 19],
    [3, 37],
    [1, 46],
    [32, 16],
    [28, 25],
    [30, 43],
    [34, 52],
    [23, 12],
    [21, 41],
    [50, 39],
    [48, 14],
];

const CORNER_COLOR: [[u8; 3]; 8] = [
    [0, 1, 2],
    [0, 2, 4],
    [0, 4, 5],
    [0, 5, 1],
    [3, 2, 1],
    [3, 4, 2],
    [3, 5, 4],
    [3, 1, 5],
];

const EDGE_COLOR: [[u8; 2]; 12] = [
    [0, 1],
    [0, 2],
    [0, 4],
    [0, 5],
    [3, 1],
    [3, 2],
    [3, 4],
    [3, 5],
    [2, 1],
    [2, 4],
    [5, 4],
    [5, 1],
];

const N_TWIST: usize = 2187;
const N_FLIP: usize = 2048;
const N_SLICE1: usize = 495;
const N_SLICE2: usize = 24;
const N_FRTOBR: usize = 11880;
const N_URFTODLF: usize = 20160;
const N_URTODF: usize = 20160;
const N_URTOUL: usize = 1320;
const N_UBTODF: usize = 1320;
const N_MERGE: usize = 336;

/// Giros permitidos en la fase 2: U1 U2 U3 R2 F2 D1 D2 D3 L2 B2.
const PHASE2_MOVES: [usize; 10] = [0, 1, 2, 4, 7, 9, 10, 11, 13, 16];

fn is_phase2_move(m: usize) -> bool {
    PHASE2_MOVES.contains(&m)
}

fn cnk(n: i32, k: i32) -> i32 {
    if n < k || k < 0 {
        return 0;
    }
    let k = if k > n / 2 { n - k } else { k };
    let mut s = 1;
    let (mut i, mut j) = (n, 1);
    while i != n - k {
        s *= i;
        s /= j;
        i -= 1;
        j += 1;
    }
    s
}

fn rotate_left(a: &mut [u8], l: usize, r: usize) {
    let t = a[l];
    for i in l..r {
        a[i] = a[i + 1];
    }
    a[r] = t;
}

fn rotate_right(a: &mut [u8], l: usize, r: usize) {
    let t = a[r];
    for i in (l + 1..=r).rev() {
        a[i] = a[i - 1];
    }
    a[l] = t;
}

/// Cubo a nivel de piezas: permutación y orientación de esquinas y aristas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CubieCube {
    pub cp: [u8; 8],
    pub co: [u8; 8],
    pub ep: [u8; 12],
    pub eo: [u8; 12],
}

impl Default for CubieCube {
    fn default() -> Self {
        CubieCube {
            cp: [0, 1, 2, 3, 4, 5, 6, 7],
            co: [0; 8],
            ep: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            eo: [0; 12],
        }
    }
}

impl CubieCube {
    /// Convierte 54 pegatinas (valores = cara a la que pertenece el color)
    /// en piezas. Devuelve un error en inglés si alguna pieza no existe.
    pub fn from_facelets(f: &[u8]) -> Result<CubieCube, String> {
        let mut c = CubieCube { cp: [0; 8], co: [0; 8], ep: [0; 12], eo: [0; 12] };
        for i in 0..8 {
            let ori = (0..3)
                .find(|&o| f[CORNER_FACELET[i][o]] == 0 || f[CORNER_FACELET[i][o]] == 3)
                .ok_or("A corner has no Up or Down color. Check the scan.")?;
            let col1 = f[CORNER_FACELET[i][(ori + 1) % 3]];
            let col2 = f[CORNER_FACELET[i][(ori + 2) % 3]];
            let j = (0..8)
                .find(|&j| CORNER_COLOR[j][1] == col1 && CORNER_COLOR[j][2] == col2)
                .ok_or("A corner has an impossible color combination. Check the scan.")?;
            c.cp[i] = j as u8;
            c.co[i] = (ori % 3) as u8;
        }
        for i in 0..12 {
            let a = f[EDGE_FACELET[i][0]];
            let b = f[EDGE_FACELET[i][1]];
            let found = (0..12).find_map(|j| {
                if EDGE_COLOR[j] == [a, b] {
                    Some((j, 0))
                } else if EDGE_COLOR[j] == [b, a] {
                    Some((j, 1))
                } else {
                    None
                }
            });
            let (j, o) = found.ok_or("Una arista tiene una combinación de colores imposible. Revisa el escaneo.")?;
            c.ep[i] = j as u8;
            c.eo[i] = o;
        }
        Ok(c)
    }

    pub fn multiply(&self, b: &CubieCube) -> CubieCube {
        let mut r = *self;
        for i in 0..8 {
            let src = b.cp[i] as usize;
            r.cp[i] = self.cp[src];
            r.co[i] = (self.co[src] + b.co[i]) % 3;
        }
        for i in 0..12 {
            let src = b.ep[i] as usize;
            r.ep[i] = self.ep[src];
            r.eo[i] = (self.eo[src] + b.eo[i]) % 2;
        }
        r
    }

    /// Comprueba que el estado se puede alcanzar con giros reales.
    pub fn verify(&self) -> Result<(), String> {
        let mut seen_c = [false; 8];
        for &c in &self.cp {
            if std::mem::replace(&mut seen_c[c as usize], true) {
                return Err("A corner appears twice. Check the scan.".into());
            }
        }
        let mut seen_e = [false; 12];
        for &e in &self.ep {
            if std::mem::replace(&mut seen_e[e as usize], true) {
                return Err("Una arista aparece dos veces. Revisa el escaneo.".into());
            }
        }
        if self.co.iter().map(|&x| x as u32).sum::<u32>() % 3 != 0 {
            return Err("Hay una esquina girada. Revisa el escaneo.".into());
        }
        if self.eo.iter().map(|&x| x as u32).sum::<u32>() % 2 != 0 {
            return Err("Hay una arista volteada. Revisa el escaneo.".into());
        }
        if self.corner_parity() != self.edge_parity() {
            return Err("Hay dos piezas intercambiadas. Revisa el escaneo.".into());
        }
        Ok(())
    }

    pub fn corner_parity(&self) -> u8 {
        let mut s = 0;
        for i in (1..8).rev() {
            for j in (0..i).rev() {
                if self.cp[j] > self.cp[i] {
                    s += 1;
                }
            }
        }
        (s % 2) as u8
    }

    pub fn edge_parity(&self) -> u8 {
        let mut s = 0;
        for i in (1..12).rev() {
            for j in (0..i).rev() {
                if self.ep[j] > self.ep[i] {
                    s += 1;
                }
            }
        }
        (s % 2) as u8
    }

    pub fn flip_parity(&self) -> u8 {
        (self.eo.iter().map(|&x| x as u32).sum::<u32>() % 2) as u8
    }

    fn twist(&self) -> usize {
        self.co[..7].iter().fold(0, |acc, &c| 3 * acc + c as usize)
    }

    fn set_twist(&mut self, mut t: usize) {
        let mut parity = 0;
        for i in (0..7).rev() {
            self.co[i] = (t % 3) as u8;
            parity += self.co[i] as usize;
            t /= 3;
        }
        self.co[7] = ((3 - parity % 3) % 3) as u8;
    }

    fn flip(&self) -> usize {
        self.eo[..11].iter().fold(0, |acc, &e| 2 * acc + e as usize)
    }

    fn set_flip(&mut self, mut f: usize) {
        let mut parity = 0;
        for i in (0..11).rev() {
            self.eo[i] = (f % 2) as u8;
            parity += self.eo[i] as usize;
            f /= 2;
        }
        self.eo[11] = ((2 - parity % 2) % 2) as u8;
    }

    fn fr_to_br(&self) -> usize {
        let (mut a, mut x) = (0i32, 0i32);
        let mut edge4 = [0u8; 4];
        for j in (0..12).rev() {
            if self.ep[j] >= 8 {
                a += cnk(11 - j as i32, x + 1);
                edge4[(3 - x) as usize] = self.ep[j];
                x += 1;
            }
        }
        let mut b = 0usize;
        for j in (1..4).rev() {
            let mut k = 0;
            while edge4[j] as usize != j + 8 {
                rotate_left(&mut edge4, 0, j);
                k += 1;
            }
            b = (j + 1) * b + k;
        }
        24 * a as usize + b
    }

    fn set_fr_to_br(&mut self, idx: usize) {
        let mut slice = [8u8, 9, 10, 11];
        let other = [0u8, 1, 2, 3, 4, 5, 6, 7];
        let mut b = idx % 24;
        let mut a = (idx / 24) as i32;
        self.ep = [DB; 12];
        for j in 1..4 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                rotate_right(&mut slice, 0, j);
                k -= 1;
            }
        }
        let mut x = 3i32;
        for j in 0..12 {
            if a - cnk(11 - j as i32, x + 1) >= 0 {
                self.ep[j] = slice[(3 - x) as usize];
                a -= cnk(11 - j as i32, x + 1);
                x -= 1;
            }
        }
        let mut x = 0;
        for j in 0..12 {
            if self.ep[j] == DB {
                // DB nunca está en `slice`, así que es un hueco por rellenar.
                self.ep[j] = other[x];
                x += 1;
            }
        }
    }

    fn urf_to_dlf(&self) -> usize {
        let (mut a, mut x) = (0i32, 0usize);
        let mut corner6 = [0u8; 6];
        for j in 0..8 {
            if self.cp[j] <= 5 {
                a += cnk(j as i32, x as i32 + 1);
                corner6[x] = self.cp[j];
                x += 1;
            }
        }
        let mut b = 0usize;
        for j in (1..6).rev() {
            let mut k = 0;
            while corner6[j] as usize != j {
                rotate_left(&mut corner6, 0, j);
                k += 1;
            }
            b = (j + 1) * b + k;
        }
        720 * a as usize + b
    }

    fn set_urf_to_dlf(&mut self, idx: usize) {
        let mut corner6 = [0u8, 1, 2, 3, 4, 5];
        let other = [6u8, 7];
        let mut b = idx % 720;
        let mut a = (idx / 720) as i32;
        self.cp = [DRB; 8];
        for j in 1..6 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                rotate_right(&mut corner6, 0, j);
                k -= 1;
            }
        }
        let mut x = 5i32;
        for j in (0..8).rev() {
            if a - cnk(j as i32, x + 1) >= 0 {
                self.cp[j] = corner6[x as usize];
                a -= cnk(j as i32, x + 1);
                x -= 1;
            }
        }
        let mut x = 0;
        for j in 0..8 {
            if self.cp[j] == DRB {
                self.cp[j] = other[x];
                x += 1;
            }
        }
    }

    fn ur_to_df(&self) -> usize {
        let (mut a, mut x) = (0i32, 0usize);
        let mut edge6 = [0u8; 6];
        for j in 0..12 {
            if self.ep[j] <= 5 {
                a += cnk(j as i32, x as i32 + 1);
                edge6[x] = self.ep[j];
                x += 1;
            }
        }
        let mut b = 0usize;
        for j in (1..6).rev() {
            let mut k = 0;
            while edge6[j] as usize != j {
                rotate_left(&mut edge6, 0, j);
                k += 1;
            }
            b = (j + 1) * b + k;
        }
        720 * a as usize + b
    }

    fn set_ur_to_df(&mut self, idx: usize) {
        let mut edge6 = [0u8, 1, 2, 3, 4, 5];
        let other = [6u8, 7, 8, 9, 10, 11];
        let mut b = idx % 720;
        let mut a = (idx / 720) as i32;
        self.ep = [BR; 12];
        for j in 1..6 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                rotate_right(&mut edge6, 0, j);
                k -= 1;
            }
        }
        let mut x = 5i32;
        for j in (0..12).rev() {
            if a - cnk(j as i32, x + 1) >= 0 {
                self.ep[j] = edge6[x as usize];
                a -= cnk(j as i32, x + 1);
                x -= 1;
            }
        }
        let mut x = 0;
        for j in 0..12 {
            if self.ep[j] == BR {
                self.ep[j] = other[x];
                x += 1;
            }
        }
    }

    /// Coordenada de 3 aristas consecutivas `first..first+3` (UR-UL o UB-DF).
    fn three_edges(&self, first: u8) -> usize {
        let (mut a, mut x) = (0i32, 0usize);
        let mut edge3 = [0u8; 3];
        for j in 0..12 {
            let e = self.ep[j];
            if e >= first && e < first + 3 {
                a += cnk(j as i32, x as i32 + 1);
                edge3[x] = e;
                x += 1;
            }
        }
        let mut b = 0usize;
        for j in (1..3).rev() {
            let mut k = 0;
            while edge3[j] != first + j as u8 {
                rotate_left(&mut edge3, 0, j);
                k += 1;
            }
            b = (j + 1) * b + k;
        }
        6 * a as usize + b
    }

    /// Coloca solo esas 3 aristas; el resto queda marcado con BR (hueco).
    fn set_three_edges(&mut self, first: u8, idx: usize) {
        let mut edge3 = [first, first + 1, first + 2];
        let mut b = idx % 6;
        let mut a = (idx / 6) as i32;
        self.ep = [BR; 12];
        for j in 1..3 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                rotate_right(&mut edge3, 0, j);
                k -= 1;
            }
        }
        let mut x = 2i32;
        for j in (0..12).rev() {
            if a - cnk(j as i32, x + 1) >= 0 {
                self.ep[j] = edge3[x as usize];
                a -= cnk(j as i32, x + 1);
                x -= 1;
            }
        }
    }
}

/// Los 18 giros como cubos de piezas, derivados de la geometría de pegatinas
/// para que ambos modelos coincidan siempre.
fn move_cubes() -> &'static [CubieCube; 18] {
    static CUBES: OnceLock<[CubieCube; 18]> = OnceLock::new();
    CUBES.get_or_init(|| {
        let g = cube::geometry(3);
        std::array::from_fn(|i| {
            let mut s = cube::solved(3);
            g.apply(&mut s, Move::from_index(i));
            CubieCube::from_facelets(&s).expect("move cube")
        })
    })
}

struct Tables {
    twist_move: Vec<[u16; 18]>,
    flip_move: Vec<[u16; 18]>,
    fr_to_br_move: Vec<[u16; 18]>,
    urf_to_dlf_move: Vec<[u16; 18]>,
    ur_to_df_move: Vec<[u16; 18]>,
    ur_to_ul_move: Vec<[u16; 18]>,
    ub_to_df_move: Vec<[u16; 18]>,
    merge: Vec<u16>,
    slice_twist_prun: Vec<u8>,
    slice_flip_prun: Vec<u8>,
    slice_urf_parity_prun: Vec<u8>,
    slice_urdf_parity_prun: Vec<u8>,
}

const PARITY_MOVE: [[u8; 18]; 2] = [
    [1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1],
    [0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0],
];

fn move_table(
    size: usize,
    only_phase2: bool,
    set: impl Fn(&mut CubieCube, usize),
    get: impl Fn(&CubieCube) -> usize,
) -> Vec<[u16; 18]> {
    let mc = move_cubes();
    let mut table = vec![[0u16; 18]; size];
    let mut a = CubieCube::default();
    for (i, row) in table.iter_mut().enumerate() {
        set(&mut a, i);
        for m in 0..18 {
            if only_phase2 && !is_phase2_move(m) {
                continue;
            }
            row[m] = get(&a.multiply(&mc[m])) as u16;
        }
    }
    table
}

/// Búsqueda en anchura sobre una tabla de poda de un byte por entrada.
fn prune_table(size: usize, moves: &[usize], next: impl Fn(usize, usize) -> usize) -> Vec<u8> {
    let mut table = vec![u8::MAX; size];
    table[0] = 0;
    let mut done = 1;
    let mut depth = 0u8;
    while done < size {
        let mut progressed = false;
        for i in 0..size {
            if table[i] != depth {
                continue;
            }
            for &m in moves {
                let j = next(i, m);
                if table[j] == u8::MAX {
                    table[j] = depth + 1;
                    done += 1;
                    progressed = true;
                }
            }
        }
        if !progressed {
            break;
        }
        depth += 1;
    }
    table
}

impl Tables {
    fn build() -> Tables {
        let twist_move = move_table(N_TWIST, false, CubieCube::set_twist, CubieCube::twist);
        let flip_move = move_table(N_FLIP, false, CubieCube::set_flip, CubieCube::flip);
        let fr_to_br_move = move_table(N_FRTOBR, false, CubieCube::set_fr_to_br, CubieCube::fr_to_br);
        let urf_to_dlf_move =
            move_table(N_URFTODLF, false, CubieCube::set_urf_to_dlf, CubieCube::urf_to_dlf);
        let ur_to_df_move = move_table(N_URTODF, true, CubieCube::set_ur_to_df, CubieCube::ur_to_df);
        let ur_to_ul_move = move_table(
            N_URTOUL,
            false,
            |c, i| c.set_three_edges(0, i),
            |c| c.three_edges(0),
        );
        let ub_to_df_move = move_table(
            N_UBTODF,
            false,
            |c, i| c.set_three_edges(3, i),
            |c| c.three_edges(3),
        );

        let mut merge = vec![0u16; N_MERGE * N_MERGE];
        for i in 0..N_MERGE {
            for j in 0..N_MERGE {
                let mut a = CubieCube::default();
                let mut b = CubieCube::default();
                a.set_three_edges(0, i);
                b.set_three_edges(3, j);
                let mut ok = true;
                for k in 0..8 {
                    if b.ep[k] != BR {
                        if a.ep[k] != BR {
                            ok = false;
                            break;
                        }
                        a.ep[k] = b.ep[k];
                    }
                }
                merge[N_MERGE * i + j] = if ok { a.ur_to_df() as u16 } else { u16::MAX };
            }
        }

        let all: Vec<usize> = (0..18).collect();
        let slice_twist_prun = prune_table(N_SLICE1 * N_TWIST, &all, |i, m| {
            let (twist, slice) = (i / N_SLICE1, i % N_SLICE1);
            let s = fr_to_br_move[slice * 24][m] as usize / 24;
            N_SLICE1 * twist_move[twist][m] as usize + s
        });
        let slice_flip_prun = prune_table(N_SLICE1 * N_FLIP, &all, |i, m| {
            let (flip, slice) = (i / N_SLICE1, i % N_SLICE1);
            let s = fr_to_br_move[slice * 24][m] as usize / 24;
            N_SLICE1 * flip_move[flip][m] as usize + s
        });
        let slice_urf_parity_prun = prune_table(N_SLICE2 * N_URFTODLF * 2, &PHASE2_MOVES, |i, m| {
            let parity = i % 2;
            let urf = (i / 2) / N_SLICE2;
            let slice = (i / 2) % N_SLICE2;
            let ns = fr_to_br_move[slice][m] as usize;
            let nu = urf_to_dlf_move[urf][m] as usize;
            (N_SLICE2 * nu + ns) * 2 + PARITY_MOVE[parity][m] as usize
        });
        let slice_urdf_parity_prun = prune_table(N_SLICE2 * N_URTODF * 2, &PHASE2_MOVES, |i, m| {
            let parity = i % 2;
            let urdf = (i / 2) / N_SLICE2;
            let slice = (i / 2) % N_SLICE2;
            let ns = fr_to_br_move[slice][m] as usize;
            let nu = ur_to_df_move[urdf][m] as usize;
            (N_SLICE2 * nu + ns) * 2 + PARITY_MOVE[parity][m] as usize
        });

        Tables {
            twist_move,
            flip_move,
            fr_to_br_move,
            urf_to_dlf_move,
            ur_to_df_move,
            ur_to_ul_move,
            ub_to_df_move,
            merge,
            slice_twist_prun,
            slice_flip_prun,
            slice_urf_parity_prun,
            slice_urdf_parity_prun,
        }
    }
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(Tables::build)
}

/// Genera las tablas por adelantado (para no hacer esperar al primer «Resolver»).
pub fn warm_up() {
    tables();
}

struct Start {
    twist: usize,
    flip: usize,
    slice: usize,
    parity: usize,
    urf_to_dlf: usize,
    fr_to_br: usize,
    ur_to_ul: usize,
    ub_to_df: usize,
}

struct Search<'a> {
    t: &'a Tables,
    start: Start,
    path: [usize; 32],
    max_total: usize,
    nodes: u64,
    node_limit: u64,
    aborted: bool,
    found: Option<Vec<usize>>,
}

impl<'a> Search<'a> {
    fn allowed(&self, n: usize, axis: usize) -> bool {
        if n == 0 {
            return true;
        }
        let last = self.path[n - 1] / 3;
        // No dos giros del mismo eje-cara seguidos, y D antes que U nunca (evita duplicados).
        !(axis == last || last == axis + 3)
    }

    fn phase1(&mut self, n: usize, twist: usize, flip: usize, slice: usize, togo: usize) -> bool {
        if self.aborted {
            return false;
        }
        if togo == 0 {
            if twist == 0 && flip == 0 && slice == 0 && (n == 0 || !is_phase2_move(self.path[n - 1])) {
                return self.phase2_start(n);
            }
            return false;
        }
        for axis in 0..6 {
            if !self.allowed(n, axis) {
                continue;
            }
            for po in 0..3 {
                let m = 3 * axis + po;
                self.nodes += 1;
                if self.nodes > self.node_limit {
                    self.aborted = true;
                    return false;
                }
                let nt = self.t.twist_move[twist][m] as usize;
                let nf = self.t.flip_move[flip][m] as usize;
                let ns = self.t.fr_to_br_move[slice * 24][m] as usize / 24;
                let h = self.t.slice_flip_prun[N_SLICE1 * nf + ns]
                    .max(self.t.slice_twist_prun[N_SLICE1 * nt + ns]) as usize;
                if h > togo - 1 {
                    continue;
                }
                // Llegar a G1 y salir de nuevo con pocos giros solo produce duplicados.
                if h == 0 && togo - 1 > 0 && togo - 1 < 5 {
                    continue;
                }
                self.path[n] = m;
                if self.phase1(n + 1, nt, nf, ns, togo - 1) {
                    return true;
                }
            }
        }
        false
    }

    fn phase2_start(&mut self, n1: usize) -> bool {
        let t = self.t;
        let s = &self.start;
        let (mut urf, mut frbr, mut urul, mut ubdf, mut parity) =
            (s.urf_to_dlf, s.fr_to_br, s.ur_to_ul, s.ub_to_df, s.parity);
        for &m in &self.path[..n1] {
            urf = t.urf_to_dlf_move[urf][m] as usize;
            frbr = t.fr_to_br_move[frbr][m] as usize;
            urul = t.ur_to_ul_move[urul][m] as usize;
            ubdf = t.ub_to_df_move[ubdf][m] as usize;
            parity = PARITY_MOVE[parity][m] as usize;
        }
        let urdf = t.merge[N_MERGE * urul + ubdf] as usize;
        let h = self.h2(urf, frbr, urdf, parity);
        let limit = (self.max_total - n1).min(18);
        for depth in h..=limit {
            if self.phase2(n1, urf, frbr, urdf, parity, depth) {
                return true;
            }
            if self.aborted {
                return false;
            }
        }
        false
    }

    fn h2(&self, urf: usize, slice: usize, urdf: usize, parity: usize) -> usize {
        let a = self.t.slice_urf_parity_prun[(N_SLICE2 * urf + slice) * 2 + parity];
        let b = self.t.slice_urdf_parity_prun[(N_SLICE2 * urdf + slice) * 2 + parity];
        a.max(b) as usize
    }

    fn phase2(&mut self, n: usize, urf: usize, slice: usize, urdf: usize, parity: usize, togo: usize) -> bool {
        if togo == 0 {
            if urf == 0 && slice == 0 && urdf == 0 {
                self.found = Some(self.path[..n].to_vec());
                return true;
            }
            return false;
        }
        for &m in &PHASE2_MOVES {
            if !self.allowed(n, m / 3) {
                continue;
            }
            self.nodes += 1;
            if self.nodes > self.node_limit {
                self.aborted = true;
                return false;
            }
            let nu = self.t.urf_to_dlf_move[urf][m] as usize;
            let ns = self.t.fr_to_br_move[slice][m] as usize;
            let nd = self.t.ur_to_df_move[urdf][m] as usize;
            let np = PARITY_MOVE[parity][m] as usize;
            if self.h2(nu, ns, nd, np) > togo - 1 {
                continue;
            }
            self.path[n] = m;
            if self.phase2(n + 1, nu, ns, nd, np, togo - 1) {
                return true;
            }
        }
        false
    }

    fn run(&mut self) -> Option<Vec<usize>> {
        let s = &self.start;
        let h = self.t.slice_flip_prun[N_SLICE1 * s.flip + s.slice]
            .max(self.t.slice_twist_prun[N_SLICE1 * s.twist + s.slice]) as usize;
        let (twist, flip, slice) = (s.twist, s.flip, s.slice);
        for depth in h..=self.max_total.min(20) {
            if self.phase1(0, twist, flip, slice, depth) {
                return self.found.take();
            }
            if self.aborted {
                return None;
            }
        }
        None
    }
}

/// Resuelve un 3×3 a partir de piezas. Devuelve la lista de giros.
///
/// Busca una primera solución y luego intenta acortarla mientras quede
/// presupuesto de nodos, así el usuario recibe soluciones de ~20 giros.
pub fn solve_cubie(c: &CubieCube) -> Result<Vec<Move>, String> {
    c.verify()?;
    if *c == CubieCube::default() {
        return Ok(Vec::new());
    }
    let t = tables();
    let start = || Start {
        twist: c.twist(),
        flip: c.flip(),
        slice: c.fr_to_br() / 24,
        parity: c.corner_parity() as usize,
        urf_to_dlf: c.urf_to_dlf(),
        fr_to_br: c.fr_to_br(),
        ur_to_ul: c.three_edges(0),
        ub_to_df: c.three_edges(3),
    };
    let mut best: Option<Vec<usize>> = None;
    let mut max_total = 24;
    let mut budget: u64 = 40_000_000;
    loop {
        let mut s = Search {
            t,
            start: start(),
            path: [0; 32],
            max_total,
            nodes: 0,
            node_limit: budget,
            aborted: false,
            found: None,
        };
        match s.run() {
            Some(sol) => {
                max_total = sol.len().saturating_sub(1);
                best = Some(sol);
                budget = 1_500_000;
                if max_total < 18 {
                    break;
                }
            }
            None => {
                if best.is_some() {
                    break;
                }
                if max_total >= 30 {
                    return Err("No se encontró solución. Revisa el escaneo.".into());
                }
                max_total += 3;
            }
        }
    }
    let path = best.unwrap_or_default();
    Ok(path.into_iter().map(|m| Move::from_index(m)).collect())
}

/// Resuelve un 3×3 dado por pegatinas con colores 0..5 arbitrarios: los
/// centros deciden qué color corresponde a cada cara.
pub fn solve_facelets(state: &[u8]) -> Result<Vec<Move>, String> {
    let faces = faces_from_centers(state)?;
    let c = CubieCube::from_facelets(&faces)?;
    solve_cubie(&c)
}

/// Traduce colores a caras usando el centro de cada cara.
pub fn faces_from_centers(state: &[u8]) -> Result<Vec<u8>, String> {
    let mut color_to_face = [u8::MAX; 6];
    for face in 0..6 {
        let color = state[face * 9 + 4] as usize;
        if color >= 6 || color_to_face[color] != u8::MAX {
            return Err("Dos centros tienen el mismo color. Cada cara necesita su propio color.".into());
        }
        color_to_face[color] = face as u8;
    }
    Ok(state.iter().map(|&c| color_to_face[c as usize]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cube::{geometry, scramble, solved};

    #[test]
    fn derived_moves_match_reference() {
        let mc = move_cubes();
        // U: URF←UBR, UFL←URF...
        assert_eq!(mc[0].cp, [3, 0, 1, 2, 4, 5, 6, 7]);
        assert_eq!(mc[0].ep, [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11]);
        // R
        assert_eq!(mc[3].cp, [4, 1, 2, 0, 7, 5, 6, 3]);
        assert_eq!(mc[3].co, [2, 0, 0, 1, 1, 0, 0, 2]);
        assert_eq!(mc[3].ep, [8, 1, 2, 3, 11, 5, 6, 7, 4, 9, 10, 0]);
        // F
        assert_eq!(mc[6].cp, [1, 5, 2, 3, 0, 4, 6, 7]);
        assert_eq!(mc[6].co, [1, 2, 0, 0, 2, 1, 0, 0]);
        assert_eq!(mc[6].eo, [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn facelet_and_cubie_models_agree() {
        let g = geometry(3);
        let moves = scramble(3, 7);
        let mut s = solved(3);
        let mut c = CubieCube::default();
        for m in moves {
            g.apply(&mut s, m);
            c = c.multiply(&move_cubes()[m.index()]);
            assert_eq!(CubieCube::from_facelets(&s).unwrap(), c);
        }
    }

    #[test]
    fn coordinates_roundtrip() {
        let mut c = CubieCube::default();
        for i in [0, 1, 500, 2186] {
            c.set_twist(i);
            assert_eq!(c.twist(), i);
        }
        for i in [0, 3, 1999] {
            c.set_flip(i);
            assert_eq!(c.flip(), i);
        }
        for i in [0, 23, 777, 11879] {
            c.set_fr_to_br(i);
            assert_eq!(c.fr_to_br(), i);
        }
        for i in [0, 719, 20159] {
            c.set_urf_to_dlf(i);
            assert_eq!(c.urf_to_dlf(), i);
            c.set_ur_to_df(i);
            assert_eq!(c.ur_to_df(), i);
        }
        for i in [0, 5, 1319] {
            c.set_three_edges(0, i);
            assert_eq!(c.three_edges(0), i);
            c.set_three_edges(3, i);
            assert_eq!(c.three_edges(3), i);
        }
    }

    #[test]
    fn solves_random_scrambles() {
        let g = geometry(3);
        for seed in 1..=25 {
            let mut s = solved(3);
            g.apply_all(&mut s, &scramble(3, seed * 7919));
            let sol = solve_facelets(&s).expect("solvable");
            assert!(sol.len() <= 24, "solution too long: {}", sol.len());
            g.apply_all(&mut s, &sol);
            assert!(crate::cube::is_solved(3, &s), "seed {seed} not solved");
        }
    }

    #[test]
    fn rejects_impossible_states() {
        let mut s = solved(3);
        s.swap(8, 9); // gira una esquina «a mano»
        assert!(solve_facelets(&s).is_err());
    }
}
