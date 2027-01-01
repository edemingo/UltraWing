//! Con lo que se hacen los mechas y los tanques bípedos: se dibujan de pie, +x a su derecha y +z hacia delante, y luego se llevan a su hueso.
use super::piezas::*;
use super::{Hueso, Talle};
use crate::mates::*;
use std::f32::consts::TAU;
pub type P2 = [f32; 2];

/// Un trozo que pasa por varias secciones con los mismos puntos.
pub fn loft(s: &[Vec<V3>]) -> Poligonos {
    let mut caras = Vec::new();
    for (i, par) in s.windows(2).enumerate() {
        let mut suyas = unir(par[0].clone(), par[1].clone());
        let (fin, ini) = (suyas.pop(), suyas.pop());
        caras.extend(suyas);
        if i == 0 {
            caras.extend(ini)
        }
        if i + 2 == s.len() {
            caras.extend(fin)
        }
    }
    caras
}

/// Un rectángulo de esquinas cortadas: medio ancho, medio alto y lo que se corta arriba y abajo.
pub fn octo([w, h]: P2, [a, b]: P2) -> Vec<P2> {
    vec![
        [-w + b, -h],
        [w - b, -h],
        [w, -h + b],
        [w, h - a],
        [w - a, h],
        [-w + a, h],
        [-w, h - a],
        [-w, -h + b],
    ]
}

/// El plano en el que se dibuja un contorno, y hacia dónde sobresale.
#[derive(Clone, Copy)]
pub struct Plano {
    pub o: V3,
    pub u: V3,
    pub v: V3,
    pub n: V3,
}
impl Plano {
    /// Mirando hacia delante, echado hacia atrás (+) tantos radianes por arriba.
    pub fn frente(o: V3, echado: f32) -> Self {
        let (s, c) = echado.sin_cos();
        Self {
            o,
            u: [1.0, 0.0, 0.0],
            v: [0.0, c, -s],
            n: [0.0, s, c],
        }
    }
    /// Mirando hacia fuera, a su derecha: u es hacia delante.
    pub fn lado(o: V3) -> Self {
        Self {
            o,
            u: [0.0, 0.0, 1.0],
            v: [0.0, 1.0, 0.0],
            n: [1.0, 0.0, 0.0],
        }
    }
    /// Igual, con lo de arriba hacia dentro (+) y girado en su plano.
    pub fn lado_torcido(o: V3, dentro: f32, gira: f32) -> Self {
        let (s, c) = dentro.sin_cos();
        let (v, n) = ([-s, c, 0.0], [c, s, 0.0]);
        let u = [0.0, 0.0, 1.0];
        let (s, c) = gira.sin_cos();
        Self {
            o,
            u: suma(por(u, c), por(v, s)),
            v: suma(por(v, c), por(u, -s)),
            n,
        }
    }
    pub fn arriba(o: V3) -> Self {
        Self {
            o,
            u: [1.0, 0.0, 0.0],
            v: [0.0, 0.0, 1.0],
            n: [0.0, 1.0, 0.0],
        }
    }
    /// A lo largo de una dirección: n va por ella.
    pub fn hacia(o: V3, d: V3) -> Self {
        let n = unitario(d);
        let u = if n[0].abs() > 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let v = unitario(vectorial(n, u));
        Self {
            o,
            u: vectorial(v, n),
            v,
            n,
        }
    }
    pub fn en(&self, [a, b]: P2, c: f32) -> V3 {
        suma(
            self.o,
            suma(suma(por(self.u, a), por(self.v, b)), por(self.n, c)),
        )
    }
    /// El mismo, corrido.
    pub fn corre(&self, p: P2, c: f32) -> Self {
        Self {
            o: self.en(p, c),
            ..*self
        }
    }
    pub fn seccion(&self, c: &[P2], n: f32) -> Vec<V3> {
        c.iter().map(|p| self.en(*p, n)).collect()
    }
}

/// El mismo contorno, con los bordes más adentro.
fn encoge(c: &[P2], b: f32) -> Vec<P2> {
    let (lo, hi) = c.iter().fold(([9.0f32; 2], [-9.0f32; 2]), |(l, h), p| {
        (
            [l[0].min(p[0]), l[1].min(p[1])],
            [h[0].max(p[0]), h[1].max(p[1])],
        )
    });
    let m = [0, 1].map(|i| (lo[i] + hi[i]) / 2.0);
    let k = [0, 1].map(|i| 1.0 - 2.0 * b / (hi[i] - lo[i]).max(1e-4));
    c.iter()
        .map(|p| [m[0] + (p[0] - m[0]) * k[0], m[1] + (p[1] - m[1]) * k[1]])
        .collect()
}

/// Una chapa con el contorno que sea, de un fondo a otro, con los cantos matados por los dos lados.
pub fn chapa(p: &Plano, c: &[P2], [a, b]: P2, bisel: f32) -> Poligonos {
    let corto = encoge(c, bisel);
    loft(&[
        p.seccion(&corto, a),
        p.seccion(c, a + bisel),
        p.seccion(c, b - bisel),
        p.seccion(&corto, b),
    ])
}
/// Sin matar.
pub fn prisma(p: &Plano, c: &[P2], [a, b]: P2) -> Poligonos {
    unir(p.seccion(c, a), p.seccion(c, b))
}

pub fn circulo(r: f32, n: usize) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let (s, c) = (TAU * (i as f32 + 0.5) / n as f32).sin_cos();
            [r * c, r * s]
        })
        .collect()
}
/// Un torneado: de un punto hacia otro, con (distancia, radio).
pub fn torno(o: V3, d: V3, perfil: &[P2], n: usize) -> Poligonos {
    let p = Plano::hacia(o, d);
    loft(
        &perfil
            .iter()
            .map(|[z, r]| p.seccion(&circulo(*r, n), *z))
            .collect::<Vec<_>>(),
    )
}
pub fn cil(a: V3, b: V3, r: f32, n: usize) -> Poligonos {
    let d = resta(b, a);
    torno(a, d, &[[0.0, r], [largo(d), r]], n)
}
/// Con los cantos matados.
pub fn disco(a: V3, b: V3, r: f32, n: usize) -> Poligonos {
    let d = resta(b, a);
    let l = largo(d);
    let k = (0.2 * r).min(0.3 * l);
    torno(a, d, &[[0.0, r - k], [k, r], [l - k, r], [l, r - k]], n)
}
pub fn bola(o: V3, r: f32, d: V3, n: usize) -> Poligonos {
    let d = unitario(d);
    let perfil: Vec<P2> = (0..=6)
        .map(|i| {
            let (s, c) = (TAU / 4.0 * (i as f32 / 3.0 - 1.0)).sin_cos();
            [r * s, (r * c).max(0.012 * r)]
        })
        .collect();
    torno(o, d, &perfil, n)
}
pub fn caja(x: P2, y: P2, z: P2) -> Poligonos {
    let m = |[a, b]: P2| ((a + b) / 2.0, (b - a) / 2.0);
    let ((x, a), (y, b), (z, c)) = (m(x), m(y), m(z));
    prisma(
        &Plano::frente([x, y, z], 0.0),
        &[[-a, -b], [a, -b], [a, b], [-a, b]],
        [-c, c],
    )
}
/// Una caja con los cantos matados.
pub fn bloque(x: P2, y: P2, z: P2, k: f32) -> Poligonos {
    let m = |[a, b]: P2| ((a + b) / 2.0, (b - a) / 2.0);
    let ((x, a), (y, b), (z, c)) = (m(x), m(y), m(z));
    chapa(
        &Plano::frente([x, y, z], 0.0),
        &octo([a, b], [k, k]),
        [-c, c],
        0.6 * k,
    )
}

/// Un hueso, la placa con la que se pierde y el lado: 1 es la derecha, y -1, lo mismo visto en un espejo.
#[derive(Clone, Copy)]
pub struct Parte {
    pub hueso: usize,
    pub placa: usize,
    pub s: f32,
}

/// Cómo cambia cada punto de lo dibujado, según su hueso.
pub type Retoque<'a> = &'a dyn Fn(usize, V3) -> V3;

pub struct Obra<'a> {
    pub piezas: Vec<Pieza>,
    retoque: Retoque<'a>,
    /// Dónde está cada hueso de pie y quieto, desde el centro de la cadera, y la altura a la que está dibujada.
    huesos: [Hueso; HUESOS],
    cadera: f32,
    tamano: f32,
}

impl<'a> Obra<'a> {
    pub fn new(talle: &Talle, retoque: Retoque<'a>) -> Self {
        let cadera = super::CENTRO / talle.tamano;
        Self::con_huesos(talle.en_reposo(), cadera, talle.tamano, retoque)
    }

    /// Con los huesos en otra postura, la que tiene el dibujo.
    pub fn con_huesos(
        huesos: [Hueso; HUESOS],
        cadera: f32,
        tamano: f32,
        retoque: Retoque<'a>,
    ) -> Self {
        Self {
            piezas: Vec::new(),
            retoque,
            huesos,
            cadera,
            tamano,
        }
    }

    fn pieza(&mut self, q: Parte, tono: Tono, trozo: Poligonos, fina: bool) {
        let hueso = if q.hueso == ESCUDO { TORSO } else { q.hueso };
        let (ejes, sitio) = &self.huesos[hueso];
        let mut triangulos = Vec::new();
        for cara in trozo {
            let mut cara: Vec<V3> = (cara.iter())
                .map(|p| {
                    let [x, y, z] = (self.retoque)(q.hueso, *p);
                    let p = por([q.s * x, y - self.cadera, -z], self.tamano);
                    por(ejes.traer(resta(p, *sitio)), 1.0 / self.tamano)
                })
                .collect();
            // Como en un espejo: al darle la vuelta, mira hacia el otro lado.
            if q.s > 0.0 {
                cara.reverse();
            }
            triangulos.extend(triangular(&cara));
        }
        alisar(&mut triangulos);
        self.piezas.push(Pieza {
            hueso,
            placa: q.placa,
            tono,
            fina,
            triangulos,
        });
    }

    pub fn pon(&mut self, q: Parte, tono: Tono, trozo: Poligonos) {
        self.pieza(q, tono, trozo, false);
    }

    pub fn fina(&mut self, q: Parte, tono: Tono, trozo: Poligonos) {
        self.pieza(q, tono, trozo, true);
    }
}

/// Dos caras que se doblan menos que esto parecen una sola: no llevan arista.
const LISO: f32 = 0.9;
fn alisar(t: &mut [Triangulo]) {
    let n: Vec<V3> = t
        .iter()
        .map(|([a, b, c], _)| unitario(vectorial(resta(*b, *a), resta(*c, *a))))
        .collect();
    let lado = |t: &Triangulo, i: usize| [t.0[(i + 1) % 3], t.0[(i + 2) % 3]];
    let junto = |a: V3, b: V3| largo(resta(a, b)) < 1e-4;
    for a in 0..t.len() {
        for b in a + 1..t.len() {
            if escalar(n[a], n[b]) < LISO {
                continue;
            }
            for i in 0..3 {
                let [p, q] = lado(&t[a], i);
                for j in 0..3 {
                    let [r, s] = lado(&t[b], j);
                    if junto(p, s) && junto(q, r) {
                        (t[a].1[i], t[b].1[j]) = (true, true)
                    }
                }
            }
        }
    }
}
