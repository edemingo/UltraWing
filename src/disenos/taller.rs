//! Las herramientas con las que se arman las naves del jugador.

use super::PLACAS;
use crate::caza::piezas::{Pieza, Trozo, espejo};
use crate::mates::*;
use crate::solido::media;

/// Lo que lleva montado una nave: si cada trozo es un detalle, y el trozo.
#[derive(Default)]
pub struct Obra(Vec<(bool, Trozo)>);

impl Obra {
    pub fn pon(&mut self, fina: bool, trozos: impl IntoIterator<Item = Trozo>) {
        self.0.extend(trozos.into_iter().map(|t| (fina, t)));
    }

    /// Lo mismo, y su reflejo al otro lado.
    pub fn pares(&mut self, fina: bool, trozos: impl IntoIterator<Item = Trozo>) {
        for t in trozos {
            self.0.push((fina, espejo(&t)));
            self.0.push((fina, t));
        }
    }

    /// La nave acabada, repartida en placas: cada triángulo es de la que tiene más cerca.
    pub fn acabar(self) -> Vec<Pieza> {
        let centros = centros(&self.0);
        let mut piezas = Vec::new();
        for (fina, (tono, triangulos)) in self.0 {
            let mut suyos: [Vec<_>; PLACAS] = Default::default();
            for t in triangulos {
                suyos[cercana(&centros, media(&t.0))].push(t);
            }
            for (placa, triangulos) in suyos.into_iter().enumerate() {
                if !triangulos.is_empty() {
                    piezas.push(Pieza {
                        placa,
                        tono,
                        fina,
                        triangulos,
                    });
                }
            }
        }
        piezas
    }
}

fn cercana(centros: &[V3], p: V3) -> usize {
    let lejos = |i: &usize| largo(resta(centros[*i], p));
    (0..centros.len())
        .min_by(|a, b| lejos(a).total_cmp(&lejos(b)))
        .unwrap_or_default()
}

/// Los centros de las placas, bien repartidos por la nave: los de la derecha y, detrás, los mismos a la izquierda.
fn centros(trozos: &[(bool, Trozo)]) -> Vec<V3> {
    let puntos: Vec<(V3, f32)> = (trozos.iter().filter(|(fina, _)| !fina))
        .flat_map(|(_, (_, triangulos))| triangulos)
        .map(|(t, ..)| {
            let area = largo(vectorial(resta(t[1], t[0]), resta(t[2], t[0])));
            (media(t), area)
        })
        .filter(|(p, _)| p[0] > 0.0)
        .collect();
    // El primero, el del morro. Cada uno, lo más lejos que se pueda de los de antes; después se centran en lo suyo.
    let morro = (puntos.iter()).min_by(|a, b| a.0[2].total_cmp(&b.0[2]));
    let mut suyos = vec![morro.expect("tiene piezas").0];
    while suyos.len() < PLACAS / 2 {
        let lejos = |p: &V3| largo(resta(suyos[cercana(&suyos, *p)], *p));
        let nuevo = (puntos.iter()).max_by(|a, b| lejos(&a.0).total_cmp(&lejos(&b.0)));
        suyos.push(nuevo.expect("tiene piezas").0);
    }
    for _ in 0..6 {
        let mut sumas = vec![([0.0; 3], 0.0); suyos.len()];
        for (p, area) in &puntos {
            let s = &mut sumas[cercana(&suyos, *p)];
            *s = (suma(s.0, por(*p, *area)), s.1 + area);
        }
        for (centro, (s, area)) in suyos.iter_mut().zip(sumas) {
            if area > 1e-6 {
                *centro = por(s, 1.0 / area);
            }
        }
    }
    let otros: Vec<V3> = suyos.iter().map(|[x, y, z]| [-x, *y, *z]).collect();
    suyos.extend(otros);
    suyos
}

/// Un corte del cuerpo a cierta altura de z: los puntos de la derecha, de arriba abajo; los de la izquierda son
/// iguales.
pub fn medio(z: f32, puntos: &[[f32; 2]]) -> Vec<V3> {
    let derecha = puntos.iter().map(|[x, y]| [*x, *y, z]);
    let izquierda = puntos.iter().rev().map(|[x, y]| [-x, *y, z]);
    derecha.chain(izquierda).collect()
}

/// Un óvalo de `n` puntos: su centro y lo que mide de medio.
pub fn ovalo(n: usize, [x, y, z]: V3, [a, b]: [f32; 2]) -> Vec<V3> {
    (0..n)
        .map(|i| {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            [x + a * s, y + b * c, z]
        })
        .collect()
}

/// Un perfil de ala: su filo de delante, el de detrás y su medio grueso, con lo alto de `arriba`.
pub fn perfil(a: V3, b: V3, t: f32, arriba: V3) -> Vec<V3> {
    let en = |k: f32, v: f32| suma(suma(a, por(resta(b, a), k)), por(arriba, v * t));
    vec![
        en(0.0, 0.0),
        en(0.18, 0.8),
        en(0.55, 1.0),
        en(1.0, 0.15),
        en(1.0, -0.15),
        en(0.55, -1.0),
        en(0.18, -0.8),
    ]
}

/// La piel que cubre unos cortes con los mismos puntos. Las caras que forman menos de `liso` grados con su vecina no
/// tienen arista entre ellas, y se ven redondas. `tono` recibe el tramo y el lado; las tapas, el lado `TAPA`.
pub fn casco(
    cortes: &[Vec<V3>],
    tapas: [bool; 2],
    liso: f32,
    tono: impl Fn(usize, usize) -> usize,
) -> Vec<Trozo> {
    let (s, n) = (cortes.len() - 1, cortes[0].len());
    let esquinas = |i: usize, j: usize| {
        let k = (j + 1) % n;
        [
            cortes[i][j],
            cortes[i][k],
            cortes[i + 1][k],
            cortes[i + 1][j],
        ]
    };
    let cruz = |[a, b, c, d]: [V3; 4]| vectorial(resta(c, a), resta(d, b));
    // De dentro afuera, esté como esté escrito.
    let mut volumen = 0.0;
    for i in 0..s {
        let eje = media(&[cortes[i].clone(), cortes[i + 1].clone()].concat());
        for j in 0..n {
            let e = esquinas(i, j);
            volumen += escalar(cruz(e), resta(media(&e), eje));
        }
    }
    let signo = if volumen < 0.0 { -1.0 } else { 1.0 };
    let normal = |i: usize, j: usize| unitario(por(cruz(esquinas(i, j)), signo));
    let normales: Vec<Vec<V3>> = (0..s)
        .map(|i| (0..n).map(|j| normal(i, j)).collect())
        .collect();
    let tope = liso.to_radians().cos();
    let vecina = |i: isize, j: usize| {
        (0..s as isize)
            .contains(&i)
            .then(|| normales[i as usize][j])
    };
    let mut trozos: Vec<Trozo> = Vec::new();
    let mut mete = |tono: usize, p: [V3; 3], l: [bool; 3], m: Option<[V3; 3]>| {
        if largo(vectorial(resta(p[1], p[0]), resta(p[2], p[0]))) < 1e-8 {
            return;
        }
        let t = if signo < 0.0 {
            (
                [p[0], p[2], p[1]],
                [l[0], l[2], l[1]],
                m.map(|m| [m[0], m[2], m[1]]),
            )
        } else {
            (p, l, m)
        };
        match trozos.iter_mut().find(|(suyo, _)| *suyo == tono) {
            Some((_, todos)) => todos.push(t),
            None => trozos.push((tono, vec![t])),
        }
    };
    for (i, fila) in normales.iter().enumerate() {
        for (j, suya) in fila.iter().copied().enumerate() {
            let (e, suyo) = (esquinas(i, j), tono(i, j));
            let (antes, luego) = ((j + n - 1) % n, (j + 1) % n);
            let lisa = |v: Option<V3>| v.is_some_and(|v| escalar(v, suya) > tope);
            // El lado de cada esquina a la siguiente, y la cara que hay al otro lado.
            let i = i as isize;
            let lados = [
                (i - 1, j, vecina(i - 1, j)),
                (i, luego, vecina(i, luego)),
                (i + 1, j, vecina(i + 1, j)),
                (i, antes, vecina(i, antes)),
            ]
            .map(|(a, b, v)| lisa(v) && tono(a as usize, b) == suyo);
            let en = |di: isize, dj: usize| {
                let caras = [(i, j), (i + di, j), (i, dj), (i + di, dj)];
                let todas = caras.into_iter().filter_map(|(a, b)| vecina(a, b));
                let juntas = todas.filter(|v| lisa(Some(*v)));
                unitario(juntas.fold([0.0; 3], suma))
            };
            let m =
                (liso > 0.0).then(|| [en(-1, antes), en(-1, luego), en(1, luego), en(1, antes)]);
            let parte = |k: [usize; 3]| (k.map(|k| e[k]), m.map(|m| k.map(|k| m[k])));
            let (p, m0) = parte([0, 1, 2]);
            mete(suyo, p, [lados[1], true, lados[0]], m0);
            let (p, m1) = parte([0, 2, 3]);
            mete(suyo, p, [lados[2], lados[3], true], m1);
        }
    }
    for (tapa, corte, del_reves) in [(tapas[0], &cortes[0], true), (tapas[1], &cortes[s], false)] {
        if tapa {
            let c = media(corte);
            let cual = tono(if del_reves { 0 } else { s - 1 }, TAPA);
            for j in 0..n {
                let (a, b) = (corte[j], corte[(j + 1) % n]);
                let (a, b) = if del_reves { (b, a) } else { (a, b) };
                mete(cual, [c, a, b], [false, true, true], None);
            }
        }
    }
    trozos
}

/// El lado de una tapa, para darle su tono.
pub const TAPA: usize = usize::MAX;

/// Una plancha: un polígono plano y convexo, con su medio grueso.
pub fn plancha(tono: usize, borde: &[V3], medio: f32) -> Trozo {
    let u = unitario(borde.iter().enumerate().fold([0.0; 3], |n, (i, p)| {
        suma(n, vectorial(*p, borde[(i + 1) % borde.len()]))
    }));
    let lado = |k: f32| borde.iter().map(|p| suma(*p, por(u, k * medio))).collect();
    let mut trozos = casco(&[lado(-1.0), lado(1.0)], [true, true], 0.0, |_, _| tono);
    trozos.pop().expect("tiene un tono")
}

/// Un dibujo plano sobre una cara de cuatro esquinas: sus puntos van de 0 a 1 de la primera a la segunda, y de la
/// primera a la cuarta. Se ve desde donde esté `fuera`.
pub fn pintado(tono: usize, [a, b, c, d]: [V3; 4], puntos: &[[f32; 2]], fuera: V3) -> Trozo {
    let mut n = unitario(vectorial(resta(c, a), resta(d, b)));
    if escalar(n, fuera) < 0.0 {
        n = por(n, -1.0);
    }
    let mezcla = |p: V3, q: V3, k: f32| suma(p, por(resta(q, p), k));
    let v: Vec<V3> = (puntos.iter())
        .map(|[u, v]| {
            suma(
                mezcla(mezcla(a, b, *u), mezcla(d, c, *u), *v),
                por(n, 0.002),
            )
        })
        .collect();
    let t = (1..v.len() - 1).map(|i| {
        let mut t = [v[0], v[i], v[i + 1]];
        if escalar(vectorial(resta(t[1], t[0]), resta(t[2], t[0])), n) < 0.0 {
            t.swap(1, 2);
        }
        (t, [true; 3], None)
    });
    (tono, t.collect())
}

/// Un rectángulo de `pintado`.
pub const fn tira([u0, v0]: [f32; 2], [u1, v1]: [f32; 2]) -> [[f32; 2]; 4] {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

/// Un corte rectangular con las esquinas cortadas: su centro, lo que mide de medio y lo que se corta.
pub fn cajon([x, y, z]: V3, [a, b]: [f32; 2], c: f32) -> Vec<V3> {
    [
        [c - a, b],
        [a - c, b],
        [a, b - c],
        [a, c - b],
        [a - c, -b],
        [c - a, -b],
        [-a, c - b],
        [-a, b - c],
    ]
    .map(|[u, v]| [x + u, y + v, z])
    .to_vec()
}

/// Una cara de una piel, para pintar encima: el tramo y el lado.
pub fn cara(cortes: &[Vec<V3>], i: usize, j: usize) -> [V3; 4] {
    let k = (j + 1) % cortes[0].len();
    [
        cortes[i][j],
        cortes[i][k],
        cortes[i + 1][k],
        cortes[i + 1][j],
    ]
}
