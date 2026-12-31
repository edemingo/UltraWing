//! Las piezas con las que se arman los cazas, que son macizos: el Dagger, el Red Scorpion y el Aguijón.

use crate::mates::*;
use crate::mecha::piezas::unir;
use crate::solido::Forma;
use std::f32::consts::TAU;

/// Los tonos que tiene cada uno, y las placas: lo que pierde con los impactos.
pub const TONOS: usize = 8;
pub const PLACAS: usize = 12;

/// Un triángulo, sus lados que no son una arista (el i es el de enfrente de la esquina i) y, si es de algo
/// redondo, la normal de cada esquina.
pub type Triangulo = ([V3; 3], [bool; 3], Option<[V3; 3]>);

/// Un trozo: su tono y sus triángulos.
pub type Trozo = (usize, Vec<Triangulo>);

/// La placa con la que se pierde, si es un detalle, y sus trozos.
pub type Grupo = (usize, bool, Vec<Trozo>);

pub struct Pieza {
    /// La placa con la que se pierde.
    pub placa: usize,
    pub tono: usize,
    /// Un detalle que de lejos no se distingue.
    pub fina: bool,
    pub triangulos: Vec<Triangulo>,
}

pub fn caras(tono: usize, poligonos: Vec<Vec<V3>>) -> Trozo {
    let mut t = Vec::new();
    for p in poligonos {
        let n = p.len();
        for i in 1..n - 1 {
            t.push(([p[0], p[i], p[i + 1]], [false, i + 1 < n - 1, i > 1], None));
        }
    }
    (tono, t)
}

/// Un cuerpo redondo entre dos puntos: por secciones, lo que lleva andado y su radio. Con `alto`, ovalado.
pub fn redondo(
    tono: usize,
    [a, b]: [V3; 2],
    n: usize,
    secciones: &[[f32; 2]],
    alto: f32,
    tapas: [bool; 2],
) -> Trozo {
    let eje = unitario(resta(b, a));
    let u = if eje[2].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        unitario(vectorial([0.0, 0.0, 1.0], eje))
    };
    let v = vectorial(eje, u);
    let hasta = resta(b, a);
    let lejos = largo(hasta);
    let punto = |[k, r]: [f32; 2], i: usize| {
        let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
        suma(
            suma(a, por(hasta, k)),
            suma(por(u, r * c), por(v, r * alto * s)),
        )
    };
    let normal = |[k0, r0]: [f32; 2], [k1, r1]: [f32; 2], i: usize| {
        let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
        let radial = unitario(suma(por(u, c * alto), por(v, s)));
        unitario(suma(
            por(radial, (k1 - k0) * lejos),
            por(eje, (r0 - r1) * (1.0 + alto) * 0.5),
        ))
    };
    let mut t = Vec::new();
    let mut mete = |p: [V3; 3], l: [bool; 3], m: Option<[V3; 3]>, fuera: V3| {
        let cara = vectorial(resta(p[1], p[0]), resta(p[2], p[0]));
        if escalar(cara, fuera) < 0.0 {
            t.push((
                [p[0], p[2], p[1]],
                [l[0], l[2], l[1]],
                m.map(|m| [m[0], m[2], m[1]]),
            ));
        } else {
            t.push((p, l, m));
        }
    };
    for s in secciones.windows(2) {
        for i in 0..n {
            let j = i + 1;
            let (p, q, r, w) = (
                punto(s[0], i),
                punto(s[0], j),
                punto(s[1], j),
                punto(s[1], i),
            );
            let (ni, nj) = (normal(s[0], s[1], i), normal(s[0], s[1], j));
            let medio = suma(ni, nj);
            if s[0][1] > 1e-4 {
                mete([p, q, r], [true, true, false], Some([ni, nj, nj]), medio);
            }
            if s[1][1] > 1e-4 {
                mete([p, r, w], [false, true, true], Some([ni, nj, ni]), medio);
            }
        }
    }
    for (tapa, s, fuera) in [
        (tapas[0], secciones[0], por(eje, -1.0)),
        (tapas[1], secciones[secciones.len() - 1], eje),
    ] {
        if tapa {
            let c = suma(a, por(hasta, s[0]));
            for i in 0..n {
                mete(
                    [c, punto(s, i), punto(s, i + 1)],
                    [false, true, true],
                    None,
                    fuera,
                );
            }
        }
    }
    (tono, t)
}

/// A lo largo de z: su centro y, por secciones, su z y su radio.
pub fn tubo(tono: usize, [x, y]: [f32; 2], n: usize, secciones: &[[f32; 2]]) -> Trozo {
    redondo(
        tono,
        [[x, y, 0.0], [x, y, 1.0]],
        n,
        secciones,
        1.0,
        [true, true],
    )
}

pub fn barra(tono: usize, a: V3, b: V3, r: f32) -> Trozo {
    redondo(tono, [a, b], 8, &[[0.0, r], [1.0, r]], 1.0, [true, true])
}

/// Un aro plano que mira hacia delante.
pub fn aro(tono: usize, [x, y, z]: V3, [r0, r1]: [f32; 2]) -> Trozo {
    const N: usize = 18;
    let en = |i: usize, r: f32| {
        let (s, c) = (i as f32 / N as f32 * TAU).sin_cos();
        [x + r * c, y + r * s, z]
    };
    let mut t = Vec::new();
    for i in 0..N {
        let (a, b, c, d) = (en(i, r0), en(i, r1), en(i + 1, r1), en(i + 1, r0));
        for p in [[a, c, b], [a, d, c]] {
            t.push((p, [true; 3], None));
        }
    }
    (tono, t)
}

pub fn caja(tono: usize, a: V3, b: V3) -> Trozo {
    let en = |z: f32| {
        vec![
            [a[0], a[1], z],
            [b[0], a[1], z],
            [b[0], b[1], z],
            [a[0], b[1], z],
        ]
    };
    caras(tono, unir(en(a[2]), en(b[2])))
}

/// Una viga de un punto a otro, tumbada hacia x: lo que mide a lo alto y a lo largo.
pub fn viga(tono: usize, a: V3, b: V3, [alto, fondo]: [f32; 2]) -> Trozo {
    let en = |[x, y, z]: V3| {
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[u, v]| [x, y + u * alto, z + v * fondo])
            .to_vec()
    };
    caras(tono, unir(en(a), en(b)))
}

pub fn mover(p: &Trozo, f: impl Fn(V3) -> V3, g: impl Fn(V3) -> V3) -> Trozo {
    (
        p.0,
        p.1.iter()
            .map(|(t, l, n)| (t.map(&f), *l, n.map(|n| n.map(&g))))
            .collect(),
    )
}

pub fn espejo(p: &Trozo) -> Trozo {
    let e = |[x, y, z]: V3| [-x, y, z];
    (
        p.0,
        p.1.iter()
            .map(|([a, b, c], [i, j, k], n)| {
                (
                    [e(*a), e(*c), e(*b)],
                    [*i, *k, *j],
                    n.map(|[a, b, c]| [e(a), e(c), e(b)]),
                )
            })
            .collect(),
    )
}

/// Un tramo entre cortes con los mismos puntos: cada uno, lo que está hacia delante y sus puntos de la derecha, de
/// arriba abajo; los de la izquierda son iguales.
pub fn tramos(tono: usize, cortes: &[(f32, &[[f32; 2]])]) -> Vec<Trozo> {
    let entero = |(d, puntos): &(f32, &[[f32; 2]])| -> Vec<V3> {
        let derecha = puntos.iter().map(|[x, y]| [*x, *y, -d]);
        let izquierda = puntos.iter().rev().map(|[x, y]| [-x, *y, -d]);
        derecha.chain(izquierda).collect()
    };
    cortes
        .windows(2)
        .map(|p| caras(tono, unir(entero(&p[0]), entero(&p[1]))))
        .collect()
}

/// Una lámina pintada que mira hacia arriba, por sus esquinas: derecha, alto y delante.
pub fn losa(tono: usize, esquinas: &[V3]) -> Trozo {
    let v: Vec<V3> = esquinas.iter().map(|[x, y, d]| [*x, *y, -d]).collect();
    let t = (1..v.len() - 1).map(|i| {
        let mut t = [v[0], v[i], v[i + 1]];
        if vectorial(resta(t[1], t[0]), resta(t[2], t[0]))[1] < 0.0 {
            t.swap(1, 2);
        }
        (t, [true; 3], None)
    });
    (tono, t.collect())
}

/// Los colores de los tonos, cada uno con su brillo; por encima de 1,1 es una luz.
pub fn juntar_tonos(colores: [(V3, f32); TONOS]) -> [f32; 4 * TONOS] {
    let mut tonos = [0.0; 4 * TONOS];
    for (suyos, ([r, g, b], brillo)) in tonos.chunks_exact_mut(4).zip(colores) {
        suyos.copy_from_slice(&[r, g, b, brillo]);
    }
    tonos
}

/// Lo que cuenta para los impactos: el centro de cada placa y hacia dónde mira.
pub fn de_placas(placas: Vec<(V3, V3)>) -> Forma {
    let placa = |(centro, normal): (V3, V3)| {
        let normal = unitario(normal);
        let u = unitario(vectorial(normal, [0.3, 0.2, 0.93]));
        let v = vectorial(normal, u);
        let borde = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let en = |[a, b]: [f32; 2]| suma(centro, suma(por(u, 0.1 * a), por(v, 0.1 * b)));
        (vec![borde.map(en).to_vec()], normal)
    };
    Forma::de_placas(placas.into_iter().map(placa).collect())
}
