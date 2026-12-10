//! Solver 4×4 por reducción a 3×3.
//!
//! 1. **Centros**, en tres etapas con tablas de distancia exactas (BFS):
//!    - los 8 centros de U/D a las caras U o D (todos los giros);
//!    - los 8 de L/R a L o R sin sacar los de U/D del eje (Uw, Dw libres,
//!      el resto de anchos solo dobles);
//!    - cada color a su cara (anchos solo dobles).
//! 2. **Aristas**: se emparejan las 24 «alas» en 12 aristas dobles con una
//!    búsqueda corta sobre giros exteriores y macros «slice-flip-slice»
//!    (`Uw · T · Uw'`), que nunca rompen los centros.
//! 3. **Paridades**: si el 3×3 reducido tiene una arista volteada (paridad
//!    OLL) o dos aristas cambiadas (paridad PLL), se aplica su algoritmo.
//! 4. **3×3**: el cubo reducido se resuelve con el solver de dos fases.
//!
//! La orientación de colores (qué color va en cada cara) se deduce de la
//! esquina DLB, que así queda ya en su sitio.

use crate::cube::{self, B, D, F, L, Move, R, U, geometry, parse_moves};
use crate::kociemba::{self, CubieCube};
use std::collections::HashMap;
use std::sync::OnceLock;

const N: usize = 4;
const NN: usize = 16;

/// Índice de pegatina 4×4 para la pegatina `i3` de un 3×3 equivalente.
fn idx3to4(i3: usize) -> usize {
    let face = i3 / 9;
    let r = (i3 % 9) / 3;
    let c = i3 % 3;
    let map = [0, 1, 3];
    face * NN + map[r] * N + map[c]
}

fn center_facelet(k: usize) -> usize {
    let face = k / 4;
    let r = 1 + (k % 4) / 2;
    let c = 1 + k % 2;
    face * NN + r * N + c
}

// ---------------------------------------------------------------------------
// Centros
// ---------------------------------------------------------------------------

/// Tablas para aplicar un giro a una máscara de 24 bits (un bit por centro)
/// en tres búsquedas por byte.
struct MaskMoves {
    byte_tables: Vec<[[u32; 256]; 3]>,
}

impl MaskMoves {
    fn build() -> Self {
        let g = geometry(N);
        let mut pos_of = [usize::MAX; 6 * NN];
        for k in 0..24 {
            pos_of[center_facelet(k)] = k;
        }
        let byte_tables = (0..36)
            .map(|mi| {
                let p = g.perm(Move::from_index(mi));
                // cperm[k] = centro de origen para el centro destino k.
                let cperm: Vec<usize> = (0..24).map(|k| pos_of[p[center_facelet(k)] as usize]).collect();
                let mut t = [[0u32; 256]; 3];
                for (b, table) in t.iter_mut().enumerate() {
                    for (v, out) in table.iter_mut().enumerate() {
                        let mut m = 0u32;
                        for (k, &src) in cperm.iter().enumerate() {
                            if src / 8 == b && (v >> (src % 8)) & 1 == 1 {
                                m |= 1 << k;
                            }
                        }
                        *out = m;
                    }
                }
                t
            })
            .collect();
        MaskMoves { byte_tables }
    }

    #[inline]
    fn apply(&self, mi: usize, mask: u32) -> u32 {
        let t = &self.byte_tables[mi];
        t[0][(mask & 0xFF) as usize] | t[1][((mask >> 8) & 0xFF) as usize] | t[2][((mask >> 16) & 0xFF) as usize]
    }
}

fn face_mask(face: usize) -> u32 {
    0xF << (4 * face)
}

/// Comprime la máscara de un color limitada a las caras `a` y `b` en 8 bits.
fn compress(mask: u32, a: usize, b: usize) -> u32 {
    ((mask >> (4 * a)) & 0xF) | (((mask >> (4 * b)) & 0xF) << 4)
}

fn expand(c: u32, a: usize, b: usize) -> u32 {
    ((c & 0xF) << (4 * a)) | (((c >> 4) & 0xF) << (4 * b))
}

const STAGE1_MOVES: [usize; 36] = {
    let mut a = [0; 36];
    let mut i = 0;
    while i < 36 {
        a[i] = i;
        i += 1;
    }
    a
};

/// Exteriores + Uw/Dw libres + Rw2 Fw2 Lw2 Bw2.
const STAGE2_MOVES: [usize; 28] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 27, 28, 29, 22, 25, 31, 34,
];

/// Exteriores + todos los anchos dobles.
const STAGE3_MOVES: [usize; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 22, 25, 28, 31, 34,
];

struct CenterTables {
    mm: MaskMoves,
    stage1: Vec<u8>,
    stage2: HashMap<u32, u8>,
    stage3: HashMap<u32, u8>,
}

fn stage3_apply(mm: &MaskMoves, mi: usize, key: u32) -> u32 {
    let mu = mm.apply(mi, expand(key & 0xFF, U, D));
    let mr = mm.apply(mi, expand((key >> 8) & 0xFF, R, L));
    let mf = mm.apply(mi, expand((key >> 16) & 0xFF, F, B));
    compress(mu, U, D) | (compress(mr, R, L) << 8) | (compress(mf, F, B) << 16)
}

impl CenterTables {
    fn build() -> Self {
        let mm = MaskMoves::build();

        // Etapa 1: tabla directa indexada por la máscara (16 MB).
        let mut stage1 = vec![u8::MAX; 1 << 24];
        let goal1 = face_mask(U) | face_mask(D);
        stage1[goal1 as usize] = 0;
        let mut frontier = vec![goal1];
        let mut depth = 0u8;
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for &m in &frontier {
                for &mi in &STAGE1_MOVES {
                    let nm = mm.apply(mi, m) as usize;
                    if stage1[nm] == u8::MAX {
                        stage1[nm] = depth + 1;
                        next.push(nm as u32);
                    }
                }
            }
            frontier = next;
            depth += 1;
        }

        let bfs = |goal: u32, moves: &[usize], step: &dyn Fn(usize, u32) -> u32| {
            let mut dist: HashMap<u32, u8> = HashMap::new();
            dist.insert(goal, 0);
            let mut frontier = vec![goal];
            let mut depth = 0u8;
            while !frontier.is_empty() {
                let mut next = Vec::new();
                for &s in &frontier {
                    for &mi in moves {
                        let ns = step(mi, s);
                        if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(ns) {
                            e.insert(depth + 1);
                            next.push(ns);
                        }
                    }
                }
                frontier = next;
                depth += 1;
            }
            dist
        };

        let stage2 = bfs(face_mask(R) | face_mask(L), &STAGE2_MOVES, &|mi, s| mm.apply(mi, s));
        let stage3 = bfs(0x0F0F0F, &STAGE3_MOVES, &|mi, s| stage3_apply(&mm, mi, s));

        CenterTables { mm, stage1, stage2, stage3 }
    }
}

fn center_tables() -> &'static CenterTables {
    static T: OnceLock<CenterTables> = OnceLock::new();
    T.get_or_init(CenterTables::build)
}

fn color_mask(state: &[u8], colors: &[u8]) -> u32 {
    (0..24).filter(|&k| colors.contains(&state[center_facelet(k)])).fold(0, |m, k| m | (1 << k))
}

/// Baja por la tabla de distancias eligiendo siempre un giro que acerque a la meta.
fn descend(
    start: u32,
    moves: &[usize],
    dist: &dyn Fn(u32) -> Option<u8>,
    step: &dyn Fn(usize, u32) -> u32,
) -> Result<Vec<Move>, String> {
    let mut cur = start;
    let mut d = dist(cur).ok_or("Los centros no se pueden resolver. Revisa el escaneo.")?;
    let mut out = Vec::new();
    while d > 0 {
        let (mi, ns) = moves
            .iter()
            .map(|&mi| (mi, step(mi, cur)))
            .find(|&(_, ns)| dist(ns) == Some(d - 1))
            .ok_or("Los centros no se pueden resolver. Revisa el escaneo.")?;
        out.push(Move::from_index(mi));
        cur = ns;
        d -= 1;
    }
    Ok(out)
}

fn solve_centers(state: &mut [u8], target: &[u8; 6]) -> Result<Vec<Move>, String> {
    let t = center_tables();
    let g = geometry(N);
    let mut out = Vec::new();

    let m1 = color_mask(state, &[target[U], target[D]]);
    let s1 = descend(
        m1,
        &STAGE1_MOVES,
        &|m| Some(t.stage1[m as usize]).filter(|&d| d != u8::MAX),
        &|mi, m| t.mm.apply(mi, m),
    )?;
    g.apply_all(state, &s1);
    out.extend(s1);

    let m2 = color_mask(state, &[target[R], target[L]]);
    let s2 = descend(m2, &STAGE2_MOVES, &|m| t.stage2.get(&m).copied(), &|mi, m| t.mm.apply(mi, m))?;
    g.apply_all(state, &s2);
    out.extend(s2);

    let key = compress(color_mask(state, &[target[U]]), U, D)
        | (compress(color_mask(state, &[target[R]]), R, L) << 8)
        | (compress(color_mask(state, &[target[F]]), F, B) << 16);
    let s3 = descend(key, &STAGE3_MOVES, &|k| t.stage3.get(&k).copied(), &|mi, k| stage3_apply(&t.mm, mi, k))?;
    g.apply_all(state, &s3);
    out.extend(s3);
    Ok(out)
}

// ---------------------------------------------------------------------------
// Aristas
// ---------------------------------------------------------------------------

/// Ala: sus dos pegatinas, en orden de cara.
type Wing = [usize; 2];

struct EdgeModel {
    /// Pegatinas de arista del 4×4 (48), en índice global.
    facelets: Vec<usize>,
    /// 12 posiciones de arista doble, cada una con sus dos alas (índices locales).
    edges: Vec<[Wing; 2]>,
    outer: Vec<(Move, Vec<u8>)>,
    macros: Vec<(Vec<Move>, Vec<u8>)>,
}

/// Cara y mitad de un giro que rota un eje fijo de U a L/F/R/B: relabel de
/// caras para una rotación y del cubo entero.
fn rotate_y(face: usize) -> usize {
    match face {
        F => L,
        L => B,
        B => R,
        R => F,
        other => other,
    }
}

fn mirror_lr(m: Move) -> Move {
    let face = match m.face as usize {
        R => L,
        L => R,
        f => f,
    };
    Move { face: face as u8, wide: m.wide, turns: 4 - m.turns }
}

impl EdgeModel {
    fn build() -> Self {
        let g = geometry(N);
        let total = 6 * NN;
        let mut by_cubie: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for i in 0..total {
            let (pos, normal) = cube::sticker_geometry(N, i);
            let cubie = [pos[0] - normal[0], pos[1] - normal[1], pos[2] - normal[2]];
            by_cubie.entry(cubie).or_default().push(i);
        }
        let extreme = N as i32 - 1;
        let mut groups: HashMap<[i32; 3], Vec<Wing>> = HashMap::new();
        for (cubie, mut stickers) in by_cubie {
            let ext = cubie.iter().filter(|c| c.abs() == extreme).count();
            if ext == 2 && stickers.len() == 2 {
                stickers.sort();
                // Clave de la arista: el cubito con la coordenada interior a 0.
                let key = cubie.map(|c| if c.abs() == extreme { c } else { 0 });
                groups.entry(key).or_default().push([stickers[0], stickers[1]]);
            }
        }
        let mut facelets: Vec<usize> = groups.values().flatten().flat_map(|w| w.iter().copied()).collect();
        facelets.sort();
        let local = |gi: usize| facelets.iter().position(|&f| f == gi).unwrap();
        let mut keys: Vec<_> = groups.keys().copied().collect();
        keys.sort();
        let edges = keys
            .iter()
            .map(|k| {
                let w = &groups[k];
                [[local(w[0][0]), local(w[0][1])], [local(w[1][0]), local(w[1][1])]]
            })
            .collect();
        let restrict = |perm: &[u16]| -> Vec<u8> {
            facelets.iter().map(|&gi| local(perm[gi] as usize) as u8).collect()
        };

        let outer = (0..18)
            .map(|i| {
                let m = Move::from_index(i);
                (m, restrict(g.perm(m)))
            })
            .collect();

        // Macros: s · T · s⁻¹ con T de giros exteriores que no mueven centros.
        let bases = ["R U R' F R' F' R", "R F' U R' F"];
        let slices = ["Uw", "Uw'", "Uw2", "Dw", "Dw'", "Dw2"];
        let mut ts: Vec<Vec<Move>> = Vec::new();
        for b in bases {
            let base = parse_moves(b).unwrap();
            for mirrored in [false, true] {
                let t: Vec<Move> = if mirrored { base.iter().map(|&m| mirror_lr(m)).collect() } else { base.clone() };
                for inverse in [false, true] {
                    let t: Vec<Move> =
                        if inverse { t.iter().rev().map(|m| m.inverse()).collect() } else { t.clone() };
                    let mut rotated = t.clone();
                    for _ in 0..4 {
                        ts.push(rotated.clone());
                        rotated = rotated
                            .iter()
                            .map(|m| Move { face: rotate_y(m.face as usize) as u8, ..*m })
                            .collect();
                    }
                }
            }
        }
        let mut macros = Vec::new();
        for s in slices {
            let s = parse_moves(s).unwrap()[0];
            for t in &ts {
                let mut seq = vec![s];
                seq.extend(t.iter().copied());
                seq.push(s.inverse());
                let p = restrict(&g.compose(&seq));
                macros.push((seq, p));
            }
        }
        EdgeModel { facelets, edges, outer, macros }
    }

    fn paired_count(&self, s: &[u8]) -> usize {
        self.edges
            .iter()
            .filter(|[a, b]| s[a[0]] == s[b[0]] && s[a[1]] == s[b[1]])
            .count()
    }

    fn extract(&self, state: &[u8]) -> Vec<u8> {
        self.facelets.iter().map(|&i| state[i]).collect()
    }
}

fn edge_model() -> &'static EdgeModel {
    static M: OnceLock<EdgeModel> = OnceLock::new();
    M.get_or_init(EdgeModel::build)
}

#[inline]
fn apply_local(s: &[u8], p: &[u8], out: &mut [u8]) {
    for (j, &src) in p.iter().enumerate() {
        out[j] = s[src as usize];
    }
}

/// Recorre secuencias de giros exteriores de longitud `depth` y prueba cada
/// macro al final; guarda la que más aristas empareja.
fn search_setups(
    em: &EdgeModel,
    s: &[u8],
    depth: usize,
    last_face: Option<u8>,
    seq: &mut Vec<Move>,
    cur: usize,
    best: &mut Option<(usize, Vec<Move>)>,
) {
    if depth == 0 {
        let mut buf = vec![0u8; s.len()];
        for (mseq, p) in &em.macros {
            apply_local(s, p, &mut buf);
            let c = em.paired_count(&buf);
            if c > cur && best.as_ref().is_none_or(|(bc, _)| c > *bc) {
                let mut full = seq.clone();
                full.extend(mseq.iter().copied());
                *best = Some((c, full));
            }
        }
        return;
    }
    let mut buf = vec![0u8; s.len()];
    for (m, p) in &em.outer {
        if let Some(lf) = last_face {
            if lf == m.face || (lf as usize % 3 == m.face as usize % 3 && lf < m.face) {
                continue;
            }
        }
        apply_local(s, p, &mut buf);
        seq.push(*m);
        search_setups(em, &buf, depth - 1, Some(m.face), seq, cur, best);
        seq.pop();
    }
}

fn pair_edges(state: &mut [u8]) -> Result<Vec<Move>, String> {
    let em = edge_model();
    let g = geometry(N);
    let mut out = Vec::new();
    for _ in 0..24 {
        let s = em.extract(state);
        let cur = em.paired_count(&s);
        if cur == 12 {
            return Ok(out);
        }
        let mut best = None;
        for depth in 0..=3 {
            search_setups(em, &s, depth, None, &mut Vec::new(), cur, &mut best);
            if best.is_some() {
                break;
            }
        }
        if best.is_none() {
            // Caso raro: hace falta encadenar dos macros sin ganancia intermedia.
            'outer: for (m1, p1) in &em.macros {
                let mut s1 = vec![0u8; s.len()];
                apply_local(&s, p1, &mut s1);
                search_setups(em, &s1, 1, None, &mut Vec::new(), cur, &mut best);
                if let Some((c, seq)) = best.take() {
                    let mut full = m1.clone();
                    full.extend(seq);
                    best = Some((c, full));
                    break 'outer;
                }
            }
        }
        let (_, seq) = best.ok_or("Las aristas no se pueden emparejar. Revisa el escaneo.")?;
        g.apply_all(state, &seq);
        out.extend(seq);
    }
    Err("Las aristas no se pueden emparejar. Revisa el escaneo.".into())
}

// ---------------------------------------------------------------------------
// Paridades y 3×3
// ---------------------------------------------------------------------------

/// Voltea la arista doble UF sin tocar centros ni el resto de aristas.
const OLL_PARITY: &str = "r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2";
/// Intercambia las aristas dobles UF y UB.
const PLL_PARITY: &str = "r2 U2 r2 Uw2 r2 Uw2";

fn reduced_cubie(state: &[u8], color_to_face: &[u8; 6]) -> Result<CubieCube, String> {
    let faces: Vec<u8> = (0..54).map(|i| color_to_face[state[idx3to4(i)] as usize]).collect();
    CubieCube::from_facelets(&faces)
}

/// Deduce qué color va en cada cara a partir de la esquina DLB.
fn color_scheme(state: &[u8]) -> Result<[u8; 6], String> {
    const CORNERS: [[usize; 3]; 8] = [
        [8, 9, 20],
        [6, 18, 38],
        [0, 36, 47],
        [2, 45, 11],
        [29, 26, 15],
        [27, 44, 24],
        [33, 53, 42],
        [35, 17, 51],
    ];
    let mut together = [[false; 6]; 6];
    for c in CORNERS {
        let cols = c.map(|i| state[idx3to4(i)] as usize);
        for &a in &cols {
            for &b in &cols {
                together[a][b] = true;
            }
        }
    }
    let bad = || "Los colores de las esquinas no son coherentes. Revisa el escaneo.".to_string();
    let opposite = |c: usize| -> Result<u8, String> {
        let others: Vec<usize> = (0..6).filter(|&o| o != c && !together[c][o]).collect();
        if others.len() == 1 { Ok(others[0] as u8) } else { Err(bad()) }
    };
    let d = state[idx3to4(33)];
    let b = state[idx3to4(53)];
    let l = state[idx3to4(42)];
    let mut target = [0u8; 6];
    target[D] = d;
    target[B] = b;
    target[L] = l;
    target[U] = opposite(d as usize)?;
    target[F] = opposite(b as usize)?;
    target[R] = opposite(l as usize)?;
    let mut seen = [false; 6];
    for &c in &target {
        if std::mem::replace(&mut seen[c as usize], true) {
            return Err(bad());
        }
    }
    Ok(target)
}

/// Resuelve un 4×4 con colores 0..5 (cada uno 16 veces).
pub fn solve(state: &[u8]) -> Result<Vec<Move>, String> {
    if cube::is_solved(N, state) {
        return Ok(Vec::new());
    }
    let g = geometry(N);
    let mut s = state.to_vec();
    let target = color_scheme(&s)?;
    let mut color_to_face = [0u8; 6];
    for (face, &c) in target.iter().enumerate() {
        color_to_face[c as usize] = face as u8;
    }

    let mut moves = solve_centers(&mut s, &target)?;
    moves.extend(pair_edges(&mut s)?);

    let mut c = reduced_cubie(&s, &color_to_face)?;
    if c.flip_parity() == 1 {
        let alg = parse_moves(OLL_PARITY).unwrap();
        g.apply_all(&mut s, &alg);
        moves.extend(alg);
        c = reduced_cubie(&s, &color_to_face)?;
    }
    if c.corner_parity() != c.edge_parity() {
        let alg = parse_moves(PLL_PARITY).unwrap();
        g.apply_all(&mut s, &alg);
        moves.extend(alg);
        c = reduced_cubie(&s, &color_to_face)?;
    }
    let finish = kociemba::solve_cubie(&c)?;
    g.apply_all(&mut s, &finish);
    moves.extend(finish);

    if !cube::is_solved(N, &s) {
        return Err("Este cubo no se puede resolver. Revisa el escaneo.".into());
    }
    Ok(cube::simplify(&moves))
}

/// Prepara las tablas del 4×4 (centros y macros de aristas).
pub fn warm_up() {
    center_tables();
    edge_model();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cube::{scramble, solved};

    fn centers_solved(s: &[u8]) -> bool {
        (0..24).all(|k| s[center_facelet(k)] == (k / 4) as u8)
    }

    #[test]
    fn stage_tables_cover_every_state() {
        let t = center_tables();
        assert_eq!(t.stage1.iter().filter(|&&d| d != u8::MAX).count(), 735_471);
        assert_eq!(t.stage2.len(), 12_870);
        assert_eq!(t.stage3.len(), 343_000);
    }

    #[test]
    fn macros_keep_centers() {
        let em = edge_model();
        let g = geometry(N);
        for (seq, _) in &em.macros {
            let mut s = solved(N);
            g.apply_all(&mut s, seq);
            assert!(centers_solved(&s), "macro breaks centers: {}", cube::format_moves(seq).join(" "));
        }
    }

    #[test]
    fn parity_algorithms_do_what_they_say() {
        let g = geometry(N);
        let em = edge_model();
        let to_face = [0, 1, 2, 3, 4, 5];

        let mut s = solved(N);
        g.apply_all(&mut s, &parse_moves(OLL_PARITY).unwrap());
        assert!(centers_solved(&s));
        assert_eq!(em.paired_count(&em.extract(&s)), 12);
        assert_eq!(reduced_cubie(&s, &to_face).unwrap().flip_parity(), 1);

        let mut s = solved(N);
        g.apply_all(&mut s, &parse_moves(PLL_PARITY).unwrap());
        assert!(centers_solved(&s));
        assert_eq!(em.paired_count(&em.extract(&s)), 12);
        let c = reduced_cubie(&s, &to_face).unwrap();
        assert_ne!(c.corner_parity(), c.edge_parity());
    }

    #[test]
    fn solves_random_scrambles() {
        let g = geometry(N);
        for seed in 1..=12u32 {
            let mut s = solved(N);
            g.apply_all(&mut s, &scramble(N, seed * 104_729));
            let sol = solve(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
            g.apply_all(&mut s, &sol);
            assert!(cube::is_solved(N, &s), "seed {seed} not solved");
            assert!(sol.len() < 260, "seed {seed}: {} moves", sol.len());
        }
    }
}

#[cfg(test)]
mod stress {
    use super::*;
    use crate::cube::{scramble, solved};

    /// Prueba larga: `cargo test --target wasm32-wasip1 -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn many_scrambles() {
        let g = geometry(N);
        let (mut total, mut max) = (0usize, 0usize);
        let count = 300u32;
        for seed in 1..=count {
            let mut s = solved(N);
            g.apply_all(&mut s, &scramble(N, seed.wrapping_mul(2_654_435_761)));
            let sol = solve(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
            g.apply_all(&mut s, &sol);
            assert!(cube::is_solved(N, &s), "seed {seed} not solved");
            total += sol.len();
            max = max.max(sol.len());
        }
        println!("4x4: media {} giros, máximo {max}", total / count as usize);
    }
}
