//! Los cascos medidos sobre una lámina de costado: cada punto se da por dónde cae en ella.

use crate::caza::piezas::*;
use crate::mates::*;

/// Dónde está el centro en la lámina, y cuánto mide en ella una unidad.
#[derive(Clone, Copy)]
pub struct Lamina {
    pub centro: [f32; 2],
    pub unidad: f32,
}

impl Lamina {
    /// Un punto de la lámina, a una distancia del eje. El morro, que en ella está a la izquierda, mira hacia -z.
    pub fn en(&self, [a, b]: [f32; 2], x: f32) -> V3 {
        [
            x,
            (self.centro[1] - b) / self.unidad,
            (a - self.centro[0]) / self.unidad,
        ]
    }
}

/// Lo que se separa del eje y la altura en la lámina, de arriba abajo.
pub type Corte = [[f32; 2]; 5];

/// Un casco redondeado, por cortes a lo largo de la lámina.
pub struct Casco {
    lamina: Lamina,
    cortes: Vec<(f32, Corte)>,
}

impl Casco {
    pub fn new(lamina: Lamina, dados: &[(f32, Corte)]) -> Self {
        const PASOS: usize = 4;
        let n = dados.len();
        let mut cortes = Vec::new();
        for i in 0..n - 1 {
            let de = |k: isize| &dados[(i as isize + k).clamp(0, n as isize - 1) as usize];
            let (a, b, c, d) = (de(-1), de(0), de(1), de(2));
            for paso in 0..PASOS {
                let t = paso as f32 / PASOS as f32;
                // Una curva por los cuatro cortes, con la pendiente que toca aunque no estén a la misma distancia.
                let curva = |pa: f32, pb: f32, pc: f32, pd: f32| {
                    let h = c.0 - b.0;
                    let recta = (pc - pb) / h;
                    let cuesta = |p: f32, q: f32, hueco: f32| {
                        if hueco < 1e-3 { recta } else { (q - p) / hueco }
                    };
                    let (m0, m1) = (cuesta(pa, pc, c.0 - a.0) * h, cuesta(pb, pd, d.0 - b.0) * h);
                    let (t2, t3) = (t * t, t * t * t);
                    (2.0 * t3 - 3.0 * t2 + 1.0) * pb
                        + (t3 - 2.0 * t2 + t) * m0
                        + (3.0 * t2 - 2.0 * t3) * pc
                        + (t3 - t2) * m1
                };
                let corte = std::array::from_fn(|j| {
                    std::array::from_fn(|k| curva(a.1[j][k], b.1[j][k], c.1[j][k], d.1[j][k]))
                });
                cortes.push((b.0 + (c.0 - b.0) * t, corte));
            }
        }
        cortes.push(dados[n - 1]);
        Self { lamina, cortes }
    }

    fn anillo(&self, i: usize) -> Vec<V3> {
        let (a, corte) = &self.cortes[i];
        let lado = |s: f32| corte.map(|[x, b]| self.lamina.en([*a, b], x * s));
        lado(1.0)
            .into_iter()
            .chain(lado(-1.0).into_iter().rev())
            .collect()
    }

    /// Las piezas de un trozo del casco, entre dos sitios de la lámina: el tono de cada franja, de arriba abajo.
    /// `lomo` y `quilla` son los de lo de encima y lo de debajo, que van de un lado a otro.
    pub fn trozo(
        &self,
        [desde, hasta]: [f32; 2],
        lomo: usize,
        franjas: [usize; 4],
        quilla: usize,
    ) -> Vec<Trozo> {
        let anillos: Vec<_> = (0..self.cortes.len()).map(|i| self.anillo(i)).collect();
        let (n, m) = (anillos.len(), 10);
        let cara = |i: usize, j: usize| -> V3 {
            let (a, b) = (&anillos[i], &anillos[i + 1]);
            vectorial(resta(b[(j + 1) % m], a[j]), resta(a[(j + 1) % m], b[j]))
        };
        let normal = |i: usize, j: usize| {
            let mut total = [0.0; 3];
            for f in [i.wrapping_sub(1), i] {
                for c in [(j + m - 1) % m, j] {
                    if f < n - 1 {
                        total = suma(total, cara(f, c));
                    }
                }
            }
            unitario(total)
        };
        let tono = |j: usize| match j {
            0..=3 => franjas[j],
            4 => quilla,
            5..=8 => franjas[8 - j],
            _ => lomo,
        };
        let dentro: Vec<usize> = (0..n - 1)
            .filter(|i| (desde - 0.01..hasta - 0.01).contains(&self.cortes[*i].0))
            .collect();
        let mut trozos = Vec::new();
        for j in 0..m {
            let k = (j + 1) % m;
            let mut t = Vec::new();
            for &i in &dentro {
                let p = [
                    anillos[i][j],
                    anillos[i][k],
                    anillos[i + 1][k],
                    anillos[i + 1][j],
                ];
                let q = [
                    normal(i, j),
                    normal(i, k),
                    normal(i + 1, k),
                    normal(i + 1, j),
                ];
                // Solo es una arista donde cambia el tono.
                let (este, otro) = (tono((j + m - 1) % m) == tono(j), tono(k) == tono(j));
                for ([a, b, c], l) in [
                    ([0, 2, 1], [otro, true, true]),
                    ([0, 3, 2], [true, true, este]),
                ] {
                    let mut v = ([p[a], p[b], p[c]], l, Some([q[a], q[b], q[c]]));
                    let hacia = vectorial(resta(v.0[1], v.0[0]), resta(v.0[2], v.0[0]));
                    if largo(hacia) < 1e-7 {
                        continue;
                    }
                    if escalar(hacia, suma(q[a], suma(q[b], q[c]))) < 0.0 {
                        v = (
                            [p[a], p[c], p[b]],
                            [l[0], l[2], l[1]],
                            Some([q[a], q[c], q[b]]),
                        );
                    }
                    t.push(v);
                }
            }
            trozos.push((tono(j), t));
        }
        trozos
    }

    /// La tapa de uno de sus extremos.
    pub fn tapa(&self, tono: usize, delante: bool) -> Trozo {
        let p = self.anillo(if delante { 0 } else { self.cortes.len() - 1 });
        let centro = por(p.iter().fold([0.0; 3], |a, b| suma(a, *b)), 0.1);
        let t = (0..10).map(|i| {
            let (a, b) = (p[i], p[(i + 1) % 10]);
            let hacia = vectorial(resta(a, centro), resta(b, centro))[2];
            (
                if (hacia < 0.0) == delante {
                    [centro, a, b]
                } else {
                    [centro, b, a]
                },
                [false, true, true],
                None,
            )
        });
        (tono, t.collect())
    }

    /// El punto del costado derecho que cae en un sitio de la lámina.
    fn costado(&self, [a, b]: [f32; 2], alza: f32) -> V3 {
        let i =
            (self.cortes.iter().rposition(|c| c.0 <= a).unwrap_or(0)).min(self.cortes.len() - 2);
        let (p, q) = (&self.cortes[i], &self.cortes[i + 1]);
        let t = ((a - p.0) / (q.0 - p.0)).clamp(0.0, 1.0);
        let corte: Vec<[f32; 2]> = (0..5)
            .map(|j| std::array::from_fn(|k| p.1[j][k] + (q.1[j][k] - p.1[j][k]) * t))
            .collect();
        let par = corte
            .windows(2)
            .find(|w| b <= w[1][1])
            .unwrap_or(&corte[3..]);
        let u = ((b - par[0][1]) / (par[1][1] - par[0][1]).max(1e-3)).clamp(0.0, 1.0);
        self.lamina
            .en([a, b], par[0][0] + (par[1][0] - par[0][0]) * u + alza)
    }

    fn pintar(&self, tono: usize, poligonos: Vec<Vec<[f32; 2]>>, alza: f32) -> Trozo {
        let mut t = Vec::new();
        for p in poligonos {
            let v: Vec<V3> = p.iter().map(|p| self.costado(*p, alza)).collect();
            for i in 1..v.len() - 1 {
                let mut c = [v[0], v[i], v[i + 1]];
                if vectorial(resta(c[1], c[0]), resta(c[2], c[0]))[0] < 0.0 {
                    c.swap(1, 2);
                }
                t.push((c, [true; 3], None));
            }
        }
        (tono, t)
    }

    /// Una línea pintada en el costado derecho, con su grueso.
    pub fn linea(&self, tono: usize, puntos: &[[f32; 2]], grueso: f32) -> Trozo {
        let mut p = Vec::new();
        for w in puntos.windows(2) {
            let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
            let l = d[0].hypot(d[1]);
            let n = [-d[1] / l * grueso / 2.0, d[0] / l * grueso / 2.0];
            let pasos = (l / 14.0).ceil() as usize;
            let en = |i: usize, s: f32| {
                let t = i as f32 / pasos as f32;
                [w[0][0] + d[0] * t + n[0] * s, w[0][1] + d[1] * t + n[1] * s]
            };
            p.extend(
                (0..pasos).map(|i| vec![en(i, 1.0), en(i, -1.0), en(i + 1, -1.0), en(i + 1, 1.0)]),
            );
        }
        self.pintar(tono, p, 0.005)
    }

    /// Una mancha de cuatro esquinas pintada en el costado derecho.
    pub fn mancha(&self, tono: usize, [a, b, c, d]: [[f32; 2]; 4], alza: f32) -> Trozo {
        const N: usize = 4;
        let mezcla =
            |p: [f32; 2], q: [f32; 2], t: f32| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
        let en = |i: usize, j: usize| {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            mezcla(mezcla(a, b, u), mezcla(d, c, u), v)
        };
        let p = (0..N * N)
            .map(|k| {
                let (i, j) = (k / N, k % N);
                vec![en(i, j), en(i + 1, j), en(i + 1, j + 1), en(i, j + 1)]
            })
            .collect();
        self.pintar(tono, p, alza)
    }

    /// Un aro pintado, o un arco: su centro, su radio, su grueso y de qué ángulo a cuál.
    pub fn aro(
        &self,
        tono: usize,
        [a, b]: [f32; 2],
        radio: f32,
        grueso: f32,
        [desde, hasta]: [f32; 2],
    ) -> Trozo {
        let puntos: Vec<_> = (0..=14)
            .map(|i| {
                let (s, c) = (desde + (hasta - desde) * i as f32 / 14.0).sin_cos();
                [a + radio * c, b + radio * s]
            })
            .collect();
        self.linea(tono, &puntos, grueso)
    }
}

/// Una chapa con su contorno en la lámina, entre dos distancias al eje; la segunda, en otro contorno si se tuerce.
pub fn chapa(tono: usize, l: Lamina, a: (&[[f32; 2]], f32), b: (&[[f32; 2]], f32)) -> Trozo {
    let en = |(p, x): (&[[f32; 2]], f32)| -> Vec<V3> { p.iter().map(|p| l.en(*p, x)).collect() };
    caras(tono, crate::mecha::piezas::unir(en(a), en(b)))
}

/// Lo mismo, corrido a un lado.
pub fn correr(trozos: Vec<Trozo>, x: f32) -> Vec<Trozo> {
    trozos
        .iter()
        .map(|t| mover(t, |[a, b, c]| [a + x, b, c], |n| n))
        .collect()
}

/// Reúne las piezas: lo de la derecha, con su placa a cada lado, se repite al otro.
pub fn reunir(enteros: Vec<Grupo>, derecha: Vec<([usize; 2], bool, Vec<Trozo>)>) -> Vec<Pieza> {
    let mut todo = enteros;
    for ([suya, otra], fina, trozos) in derecha {
        todo.push((otra, fina, trozos.iter().map(espejo).collect()));
        todo.push((suya, fina, trozos));
    }
    (todo.into_iter())
        .flat_map(|(placa, fina, trozos)| {
            trozos.into_iter().map(move |(tono, triangulos)| Pieza {
                placa,
                tono,
                fina,
                triangulos,
            })
        })
        .collect()
}

/// Un cañón a la derecha, pegado al casco: el sitio de su boca y de su culata en la lámina, a qué distancia del eje
/// va, desde cuál sale su soporte, y sus tonos: la caja, el tubo y el adorno.
pub fn canon(
    l: Lamina,
    [boca, culata]: [[f32; 2]; 2],
    [x, dentro]: [f32; 2],
    [caja, tubo, adorno]: [usize; 3],
) -> Vec<Trozo> {
    let en = |t: f32| {
        l.en(
            [
                boca[0] + (culata[0] - boca[0]) * t,
                boca[1] + (culata[1] - boca[1]) * t,
            ],
            x,
        )
    };
    let cuerpo = |tono: usize, a: f32, b: f32, r: [f32; 2]| {
        redondo(
            tono,
            [en(a), en(b)],
            12,
            &[[0.0, r[0]], [1.0, r[1]]],
            1.0,
            [true, true],
        )
    };
    let [_, y, z] = en(0.76);
    let pilar = |x: f32, y: f32, alto: f32, fondo: f32| -> Vec<V3> {
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[u, v]| [x, y + u * alto, z + v * fondo])
            .to_vec()
    };
    vec![
        // El freno de la boca, con su hueco; el tubo y sus dos anillos.
        cuerpo(tubo, 0.0, 0.1, [0.0155, 0.0155]),
        cuerpo(adorno, 0.1, 0.13, [0.013, 0.013]),
        cuerpo(tubo, 0.13, 0.5, [0.0095, 0.011]),
        cuerpo(adorno, 0.46, 0.5, [0.017, 0.017]),
        // La caja, redondeada por delante y por detrás.
        cuerpo(caja, 0.5, 0.56, [0.017, 0.025]),
        cuerpo(caja, 0.56, 0.92, [0.025, 0.025]),
        cuerpo(caja, 0.92, 1.0, [0.025, 0.015]),
        cuerpo(adorno, 0.6, 0.64, [0.02575, 0.02575]),
        // El soporte.
        caras(
            caja,
            crate::mecha::piezas::unir(
                pilar(dentro, y + 0.015, 0.015, 0.06),
                pilar(x, y, 0.009, 0.045),
            ),
        ),
    ]
}
