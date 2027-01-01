//! Propuestas de torres: 0-2 de cañones (torre_001_v2), 3-5 de cohetes (torre_002_v2). Miran hacia +z; el eje está en el origen.
use crate::caza::piezas::{TONOS, Trozo, Triangulo, caras, juntar_tonos, redondo};
use crate::mates::*;
use crate::mecha::piezas::unir;
use std::f32::consts::{PI, TAU};

pub const BLANCO: usize = 0; pub const AZUL: usize = 1; pub const GRIS: usize = 2; pub const DIENTE: usize = 3;
pub const ACERO: usize = 4; pub const LUZ: usize = 5; pub const NEGRO: usize = 6; pub const NARANJA: usize = 7;
pub fn tonos() -> [f32; 4 * TONOS] {
    juntar_tonos([([0.95, 0.96, 0.97], 1.0), ([0.72, 0.78, 0.84], 1.0), ([0.55, 0.6, 0.66], 1.0), ([0.2, 0.2, 0.21], 1.0),
        ([0.4, 0.43, 0.48], 1.0), ([1.0, 0.35, 0.2], 1.4), ([0.07, 0.075, 0.085], 1.0), ([0.9, 0.4, 0.1], 1.0)])
}
#[derive(Default)]
pub struct T { pub p: Vec<(usize, bool, Trozo)>, pub h: usize }
impl T {
    fn pon(&mut self, t: Trozo) { self.p.push((self.h, false, t)) }
    fn fino(&mut self, t: Trozo) { self.p.push((self.h, true, t)) }
    fn corre(&mut self, desde: usize, f: impl Fn(V3) -> V3) { for (_, _, (_, t)) in &mut self.p[desde..] { for x in t { x.0 = x.0.map(&f); } } }
}
type P2 = [f32; 2];
/// Une aros de puntos, uno tras otro. Las aristas salen donde dobla; en las costuras, una raya por arriba.
fn loft(tono: usize, aros: &[Vec<V3>], tapas: bool, cerrado: bool, costuras: &[usize]) -> Trozo {
    let (m, n) = (aros.len(), aros[0].len());
    let q = if cerrado { m } else { m - 1 };
    let en = |i: usize, j: usize| aros[i % m][j % n];
    let normal = |i: usize, j: usize| {
        let d1 = resta(en(i + 1, j + 1), en(i, j)); let d2 = resta(en(i + 1, j), en(i, j + 1));
        let v = vectorial(d1, d2); let l = largo(v); if l < 1e-9 { [0.0; 3] } else { por(v, 1.0 / l) }
    };
    let ns: Vec<Vec<V3>> = (0..q).map(|i| (0..n).map(|j| normal(i, j)).collect()).collect();
    let liso = |a: V3, b: V3| escalar(a, b) > 0.8;
    let mut t: Vec<Triangulo> = vec![];
    for i in 0..q { for j in 0..n {
        let yo = ns[i][j]; if yo == [0.0; 3] { continue }
        let (ja, jb) = ((j + n - 1) % n, (j + 1) % n);
        let ia = if i > 0 { Some(i - 1) } else if cerrado { Some(q - 1) } else { None };
        let ib = if i + 1 < q { Some(i + 1) } else if cerrado { Some(0) } else { None };
        let vec = |i2: Option<usize>, j2: usize| i2.map(|i2| ns[i2][j2]).filter(|v| liso(*v, yo));
        let esquina = |i2: Option<usize>, j2: usize| {
            let mut s = yo; for v in [vec(Some(i), j2), vec(i2, j), vec(i2, j2)].into_iter().flatten() { s = suma(s, v) } unitario(s)
        };
        let raya = |r: usize| costuras.contains(&r) && yo[1] > 0.3;
        let [c0, c1, c2, c3] = [en(i, j), en(i, j + 1), en(i + 1, j + 1), en(i + 1, j)];
        let [n0, n1, n2, n3] = [esquina(ia, ja), esquina(ia, jb), esquina(ib, jb), esquina(ib, ja)];
        let l01 = vec(ia, j).is_some() && !raya(i); let l12 = vec(Some(i), jb).is_some();
        let l23 = vec(ib, j).is_some() && !raya(i + 1); let l30 = vec(Some(i), ja).is_some();
        if largo(vectorial(resta(c1, c0), resta(c2, c0))) > 1e-9 { t.push(([c0, c1, c2], [l12, true, l01], Some([n0, n1, n2]))) }
        if largo(vectorial(resta(c2, c0), resta(c3, c0))) > 1e-9 { t.push(([c0, c2, c3], [l23, l30, true], Some([n0, n2, n3]))) }
    } }
    if tapas && !cerrado { for (i, da) in [(0, true), (m - 1, false)] {
        let c = por(aros[i].iter().fold([0.0; 3], |a, b| suma(a, *b)), 1.0 / n as f32);
        for j in 0..n { let (a, b) = (en(i, j), en(i, j + 1)); if largo(resta(a, b)) < 1e-6 { continue }
            t.push(if da { ([c, b, a], [false, true, true], None) } else { ([c, a, b], [false, true, true], None) }) }
    } }
    let vol: f32 = t.iter().map(|(t, ..)| escalar(t[0], vectorial(t[1], t[2]))).sum();
    if vol < 0.0 { for x in &mut t { x.0.swap(1, 2); x.1.swap(1, 2); if let Some(n) = &mut x.2 { n.swap(1, 2); } } }
    for x in &mut t { let c = vectorial(resta(x.0[1], x.0[0]), resta(x.0[2], x.0[0])); if let Some(n) = &mut x.2 { if escalar(c, n[0]) < 0.0 { *n = n.map(|n| por(n, -1.0)); } } }
    (tono, t)
}
/// De revolución alrededor de lo alto: por puntos, su radio y su altura.
fn torno(tono: usize, n: usize, p: &[P2], cerrado: bool) -> Trozo {
    let aros: Vec<Vec<V3>> = p.iter().map(|[r, y]| (0..n).map(|i| { let (s, c) = ((i as f32 + 0.5) * TAU / n as f32).sin_cos(); [r * s, *y, r * c] }).collect()).collect();
    loft(tono, &aros, true, cerrado, &[])
}
/// De revolución alrededor de z: su z y su radio.
fn bola(tono: usize, [x, y]: P2, n: usize, p: &[P2], costuras: &[usize]) -> Trozo {
    let aros: Vec<Vec<V3>> = p.iter().map(|[z, r]| (0..n).map(|i| { let (s, c) = ((i as f32 + 0.5) * TAU / n as f32).sin_cos(); [x + r * c, y + r * s, *z] }).collect()).collect();
    loft(tono, &aros, true, false, costuras)
}
fn caja(tono: usize, [x0, x1]: P2, [y0, y1]: P2, [z0, z1]: P2) -> Trozo {
    let en = |z: f32| vec![[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    caras(tono, unir(en(z0), en(z1)))
}
/// Caja de esquinas cortadas a lo largo de z.
fn ocho([x0, x1]: P2, [y0, y1]: P2, c: f32, z: f32) -> Vec<V3> {
    vec![[x0 + c, y0, z], [x1 - c, y0, z], [x1, y0 + c, z], [x1, y1 - c, z], [x1 - c, y1, z], [x0 + c, y1, z], [x0, y1 - c, z], [x0, y0 + c, z]]
}
/// Una placa de esquinas cortadas, pegada a un costado: hacia x, desde dónde sobresale y cuánto.
fn placa(tono: usize, x: f32, saca: f32, [z0, z1]: P2, [y0, y1]: P2, c: f32) -> Trozo {
    let en = |x: f32, m: f32| ocho([z0 + m, z1 - m], [y0 + m, y1 - m], c, x).into_iter().map(|[z, y, x]| [x, y, z]).collect::<Vec<V3>>();
    caras(tono, unir(en(x - saca, 0.0), en(x + saca, 0.3 * saca.abs())))
}
/// Una plancha de contorno libre en (z, y), por tramos: su z, su abajo y su arriba; de un x a otro.
fn tramos(tono: usize, [x0, x1]: P2, s: &[[f32; 3]]) -> Trozo {
    let aros: Vec<Vec<V3>> = s.iter().map(|[z, a, b]| vec![[x0, *a, *z], [x1, *a, *z], [x1, *b, *z], [x0, *b, *z]]).collect();
    loft(tono, &aros, true, false, &[])
}

// ───────────── La de cañones
pub struct Canones { lado: f32, largo: f32, funda: f32 }

/// Un cañón de raíles con su funda.
fn canon(t: &mut T, lado: f32, c: &Canones) {
    let desde = t.p.len();
    let f = 1.62; // donde acaba la funda
    let l = c.largo; let fin = f + l;
    let z = |k: f32| f + l * k; // de la funda a la boca
    const A: f32 = 0.18; // medio ancho
    const H: f32 = 0.3;
    for s in [1.0f32, -1.0] {
        let g = 0.035; let w = 0.15;
        // La plancha de fuera y la de dentro, con sus dos ventanas.
        let perfil = [[z(-0.1), w * 0.9], [z(0.1), w * 0.9], [z(0.105), g], [z(0.3), g], [z(0.36), w], [z(0.56), w], [z(0.66), g], [fin, g]];
        for x in [1.0f32, -1.0] {
            let pr: Vec<[f32; 3]> = perfil.iter().map(|[z, y]| if s > 0.0 { [*z, *y, H - 0.06] } else { [*z, 0.06 - H, -y] }).collect();
            t.pon(tramos(AZUL, [x * (A - 0.045), x * A], &pr));
            // El marco de las ventanas, que dibuja el borde.
            for v in [&perfil[3..7], &perfil[0..3]] {
                let m: Vec<[f32; 3]> = v.iter().map(|[z, y]| if s > 0.0 { [*z, *y - 0.004, *y + 0.022] } else { [*z, -y - 0.022, 0.004 - y] }).collect();
                t.pon(tramos(GRIS, [x * (A - 0.06), x * (A + 0.008)], &m));
            }
            // Los recuadros junto a la boca.
            let y = if s > 0.0 { [0.085, 0.215] } else { [-0.215, -0.085] };
            t.pon(placa(AZUL, x * A, x * 0.006, [z(0.74), z(0.95)], y, 0.025));
            t.fino(placa(GRIS, x * A, x * 0.01, [z(0.755), z(0.935)], [y[0] + 0.02, y[1] - 0.02], 0.02));
        }
        // El lomo, de bordes cortados, en dos tramos: el de atrás es más ancho.
        let lomo = |z: f32, k: f32| -> Vec<V3> {
            [[-A * k, H - 0.07], [A * k, H - 0.07], [A * k, H - 0.06], [0.1, H * k + 0.005], [-0.1, H * k + 0.005], [-A * k, H - 0.06]].map(|[x, y]| [x, s * y, z]).to_vec()
        };
        t.pon(loft(AZUL, &[lomo(z(0.3), 1.0), lomo(fin, 1.0)], true, false, &[]));
        t.pon(loft(AZUL, &[lomo(z(-0.1), 1.05), lomo(z(0.3), 1.05)], true, false, &[]));
        t.pon(loft(AZUL, &[lomo(z(-0.1), 1.1), lomo(z(0.17), 1.1)], true, false, &[]));
        // La placa de encima de la boca.
        let y = s * (H + 0.005);
        let en = |y: f32| ocho([-0.085, 0.085], [z(0.72), z(0.95)], 0.02, y).into_iter().map(|[x, z, y]| [x, y, z]).collect::<Vec<V3>>();
        t.pon(caras(BLANCO, unir(en(y - s * 0.004), en(y + s * 0.008))));
        // El raíl de dentro, con los dientes inclinados, y el bloque del fondo de la boca.
        t.pon(caja(DIENTE, [-0.09, 0.09], if s > 0.0 { [0.2, 0.25] } else { [-0.25, -0.2] }, [z(-0.05), z(0.97)]));
        let cuantos = (l / 0.088) as usize;
        for k in 0..cuantos {
            let zz = z(0.0) + 0.03 + k as f32 * (l - 0.14) / cuantos as f32;
            let [a, b] = if s > 0.0 { [0.22, 0.085] } else { [-0.22, 0.012] };
            let d = |y: f32, e: f32| vec![[-0.07, y, zz + e], [0.07, y, zz + e], [0.07, y, zz + 0.05 + e], [-0.07, y, zz + 0.05 + e]];
            t.fino(caras(DIENTE, unir(d(a, 0.0), d(a + (b - a) * 0.68, 0.035))));
            let d2 = |y: f32, e: f32| vec![[-0.035, y, zz + 0.008 + e], [0.035, y, zz + 0.008 + e], [0.035, y, zz + 0.042 + e], [-0.035, y, zz + 0.042 + e]];
            t.fino(caras(ACERO, unir(d2(a + (b - a) * 0.68, 0.035), d2(b, 0.05))));
        }
        t.pon(caja(ACERO, [-0.075, 0.075], if s > 0.0 { [0.06, 0.24] } else { [-0.24, -0.06] }, [fin - 0.14, fin - 0.05]));
    }
    // La funda: alta, de canto redondo por arriba, que baja en curva por delante y en rampa por detrás.
    let m = 0.245; let hf = c.funda;
    let perfil: [[f32; 3]; 12] = [
        [f, 0.34, -0.34], [f - 0.02, 0.42, -0.36], [f - 0.08, 0.52 * hf, -0.39], [f - 0.18, 0.62 * hf, -0.43], [f - 0.32, 0.69 * hf, -0.47], [f - 0.5, 0.73 * hf, -0.5],
        [f - 0.72, 0.745 * hf, -0.5], [f - 1.3, 0.77 * hf, -0.5], [f - 1.44, 0.775 * hf, -0.5], [f - 1.5, 0.76 * hf, -0.48], [f - 1.85, 0.45 * hf, -0.42], [f - 2.0, 0.3, -0.3]];
    let corte = |[z, a, b]: [f32; 3]| -> Vec<V3> {
        let r = 0.2f32.min((a - b) * 0.45);
        let mut v = vec![[-m + 0.05, b, z], [m - 0.05, b, z], [m, b + 0.05, z]];
        v.extend((0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * PI).sin_cos(); [m * c, a - r + r * s, z] }));
        v.push([-m, b + 0.05, z]); v
    };
    t.pon(loft(BLANCO, &perfil.map(corte), true, false, &[5, 7]));
    // El recuadro de su costado, el ojal del frente y el muñón.
    t.pon(placa(BLANCO, lado * m, lado * 0.006, [f - 1.25, f - 0.35], [0.12, 0.46 * hf], 0.03));
    t.pon(caja(AZUL, [-0.2, 0.2], [-0.32, 0.325], [f - 0.05, f + 0.02]));
    t.pon(redondo(BLANCO, [[-0.27, 0.0, 0.0], [0.27, 0.0, 0.0]], 28, &[[0.0, 0.3], [0.04, 0.33], [0.96, 0.33], [1.0, 0.3]], 1.0, [true; 2]));
    t.fino(redondo(AZUL, [[-0.29, 0.0, 0.0], [0.29, 0.0, 0.0]], 20, &[[0.0, 0.16], [1.0, 0.16]], 1.0, [true; 2]));
    t.corre(desde, |[x, y, z]| [x + lado * c.lado, y, z]);
}

/// La cabina: el ojo redondo entre los dos cañones, con sus abrazaderas, el cilindro de arriba, las aletas de atrás y la viga.
fn cabina(t: &mut T) {
    let y = 0.2;
    t.pon(bola(BLANCO, [0.0, y], 40, &[[0.72, 0.001], [0.72, 0.28], [0.96, 0.3], [1.0, 0.33], [0.97, 0.36], [0.9, 0.38], [0.72, 0.43], [0.45, 0.475], [0.15, 0.49], [-0.2, 0.49], [-0.7, 0.49], [-0.95, 0.4], [-0.95, 0.001]], &[6, 8]));
    // Las lentes.
    for (x, yy, r, z) in [(-0.11, 0.1, 0.125, 0.86), (0.0, -0.06, 0.085, 1.0), (0.14, -0.04, 0.06, 0.95), (0.08, 0.13, 0.05, 0.85)] {
        t.pon(bola(BLANCO, [x, y + yy], 20, &[[0.7, r], [z - 0.05, r], [z - 0.015, r * 0.85], [z, r * 0.55]], &[]));
    }
    t.fino(bola(NEGRO, [0.0, y - 0.06], 16, &[[0.99, 0.035], [1.004, 0.035]], &[]));
    let radial = |tono: usize, [z0, z1]: P2, [r0, r1]: P2, a: f32, g: f32| -> Trozo {
        let (s, c) = g.to_radians().sin_cos();
        let en = |r: f32, a: f32, z: f32| [r * c - a * s, y + r * s + a * c, z];
        let cara = |r: f32| vec![en(r, -a, z0), en(r, a, z0), en(r, a, z1), en(r, -a, z1)];
        caras(tono, unir(cara(r0), cara(r1)))
    };
    for g in [75.0, 195.0, 315.0] {
        let (s, c) = (g as f32).to_radians().sin_cos();
        t.pon(bola(BLANCO, [0.37 * c, y + 0.37 * s], 12, &[[0.8, 0.045], [1.0, 0.045], [1.02, 0.035]], &[]));
        t.fino(bola(NEGRO, [0.37 * c, y + 0.37 * s], 8, &[[1.01, 0.018], [1.024, 0.018]], &[]));
    }
    for (z, g, a) in [([0.2, 0.34], 52.0, 0.06), ([0.2, 0.34], 30.0, 0.06), ([0.48, 0.66], 8.0, 0.07)] { t.fino(radial(AZUL, z, [0.4, 0.497], a, g)) }
    // Las abrazaderas.
    for z in [-0.06, -0.5] {
        for (r, a, tono) in [(0.545, 0.07, BLANCO), (0.575, 0.035, AZUL)] {
            let aros: Vec<Vec<V3>> = (0..=14).map(|i| { let (s, c) = (-20f32 + 220.0 * i as f32 / 14.0).to_radians().sin_cos();
                [[0.46, -a], [0.46, a], [r, a], [r, -a]].map(|[r, a]| [r * c, y + r * s, z + a]).to_vec() }).collect();
            t.pon(loft(tono, &aros, true, false, &[]));
        }
    }
    // El cilindro de arriba, con su tapa.
    t.pon(torno(BLANCO, 32, &[[0.21, y + 0.4], [0.21, y + 0.72], [0.19, y + 0.765], [0.16, y + 0.78]], false)); let d = t.p.len() - 1;
    t.fino(torno(AZUL, 28, &[[0.13, y + 0.775], [0.13, y + 0.79]], false));
    for x in [-0.08, 0.09] { t.fino(torno(ACERO, 10, &[[0.022, y + 0.78], [0.022, y + 0.815]], false)); let k = t.p.len() - 1; t.corre(k, |[a, b, c]| [a + x, b, c + 0.05]); }
    t.corre(d, |[a, b, c]| [a, b, c - 0.27]);
    for s in [1.0f32, -1.0] {
        // La plancha escalonada de cada lado del ojo, con su peine negro.
        t.pon(tramos(BLANCO, [s * 0.5, s * 0.62], &[[-0.95, -0.3, 0.52], [-0.1, -0.3, 0.6], [0.3, -0.3, 0.6], [0.42, -0.3, 0.5], [0.5, -0.3, 0.3], [0.62, -0.3, 0.2], [0.68, -0.28, 0.1]]));
        t.pon(caja(AZUL, [s * 0.5, s * 0.64], [0.6, 0.64], [-0.12, 0.28]));
        for k in 0..7 { let z = -0.1 + 0.052 * k as f32; t.fino(caja(NEGRO, [s * 0.5, s * 0.64], [0.63, 0.72], [z, z + 0.03])); }
        // La aleta alta de atrás, cóncava por delante.
        let sec = |y: f32, a: f32, b: f32, x: f32| vec![[s * (0.72 - x), y, b], [s * (0.72 + x), y, b], [s * (0.72 + x), y, a], [s * (0.72 - x), y, a]];
        t.pon(loft(BLANCO, &[sec(-0.2, 0.05, -1.5, 0.17), sec(0.35, -0.38, -1.5, 0.17), sec(0.5, -0.58, -1.5, 0.17), sec(0.68, -0.76, -1.5, 0.17), sec(0.88, -0.9, -1.5, 0.17), sec(1.08, -0.97, -1.5, 0.17), sec(1.1, -0.97, -1.5, 0.17), sec(1.26, -0.98, -1.48, 0.17), sec(1.32, -1.04, -1.44, 0.14), sec(1.34, -1.12, -1.38, 0.1)], true, false, &[]));
        // La joroba redonda, con su hueco.
        let jor = |z: f32| -> Vec<V3> { let mut v = vec![[s * 0.3 - 0.17, -0.2, z], [s * 0.3 + 0.17, -0.2, z]]; v.extend((0..=8).map(|i| { let (se, c) = (i as f32 / 8.0 * PI).sin_cos(); [s * 0.3 + 0.17 * c, 0.78 + 0.17 * se, z] })); v };
        t.pon(loft(BLANCO, &[jor(-0.72), jor(-1.32)], true, false, &[]));
        t.pon(caja(AZUL, [s * 0.3 - 0.11, s * 0.3 + 0.11], [0.5, 0.82], [-0.73, -0.705]));
        t.pon(caja(NEGRO, [s * 0.3 - 0.07, s * 0.3 + 0.07], [0.54, 0.78], [-0.72, -0.695]));
    }
    // La viga de debajo, con su cartela.
    t.pon(caja(BLANCO, [-0.075, 0.075], [-0.36, -0.1], [-0.9, 1.75]));
    t.pon(caras(BLANCO, unir(vec![[-0.05, -0.36, 0.9], [-0.05, -0.36, 1.3], [-0.05, -0.78, 0.55]], vec![[0.05, -0.36, 0.9], [0.05, -0.36, 1.3], [0.05, -0.78, 0.55]])));
    // El cuerpo que lo sujeta todo, y el tambor.
    t.pon(loft(BLANCO, &[ocho([-0.75, 0.75], [-1.5, 0.3], 0.15, -0.3).iter().map(|[a, b, _]| [*a, -0.75, *b + 0.35]).collect(), ocho([-0.6, 0.6], [-1.4, 0.2], 0.12, 0.0).iter().map(|[a, b, _]| [*a, -0.2, *b + 0.2]).collect()], true, false, &[]));
    t.pon(torno(BLANCO, 56, &[[0.5, -0.62], [0.9, -0.66], [1.1, -0.74], [1.2, -0.86], [1.22, -0.98], [1.22, -1.5], [1.3, -1.56], [1.3, -1.8]], false));
}

/// El plato de la foto: un muro redondo y, por dentro, un cuenco.
fn plato(t: &mut T, r: f32, [y0, y1]: P2, nervios: bool) {
    let h = y1 - y0; let d = r - 1.3;
    t.pon(torno(BLANCO, 72, &[[1.15, y0], [r, y0], [r + 0.04, y1 - 0.06], [r, y1], [r - 0.14 * d, y1], [r - 0.2 * d, y1 - 0.06 * h], [r - 0.3 * d, y1 - 0.3 * h], [r - 0.44 * d, y1 - 0.55 * h], [r - 0.62 * d, y1 - 0.72 * h], [r - 0.85 * d, y1 - 0.8 * h], [1.15, y1 - 0.82 * h]], true));
    // Las placas del cuenco.
    for i in 0..12 { let g = (i as f32 + 0.5) * TAU / 12.0; let desde = t.p.len();
        t.fino(caja(if i % 3 == 0 { AZUL } else { BLANCO }, [-0.16, 0.16], [y1 - 0.85 * h, y1 - 0.74 * h], [r - 0.9 * d, r - 0.72 * d]));
        if nervios { t.pon(caras(AZUL, unir(vec![[-0.13, y0, r - 0.05], [0.13, y0, r - 0.05], [0.13, y1 + 0.03, r - 0.05], [-0.13, y1 + 0.03, r - 0.05]], vec![[-0.11, y0, r + 0.14], [0.11, y0, r + 0.14], [0.11, y1 - 0.08, r + 0.1], [-0.11, y1 - 0.08, r + 0.1]]))); }
        let (s, c) = g.sin_cos(); t.corre(desde, |[x, y, z]| [x * c + z * s, y, z * c - x * s]); }
}

fn columna(t: &mut T, [y0, y1]: P2, r: f32, tramos_: usize) {
    t.pon(torno(BLANCO, 56, &[[r * 1.35, y0], [r * 1.35, y0 + 0.22], [r * 1.22, y0 + 0.34], [r, y0 + 0.5], [r, y1 - 0.45], [r * 1.2, y1 - 0.12], [r * 1.3, y1]], false));
    for i in 0..tramos_ { let g = (i as f32 + 0.5) * TAU / tramos_ as f32; let (s, c) = g.sin_cos(); let d = t.p.len();
        let (a, b) = (y0 + 0.62, y1 - 0.62);
        t.pon(caras(AZUL, unir(vec![[-0.16, a, r - 0.04], [0.16, a, r - 0.04], [0.16, b, r - 0.04], [-0.16, b, r - 0.04]], vec![[-0.13, a + 0.04, r + 0.05], [0.13, a + 0.04, r + 0.05], [0.13, b - 0.04, r + 0.05], [-0.13, b - 0.04, r + 0.05]])));
        // La ranura con los mismos dientes que los cañones.
        t.pon(caja(NEGRO, [-0.06, 0.06], [a + 0.18, b - 0.18], [r, r + 0.058]));
        let n = ((b - a - 0.36) / 0.13) as usize;
        for k in 0..n { let y = a + 0.2 + k as f32 * 0.13; t.fino(caja(ACERO, [-0.045, 0.045], [y, y + 0.07], [r, r + 0.08])); }
        t.corre(d, |[x, y, z]| [x * c + z * s, y, z * c - x * s]); }
}

// ───────────── La de cohetes
struct Lanza { medio: P2, filas: &'static [usize], alto: f32, doble: bool, z: P2 }

/// La caja de los tubos: el cuello liso de delante, las costillas de los costados y la bandeja de debajo.
fn lanzadera(t: &mut T, l: &Lanza, x0: f32, fuera: [bool; 2]) {
    let desde = t.p.len();
    let [a, b] = l.medio; let [z0, z1] = l.z; let zc = z1 - 0.3 * (z1 - z0);
    // El corte: arriba, las esquinas muy cortadas; abajo, poco.
    let sec = |z: f32, k: f32| -> Vec<V3> { let (a, b) = (a * k, b * k); let c = 0.42 * a.min(b); let d = 0.16 * a.min(b);
        vec![[-a + d, -b, z], [a - d, -b, z], [a, -b + d, z], [a, b - 1.25 * c, z], [a - c, b, z], [-a + c, b, z], [-a, b - 1.25 * c, z], [-a, -b + d, z]] };
    t.pon(loft(BLANCO, &[sec(zc, 0.97), sec(zc + 0.05, 1.0), sec(z1 - 0.03, 1.0), sec(z1, 0.975)], true, false, &[]));
    t.pon(loft(BLANCO, &[sec(z0, 0.82), sec(z0 + 0.12, 0.9), sec(zc, 0.9)], true, false, &[]));
    // La cara de los tubos, y los cohetes que asoman.
    t.pon(loft(AZUL, &[sec(z1 - 0.01, 0.93), sec(z1 + 0.012, 0.92)], true, false, &[]));
    let n = l.filas.len(); let sube = 2.0 * b * 0.86 / n as f32; let ancho = *l.filas.iter().max().unwrap() as f32; let paso = 2.0 * a * 0.92 / ancho;
    let r = 0.33 * paso.min(sube);
    for (i, cuantos) in l.filas.iter().enumerate() { let y = b * 0.86 - sube * (i as f32 + 0.5) - 0.02 * b;
        for k in 0..*cuantos { let x = (k as f32 - (*cuantos as f32 - 1.0) / 2.0) * paso;
            t.pon(bola(BLANCO, [x, y], 16, &[[z1, r * 1.16], [z1 + 0.02, r * 1.16], [z1 + 0.02, r], [z1 + 0.014, r]], &[]));
            t.pon(bola(NEGRO, [x, y], 16, &[[z1, r], [z1 + 0.0205, r]], &[]));
            t.fino(bola(BLANCO, [x, y], 10, &[[z1, 0.042], [z1 + 0.05, 0.042], [z1 + 0.075, 0.03], [z1 + 0.085, 0.01]], &[]));
            t.fino(bola(NARANJA, [x, y], 10, &[[z1 + 0.026, 0.044], [z1 + 0.036, 0.044]], &[])); } }
    for (s, si) in [(1.0f32, fuera[0]), (-1.0, fuera[1])] { if !si { continue }
        // El costado de costillas: el fondo oscuro y la rejilla encima.
        let (y0, y1) = (-0.72 * b, b - 0.66 * a.min(b)); let (c0, c1) = (z0 + 0.2, zc - 0.03); let x = s * 0.9 * a;
        t.pon(caja(DIENTE, [x - s * 0.02, x + s * 0.008], [y0, y1], [c0, c1]));
        for k in 0..6 { let z = c0 + (c1 - c0 - 0.03) * k as f32 / 5.0; t.pon(caja(AZUL, [x, x + s * 0.1 * a], [y0, y1], [z, z + 0.03])); }
        for k in 0..6 { let y = y0 + (y1 - y0 - 0.03) * k as f32 / 5.0; t.pon(caja(AZUL, [x, x + s * 0.08 * a], [y, y + 0.03], [c0, c1])); }
        // Los enganches del borde de delante, y el tubo de abajo.
        for y in [0.42 * b, -0.35 * b] { t.pon(caja(ACERO, [s * a * 0.98, s * (a + 0.05)], [y - 0.025, y + 0.025], [z1 - 0.12, z1 + 0.03])); t.fino(caja(DIENTE, [s * a * 0.98, s * (a + 0.075)], [y - 0.05, y + 0.05], [z1 - 0.07, z1 - 0.03])); }
        t.pon(bola(AZUL, [s * 0.86 * a, -b - 0.01], 12, &[[z0 + 0.25, 0.03], [z0 + 0.28, 0.055], [z1 - 0.42, 0.055], [z1 - 0.38, 0.03]], &[]));
    }
    // La bandeja, con sus ranuras.
    t.pon(loft(AZUL, &[ocho([-0.72 * a, 0.72 * a], [-b - 0.16, -b + 0.02], 0.04, z0 + 0.1), ocho([-0.72 * a, 0.72 * a], [-b - 0.16, -b + 0.02], 0.04, z1 - 0.5), ocho([-0.6 * a, 0.6 * a], [-b - 0.05, -b + 0.02], 0.02, z1 - 0.12)], true, false, &[]));
    for k in 0..4 { let x = (k as f32 - 1.5) * 0.3 * a; t.fino(caja(NEGRO, [x - 0.03 * a, x + 0.03 * a], [-b - 0.166, -b - 0.15], [z0 + 0.3, z1 - 0.62])); }
    for (x, y) in [(-0.4, 0.4), (0.4, 0.4), (-0.4, -0.35), (0.4, -0.35)] { t.fino(bola(ACERO, [x * a, y * b], 14, &[[z0 - 0.06, 0.13 * a], [z0 + 0.02, 0.16 * a]], &[])); }
    t.corre(desde, |[x, y, z]| [x + x0, y, z]);
}

/// Una placa atornillada del costado de un pilar, con su asa.
fn tapa(t: &mut T, x: f32, s: f32, z: P2, y: P2) {
    t.pon(placa(AZUL, x, s * 0.022, z, y, 0.025));
    let (zm, ym) = ((z[0] + z[1]) / 2.0, (y[0] + y[1]) / 2.0);
    t.fino(caja(DIENTE, [x, x + s * 0.045], [ym - 0.06, ym + 0.06], [zm - 0.02, zm + 0.02]));
    for zz in [z[0] + 0.03, zm, z[1] - 0.03] { for yy in [y[0] + 0.03, y[1] - 0.03] { t.fino(caja(ACERO, [x, x + s * 0.032], [yy - 0.009, yy + 0.009], [zz - 0.009, zz + 0.009])); } }
}

/// Los dos pilares, entre los que sube y baja la caja, y la mesa que gira.
fn pilares(t: &mut T, x: f32, pie: f32, g: f32) {
    for s in [1.0f32, -1.0] {
        let sec = |y: f32, z0: f32, z1: f32, e: f32, c: f32| -> Vec<V3> { let (a, b) = (x + g / 2.0 - e / 2.0, x + g / 2.0 + e / 2.0);
            vec![[s * a, y, z0], [s * (b - c), y, z0], [s * b, y, z0 + c], [s * b, y, z1 - c], [s * (b - c), y, z1], [s * a, y, z1]] };
        let h = -pie;
        t.pon(loft(BLANCO, &[sec(pie, -0.5, 0.5, g, 0.1), sec(pie + 0.3 * h, -0.62, 0.6, g, 0.13), sec(-0.05 * h, -0.56, 0.5, g, 0.13), sec(0.28, -0.42, 0.36, g, 0.12), sec(0.38, -0.34, 0.3, g * 0.9, 0.1)], true, false, &[]));
        // La falda, más ancha.
        t.pon(loft(GRIS, &[sec(pie, -0.56, 0.68, g + 0.05, 0.14), sec(pie + 0.3 * h, -0.67, 0.58, g + 0.06, 0.16)], true, false, &[]));
        let f = x + g;
        tapa(t, s * f, s, [-0.26, 0.2], [-0.16, 0.22]);
        if h > 1.2 { tapa(t, s * f, s, [-0.16, 0.12], [-0.2 - 0.3 * h, -0.26]); tapa(t, s * f, s, [-0.16, 0.12], [pie + 0.38 * h, pie + 0.52 * h]); }
        tapa(t, s * (f + 0.03), s, [-0.16, 0.14], [pie + 0.05 * h, pie + 0.25 * h]);
        // Las orejas de delante, y el muñón por dentro.
        for y in [pie + 0.12 * h, pie + 0.45 * h] { t.pon(redondo(AZUL, [[s * (x + 0.1), y, 0.66], [s * (x + 0.24), y, 0.66]], 14, &[[0.0, 0.07], [1.0, 0.07]], 1.0, [true; 2])); t.pon(caja(AZUL, [s * (x + 0.12), s * (x + 0.22)], [y - 0.06, y + 0.06], [0.45, 0.66]));
            t.fino(redondo(NEGRO, [[s * (x + 0.09), y, 0.66], [s * (x + 0.25), y, 0.66]], 10, &[[0.0, 0.03], [1.0, 0.03]], 1.0, [true; 2])); }
        t.pon(redondo(ACERO, [[s * (x - 0.1), 0.0, 0.0], [s * (x + 0.03), 0.0, 0.0]], 20, &[[0.0, 0.16], [1.0, 0.2]], 1.0, [true; 2]));
    }
    let r = x + g + 0.22;
    t.pon(torno(BLANCO, 56, &[[r + 0.1, pie - 0.2], [r + 0.1, pie - 0.1], [r, pie - 0.08], [r, pie], [r - 0.04, pie + 0.02]], false));
}

/// La plataforma de ocho lados, con las bridas oscuras de las esquinas.
fn plataforma(t: &mut T, r: f32, [y0, y1]: P2) {
    t.pon(torno(BLANCO, 8, &[[r + 0.1, y0], [r + 0.1, y0 + 0.5 * (y1 - y0)], [r, y1]], false));
    for i in 0..4 { let g = PI / 4.0 + i as f32 * PI / 2.0; let (s, c) = g.sin_cos(); let d = t.p.len(); let z = 0.93 * r;
        t.pon(caja(AZUL, [-0.42, 0.42], [y0, y1 + 0.06], [z - 0.2, z + 0.16]));
        for k in 0..9 { let x = -0.36 + 0.09 * k as f32; t.pon(redondo(DIENTE, [[x - 0.028, y1 - 0.06, z + 0.12], [x + 0.028, y1 - 0.06, z + 0.12]], 14, &[[0.0, 0.15], [1.0, 0.15]], 1.0, [true; 2])); }
        t.pon(caja(ACERO, [-0.5, 0.5], [y1 + 0.02, y1 + 0.1], [z - 0.14, z - 0.02]));
        for x in [-0.3, 0.0, 0.3] { t.fino(caja(DIENTE, [x - 0.05, x + 0.05], [y1 + 0.05, y1 + 0.15], [z - 0.12, z + 0.06])); }
        t.corre(d, |[x, y, z]| [x * c + z * s, y, z * c - x * s]); }
    for i in 0..4 { let g = i as f32 * PI / 2.0; let (s, c) = g.sin_cos(); let d = t.p.len();
        for x in [-0.3, -0.1, 0.1, 0.3] { t.fino(torno(ACERO, 8, &[[0.03, y1 - 0.01], [0.03, y1 + 0.02]], false)); let k = t.p.len() - 1; t.corre(k, |[a, b, e]| [a + x, b, e + 0.86 * r]); }
        t.corre(d, |[x, y, z]| [x * c + z * s, y, z * c - x * s]); }
}

/// Hueso 0, lo quieto; 1, lo que gira; 2, lo que además sube y baja.
pub fn torre(cual: usize) -> Vec<(usize, bool, Trozo)> {
    let mut t = T::default();
    if cual < 3 {
        let c = [Canones { lado: 0.98, largo: 2.55, funda: 1.0 }, Canones { lado: 0.98, largo: 2.3, funda: 1.0 }, Canones { lado: 1.0, largo: 1.55, funda: 1.22 }];
        t.h = 2; for s in [1.0, -1.0] { canon(&mut t, s, &c[cual]); }
        t.h = 1; cabina(&mut t); t.h = 0;
        match cual { 0 => plato(&mut t, 2.5, [-1.95, -1.02], false),
            1 => { plato(&mut t, 2.0, [-1.9, -1.1], false); columna(&mut t, [-4.9, -1.75], 1.1, 10); }
            _ => { plato(&mut t, 2.15, [-2.0, -1.1], true); t.pon(torno(BLANCO, 64, &[[2.1, -2.75], [2.1, -2.5], [1.9, -2.38], [1.6, -2.3], [1.6, -1.95]], false)); for i in 0..16 { let (s, c) = (i as f32 * TAU / 16.0).sin_cos(); let d = t.p.len(); t.pon(caja(AZUL, [-0.14, 0.14], [-2.34, -2.0], [1.55, 1.68])); t.fino(caja(NEGRO, [-0.09, 0.09], [-2.28, -2.06], [1.6, 1.69])); t.corre(d, |[x, y, z]| [x * c + z * s, y, z * c - x * s]); } } }
    } else {
        let l = [Lanza { medio: [0.66, 0.84], filas: &[3, 4, 3, 4, 3, 4], alto: 0.0, doble: false, z: [-1.15, 1.35] }, Lanza { medio: [0.42, 0.8], filas: &[2, 2, 2, 2, 2], alto: 0.0, doble: true, z: [-1.15, 1.35] }, Lanza { medio: [0.98, 0.6], filas: &[4, 6, 5, 6], alto: 0.0, doble: false, z: [-1.1, 1.3] }];
        let l = &l[cual - 3]; t.h = 2;
        if l.doble { for s in [1.0f32, -1.0] { lanzadera(&mut t, l, s * 0.47, [s > 0.0, s < 0.0]); }
            t.pon(caja(ACERO, [-0.06, 0.06], [-0.55, 0.45], [-0.9, 0.95])); } else { lanzadera(&mut t, l, 0.0, [true; 2]); }
        let (x, pie, g) = [(0.8, -1.75, 0.46), (1.02, -1.75, 0.46), (1.12, -1.15, 0.42)][cual - 3];
        t.h = 1; pilares(&mut t, x, pie, g); t.h = 0;
        plataforma(&mut t, [2.0, 2.15, 2.15][cual - 3], [pie - 0.5, pie - 0.18]);
        let _ = l.alto;
    }
    t.p
}
