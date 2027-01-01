//! Con lo que se dibujan los mechas del jugador: su esqueleto, y las piezas que se repiten en los cuatro diseños.

pub use crate::mates::*;
pub use crate::mecha::piezas::{Tono::*, *};
pub use crate::mecha::taller::*;
pub use crate::mecha::{Ejes, Hueso};
pub use std::f32::consts::{FRAC_PI_2, PI};

/// Las articulaciones de la derecha, con todo estirado: +x a su derecha y +z hacia delante.
#[derive(Clone, Copy)]
pub struct Esqueleto {
    pub cadera: V3,
    pub rodilla: V3,
    pub tobillo: V3,
    pub torso: V3,
    pub hombro: V3,
    pub codo: V3,
    pub cuello: V3,
    pub canon: V3,
    pub otro: V3,
}
impl Esqueleto {
    pub fn sitio(&self, h: usize) -> (V3, f32) {
        let par = |b: usize| if h == b { 1.0 } else { -1.0 };
        match h {
            PELVIS => ([0.0, self.cadera[1], 0.0], 1.0),
            FALDON | 2 => (self.cadera, par(FALDON)),
            MUSLO | 4 => (self.cadera, par(MUSLO)),
            TIBIA | 6 => (self.rodilla, par(TIBIA)),
            PIE | 8 => (self.tobillo, par(PIE)),
            TORSO => (self.torso, 1.0),
            CANON => (self.canon, 1.0),
            TUBO => (self.otro, 1.0),
            HOMBRERA | 13 => (self.hombro, par(HOMBRERA)),
            BRAZO | 15 => (self.hombro, par(BRAZO)),
            ANTEBRAZO | 17 => (self.codo, par(ANTEBRAZO)),
            _ => (self.cuello, 1.0),
        }
    }
    /// El mismo, con cada hueso más ancho, más alto y más hondo.
    pub fn con(&self, k: fn(usize) -> V3) -> Self {
        let de = |h: usize, a: V3, b: V3, n: V3| {
            let k = k(h);
            suma(n, [0, 1, 2].map(|i| (b[i] - a[i]) * k[i]))
        };
        let pel = [0.0, self.cadera[1], 0.0];
        let (cadera, torso) = (
            de(PELVIS, pel, self.cadera, pel),
            de(PELVIS, pel, self.torso, pel),
        );
        let rodilla = de(MUSLO, self.cadera, self.rodilla, cadera);
        let tobillo = de(TIBIA, self.rodilla, self.tobillo, rodilla);
        let t = |p: V3| de(TORSO, self.torso, p, torso);
        let junta = |[x, y, z]: V3| [0.91 * x, y, z];
        let baja = |p: V3| {
            if self.canon[1] > 1.6 {
                mas(junta(p), [0.0, -0.062, -0.05])
            } else {
                p
            }
        };
        let hombro = junta(t(self.hombro));
        Self {
            cadera,
            torso,
            rodilla,
            tobillo,
            hombro,
            codo: de(BRAZO, self.hombro, self.codo, hombro),
            cuello: mas(t(self.cuello), [0.0, -0.022, 0.012]),
            canon: baja(t(self.canon)),
            otro: baja(t(self.otro)),
        }
    }
    /// Lleva un punto dibujado sobre este esqueleto a donde le toca en el ensanchado.
    pub fn lleva(&self, a: &Self, k: fn(usize) -> V3, h: usize, p: V3) -> V3 {
        let pos = |e: &Self| {
            let [x, y, z] = e.sitio(h).0;
            [x.abs(), y, z]
        };
        let (d, n, k) = (pos(self), pos(a), k(h));
        suma(n, [0, 1, 2].map(|i| (p[i] - d[i]) * k[i]))
    }
    pub fn estirado(&self) -> [Hueso; HUESOS] {
        std::array::from_fn(|h| {
            let (p, s) = self.sitio(h);
            (Ejes::rumbo(0.0), [s * p[0], p[1] - self.cadera[1], -p[2]])
        })
    }
}
pub fn par(h: usize) -> usize {
    match h {
        2 | 4 | 6 | 8 | 13 | 15 | 17 => h - 1,
        _ => h,
    }
}
/// El esqueleto en el que están dibujados el segundo, el tercero y el cuarto.
pub const D: Esqueleto = Esqueleto {
    cadera: [0.15, 1.02, 0.0],
    rodilla: [0.16, 0.61, 0.0],
    tobillo: [0.16, 0.17, -0.01],
    torso: [0.0, 1.1, 0.0],
    hombro: [0.34, 1.46, 0.0],
    codo: [0.37, 1.19, 0.0],
    cuello: [0.0, 1.55, 0.03],
    canon: [0.33, 1.66, -0.08],
    otro: [-0.33, 1.66, -0.08],
};
pub struct J<'a> {
    pub o: Obra<'a>,
}
pub fn q(hueso: usize, placa: usize, s: f32) -> Parte {
    Parte { hueso, placa, s }
}
/// Mirando hacia delante, girado hacia fuera y echado hacia atrás.
pub fn gir(o: V3, fuera: f32, echado: f32) -> Plano {
    let p = Plano::frente(o, echado);
    let (s, c) = fuera.sin_cos();
    let g = |[x, y, z]: V3| [x * c + z * s, y, z * c - x * s];
    Plano {
        o,
        u: g(p.u),
        v: g(p.v),
        n: g(p.n),
    }
}
/// El mismo plano, girado sobre sí.
pub fn rota(p: Plano, a: f32) -> Plano {
    let (s, c) = a.sin_cos();
    Plano {
        u: suma(por(p.u, c), por(p.v, s)),
        v: suma(por(p.v, c), por(p.u, -s)),
        ..p
    }
}
pub fn esc(c: &[P2], k: f32) -> Vec<P2> {
    let n = c.len() as f32;
    let m = [0, 1].map(|i| c.iter().map(|p| p[i]).sum::<f32>() / n);
    c.iter()
        .map(|p| [m[0] + (p[0] - m[0]) * k, m[1] + (p[1] - m[1]) * k])
        .collect()
}
/// Una coraza abombada: el contorno, lo que se mete por detrás y lo que sale.
pub fn domo(p: &Plano, c: &[P2], dentro: f32, sale: f32) -> Poligonos {
    loft(&[
        p.seccion(&esc(c, 0.94), -dentro),
        p.seccion(c, 0.0),
        p.seccion(&esc(c, 0.86), 0.62 * sale),
        p.seccion(&esc(c, 0.55), sale),
    ])
}
/// Una planta de esquinas cortadas: [y, x, z, medio ancho, medio fondo, corte].
pub fn pla([y, x, z, a, b, k]: [f32; 6]) -> Vec<V3> {
    Plano::arriba([x, y, z]).seccion(&octo([a, b], [k, k]), 0.0)
}
pub fn mas(a: V3, b: V3) -> V3 {
    suma(a, b)
}
impl J<'_> {
    pub fn p(&mut self, q: Parte, t: Tono, x: Poligonos) {
        self.o.pon(q, t, x)
    }
    pub fn f(&mut self, q: Parte, t: Tono, x: Poligonos) {
        self.o.fina(q, t, x)
    }
    /// Un cuerpo que sube por varias plantas.
    pub fn lt(&mut self, q: Parte, t: Tono, s: &[[f32; 6]]) {
        self.o
            .pon(q, t, loft(&s.iter().map(|s| pla(*s)).collect::<Vec<_>>()))
    }
    pub fn ch(&mut self, q: Parte, t: Tono, p: Plano, c: &[P2], f: P2, k: f32) {
        self.o.pon(q, t, chapa(&p, c, f, k))
    }
    pub fn dm(&mut self, q: Parte, t: Tono, p: Plano, c: &[P2], a: f32, b: f32) {
        self.o.pon(q, t, domo(&p, c, a, b))
    }
    /// Un detalle plano pegado a una plancha.
    pub fn de(&mut self, q: Parte, t: Tono, p: Plano, c: &[P2], f: P2) {
        self.o.fina(q, t, prisma(&p, c, f))
    }
    /// Un contorno hueco.
    pub fn marco(&mut self, q: Parte, t: Tono, p: Plano, c: &[P2], k: f32, f: P2) {
        let d = esc(c, k);
        let n = c.len();
        for i in 0..n {
            let j = (i + 1) % n;
            self.o.fina(q, t, prisma(&p, &[c[i], c[j], d[j], d[i]], f))
        }
    }
    pub fn cab(&mut self, q: Parte, t: Tono, v: &[V3], r: f32) {
        for w in v.windows(2) {
            self.o.fina(q, t, cil(w[0], w[1], r, 6))
        }
    }
    /// Un cable que cuelga entre dos puntos, con su panza.
    #[allow(clippy::too_many_arguments)]
    pub fn cuelga(&mut self, q: Parte, t: Tono, a: V3, b: V3, panza: V3, r: f32, n: usize) {
        let v: Vec<V3> = (0..=n)
            .map(|i| {
                let k = i as f32 / n as f32;
                suma(
                    suma(por(a, 1.0 - k), por(b, k)),
                    por(panza, 4.0 * k * (1.0 - k)),
                )
            })
            .collect();
        self.cab(q, t, &v, r)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn cadena(&mut self, q: Parte, t: Tono, a: V3, b: V3, panza: V3, r: f32, n: usize) {
        let en = |k: f32| {
            suma(
                suma(por(a, 1.0 - k), por(b, k)),
                por(panza, 4.0 * k * (1.0 - k)),
            )
        };
        for i in 0..n {
            let (c, d) = (
                en((i as f32 + 0.05) / n as f32),
                en((i as f32 + 0.95) / n as f32),
            );
            let p = Plano::hacia(c, resta(d, c));
            let l = largo(resta(d, c));
            let m = if i % 2 == 0 {
                [1.9 * r, 0.7 * r]
            } else {
                [0.7 * r, 1.9 * r]
            };
            self.o
                .fina(q, t, prisma(&p, &octo(m, [0.3 * r, 0.3 * r]), [0.0, l]))
        }
    }
    /// Una articulación redonda que se ve de lado: el tambor, su aro y el centro.
    pub fn eje(&mut self, q: Parte, a: V3, b: V3, r: f32, aro: Tono, centro: Tono) {
        let d = unitario(resta(b, a));
        self.o.pon(q, Oscuro, disco(a, b, r, 14));
        self.o.fina(
            q,
            aro,
            torno(
                mas(b, por(d, -0.004)),
                d,
                &[[0.0, 0.72 * r], [0.009, 0.68 * r]],
                14,
            ),
        );
        self.o.fina(
            q,
            Canon,
            torno(b, d, &[[0.0, 0.5 * r], [0.008, 0.48 * r]], 12),
        );
        self.o.fina(
            q,
            centro,
            torno(b, d, &[[0.0, 0.26 * r], [0.012, 0.22 * r]], 10),
        );
    }
    /// Un repulsor: un disco plano y encendido, metido en su aro. Nada de toberas.
    pub fn repulsor(&mut self, q: Parte, o: V3, d: V3, r: f32) {
        let d = unitario(d);
        self.o.pon(
            q,
            Oscuro,
            torno(
                o,
                d,
                &[
                    [-0.04, 0.8 * r],
                    [-0.02, 1.15 * r],
                    [0.012, 1.15 * r],
                    [0.02, 1.02 * r],
                ],
                18,
            ),
        );
        self.o.fina(
            q,
            Oro,
            torno(o, d, &[[0.018, 1.0 * r], [0.03, 0.92 * r]], 18),
        );
        self.o.fina(
            q,
            Canon,
            torno(o, d, &[[0.028, 0.86 * r], [0.032, 0.84 * r]], 18),
        );
        self.o.fina(
            q,
            Luz,
            torno(o, d, &[[0.03, 0.62 * r], [0.036, 0.58 * r]], 18),
        );
        let p = Plano::hacia(o, d);
        for i in 0..9 {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 9.0).sin_cos();
            let e = |k: f32| p.en([k * r * c, k * r * s], 0.034);
            self.o.fina(q, Luz, cil(e(0.68), e(0.82), 0.045 * r, 4))
        }
    }
    /// Una mano que cuelga: la palma, cuatro dedos de tres falanges y el pulgar. `cierra`, de 0 a 1; `k`, el tamaño; +x es hacia fuera.
    #[allow(clippy::too_many_arguments)]
    pub fn mano(
        &mut self,
        q: Parte,
        o: V3,
        k: f32,
        cierra: f32,
        dorso: Tono,
        dedos: Tono,
        punta: f32,
    ) {
        let en = |a: f32, b: f32, c: f32| mas(o, [k * a, k * b, k * c]);
        let pl = |a: f32, b: f32, c: f32| Plano {
            o: en(a, b, c),
            u: [0.0, 0.0, 1.0],
            v: [0.0, 1.0, 0.0],
            n: [1.0, 0.0, 0.0],
        };
        self.o.pon(
            q,
            Oscuro,
            chapa(
                &pl(0.0, -0.045, 0.0),
                &[
                    [-0.045, -0.045],
                    [0.045, -0.045],
                    [0.05, 0.02],
                    [0.035, 0.05],
                    [-0.035, 0.05],
                    [-0.05, 0.02],
                ]
                .map(|[a, b]| [k * a, k * b]),
                [-0.02 * k, 0.022 * k],
                0.005,
            ),
        );
        self.o.pon(
            q,
            dorso,
            chapa(
                &pl(0.022, -0.035, 0.0),
                &[
                    [-0.042, -0.035],
                    [0.042, -0.035],
                    [0.045, 0.02],
                    [0.03, 0.04],
                    [-0.03, 0.04],
                    [-0.045, 0.02],
                ]
                .map(|[a, b]| [k * a, k * b]),
                [0.0, 0.016 * k],
                0.004,
            ),
        );
        for i in 0..4 {
            let z = -0.036 + 0.024 * i as f32;
            let l = [0.9, 1.05, 1.08, 0.95][i];
            let (mut p, mut a) = (en(0.004, -0.088, z), 0.15 + 0.5 * cierra);
            for (j, n) in [0.042, 0.034, 0.028].into_iter().enumerate() {
                let (s, c) = a.sin_cos();
                let b = mas(p, por([-s, -c, 0.0], k * n * l));
                let r = k * (0.0115 - 0.0012 * j as f32);
                if j == 2 && punta > 0.0 {
                    self.o.fina(
                        q,
                        dedos,
                        torno(
                            p,
                            resta(b, p),
                            &[
                                [0.0, r],
                                [0.3 * k * n, 1.05 * r],
                                [k * n * (1.0 + punta), 0.1 * r],
                            ],
                            6,
                        ),
                    )
                } else {
                    self.o.fina(q, dedos, disco(p, b, r, 6))
                }
                self.o.fina(q, Canon, bola(p, 1.05 * r, [0.0, 0.0, 1.0], 6));
                p = b;
                a += 0.25 + 1.25 * cierra;
            }
        }
        let (a, b) = (en(-0.01, -0.03, 0.05), en(-0.028, -0.07, 0.066));
        self.o.fina(q, dedos, disco(a, b, 0.0135 * k, 6));
        let c = mas(b, [-0.012 * k - 0.02 * k * cierra, -0.036 * k, -0.01 * k]);
        self.o.fina(
            q,
            dedos,
            if punta > 0.0 {
                torno(
                    b,
                    resta(c, b),
                    &[[0.0, 0.012 * k], [0.04 * k * (1.0 + punta), 0.002]],
                    6,
                )
            } else {
                disco(b, c, 0.0115 * k, 6)
            },
        );
    }

    /// Una rueda vista de lado, con su aro de color: desde o, hacia d.
    pub fn rueda(&mut self, q: Parte, o: V3, d: V3, r: f32, g: f32, aro: Tono) {
        self.o.pon(
            q,
            Oscuro,
            torno(
                o,
                d,
                &[[-g, 0.9 * r], [-0.8 * g, r], [0.8 * g, r], [g, 0.88 * r]],
                18,
            ),
        );
        self.o.fina(
            q,
            Canon,
            torno(o, d, &[[g - 0.002, 0.76 * r], [g + 0.006, 0.72 * r]], 18),
        );
        self.o.fina(
            q,
            aro,
            torno(o, d, &[[g + 0.003, 0.58 * r], [g + 0.009, 0.54 * r]], 16),
        );
        self.o.fina(
            q,
            Oscuro,
            torno(o, d, &[[g + 0.005, 0.44 * r], [g + 0.012, 0.42 * r]], 14),
        );
        self.o.fina(
            q,
            aro,
            torno(o, d, &[[g + 0.008, 0.16 * r], [g + 0.015, 0.14 * r]], 8),
        );
    }
    /// Un punto de luz redondo.
    pub fn luz(&mut self, q: Parte, t: Tono, p: Plano, a: P2, c: f32, r: f32) {
        let o = p.en(a, c);
        self.o.fina(
            q,
            Oscuro,
            torno(o, p.n, &[[-0.01, 1.5 * r], [0.004, 1.4 * r]], 10),
        );
        self.o
            .fina(q, t, torno(o, p.n, &[[0.0, r], [0.007, 0.8 * r]], 10))
    }
    /// La maquinaria de dentro: lo oscuro que se ve entre las planchas.
    pub fn maquina(&mut self) {
        let c = q(PELVIS, 0, 1.0);
        self.lt(
            c,
            Oscuro,
            &[
                [0.9, 0.0, 0.0, 0.05, 0.07, 0.02],
                [0.98, 0.0, 0.0, 0.1, 0.09, 0.03],
                [1.08, 0.0, 0.0, 0.09, 0.075, 0.03],
            ],
        );
        self.p(
            c,
            Oscuro,
            cil([-0.2, 1.02, 0.0], [0.2, 1.02, 0.0], 0.06, 12),
        );
        let t = q(TORSO, 0, 1.0);
        self.lt(
            t,
            Oscuro,
            &[
                [1.07, 0.0, 0.0, 0.07, 0.06, 0.02],
                [1.18, 0.0, 0.0, 0.085, 0.07, 0.025],
                [1.28, 0.0, 0.0, 0.15, 0.095, 0.03],
                [1.42, 0.0, -0.01, 0.23, 0.12, 0.04],
                [1.54, 0.0, -0.02, 0.16, 0.1, 0.03],
            ],
        );
        for s in [1.0, -1.0] {
            let i = (s < 0.0) as usize;
            let t = q(TORSO, 0, s);
            for k in 0..4 {
                let a = 0.028 * k as f32;
                self.cuelga(
                    t,
                    [Canon, Oscuro][k % 2],
                    [0.06 + a, 1.3, 0.1 - 0.9 * a],
                    [0.045 + 0.55 * a, 1.05, 0.075 - 0.7 * a],
                    [0.022, 0.0, 0.014],
                    0.0115,
                    5,
                )
            }
            self.p(
                t,
                Oscuro,
                disco([0.2, 1.46, 0.0], [0.3, 1.46, 0.0], 0.075, 14),
            );
            self.p(
                q(HOMBRERA + i, [1, 3][i], s),
                Oscuro,
                bola([0.35, 1.46, 0.0], 0.08, [1.0, 0.0, 0.0], 12),
            );
            let b = q(BRAZO + i, [1, 3][i], s);
            self.p(
                b,
                Oscuro,
                cil([0.35, 1.44, 0.0], [0.37, 1.19, 0.0], 0.045, 10),
            );
            self.eje(
                b,
                [0.325, 1.19, 0.0],
                [0.425, 1.19, 0.0],
                0.048,
                Canon,
                Canon,
            );
            for z in [0.045, -0.05] {
                self.cuelga(
                    b,
                    Canon,
                    [0.35, 1.29, z],
                    [0.365, 1.14, z],
                    [0.0, 0.0, 0.5 * z],
                    0.011,
                    5,
                )
            }
            let a = q(ANTEBRAZO + i, [1, 3][i], s);
            self.lt(
                a,
                Oscuro,
                &[
                    [0.91, 0.375, 0.0, 0.036, 0.04, 0.012],
                    [1.03, 0.375, 0.0, 0.05, 0.056, 0.016],
                    [1.17, 0.37, 0.0, 0.042, 0.046, 0.014],
                ],
            );
            let m = q(MUSLO + i, 4, s);
            self.p(
                m,
                Oscuro,
                bola([0.16, 1.02, 0.0], 0.08, [1.0, 0.0, 0.0], 12),
            );
            self.lt(
                m,
                Oscuro,
                &[
                    [0.62, 0.16, 0.0, 0.048, 0.05, 0.016],
                    [0.75, 0.16, 0.0, 0.066, 0.072, 0.02],
                    [0.92, 0.16, 0.0, 0.074, 0.085, 0.024],
                    [1.0, 0.16, 0.0, 0.06, 0.07, 0.02],
                ],
            );
            let t = q(TIBIA + i, 4, s);
            self.p(
                t,
                Oscuro,
                disco([0.09, 0.61, 0.0], [0.23, 0.61, 0.0], 0.056, 14),
            );
            self.lt(
                t,
                Oscuro,
                &[
                    [0.18, 0.16, -0.01, 0.036, 0.042, 0.012],
                    [0.3, 0.16, -0.012, 0.045, 0.055, 0.016],
                    [0.45, 0.16, -0.02, 0.06, 0.075, 0.02],
                    [0.57, 0.16, -0.01, 0.052, 0.06, 0.018],
                ],
            );
            for z in [-0.02, -0.055] {
                self.p(
                    t,
                    Canon,
                    cil([0.16, 0.42, z - 0.02], [0.16, 0.2, z], 0.014, 7),
                )
            }
            let p = q(PIE + i, 4, s);
            self.p(
                p,
                Oscuro,
                bola([0.16, 0.165, -0.01], 0.048, [1.0, 0.0, 0.0], 10),
            );
            self.lt(
                p,
                Oscuro,
                &[
                    [0.03, 0.16, -0.01, 0.055, 0.075, 0.02],
                    [0.15, 0.16, -0.012, 0.04, 0.045, 0.014],
                ],
            );
        }
    }
}
/// Un contorno visto en un espejo.
pub fn espejo(c: &[P2]) -> Vec<P2> {
    c.iter().map(|[a, b]| [-a, *b]).collect()
}
/// Mirando hacia dentro: u sigue siendo hacia delante.
pub fn dentro(o: V3) -> Plano {
    Plano {
        n: [-1.0, 0.0, 0.0],
        ..Plano::lado(o)
    }
}
pub fn atras(o: V3, fuera: f32, echado: f32) -> Plano {
    gir(o, std::f32::consts::PI - fuera, echado)
}
