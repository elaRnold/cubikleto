//! Detección de colores a partir de fotos de las caras.
//!
//! 1. `sample_face` toma la zona central de cada casilla de la guía y
//!    calcula la mediana por canal (robusta a reflejos y bordes negros).
//! 2. `white_balance` corrige la dominante de color de cada foto usando su
//!    casilla clara menos saturada (casi siempre una pegatina blanca): así un
//!    blanco que la cámara ve azulado vuelve a ser neutro.
//! 3. `classify` pasa las muestras a CIELAB y las compara con colores de
//!    referencia usando CIEDE2000:
//!    - en el 3×3 el centro de cada cara fotografiada *es* el color de esa
//!      cara, así que se usa como referencia (corrige la luz de la foto);
//!    - en el 4×4 se refinan las referencias con unas iteraciones de k-medias
//!      a partir de la paleta del usuario.
//! 4. Con las 6 caras se fuerza que cada color aparezca exactamente N² veces
//!    (asignación óptima con el algoritmo húngaro).
//! 5. Una casilla es «dudosa» si sus dos colores más cercanos están casi a la
//!    misma distancia o si el reparto equilibrado la cambió de color.

pub type Lab = [f64; 3];

/// Margen CIEDE2000 por debajo del cual una casilla se marca como dudosa.
const DOUBT_MARGIN: f64 = 6.0;

pub fn srgb_to_lab(rgb: [f64; 3]) -> Lab {
    let lin = |c: f64| {
        let c = (c / 255.0).clamp(0.0, 1.0);
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (lin(rgb[0]), lin(rgb[1]), lin(rgb[2]));
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b;
    let z = (0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b) / 1.088_83;
    let f = |t: f64| if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Diferencia de color CIEDE2000.
pub fn delta_e2000(a: Lab, b: Lab) -> f64 {
    use std::f64::consts::PI;
    let (l1, a1, b1) = (a[0], a[1], a[2]);
    let (l2, a2, b2) = (b[0], b[1], b[2]);
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let cm = (c1 + c2) / 2.0;
    let g = 0.5 * (1.0 - (cm.powi(7) / (cm.powi(7) + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let hue = |bb: f64, ap: f64| {
        if bb == 0.0 && ap == 0.0 {
            0.0
        } else {
            let h = bb.atan2(ap).to_degrees();
            if h < 0.0 { h + 360.0 } else { h }
        }
    };
    let h1p = hue(b1, a1p);
    let h2p = hue(b2, a2p);
    let dl = l2 - l1;
    let dc = c2p - c1p;
    let dh = if c1p * c2p == 0.0 {
        0.0
    } else if (h2p - h1p).abs() <= 180.0 {
        h2p - h1p
    } else if h2p - h1p > 180.0 {
        h2p - h1p - 360.0
    } else {
        h2p - h1p + 360.0
    };
    let dhh = 2.0 * (c1p * c2p).sqrt() * (dh.to_radians() / 2.0).sin();
    let lm = (l1 + l2) / 2.0;
    let cmp = (c1p + c2p) / 2.0;
    let hm = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (hm - 30.0).to_radians().cos() + 0.24 * (2.0 * hm).to_radians().cos()
        + 0.32 * (3.0 * hm + 6.0).to_radians().cos()
        - 0.20 * (4.0 * hm - 63.0).to_radians().cos();
    let dtheta = 30.0 * (-((hm - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (cmp.powi(7) / (cmp.powi(7) + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lm - 50.0).powi(2) / (20.0 + (lm - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cmp;
    let sh = 1.0 + 0.015 * cmp * t;
    let rt = -(2.0 * dtheta * PI / 180.0).sin() * rc;
    let (x, y, z) = (dl / sl, dc / sc, dhh / sh);
    (x * x + y * y + z * z + rt * y * z).sqrt()
}

/// Mediana por canal de la zona central de cada casilla de una imagen RGBA
/// recortada al recuadro de la guía. Devuelve `n*n*3` valores sRGB 0..255.
pub fn sample_face(rgba: &[u8], width: usize, height: usize, n: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(n * n * 3);
    for r in 0..n {
        for c in 0..n {
            let x0 = ((c as f64 + 0.3) / n as f64 * width as f64) as usize;
            let x1 = ((c as f64 + 0.7) / n as f64 * width as f64) as usize;
            let y0 = ((r as f64 + 0.3) / n as f64 * height as f64) as usize;
            let y1 = ((r as f64 + 0.7) / n as f64 * height as f64) as usize;
            let step = ((x1 - x0).max(y1 - y0) / 24).max(1);
            let mut ch: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for y in (y0..y1.min(height)).step_by(step) {
                for x in (x0..x1.min(width)).step_by(step) {
                    let i = (y * width + x) * 4;
                    if i + 2 < rgba.len() {
                        for k in 0..3 {
                            ch[k].push(rgba[i + k]);
                        }
                    }
                }
            }
            for v in ch.iter_mut() {
                if v.is_empty() {
                    out.push(0.0);
                } else {
                    v.sort_unstable();
                    out.push(v[v.len() / 2] as f32);
                }
            }
        }
    }
    out
}

/// Resultado de la clasificación: un color (0..5) y una marca de duda por casilla.
pub struct Classified {
    pub labels: Vec<u8>,
    pub doubtful: Vec<bool>,
}

/// Clasifica las casillas de las caras escaneadas hasta ahora.
///
/// - `faces`: qué cara (0..5, orden U R F D L B) es cada foto.
/// - `samples`: `faces.len() * n * n * 3` valores sRGB.
/// - `palette`: 6 colores sRGB (18 bytes), el color por defecto de cada cara.
pub fn classify(n: usize, faces: &[u8], samples: &[f32], palette: &[u8]) -> Classified {
    let nn = n * n;
    let count = faces.len() * nn;
    let samples = &white_balance(samples, nn);
    let labs: Vec<Lab> = (0..count)
        .map(|i| srgb_to_lab([samples[3 * i] as f64, samples[3 * i + 1] as f64, samples[3 * i + 2] as f64]))
        .collect();
    let mut refs: Vec<Lab> = (0..6)
        .map(|k| srgb_to_lab([palette[3 * k] as f64, palette[3 * k + 1] as f64, palette[3 * k + 2] as f64]))
        .collect();

    // En el 3×3 el centro fija el color de su cara.
    let mut fixed: Vec<Option<u8>> = vec![None; count];
    if n == 3 {
        for (fi, &face) in faces.iter().enumerate() {
            let center = fi * nn + 4;
            refs[face as usize] = labs[center];
            fixed[center] = Some(face);
        }
    }

    let nearest = |refs: &[Lab], lab: Lab| -> (u8, f64, f64) {
        let mut d: Vec<(f64, u8)> = refs.iter().enumerate().map(|(k, r)| (delta_e2000(lab, *r), k as u8)).collect();
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        (d[0].1, d[0].0, d[1].0)
    };

    let mut labels: Vec<u8> = (0..count).map(|i| fixed[i].unwrap_or_else(|| nearest(&refs, labs[i]).0)).collect();

    // k-medias ligero: las referencias se acercan a cómo se ven los colores en la foto.
    if n != 3 {
        for _ in 0..4 {
            refs = recenter(&labs, &labels, &refs);
            labels = (0..count).map(|i| nearest(&refs, labs[i]).0).collect();
        }
    }

    let complete = faces.len() == 6;
    let mut balanced_changed = vec![false; count];
    if complete {
        for round in 0..2 {
            let assigned = balanced_assignment(n, &labs, &refs, &fixed);
            for i in 0..count {
                balanced_changed[i] = assigned[i] != nearest(&refs, labs[i]).0;
            }
            labels = assigned;
            if round == 0 && n != 3 {
                refs = recenter(&labs, &labels, &refs);
            }
        }
    }

    let doubtful = (0..count)
        .map(|i| {
            if fixed[i].is_some() {
                return false;
            }
            let (_, d1, d2) = nearest(&refs, labs[i]);
            d2 - d1 < DOUBT_MARGIN || balanced_changed[i]
        })
        .collect();
    Classified { labels, doubtful }
}

/// Saturación HSV máxima para considerar una casilla «casi blanca».
const WHITE_MAX_SATURATION: f32 = 0.35;
/// Brillo mínimo (0..255) de esa casilla: descarta sombras y plástico negro.
const WHITE_MIN_VALUE: f32 = 90.0;

/// Balance de blancos por foto (corrección de von Kries).
///
/// En cada foto busca la casilla clara menos saturada; si existe, escala los
/// canales para que se vuelva gris neutro. Las ganancias se limitan para no
/// deformar una foto sin blancos en la que esa casilla sea otro color pálido.
pub fn white_balance(samples: &[f32], nn: usize) -> Vec<f32> {
    let mut out = samples.to_vec();
    for photo in out.chunks_mut(nn * 3) {
        let mut best: Option<([f32; 3], f32)> = None;
        for px in photo.chunks_exact(3) {
            let (hi, lo) = (px[0].max(px[1]).max(px[2]), px[0].min(px[1]).min(px[2]));
            if hi < WHITE_MIN_VALUE {
                continue;
            }
            let sat = (hi - lo) / hi;
            if sat > WHITE_MAX_SATURATION {
                continue;
            }
            // Preferimos poca saturación y, a igualdad, más brillo.
            let score = sat - hi / 2550.0;
            if best.is_none_or(|(_, s)| score < s) {
                best = Some(([px[0], px[1], px[2]], score));
            }
        }
        let Some((w, _)) = best else { continue };
        let mean = (w[0] + w[1] + w[2]) / 3.0;
        let gains = w.map(|c| (mean / c.max(1.0)).clamp(0.75, 1.33));
        for px in photo.chunks_exact_mut(3) {
            for k in 0..3 {
                px[k] = (px[k] * gains[k]).clamp(0.0, 255.0);
            }
        }
    }
    out
}

fn recenter(labs: &[Lab], labels: &[u8], old: &[Lab]) -> Vec<Lab> {
    let mut sum = vec![[0.0f64; 3]; 6];
    let mut cnt = [0usize; 6];
    for (lab, &l) in labs.iter().zip(labels) {
        for k in 0..3 {
            sum[l as usize][k] += lab[k];
        }
        cnt[l as usize] += 1;
    }
    (0..6)
        .map(|k| if cnt[k] == 0 { old[k] } else { sum[k].map(|s| s / cnt[k] as f64) })
        .collect()
}

/// Asigna colores con la restricción de que cada uno aparezca N² veces,
/// minimizando la suma de distancias.
fn balanced_assignment(n: usize, labs: &[Lab], refs: &[Lab], fixed: &[Option<u8>]) -> Vec<u8> {
    let nn = n * n;
    let m = labs.len();
    const BIG: f64 = 1.0e6;
    let cost: Vec<Vec<f64>> = (0..m)
        .map(|i| {
            (0..m)
                .map(|slot| {
                    let label = (slot / nn) as u8;
                    match fixed[i] {
                        Some(f) if f != label => BIG,
                        Some(_) => 0.0,
                        None => delta_e2000(labs[i], refs[label as usize]),
                    }
                })
                .collect()
        })
        .collect();
    hungarian(&cost).into_iter().map(|slot| (slot / nn) as u8).collect()
}

/// Algoritmo húngaro O(n³) para una matriz cuadrada de costes.
/// Devuelve, para cada fila, la columna asignada.
fn hungarian(cost: &[Vec<f64>]) -> Vec<usize> {
    let n = cost.len();
    let inf = f64::INFINITY;
    let mut u = vec![0.0; n + 1];
    let mut v = vec![0.0; n + 1];
    let mut p = vec![0usize; n + 1];
    let mut way = vec![0usize; n + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![inf; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = inf;
            let mut j1 = 0;
            for j in 1..=n {
                if !used[j] {
                    let cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut ans = vec![0usize; n];
    for j in 1..=n {
        if p[j] > 0 {
            ans[p[j] - 1] = j - 1;
        }
    }
    ans
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cube::{geometry, scramble, solved};

    const PALETTE: [u8; 18] = [
        0xf5, 0xf5, 0xff, 0xff, 0x3b, 0x5c, 0x39, 0xff, 0x88, 0xff, 0xe9, 0x3b, 0xff, 0x9b, 0x2f, 0x3b, 0x8b, 0xff,
    ];

    /// Colores «de cámara»: apagados y con dominante cálida, lejos de la paleta neón.
    const CAMERA: [[f32; 3]; 6] = [
        [205.0, 200.0, 185.0],
        [170.0, 30.0, 40.0],
        [20.0, 150.0, 80.0],
        [210.0, 195.0, 40.0],
        [225.0, 105.0, 30.0],
        [25.0, 70.0, 170.0],
    ];

    fn photo_samples(state: &[u8], noise_seed: u32) -> Vec<f32> {
        let mut rng = crate::cube::Rng::new(noise_seed);
        state
            .iter()
            .flat_map(|&c| CAMERA[c as usize].map(|v| (v + (rng.below(21) as f32 - 10.0)).clamp(0.0, 255.0)))
            .collect()
    }

    #[test]
    fn delta_e_reference_pair() {
        // Par de referencia de Sharma et al. (2005): ΔE00 = 2.0425.
        let d = delta_e2000([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485]);
        assert!((d - 2.0425).abs() < 1e-3, "{d}");
    }

    #[test]
    fn classifies_full_scrambled_cubes() {
        for n in [3, 4] {
            let g = geometry(n);
            let mut s = solved(n);
            g.apply_all(&mut s, &scramble(n, 99));
            let samples = photo_samples(&s, 5);
            let faces = [0u8, 1, 2, 3, 4, 5];
            let res = classify(n, &faces, &samples, &PALETTE);
            assert_eq!(res.labels, s, "{n}x{n} mal clasificado");
        }
    }

    /// Aplica a cada foto su propia dominante de color.
    fn with_casts(n: usize, samples: &mut [f32], casts: &[[f32; 3]; 6]) {
        let nn = n * n;
        for (i, v) in samples.iter_mut().enumerate() {
            *v = (*v * casts[i / (nn * 3)][i % 3]).clamp(0.0, 255.0);
        }
    }

    /// Luz muy fría en varias fotos: sin balance de blancos el 3×3 confunde
    /// blanco con azul (y amarillo con blanco); con él, ninguna casilla falla.
    /// En el 4×4 (sin centros fijos) se exige con dominantes moderadas.
    #[test]
    fn survives_per_photo_color_casts() {
        let strong: [[f32; 3]; 6] = [
            [1.0, 1.0, 1.0],
            [0.62, 0.78, 1.3],
            [1.2, 1.0, 0.75],
            [0.6, 0.75, 1.3],
            [0.7, 0.7, 0.75],
            [0.65, 0.8, 1.3],
        ];
        let moderate: [[f32; 3]; 6] = [
            [0.78, 0.88, 1.18],
            [1.0, 1.0, 1.0],
            [1.15, 1.0, 0.8],
            [0.82, 0.9, 1.15],
            [0.9, 0.9, 0.9],
            [0.75, 0.85, 1.2],
        ];
        for (n, casts) in [(3, &strong), (4, &moderate)] {
            for seed in 1..20 {
                let g = geometry(n);
                let mut s = solved(n);
                g.apply_all(&mut s, &scramble(n, seed));
                let mut samples = photo_samples(&s, seed + 7);
                with_casts(n, &mut samples, casts);
                let res = classify(n, &[0, 1, 2, 3, 4, 5], &samples, &PALETTE);
                assert_eq!(res.labels, s, "{n}x{n} semilla {seed}");
            }
        }
    }

    #[test]
    fn sample_face_takes_cell_medians() {
        let (w, h, n) = (90, 90, 3);
        let mut img = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let cell = (y / 30) * 3 + x / 30;
                let i = (y * w + x) * 4;
                img[i] = (cell * 20) as u8;
                img[i + 1] = 100;
                img[i + 2] = 200;
                img[i + 3] = 255;
            }
        }
        let s = sample_face(&img, w, h, n);
        for cell in 0..9 {
            assert_eq!(s[cell * 3], (cell * 20) as f32);
        }
    }

    #[test]
    fn hungarian_finds_optimum() {
        let cost = vec![vec![4.0, 1.0, 3.0], vec![2.0, 0.0, 5.0], vec![3.0, 2.0, 2.0]];
        assert_eq!(hungarian(&cost), vec![1, 0, 2]);
    }
}
