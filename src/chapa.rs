//! La chapa de la nave capital: su casco como algo macizo, para volar alrededor sin atravesarlo. Son los mismos
//! triángulos que se dibujan, repartidos en una rejilla vista desde arriba.

use crate::capitales::Capital;
use crate::casco::{Casco, Plano};
use crate::mates::*;

/// Lo que mide cada celda de la rejilla, en huecos.
const CELDA: f32 = 4.0;
/// Lo que baja la cubierta por debajo del tablero.
pub const GRUESO: f32 = 0.3;
/// Lo que puede asomar por encima de ella sin cortar el paso.
const ESCALON: f32 = 0.12;
/// Se mira un poco al lado: justo en una arista no se sabría a qué lado está.
const APARTE: [f32; 2] = [0.00137, 0.00091];
/// En cuántos sitios a lo largo de la nave se busca por dónde rodearla.
const TRAMOS: usize = 7;
/// Donde no hay nada debajo.
pub const HONDO: f32 = -1e4;

pub type Triangulo = [V3; 3];

/// Un objetivo de fuera: dónde está pegado al casco y hacia dónde sobresale.
#[derive(Clone, Copy, Debug)]
pub struct Anclaje {
    pub sitio: V3,
    pub hacia: V3,
}

#[derive(Debug)]
pub struct Chapa {
    triangulos: Vec<Triangulo>,
    /// Los que pasan por cada celda, vistos desde arriba.
    celdas: Vec<Vec<u32>>,
    lados: [usize; 2],
    pub min: V3,
    pub max: V3,
    pub plano: Plano,
    /// Por dónde se la rodea, y lo que hay de cada sitio a cada otro.
    pasos: Vec<V3>,
    lejos: Vec<f32>,
}

/// El punto de un triángulo más cercano a otro.
fn mas_cerca(p: V3, [a, b, c]: Triangulo) -> V3 {
    let (ab, ac, ap) = (resta(b, a), resta(c, a), resta(p, a));
    let (d1, d2) = (escalar(ab, ap), escalar(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = resta(p, b);
    let (d3, d4) = (escalar(ab, bp), escalar(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return suma(a, por(ab, d1 / (d1 - d3)));
    }
    let cp = resta(p, c);
    let (d5, d6) = (escalar(ab, cp), escalar(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return suma(a, por(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        let parte = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return suma(b, por(resta(c, b), parte));
    }
    let total = va + vb + vc;
    suma(a, suma(por(ab, vb / total), por(ac, vc / total)))
}

/// Lo que se avanza por una línea hasta cruzar un triángulo.
fn cruza(desde: V3, rumbo: V3, [a, b, c]: Triangulo) -> Option<f32> {
    let (e, f) = (resta(b, a), resta(c, a));
    let h = vectorial(rumbo, f);
    let det = escalar(e, h);
    if det.abs() < 1e-9 {
        return None;
    }
    let s = resta(desde, a);
    let u = escalar(s, h) / det;
    let q = vectorial(s, e);
    let v = escalar(rumbo, q) / det;
    let t = escalar(f, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t >= 0.0).then_some(t)
}

/// La altura a la que una vertical cruza un triángulo, y si es una cara que mira hacia arriba.
fn altura([a, b, c]: Triangulo, [x, z]: [f32; 2]) -> Option<(f32, bool)> {
    let lado = |p: V3, q: V3| (q[0] - p[0]) * (z - p[2]) - (q[2] - p[2]) * (x - p[0]);
    let (ab, bc, ca) = (lado(a, b), lado(b, c), lado(c, a));
    let mismo = ab > 0.0 && bc > 0.0 && ca > 0.0 || ab < 0.0 && bc < 0.0 && ca < 0.0;
    let total = ab + bc + ca;
    (mismo && total.abs() > 1e-9).then(|| {
        let y = (a[1] * bc + b[1] * ca + c[1] * ab) / total;
        // La normal apunta hacia arriba si, desde arriba, gira hacia el otro lado.
        (y, total < 0.0)
    })
}

impl Chapa {
    /// Hasta dónde llega a la izquierda y a la derecha, entre dos sitios a lo largo y entre dos alturas.
    pub fn costados(&self, [desde, hasta]: [f32; 2], [abajo, arriba]: [f32; 2]) -> [f32; 2] {
        let mut lados = [0.0, self.plano.ancho];
        for t in &self.triangulos {
            let en = |f: fn(f32, f32) -> f32, i: usize| f(f(t[0][i], t[1][i]), t[2][i]);
            let a_lo_largo = en(f32::max, 2) >= desde && en(f32::min, 2) <= hasta;
            if a_lo_largo && en(f32::max, 1) >= abajo && en(f32::min, 1) <= arriba {
                lados = [en(f32::min, 0).min(lados[0]), en(f32::max, 0).max(lados[1])];
            }
        }
        lados
    }

    pub fn new(plano: Plano) -> Self {
        let mut casco = Casco::new(plano);
        casco.losa([0.0, -GRUESO, 0.0], [plano.ancho, 0.0, plano.largo]);
        let triangulos = casco.macizo;
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in triangulos.iter().flatten() {
            min = [0, 1, 2].map(|i| min[i].min(p[i]));
            max = [0, 1, 2].map(|i| max[i].max(p[i]));
        }
        let lados = [0, 2].map(|i| ((max[i] - min[i]) / CELDA) as usize + 1);
        let mut chapa = Self {
            celdas: vec![Vec::new(); lados[0] * lados[1]],
            triangulos: Vec::new(),
            lados,
            min,
            max,
            plano,
            pasos: Vec::new(),
            lejos: Vec::new(),
        };
        for (i, t) in triangulos.iter().enumerate() {
            let caben = |eje: usize| {
                let suyos = t.map(|p| p[eje]);
                [
                    suyos.into_iter().fold(f32::MAX, f32::min),
                    suyos.into_iter().fold(f32::MIN, f32::max),
                ]
            };
            let ([x0, x1], [z0, z1]) = (caben(0), caben(2));
            for celda in chapa.cerca_de([x0, z0], [x1, z1]) {
                if chapa.pasa(*t, celda) {
                    chapa.celdas[celda].push(i as u32);
                }
            }
        }
        chapa.triangulos = triangulos;
        chapa.trazar();
        chapa
    }

    /// Las celdas de un rectángulo.
    fn cerca_de(&self, min: [f32; 2], max: [f32; 2]) -> impl Iterator<Item = usize> + use<> {
        let suya = |n: f32, eje: usize| (n - [self.min[0], self.min[2]][eje]) / CELDA;
        let tramo = |eje: usize| {
            let total = self.lados[eje] as isize;
            let desde = (suya(min[eje], eje).floor() as isize).max(0);
            let hasta = (suya(max[eje], eje).floor() as isize).min(total - 1);
            desde..hasta + 1
        };
        let (cols, fils, ancho) = (tramo(0), tramo(1), self.lados[0]);
        fils.flat_map(move |f| cols.clone().map(move |c| f as usize * ancho + c as usize))
    }

    /// Si un triángulo, visto desde arriba, pasa por una celda. Puede decir que sí de más, pero no que no.
    fn pasa(&self, t: Triangulo, celda: usize) -> bool {
        let [c, f] = [celda % self.lados[0], celda / self.lados[0]].map(|n| n as f32);
        let medio = [
            self.min[0] + (c + 0.5) * CELDA,
            self.min[2] + (f + 0.5) * CELDA,
        ];
        (0..3).all(|i| {
            let (a, b, otro) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
            let [nx, nz] = [a[2] - b[2], b[0] - a[0]];
            let lado = |x: f32, z: f32| nx * (x - a[0]) + nz * (z - a[2]);
            let suyo = lado(otro[0], otro[2]);
            let llega = (nx.abs() + nz.abs()) * (CELDA / 2.0 + 0.01);
            lado(medio[0], medio[1]) * suyo.signum() >= -llega
        })
    }

    fn en(&self, celda: usize) -> impl Iterator<Item = Triangulo> {
        (self.celdas[celda].iter()).map(|i| self.triangulos[*i as usize])
    }

    /// Las caras que hay en la vertical de un punto: su altura y si miran hacia arriba.
    fn vertical(&self, [x, z]: [f32; 2]) -> impl Iterator<Item = (f32, bool)> {
        let [x, z] = [x + APARTE[0], z + APARTE[1]];
        (self.cerca_de([x, z], [x, z]))
            .flat_map(|celda| self.en(celda))
            .filter_map(move |t| altura(t, [x, z]))
    }

    /// Si un punto está dentro del casco: subiendo, salen más caras de las que entran.
    pub fn dentro(&self, [x, y, z]: V3) -> bool {
        if (0..3).any(|i| [x, y, z][i] < self.min[i] || [x, y, z][i] > self.max[i]) {
            return false;
        }
        // Se confirma un poco al lado: justo en una arista se puede contar una cara de menos.
        [[x, z], [x - 0.0031, z - 0.0043]].into_iter().all(|en| {
            let encima = self.vertical(en).filter(|(alto, _)| *alto > y);
            encima
                .map(|(_, arriba)| if arriba { 1 } else { -1 })
                .sum::<i32>()
                > 0
        })
    }

    /// Hasta dónde llega por encima de un sitio de la cubierta, si tapa el paso a quien anda por ella.
    pub fn asoma(&self, [x, z]: [f32; 2]) -> f32 {
        let caras: Vec<_> = self.vertical([x, z]).collect();
        let alto =
            (caras.iter()).fold(0.0f32, |m, (y, arriba)| if *arriba { m.max(*y) } else { m });
        // Por debajo de lo que cuelga muy alto se pasa, y un escalón no estorba.
        let tapa = |y: f32| {
            let salen = caras.iter().filter(|(alto, _)| *alto > y);
            salen
                .map(|(_, arriba)| if *arriba { 1 } else { -1 })
                .sum::<i32>()
                > 0
        };
        let estorba = (0..6).any(|i| tapa(ESCALON + 0.3 * i as f32));
        if estorba { alto } else { 0.0 }
    }

    /// La altura de lo primero que hay debajo de un punto.
    pub fn suelo(&self, [x, y, z]: V3) -> f32 {
        let debajo = (self.vertical([x, z])).filter(|(alto, arriba)| *arriba && *alto <= y);
        debajo.fold(HONDO, |m, (alto, _)| m.max(alto))
    }

    /// El punto del casco más cercano a otro, si está a menos de un radio.
    pub fn roza(&self, punto: V3, radio: f32) -> Option<V3> {
        if (0..3).any(|i| punto[i] < self.min[i] - radio || punto[i] > self.max[i] + radio) {
            return None;
        }
        let [x, y, z] = punto;
        let mut mejor = (radio * radio, None);
        for celda in self.cerca_de([x - radio, z - radio], [x + radio, z + radio]) {
            for t in self.en(celda) {
                let altos = t.map(|p| p[1]);
                if altos.iter().all(|a| *a > y + radio) || altos.iter().all(|a| *a < y - radio) {
                    continue;
                }
                let suyo = mas_cerca(punto, t);
                let hasta = resta(suyo, punto);
                let lejos = escalar(hasta, hasta);
                if lejos < mejor.0 {
                    mejor = (lejos, Some(suyo));
                }
            }
        }
        mejor.1
    }

    /// Lo primero del casco que hay por una línea, si es antes de tanto: dónde, y hacia dónde mira.
    pub fn mira(&self, desde: V3, rumbo: V3, lejos: f32) -> Option<(V3, V3)> {
        let hasta = self.alcanza(desde, rumbo, lejos)?;
        let punto = suma(desde, por(rumbo, hasta));
        let [x, _, z] = punto;
        let suyos = self
            .cerca_de([x, z], [x, z])
            .flat_map(|celda| self.en(celda));
        let suyo = suyos.min_by(|a, b| {
            let lejos = |t: &Triangulo| largo(resta(mas_cerca(punto, *t), punto));
            lejos(a).total_cmp(&lejos(b))
        })?;
        let mira = unitario(vectorial(resta(suyo[1], suyo[0]), resta(suyo[2], suyo[0])));
        Some((punto, mira))
    }

    /// Lo que se avanza por una línea, que mide 1, hasta dar con el casco, si es antes de tanto.
    pub fn alcanza(&self, desde: V3, rumbo: V3, lejos: f32) -> Option<f32> {
        // Solo el trozo que pasa por donde hay nave.
        let (mut t, mut fin) = (0.0f32, lejos);
        for i in 0..3 {
            let (p, v) = (desde[i], rumbo[i]);
            if v.abs() < 1e-9 {
                if p < self.min[i] || p > self.max[i] {
                    return None;
                }
                continue;
            }
            let (a, b) = ((self.min[i] - p) / v, (self.max[i] - p) / v);
            (t, fin) = (t.max(a.min(b)), fin.min(a.max(b)));
        }
        if t > fin {
            return None;
        }
        let eje = |cual: usize, i: usize| {
            let (p, v) = (desde[i] - self.min[i], rumbo[i]);
            let ultima = self.lados[cual] as f32 - 1.0;
            let celda = ((p + v * t) / CELDA).floor().clamp(0.0, ultima) as isize;
            let sale = (celda + (v > 0.0) as isize) as f32 * CELDA;
            if v.abs() < 1e-9 {
                (celda, 0, f32::INFINITY, f32::INFINITY)
            } else {
                (celda, v.signum() as isize, (sale - p) / v, CELDA / v.abs())
            }
        };
        let (mut c, pasa_c, mut hasta_c, cada_c) = eje(0, 0);
        let (mut f, pasa_f, mut hasta_f, cada_f) = eje(1, 2);
        loop {
            let sale = hasta_c.min(hasta_f).min(fin);
            let celda = f as usize * self.lados[0] + c as usize;
            let da = (self.en(celda))
                .filter_map(|t| cruza(desde, rumbo, t))
                .fold(f32::INFINITY, f32::min);
            if da <= sale + 1e-3 && da <= lejos {
                return Some(da);
            }
            if sale >= fin {
                return None;
            }
            if hasta_c < hasta_f {
                (c, hasta_c) = (c + pasa_c, hasta_c + cada_c);
            } else {
                (f, hasta_f) = (f + pasa_f, hasta_f + cada_f);
            }
            if c < 0 || f < 0 || c >= self.lados[0] as isize || f >= self.lados[1] as isize {
                return None;
            }
        }
    }

    /// Un sitio del dibujo de la nave, en la de verdad.
    fn anclar(&self, desde: V3, hacia: V3) -> Option<Anclaje> {
        let (desde, a) = (
            self.plano.punto(desde),
            self.plano.punto(suma(desde, hacia)),
        );
        let rumbo = unitario(resta(a, desde));
        let lejos = self.alcanza(desde, rumbo, 1e3)?;
        Some(Anclaje {
            sitio: suma(desde, por(rumbo, lejos)),
            hacia: por(rumbo, -1.0),
        })
    }

    /// Los sitios de los objetivos de fuera, por orden: los dos primeros son los de siempre.
    pub fn anclajes(&self) -> Vec<Anclaje> {
        let suyos = self.plano.capital.anclajes().iter();
        suyos.filter_map(|(d, h)| self.anclar(*d, *h)).collect()
    }

    /// Si se puede ir en línea recta de un sitio a otro.
    fn libre(&self, a: V3, b: V3) -> bool {
        let hasta = resta(b, a);
        self.alcanza(a, unitario(hasta), largo(hasta)).is_none()
    }

    /// Sitios alrededor de la nave por los que se la puede rodear, y lo que hay de cada uno a los demás.
    fn trazar(&mut self) {
        let (medio, k) = (self.plano.ancho / 2.0, self.plano.escala());
        let abajo = self.min[1] - 6.0 * k;
        let (proa, popa) = (self.min[2] - 8.0 * k, self.max[2] + 8.0 * k);
        for i in 0..TRAMOS {
            let z = proa + (popa - proa) * i as f32 / (TRAMOS - 1) as f32;
            let lado = self.plano.manga(z).max(12.0 * k) + 9.0 * k;
            for y in [abajo, -10.0 * k, 17.0 * k, self.max[1] + 6.0 * k] {
                for x in [-lado, 0.0, lado] {
                    let p = [medio + x, y, z];
                    if !self.dentro(p) && self.roza(p, 1.5).is_none() {
                        self.pasos.push(p);
                    }
                }
            }
        }
        let n = self.pasos.len();
        let mut lejos = vec![f32::INFINITY; n * n];
        for i in 0..n {
            for j in 0..=i {
                let (a, b) = (self.pasos[i], self.pasos[j]);
                if i == j || self.libre(a, b) {
                    (lejos[i * n + j], lejos[j * n + i]) = (largo(resta(a, b)), largo(resta(a, b)));
                }
            }
        }
        // De cada uno a cada otro, pasando por los que haga falta.
        for m in 0..n {
            for i in 0..n {
                for j in 0..n {
                    let por_ahi = lejos[i * n + m] + lejos[m * n + j];
                    lejos[i * n + j] = lejos[i * n + j].min(por_ahi);
                }
            }
        }
        self.lejos = lejos;
    }

    /// Por dónde ir de un sitio a otro sin atravesar la nave: el mismo destino si no hay nada en medio, y si no, el
    /// primer sitio del camino más corto que la rodea.
    pub fn rodeo(&self, desde: V3, destino: V3) -> V3 {
        if self.libre(desde, destino) {
            return destino;
        }
        let n = self.pasos.len();
        let se_ven = |p: V3| -> Vec<(usize, f32)> {
            let suyos = self.pasos.iter().enumerate();
            let suyos = suyos.filter(|(_, q)| self.libre(p, **q));
            suyos.map(|(i, q)| (i, largo(resta(p, *q)))).collect()
        };
        let llegan = se_ven(destino);
        let mut mejor = (f32::INFINITY, destino);
        for (i, a) in se_ven(desde) {
            // En el que ya está no hace nada: desde ahí se ve el siguiente.
            if a < 2.0 {
                continue;
            }
            for (j, b) in &llegan {
                let total = a + self.lejos[i * n + j] + b;
                if total < mejor.0 {
                    mejor = (total, self.pasos[i]);
                }
            }
        }
        mejor.1
    }
}

impl Capital {
    /// Desde dónde y hacia dónde se busca el casco para poner cada objetivo de fuera, con las medidas del dibujo.
    pub fn anclajes(self) -> &'static [(V3, V3); 4] {
        const SUBE: V3 = [0.0, 1.0, 0.0];
        const BAJA: V3 = [0.0, -1.0, 0.0];
        const IZQUIERDA: V3 = [-1.0, 0.0, 0.0];
        const DERECHA: V3 = [1.0, 0.0, 0.0];
        match self {
            Self::Daga => &[
                ([0.0, -90.0, 120.0], SUBE),
                ([140.0, -13.0, 215.0], IZQUIERDA),
                ([-140.0, -13.0, 70.0], DERECHA),
                ([0.0, -90.0, 225.0], SUBE),
            ],
            Self::Martillo => &[
                ([0.0, -90.0, 250.0], SUBE),
                ([-90.0, -12.0, 121.0], DERECHA),
                ([90.0, -12.0, 121.0], IZQUIERDA),
                ([0.0, -90.0, -18.0], SUBE),
            ],
            Self::Tridente => &[
                ([66.0, -90.0, 150.0], SUBE),
                ([-120.0, -14.0, 60.0], DERECHA),
                ([0.0, -90.0, 200.0], SUBE),
                ([120.0, -14.0, 230.0], IZQUIERDA),
            ],
            Self::Manta => &[
                ([0.0, -90.0, 150.0], SUBE),
                ([90.0, 60.0, 175.0], BAJA),
                ([-90.0, 60.0, 175.0], BAJA),
                ([0.0, -90.0, 20.0], SUBE),
            ],
            Self::Lanza => &[
                ([0.0, 60.0, -78.0], BAJA),
                ([0.0, -90.0, 200.0], SUBE),
                ([0.0, -90.0, 60.0], SUBE),
                ([90.0, -14.0, 268.0], IZQUIERDA),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;

    fn chapas() -> impl Iterator<Item = Chapa> {
        CAPITALES.into_iter().flat_map(|capital| {
            [[60.0, 240.0], [20.0, 80.0]]
                .map(|[ancho, largo]| Chapa::new(Plano::pelado(capital, [ancho, largo])))
        })
    }

    fn al_azar(chapa: &Chapa, azar: &mut Azar) -> V3 {
        [0, 1, 2].map(|i| {
            let (a, b) = (chapa.min[i] - 5.0, chapa.max[i] + 5.0);
            a + (b - a) * azar.parte()
        })
    }

    #[test]
    fn el_casco_esta_cerrado() {
        let mut azar = Azar::new();
        for chapa in chapas() {
            // Subiendo desde cualquier sitio, nunca se sale de más cosas de las que se entra.
            let cuadra = |en: [f32; 2]| {
                let mut caras: Vec<_> = chapa.vertical(en).collect();
                caras.sort_by(|a, b| b.0.total_cmp(&a.0));
                let mut dentro = 0;
                caras.iter().enumerate().all(|(i, (y, arriba))| {
                    dentro += if *arriba { 1 } else { -1 };
                    // La punta de la Manta se dobla un poco sobre sí misma.
                    let grueso = caras.get(i + 1).map_or(f32::MAX, |(otro, _)| y - otro);
                    dentro >= 0 || grueso < 1.0
                }) && dentro == 0
            };
            for _ in 0..4000 {
                let [x, _, z] = al_azar(&chapa, &mut azar);
                // Justo en una arista puede faltar una cara: un agujero también se vería al lado.
                assert!(
                    cuadra([x, z]) || cuadra([x - 0.0031, z - 0.0043]),
                    "{:?} {x} {z}",
                    chapa.plano
                );
            }
        }
    }

    #[test]
    fn bajo_la_cubierta_hay_nave_y_mas_abajo_no() {
        for chapa in chapas() {
            let Plano { ancho, largo, .. } = chapa.plano;
            for [a, b] in [[0.5, 0.5], [0.1, 0.2], [0.9, 0.8], [0.01, 0.99]] {
                let en = |y: f32| [a * ancho, y, b * largo];
                let caras: Vec<_> = chapa.vertical([en(0.0)[0], en(0.0)[2]]).collect();
                assert!(
                    chapa.dentro(en(-0.1)),
                    "{:?} {a} {b} {caras:?}",
                    chapa.plano
                );
                assert!(
                    chapa.dentro(en(-1.5)),
                    "{:?} {a} {b} {caras:?}",
                    chapa.plano
                );
                assert!(!chapa.dentro(en(0.1)) && !chapa.dentro(en(chapa.min[1] + 0.01 - 1.0)));
                assert!(chapa.suelo(en(5.0)).abs() < 1e-3);
                assert_eq!(chapa.suelo(en(chapa.min[1] - 1.0)), HONDO);
            }
        }
    }

    #[test]
    fn una_linea_da_con_lo_mismo_que_yendo_pasito_a_pasito() {
        const PASITO: f32 = 0.05;
        let mut azar = Azar::new();
        for chapa in chapas() {
            let (mut dan, mut mal) = (0, 0);
            for _ in 0..150 {
                let desde = al_azar(&chapa, &mut azar);
                if chapa.dentro(desde) || chapa.roza(desde, 0.1).is_some() {
                    continue;
                }
                let rumbo = unitario(resta(al_azar(&chapa, &mut azar), desde));
                let punto = |d: f32| suma(desde, por(rumbo, d));
                let despacio = (0..1600)
                    .map(|i| i as f32 * PASITO)
                    .find(|d| chapa.dentro(punto(*d)));
                let da = chapa.alcanza(desde, rumbo, 80.0);
                dan += da.is_some() as usize;
                match (despacio, da) {
                    (Some(a), Some(b)) => {
                        // De refilón uno puede entrar un poco antes, y detrás de las palas de una turbina hay un hueco.
                        let en = punto(a);
                        let raspa = chapa.roza(en, 0.1).is_some();
                        let turbinas = chapa.plano.turbinas();
                        let turbina = |(c, r): &(V3, f32)| largo(resta(en, *c)) < 1.4 * r;
                        assert!(
                            b <= a + 0.02 || raspa || turbinas.iter().any(turbina),
                            "{:?} {a} {b} {en:?}",
                            chapa.plano
                        );
                    }
                    (Some(_), None) => mal += 1,
                    // Puede haber pasado de esquina, entre dos pasitos.
                    (None, Some(d)) => assert!(chapa.roza(punto(d), 0.01).is_some()),
                    (None, None) => {}
                }
            }
            assert!(dan > 10 && mal == 0, "{:?} {dan} {mal}", chapa.plano);
        }
    }

    #[test]
    fn roza_lo_mas_cercano() {
        let mut azar = Azar::new();
        for chapa in chapas() {
            for _ in 0..400 {
                let p = al_azar(&chapa, &mut azar);
                let todos = chapa
                    .triangulos
                    .iter()
                    .map(|t| largo(resta(mas_cerca(p, *t), p)));
                let cerca = todos.fold(f32::MAX, f32::min);
                match chapa.roza(p, 3.0) {
                    Some(q) => assert!((largo(resta(q, p)) - cerca).abs() < 1e-3),
                    None => assert!(cerca > 2.999, "{p:?} {cerca}"),
                }
            }
        }
    }

    #[test]
    fn los_objetivos_de_fuera_estan_despejados_y_separados() {
        for chapa in chapas() {
            let suyos = chapa.anclajes();
            let k = chapa.plano.escala();
            assert_eq!(suyos.len(), 4, "{:?}", chapa.plano);
            for (i, a) in suyos.iter().enumerate() {
                assert!(chapa.roza(a.sitio, 0.1).is_some());
                for lejos in [1.5, 4.0, 8.0, 20.0] {
                    let en = suma(a.sitio, por(a.hacia, lejos));
                    assert!(!chapa.dentro(en), "{:?} {i} {lejos}", chapa.plano);
                }
                for b in &suyos[i + 1..] {
                    assert!(largo(resta(a.sitio, b.sitio)) > 40.0 * k);
                }
            }
        }
    }

    #[test]
    fn rodea_la_nave_sin_atravesarla() {
        let mut azar = Azar::new();
        for chapa in chapas() {
            let (mut llegan, mut veces) = (0, 0);
            while veces < 60 {
                let (mut en, fin) = (al_azar(&chapa, &mut azar), al_azar(&chapa, &mut azar));
                if [en, fin]
                    .iter()
                    .any(|p| chapa.dentro(*p) || chapa.roza(*p, 1.0).is_some())
                {
                    continue;
                }
                veces += 1;
                for _ in 0..6 {
                    en = chapa.rodeo(en, fin);
                    if en == fin {
                        llegan += 1;
                        break;
                    }
                }
            }
            assert!(llegan >= 57, "{:?} {llegan}", chapa.plano);
        }
    }
}
