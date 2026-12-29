//! La nave que lleva el tablero en la cubierta: el casco, con la proa en punta, el puente de mando a popa y
//! los motores. No se toca: el borde del tablero no deja llegar a ella.

use crate::mates::*;
use std::f32::consts::TAU;

/// Lo que se le parece al color del casco cada trozo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tono {
    Casco,
    Oscuro,
    Tinte(V3),
    /// Lo que da luz, de su propio color.
    Luz(V3),
}

/// El ancho del tablero con el que está dibujada. Con otro, crece o encoge a la vez.
const ANCHO: f32 = 60.0;
/// La altura de su cubierta: justo por debajo del tablero, que mide eso de grueso.
const CUBIERTA: f32 = -0.3;
/// Lo que baja el casco, y la parte de su ancho que queda abajo del todo.
const FONDO: f32 = 26.0;
const QUILLA: f32 = 0.55;
/// Lo que mide la proa desde el tablero hasta la punta, y la popa desde él hasta los motores.
const PROA: f32 = 95.0;
const POPA: f32 = 26.0;
/// Lo que sobresale a los lados junto a la proa y junto a la popa.
const LADOS: [f32; 2] = [7.0, 16.0];

pub const MOTOR: V3 = [0.47, 0.78, 1.0];
/// Lo que se separa del centro cada motor.
const MOTORES: [f32; 3] = [-18.0, 0.0, 18.0];
const NUCLEO: V3 = [0.92, 0.98, 1.0];

/// Una cara plana y convexa, que se ve por el lado al que mira.
type Cara = (Vec<V3>, Tono);

#[derive(Default)]
pub struct Casco {
    pub caras: Vec<Cara>,
    /// Los filos que se marcan.
    pub filos: Vec<[V3; 2]>,
}

/// Los tres cuerpos del puente de mando, de abajo arriba: dos esquinas opuestas de cada uno.
pub fn puente(ancho: f32, largo: f32) -> [[V3; 2]; 3] {
    let (k, medio) = (ancho / ANCHO, ancho / 2.0);
    [
        (18.0, [CUBIERTA, 12.0 * k], [5.0, 24.0]),
        (9.0, [12.0 * k, 22.0 * k], [8.0, 20.0]),
        (22.0, [22.0 * k, 28.0 * k], [10.0, 18.0]),
    ]
    .map(|(lado, [y0, y1], [z0, z1])| {
        [
            [medio - lado * k, y0, largo + z0 * k],
            [medio + lado * k, y1, largo + z1 * k],
        ]
    })
}

/// Las luces del puente, en la cara que da al tablero.
pub fn ventanas(ancho: f32, largo: f32) -> [[V3; 2]; 11] {
    let (k, medio) = (ancho / ANCHO, ancho / 2.0);
    std::array::from_fn(|i| {
        let x = medio + (i as f32 - 5.0) * 3.8 * k;
        [
            [x - 1.45 * k, 23.7 * k, largo + 9.6 * k],
            [x + 1.45 * k, 26.5 * k, largo + 10.1 * k],
        ]
    })
}

/// Las veces que es mayor que la que está dibujada.
pub fn escala(ancho: f32) -> f32 {
    ancho / ANCHO
}

/// Lo que ocupa vista desde arriba: dos esquinas opuestas.
pub fn planta(ancho: f32, largo: f32) -> ([f32; 2], [f32; 2]) {
    let k = escala(ancho);
    (
        [-LADOS[1] * k, -PROA * k],
        [ancho + LADOS[1] * k, largo + POPA * k],
    )
}

/// El centro de cada motor.
pub fn motores(ancho: f32, largo: f32) -> [V3; 3] {
    let k = escala(ancho);
    MOTORES.map(|lado| {
        [
            ancho / 2.0 + lado * k,
            CUBIERTA - 11.0 * k,
            largo + (POPA + 0.3) * k,
        ]
    })
}

/// Si debajo de un punto hay nave, y no espacio.
pub fn debajo(ancho: f32, largo: f32, [x, _, z]: V3) -> bool {
    let k = ancho / ANCHO;
    let lado = LADOS[0] + (LADOS[1] - LADOS[0]) * (z / largo).clamp(0.0, 1.0);
    x > -lado * k && x < ancho + lado * k
}

fn normal(cara: &[V3]) -> V3 {
    vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0]))
}

impl Casco {
    /// La que le corresponde a un tablero de tantos huecos de ancho y de largo.
    pub fn new(ancho: f32, largo: f32) -> Self {
        if let Ok(c) = std::env::var("CASCO") { return Self::alternativa(c.parse().unwrap(), ancho, largo); }
        let mut casco = Self::default();
        let (k, medio) = (ancho / ANCHO, ancho / 2.0);
        let [delante, detras] = LADOS.map(|l| medio + l * k);
        // La mitad de la derecha, de proa a popa: lo que se separa del centro, y dónde.
        let perfil = [
            [0.0, -PROA * k],
            [delante, 0.0],
            [detras, largo + 8.0 * k],
            [medio + 8.0 * k, largo + POPA * k],
        ];
        let en = |[lado, z]: [f32; 2], signo: f32| [medio + signo * lado, CUBIERTA, z];
        let abajo = |[x, _, z]: V3| {
            let z = if z < 0.0 { z * 0.85 } else { z - 4.0 * k };
            [medio + (x - medio) * QUILLA, CUBIERTA - FONDO * k, z]
        };
        let dentro = [medio, -FONDO * k / 2.0, largo / 2.0];

        // Los costados, la popa y el fondo.
        for signo in [1.0, -1.0] {
            for par in perfil.windows(2) {
                let [a, b] = [en(par[0], signo), en(par[1], signo)];
                casco.cara(vec![a, b, abajo(b), abajo(a)], Tono::Oscuro, dentro);
                casco
                    .filos
                    .extend([[a, b], [abajo(a), abajo(b)], [b, abajo(b)]]);
            }
        }
        let [a, b] = [1.0, -1.0].map(|signo| en(perfil[3], signo));
        casco.cara(vec![a, b, abajo(b), abajo(a)], Tono::Oscuro, dentro);
        casco.filos.extend([[a, b], [abajo(a), abajo(b)]]);
        let punta = en(perfil[0], 1.0);
        casco.filos.push([punta, abajo(punta)]);
        let mut fondo: Vec<_> = perfil.iter().map(|p| abajo(en(*p, 1.0))).collect();
        fondo.extend(perfil[1..].iter().rev().map(|p| abajo(en(*p, -1.0))));
        casco.cara(fondo, Tono::Oscuro, dentro);

        // La cubierta alrededor del tablero, que tapa el centro.
        let esquina = |x: f32, z: f32| [x, CUBIERTA, z];
        let [izquierda, derecha] = [0.0, ancho].map(|x| [esquina(x, 0.0), esquina(x, largo)]);
        let lado = |signo: f32| [1, 2, 3].map(|i| en(perfil[i], signo));
        let ([d1, d2, d3], [i1, i2, i3]) = (lado(1.0), lado(-1.0));
        for cara in [
            vec![punta, i1, izquierda[0], derecha[0], d1],
            vec![derecha[0], d1, d2, derecha[1]],
            vec![izquierda[0], i1, i2, izquierda[1]],
            vec![izquierda[1], derecha[1], d2, d3, i3, i2],
        ] {
            casco.cara(cara, Tono::Casco, dentro);
        }
        // Las juntas de la proa: una a lo largo y varias de lado a lado.
        casco.filos.push([punta, esquina(medio, 0.0)]);
        for parte in [0.2, 0.4, 0.6, 0.8] {
            let en =
                |signo: f32| esquina(medio + signo * delante * parte, PROA * k * (parte - 1.0));
            casco.filos.push([en(-1.0), en(1.0)]);
        }

        // El puente de mando. Sus luces van aparte: se pueden romper.
        let z = |n: f32| largo + n * k;
        let tonos = [Tono::Oscuro, Tono::Oscuro, Tono::Casco];
        for ([min, max], tono) in puente(ancho, largo).into_iter().zip(tonos) {
            casco.caja(min, max, tono, true);
        }

        // Los motores: un aro oscuro, la llama y su centro.
        for lado in MOTORES {
            for (i, (radio, tono)) in [
                (7.5, Tono::Oscuro),
                (6.0, Tono::Luz(MOTOR)),
                (3.6, Tono::Luz(NUCLEO)),
            ]
            .into_iter()
            .enumerate()
            {
                const PUNTAS: usize = 16;
                let aro = (0..PUNTAS).map(|p| {
                    let (s, c) = (p as f32 / PUNTAS as f32 * TAU).sin_cos();
                    let y = CUBIERTA + (-11.0 + s * radio) * k;
                    [
                        medio + (lado + c * radio) * k,
                        y,
                        z(POPA + 0.3 + 0.2 * i as f32),
                    ]
                });
                casco.cara(aro.collect(), tono, dentro);
            }
        }
        casco
    }

    /// Añade una cara, vuelta hacia el lado contrario al de un punto de dentro.
    fn cara(&mut self, mut cara: Vec<V3>, tono: Tono, dentro: V3) {
        if escalar(normal(&cara), resta(cara[0], dentro)) < 0.0 {
            cara.reverse();
        }
        self.caras.push((cara, tono));
    }

    fn caja(&mut self, min: V3, max: V3, tono: Tono, filos: bool) {
        let dentro = por(suma(min, max), 0.5);
        // Cada esquina, según el lado de cada eje en el que está.
        let esquina = |i: usize| [0, 1, 2].map(|eje| [min, max][i >> eje & 1][eje]);
        for eje in 0..3 {
            let [a, b] = [1 << ((eje + 1) % 3), 1 << ((eje + 2) % 3)];
            for lado in [0, 1 << eje] {
                let cara = [0, a, a | b, b].map(|i| esquina(lado | i));
                self.cara(cara.to_vec(), tono, dentro);
            }
            if filos {
                let puntas = [0, a, b, a | b];
                (self.filos).extend(puntas.map(|i| [esquina(i), esquina(i | 1 << eje)]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_casco_rodea_al_tablero_sin_meterse_en_el() {
        for (ancho, largo) in [(20.0, 80.0), (60.0, 240.0), (83.0, 332.0), (11.0, 11.0)] {
            let casco = Casco::new(ancho, largo);
            for (cara, tono) in &casco.caras {
                assert!(largo_de(normal(cara)) > 0.0, "{cara:?}");
                // Casi planas: los triángulos en los que se parten miran todos hacia el mismo lado. Y
                // ninguna tapa por encima el sitio en el que se juega.
                let n = unitario(normal(cara));
                for i in 1..cara.len() - 1 {
                    let suya = normal(&[cara[0], cara[i], cara[i + 1]]);
                    assert!(escalar(n, unitario(suya)) > 0.9, "{tono:?} {cara:?}");
                }
                for p in cara {
                    let encima = p[0] > 0.0 && p[0] < ancho && p[2] > 0.0 && p[2] < largo;
                    assert!(!encima || p[1] < 0.0, "{p:?}");
                }
            }
            // La cubierta la cierra entera, y es más larga por delante.
            let cubierta: Vec<_> = (casco.caras.iter())
                .filter(|(c, _)| c.iter().all(|p| p[1] == CUBIERTA) && normal(c)[1] > 0.0)
                .collect();
            assert_eq!(cubierta.len(), 4);
            let puntas = casco.caras.iter().flat_map(|(c, _)| c).map(|p| p[2]);
            let (proa, popa) = puntas.fold((0f32, 0f32), |(a, b), z| (a.min(z), b.max(z)));
            assert!(-proa > ancho && popa - largo < ancho / 2.0);
        }
    }

    fn largo_de(v: V3) -> f32 {
        crate::mates::largo(v)
    }
}

// --- Prototipos de la lámina ---

const CIAN: V3 = [0.35, 0.85, 1.0];
const AMBAR: V3 = [1.0, 0.72, 0.3];
const ROJO: V3 = [1.0, 0.25, 0.18];
const VIOLETA: V3 = [0.72, 0.4, 1.0];
const VERDE: V3 = [0.4, 1.0, 0.65];

/// Dibuja con el tablero de 60 x 240 y el centro en x = 0; `k` lo lleva a su tamaño.
struct Obra {
    c: Casco,
    k: f32,
    medio: f32,
}

impl Obra {
    fn p(&self, [x, y, z]: V3) -> V3 {
        [self.medio + x * self.k, y * self.k, z * self.k]
    }
    fn cara(&mut self, cara: &[V3], tono: Tono, dentro: V3) {
        let suya: Vec<_> = cara.iter().map(|p| self.p(*p)).collect();
        let d = self.p(dentro);
        for i in 1..suya.len() - 1 {
            let t = vec![suya[0], suya[i], suya[i + 1]];
            if largo(normal(&t)) > 1e-3 {
                self.c.cara(t, tono, d);
            }
        }
    }
    fn filo(&mut self, a: V3, b: V3) {
        let f = [self.p(a), self.p(b)];
        self.c.filos.push(f);
    }
    /// Un cuerpo de secciones simétricas: en cada z, medio perfil de arriba abajo, alrededor de un centro.
    fn cuerpo(&mut self, cx: f32, partes: &[(f32, Vec<[f32; 2]>)], tonos: &[Tono]) {
        let n = partes[0].1.len();
        let anillo = |(z, m): &(f32, Vec<[f32; 2]>)| -> Vec<V3> {
            let d = m.iter().map(|[x, y]| [cx + x, *y, *z]);
            let i = m.iter().rev().map(|[x, y]| [cx - x, *y, *z]);
            d.chain(i).collect()
        };
        let centro = |a: &[V3]| por(a.iter().fold([0.0; 3], |s, p| suma(s, *p)), 1.0 / a.len() as f32);
        // tonos: arriba, y cada banda del costado hasta la de abajo.
        for par in partes.windows(2) {
            let (a, b) = (anillo(&par[0]), anillo(&par[1]));
            let dentro = por(suma(centro(&a), centro(&b)), 0.5);
            for i in 0..2 * n {
                let j = (i + 1) % (2 * n);
                let banda = if i == 2 * n - 1 { 0 } else if i < n { i + 1 } else { 2 * n - 1 - i };
                self.cara(&[a[i], b[i], b[j], a[j]], tonos[banda.min(tonos.len() - 1)], dentro);
                self.filo(a[i], b[i]);
            }
        }
        for (cual, otro) in [(0, 1), (partes.len() - 1, partes.len() - 2)] {
            let (a, b) = (anillo(&partes[cual]), anillo(&partes[otro]));
            self.cara(&a, tonos[1.min(tonos.len() - 1)], centro(&b));
        }
        for parte in partes {
            let a = anillo(parte);
            for i in 0..a.len() {
                self.filo(a[i], a[(i + 1) % a.len()]);
            }
        }
    }
    fn caja(&mut self, min: V3, max: V3, tono: Tono) {
        let (cx, w) = ((min[0] + max[0]) / 2.0, (max[0] - min[0]) / 2.0);
        let m = vec![[w, max[1]], [w, min[1]]];
        self.cuerpo(cx, &[(min[2], m.clone()), (max[2], m)], &[tono]);
    }
    /// La misma caja a cada lado.
    fn cajas(&mut self, min: V3, max: V3, tono: Tono) {
        self.caja(min, max, tono);
        self.caja([-max[0], min[1], min[2]], [-min[0], max[1], max[2]], tono);
    }
    /// Una luz plana en un costado, a los dos lados.
    fn luz(&mut self, x: f32, y: f32, z: f32, medio: [f32; 2], color: V3) {
        for s in [1.0, -1.0] {
            let en = |a: f32, b: f32| [s * x, y + a * medio[0], z + b * medio[1]];
            self.cara(&[en(-1.0, -1.0), en(-1.0, 1.0), en(1.0, 1.0), en(1.0, -1.0)], Tono::Luz(color), [0.0, y, z]);
        }
    }
    fn motor(&mut self, x: f32, y: f32, z: f32, radio: f32, color: V3) {
        // La tobera, que sobresale.
        let corona = |r: f32, z: f32| -> Vec<V3> {
            (0..16).map(|i| { let (s, c) = (i as f32 / 16.0 * TAU).sin_cos(); [x + c * r, y + s * r, z] }).collect()
        };
        let (a, b) = (corona(radio * 0.95, z), corona(radio * 1.15, z + radio * 0.7));
        for i in 0..16 {
            let j = (i + 1) % 16;
            self.cara(&[a[i], a[j], b[j], b[i]], Tono::Oscuro, [x, y, z]);
        }
        let fin = z + radio * 0.7;
        for (r, d, t) in [(1.15, 0.0, Tono::Oscuro), (0.95, 0.15, Tono::Luz(color)), (0.55, 0.3, Tono::Luz(NUCLEO))] {
            self.cara(&corona(radio * r, fin + d), t, [x, y, z - 5.0]);
        }
    }
    /// Un aro de cajas de luz alrededor de un eje a lo largo.
    fn aro(&mut self, y: f32, z: f32, radio: f32, grueso: f32, tono: Tono, lados: usize) {
        let en = |i: usize, r: f32| { let (s, c) = ((i as f32 + 0.5) / lados as f32 * TAU).sin_cos(); [c * r, y + s * r] };
        for i in 0..lados {
            let [a, b, c, d] = [en(i, radio), en(i + 1, radio), en(i + 1, radio + grueso), en(i, radio + grueso)];
            let con = |[x, y]: [f32; 2], z: f32| [x, y, z];
            let g = grueso * 0.8;
            let dentro = por(suma(con(a, z), con(c, z)), 0.5);
            for (p, q) in [(a, b), (c, d)] {
                self.cara(&[con(p, z - g), con(q, z - g), con(q, z + g), con(p, z + g)], tono, dentro);
            }
            for s in [-g, g] {
                self.cara(&[con(a, z + s), con(b, z + s), con(c, z + s), con(d, z + s)], tono, dentro);
                self.filo(con(c, z + s), con(d, z + s));
            }
        }
    }
    /// Una turbina que traga por delante: el labio, el conducto, las palas y el cono, con la luz al fondo.
    fn turbina(&mut self, x: f32, y: f32, z: f32, r: f32, palas: usize, luz: V3) {
        const L: usize = 32;
        let anillo = |radio: f32, z: f32| -> Vec<V3> {
            (0..L).map(|i| { let (s, c) = (i as f32 / L as f32 * TAU).sin_cos(); [x + c * radio, y + s * radio, z] }).collect()
        };
        // Por fuera, el labio redondeado y por dentro: cada tramo mira hacia su lado.
        let tramos = [(1.22, 0.0, 1.25, -0.35, Tono::Oscuro, true), (1.25, -0.35, 1.2, -0.62, Tono::Casco, true), (1.2, -0.62, 1.1, -0.72, Tono::Casco, true), (1.1, -0.72, 1.0, -0.62, Tono::Casco, false), (1.0, -0.62, 0.94, -0.05, Tono::Oscuro, false)];
        for (ra, za, rb, zb, tono, fuera) in tramos {
            let (a, b) = (anillo(r * ra, z + r * za), anillo(r * rb, z + r * zb));
            for i in 0..L {
                let j = (i + 1) % L;
                let m = por(suma(suma(a[i], a[j]), suma(b[i], b[j])), 0.25);
                let dentro = if fuera { [x, y, z] } else { [2.0 * m[0] - x, 2.0 * m[1] - y, m[2] + r] };
                self.cara(&[a[i], a[j], b[j], b[i]], tono, dentro);
            }
        }
        for (radio, z) in [(1.2, z - r * 0.62), (1.0, z - r * 0.62), (0.94, z - r * 0.05)] {
            let a = anillo(r * radio, z);
            for i in 0..L { self.filo(a[i], a[(i + 1) % L]); }
        }
        let detras = [x, y, z + 50.0];
        self.cara(&anillo(r * 0.96, z - r * 0.04), Tono::Luz(por(luz, 0.22)), detras);
        for i in 0..L {
            // Un aro encendido alrededor, al fondo.
            let (a, b) = (anillo(r * 0.94, z - r * 0.06), anillo(r * 0.86, z - r * 0.06));
            let j = (i + 1) % L;
            self.cara(&[a[i], a[j], b[j], b[i]], Tono::Luz(luz), detras);
        }
    }
    /// Lo que gira: las palas y el cono.
    fn palas(&mut self, x: f32, y: f32, z: f32, r: f32, palas: usize, luz: V3, giro: f32) {
        const L: usize = 32;
        let detras = [x, y, z + 50.0];
        let anillo = |radio: f32, z: f32| -> Vec<V3> {
            (0..L).map(|i| { let (s, c) = (i as f32 / L as f32 * TAU + giro).sin_cos(); [x + c * radio, y + s * radio, z] }).collect()
        };
        for i in 0..palas {
            let paso = TAU / palas as f32;
            let en = |radio: f32, mas: f32, z: f32| { let (s, c) = (i as f32 * paso + mas + giro).sin_cos(); [x + c * radio * r, y + s * radio * r, z] };
            // Retorcidas: más tumbadas en la punta.
            let p = [en(0.24, 0.0, z - r * 0.36), en(0.60, 0.10, z - r * 0.32), en(0.93, 0.26, z - r * 0.26), en(0.93, 0.26 + paso * 0.72, z - r * 0.12), en(0.60, 0.10 + paso * 0.66, z - r * 0.14), en(0.24, paso * 0.6, z - r * 0.18)];
            for cara in [[p[0], p[1], p[4], p[5]], [p[1], p[2], p[3], p[4]]] {
                self.cara(&cara, Tono::Tinte([0.36, 0.38, 0.43]), detras);
                self.cara(&cara, Tono::Oscuro, [x, y, z - 50.0]);
            }
            self.filo(p[0], p[1]); self.filo(p[1], p[2]); self.filo(p[2], p[3]);
        }
        let cono = [(0.27, -0.2), (0.24, -0.42), (0.15, -0.58), (0.02, -0.66)];
        for t in cono.windows(2) {
            let (a, b) = (anillo(r * t[0].0, z + r * t[0].1), anillo(r * t[1].0, z + r * t[1].1));
            for i in 0..L { let j = (i + 1) % L; self.cara(&[a[i], a[j], b[j], b[i]], if i % 8 < 2 { Tono::Luz(luz) } else { Tono::Casco }, [x, y, z]); }
        }
    }
    /// Bultos de chapa repartidos: siempre los mismos.
    fn bultos(&mut self, [x0, x1]: [f32; 2], y: f32, [z0, z1]: [f32; 2], cuantos: usize, alto: f32, semilla: usize) {
        for i in 0..cuantos {
            let n = |c: usize| crate::flota::azar(semilla, i * 7 + c);
            let (x, z) = (x0 + (x1 - x0) * n(0), z0 + (z1 - z0) * (i as f32 + n(1)) / cuantos as f32);
            let (a, l, h) = (0.8 + 1.8 * n(2), 2.0 + 5.0 * n(3), alto * (0.3 + 0.7 * n(4)));
            self.cajas([x - a, y, z - l], [x + a, y + h, z + l], if n(5) < 0.5 { Tono::Oscuro } else { Tono::Casco });
        }
    }
    fn puente(&mut self, ancho: f32, largo: f32) {
        for ([min, max], tono) in puente(ancho, largo).into_iter().zip([Tono::Oscuro, Tono::Oscuro, Tono::Casco]) {
            self.c.caja(min, max, tono, true);
        }
    }
}

const D: f32 = -0.3;

/// Lo que gira de una alternativa, con su giro.
pub fn giratorio(cual: usize, ancho: f32, giro: f32) -> Casco {
    let mut o = Obra { c: Casco::default(), k: ancho / ANCHO, medio: ancho / 2.0 };
    if cual == 6 {
        o.palas(0.0, -21.0, -9.0, 17.0, 18, CIAN, giro);
    } else if cual == 7 {
        for (i, x) in [-26.5, 0.0, 26.5].into_iter().enumerate() { o.palas(x, -13.5, -9.0, 10.0, 14, CIAN, if i == 1 { -giro } else { giro }); }
    }
    o.c
}

impl Casco {
    pub fn alternativa(cual: usize, ancho: f32, largo: f32) -> Self {
        let mut o = Obra { c: Self::default(), k: ancho / ANCHO, medio: ancho / 2.0 };
        let (c, n) = (Tono::Casco, Tono::Oscuro);
        o.puente(ancho, largo);
        match cual {
            // 1. Daga: una cuña enorme de dos placas, con una trinchera de luces entre ellas.
            1 => {
                let placa = |z: f32, w: f32| (z, vec![[w, D], [w + 1.5, -6.0]]);
                let trinchera = |z: f32, w: f32| (z, vec![[(w - 4.0).max(0.3), -6.0], [(w - 4.0).max(0.3), -10.0]]);
                let bajo = |z: f32, w: f32, h: f32| (z, vec![[w + 1.5, -10.0], [w * 0.92, -15.0], [w * 0.3, -h]]);
                let e = [(-120.0, 1.0), (0.0, 38.0), (150.0, 66.0), (262.0, 88.0)];
                o.cuerpo(0.0, &e.map(|(z, w)| placa(z, w)), &[c, n, n]);
                o.cuerpo(0.0, &e.map(|(z, w)| trinchera(z, w)), &[n]);
                let h = [15.5, 27.0, 38.0, 40.0];
                let b: Vec<_> = e.iter().zip(h).map(|((z, w), h)| bajo(*z, *w, h)).collect();
                o.cuerpo(0.0, &b, &[n, n, n, n]);
                for i in 0..44 {
                    let z = -95.0 + 8.0 * i as f32;
                    let w = if z < 0.0 { 1.0 + 37.0 * (z + 120.0) / 120.0 } else if z < 150.0 { 38.0 + 28.0 * z / 150.0 } else { 66.0 + 22.0 * (z - 150.0) / 112.0 };
                    if z < 258.0 { o.luz(w - 2.6, -8.0, z, [1.4, 2.8], if i % 5 == 0 { AMBAR } else { CIAN }); }
                }
                // Terrazas a los lados de popa, por fuera del tablero.
                for (x, y, z, w) in [(40.0, 3.0, 110.0, 12.0), (46.0, 6.0, 165.0, 14.0), (50.0, 10.0, 205.0, 16.0)] {
                    let m = |a: f32| vec![[a, y], [a + 2.0, D]];
                    for s in [1.0, -1.0] {
                        o.cuerpo(s * (x + w / 2.0), &[(z, m(w * 0.2)), (z + 30.0, m(w * 0.5)), (258.0, m(w * 0.5))], &[c, n]);
                    }
                }
                o.bultos([36.0, 40.0], D, [20.0, 240.0], 26, 2.5, 3);
                o.bultos([4.0, 22.0], D, [-55.0, -8.0], 9, 2.2, 5);
                // El reactor de debajo.
                o.cuerpo(0.0, &[(170.0, vec![[4.0, -36.0], [2.0, -40.0]]), (185.0, vec![[14.0, -36.0], [8.0, -49.0]]), (210.0, vec![[14.0, -36.0], [8.0, -49.0]]), (225.0, vec![[4.0, -36.0], [2.0, -40.0]])], &[n]);
                for (x, r) in [(0.0, 10.0), (27.0, 10.0), (-27.0, 10.0), (50.0, 5.0), (-50.0, 5.0)] { o.motor(x, -20.0 + if r < 6.0 { 4.0 } else { 0.0 }, 262.0, r, MOTOR); }
                o.cajas([24.0, 22.0, 252.0], [28.0, 40.0, 256.0], n);
            }
            // 6 y 7. La Daga cortada: sin proa, y en el corte, una turbina grande o tres.
            6 | 7 => {
                let una = cual == 6;
                let e = [(-9.0, 42.0), (150.0, 64.0), (262.0, 84.0)];
                let ancho_en = |z: f32| if z < 150.0 { 42.0 + 22.0 * (z + 9.0) / 159.0 } else { 64.0 + 20.0 * (z - 150.0) / 112.0 };
                let placa = |z: f32, w: f32| (z, vec![[w, D], [w + 1.5, -6.0]]);
                let trinchera = |z: f32, w: f32| (z, vec![[w - 4.0, -6.0], [w - 4.0, -10.0]]);
                let hondo = if una { 40.0 } else { 30.0 };
                let bajo = |z: f32, w: f32, h: f32| (z, vec![[w + 1.5, -10.0], [w * 0.92, -16.0], [w * 0.42, -h]]);
                o.cuerpo(0.0, &e.map(|(z, w)| placa(z, w)), &[c, n, n]);
                o.cuerpo(0.0, &e.map(|(z, w)| trinchera(z, w)), &[n]);
                let b: Vec<_> = e.iter().zip([hondo, 40.0, 40.0]).map(|((z, w), h)| bajo(*z, *w, h)).collect();
                o.cuerpo(0.0, &b, &[n]);
                for i in 0..34 {
                    let z = -3.0 + 8.0 * i as f32;
                    if z < 258.0 { o.luz(ancho_en(z) - 2.6, -8.0, z, [1.4, 2.8], if i % 5 == 0 { AMBAR } else { CIAN }); }
                }
                for (x, y, z, w) in [(40.0, 3.0, 110.0, 12.0), (46.0, 6.0, 165.0, 14.0), (50.0, 10.0, 205.0, 16.0)] {
                    let m = |a: f32| vec![[a, y], [a + 2.0, D]];
                    for s in [1.0, -1.0] {
                        o.cuerpo(s * (x + w / 2.0), &[(z, m(w * 0.2)), (z + 30.0, m(w * 0.5)), (258.0, m(w * 0.5))], &[c, n]);
                    }
                }
                o.bultos([36.0, 41.0], D, [16.0, 240.0], 26, 2.5, 3);
                // La admisión.
                if una {
                    o.turbina(0.0, -21.0, -9.0, 17.0, 18, CIAN);
                    for s in [1.0, -1.0] {
                        // Dos tomas con lamas a los lados.
                        o.cuerpo(s * 31.5, &[(-15.0, vec![[7.5, -3.0], [7.5, -17.0]]), (-9.0, vec![[8.5, -2.0], [8.5, -19.0]])], &[n]);
                        for j in 0..4 {
                            let y = -5.0 - 3.2 * j as f32;
                            o.cara(&[[s * 31.5 - 6.3, y, -15.3], [s * 31.5 + 6.3, y, -15.3], [s * 31.5 + 6.3, y - 1.2, -15.3], [s * 31.5 - 6.3, y - 1.2, -15.3]], Tono::Luz(CIAN), [s * 31.5, y, 0.0]);
                        }
                    }
                } else {
                    for x in [-26.5, 0.0, 26.5] { o.turbina(x, -13.5, -9.0, 10.0, 14, CIAN); }
                }
                // Por debajo, los conductos que llevan el aire a los motores.
                for x in if una { vec![0.0] } else { vec![-26.5, 0.0, 26.5] } {
                    let (w, y) = if una { (15.0, -30.0) } else { (7.0, -18.0) };
                    let m = |w: f32, h: f32| vec![[w, y], [w, y - h * 0.6], [w * 0.5, y - h]];
                    let h = if una { 14.0 } else { 14.0 };
                    let _ = x;
                    o.cuerpo(x, &[(-9.0, m(w, h * 0.7)), (30.0, m(w, h + 2.0)), (225.0, m(w * 0.8, h + 11.0 * (!una) as u8 as f32)), (258.0, m(w * 0.5, h * 0.5))], &[n]);
                }
                for (x, r) in [(0.0, 10.0), (27.0, 10.0), (-27.0, 10.0), (50.0, 5.0), (-50.0, 5.0)] { o.motor(x, -20.0 + if r < 6.0 { 4.0 } else { 0.0 }, 262.0, r, MOTOR); }
                o.cajas([24.0, 22.0, 252.0], [28.0, 40.0, 256.0], n);
            }
            // 2. Martillo: cuello estrecho, cabeza ancha con una ranura de luz y un bloque de motores.
            2 => {
                let m = |w: f32, a: f32, b: f32| vec![[w, a], [w + 3.0, a - 4.0], [w + 3.0, b + 7.0], [w - 7.0, b]];
                o.cuerpo(0.0, &[(-4.0, m(33.0, D, -24.0)), (232.0, m(33.0, D, -24.0))], &[c, c, n, n, n]);
                o.cuerpo(0.0, &[(-62.0, m(15.0, -2.0, -20.0)), (-4.0, m(20.0, -1.0, -22.0))], &[c, c, n, n, n]);
                let cab = |w: f32, a: f32, b: f32| vec![[w - 7.0, a], [w, a - 5.0], [w, b + 6.0], [w - 7.0, b]];
                o.cuerpo(0.0, &[(-118.0, cab(38.0, 0.0, -20.0)), (-104.0, cab(56.0, 5.0, -27.0)), (-72.0, cab(60.0, 6.0, -28.0)), (-58.0, cab(48.0, 2.0, -22.0))], &[c, c, n, n, n]);
                // La ranura.
                o.cara(&[[-33.0, -8.0, -118.4], [33.0, -8.0, -118.4], [33.0, -11.5, -118.4], [-33.0, -11.5, -118.4]], Tono::Luz(ROJO), [0.0, -9.0, 0.0]);
                for i in 0..5 { o.luz(60.4, -5.0 - 3.6 * i as f32, -88.0, [0.7, 11.0 - i as f32], AMBAR); }
                // Las cuadernas y las bandas pintadas.
                for i in 0..7 {
                    let z = 14.0 + 30.0 * i as f32;
                    o.cuerpo(0.0, &[(z, m(36.0, -1.5, -28.0)), (z + 7.0, m(36.0, -1.5, -28.0))], &[n]);
                    for j in 0..3 { o.luz(36.3, -9.0, z + 11.0 + 5.0 * j as f32, [0.9, 1.4], AMBAR); }
                }
                // Los hangares de los costados.
                for s in [1.0, -1.0] {
                    o.cuerpo(s * 47.0, &[(76.0, vec![[5.0, -5.0], [8.0, -12.0], [5.0, -19.0]]), (92.0, vec![[9.0, -2.0], [13.0, -12.0], [9.0, -24.0]]), (150.0, vec![[9.0, -2.0], [13.0, -12.0], [9.0, -24.0]]), (166.0, vec![[5.0, -5.0], [8.0, -12.0], [5.0, -19.0]])], &[Tono::Tinte([0.62, 0.30, 0.13]), c, n, n]);
                }
                o.cuerpo(0.0, &[(212.0, cab(44.0, -2.0, -30.0)), (228.0, cab(60.0, -1.0, -40.0)), (274.0, cab(60.0, -1.0, -40.0)), (286.0, cab(50.0, -5.0, -34.0))], &[c, Tono::Tinte([0.62, 0.30, 0.13]), n, n, n]);
                o.bultos([40.0, 52.0], -1.0, [232.0, 270.0], 9, 5.0, 11);
                o.bultos([8.0, 44.0], 6.0, [-100.0, -76.0], 10, 3.0, 12);
                for x in [-34.0, -11.5, 11.5, 34.0] { for y in [-12.0, -27.0] { o.motor(x, y, 286.0, 6.6, [1.0, 0.62, 0.3]); } }
            }
            // 3. Tridente: dos cascos largos y afilados a los lados, unidos por brazos.
            3 => {
                let q = |w: f32, a: f32, b: f32| vec![[w, a], [w + 1.0, a - 5.0], [w * 0.5, b]];
                o.cuerpo(0.0, &[(-58.0, q(1.0, -1.0, -8.0)), (0.0, q(33.0, D, -20.0)), (236.0, q(34.0, D, -24.0)), (270.0, q(26.0, D, -18.0))], &[c, n, n, n]);
                let casco = |w: f32, a: f32, b: f32| vec![[w * 0.45, a], [w, a - 8.0], [w * 0.9, b + 7.0], [w * 0.35, b]];
                let mas = Tono::Tinte([0.16, 0.34, 0.52]);
                for s in [1.0, -1.0] {
                    o.cuerpo(s * 66.0, &[(-165.0, casco(0.8, -9.0, -18.0)), (-90.0, casco(7.0, -1.0, -20.0)), (20.0, casco(12.0, 5.0, -24.0)), (215.0, casco(14.0, 7.0, -28.0)), (276.0, casco(9.0, 2.0, -22.0))], &[mas, c, n, n, n]);
                    // Aletas.
                    o.cuerpo(s * 66.0, &[(196.0, vec![[0.8, 7.5], [1.2, 5.0]]), (236.0, vec![[0.5, 34.0], [1.2, 5.0]]), (262.0, vec![[0.4, 36.0], [1.2, 3.0]])], &[n]);
                    o.motor(s * 66.0, -9.0, 276.0, 9.0, MOTOR);
                }
                for z in [10.0, 78.0, 146.0, 214.0] {
                    o.cajas([32.0, -12.0, z], [56.0, -5.0, z + 14.0], n);
                    o.luz(44.0, -8.5, z - 0.3, [0.0, 0.0], CIAN);
                }
                for i in 0..34 { o.luz(66.0 + 13.6, -5.0, 4.0 + 6.4 * i as f32, [0.7, 1.6], CIAN); }
                for i in 0..20 { o.luz(66.0 - 14.2, -5.0, 30.0 + 9.0 * i as f32, [0.7, 1.6], CIAN); }
                for x in [-13.0, 13.0] { o.motor(x, -10.0, 270.0, 6.5, MOTOR); }
                o.bultos([60.0, 72.0], 5.0, [40.0, 190.0], 14, 3.0, 21);
            }
            // 4. Manta: un ala viva, de curvas, con venas de luz.
            4 => {
                let piel = Tono::Tinte([0.23, 0.19, 0.32]);
                let e = [(-78.0, 12.0, -9.0, 8.0), (-58.0, 27.0, -7.0, 13.0), (-28.0, 38.0, -5.0, 18.0), (5.0, 47.0, -5.0, 22.0), (50.0, 62.0, -6.0, 26.0), (100.0, 86.0, -7.0, 28.0), (145.0, 118.0, -7.0, 28.0), (180.0, 142.0, -3.0, 25.0), (200.0, 122.0, -5.0, 23.0), (222.0, 78.0, -6.0, 20.0), (246.0, 50.0, -7.0, 17.0), (272.0, 30.0, -8.0, 14.0)];
                let s: Vec<_> = e.iter().map(|&(z, w, y, h): &(f32, f32, f32, f32)| {
                    let borde = if z < 0.0 { 32.0 * (1.0 + z / 110.0) } else if z > 240.0 { 34.0 - (z - 240.0) * 0.5 } else { 34.0 };
                    (z, vec![[borde.min(w - 2.0), if z < -20.0 { D + (z + 20.0) * 0.08 } else { D }], [w, y], [w * 0.5, -h * 0.75], [w * 0.15, -h]])
                }).collect();
                o.cuerpo(0.0, &s, &[c, piel, piel, n, n]);
                // Las venas, por los pliegues.
                for i in 3..11 {
                    for lado in [1.0, -1.0] {
                        let (z, m) = &s[i];
                        let [a, b] = [m[0], m[1]];
                        let en = |t: f32, dz: f32| [lado * (a[0] + 2.0 + (b[0] - a[0] - 4.0) * t), a[1] + (b[1] - a[1]) * t + 0.5, z + dz];
                        o.cara(&[en(0.0, -0.9), en(1.0, -0.15), en(1.0, 0.15), en(0.0, 0.9)], Tono::Luz(VIOLETA), [0.0, -60.0, *z]);
                    }
                }
                // Los cuernos.
                for l in [1.0, -1.0] {
                    let cu = |w: f32, y: f32| vec![[w, y], [w * 1.2, y - w], [w * 0.4, y - 2.2 * w]];
                    for (i, w) in [(0, 6.0), (1, 5.0), (2, 3.6), (3, 2.0)] {
                        let (z, x) = [(-40.0, 26.0), (-75.0, 31.0), (-108.0, 27.0), (-138.0, 15.0), (-156.0, 4.0)][i];
                        let (z2, x2) = [(-75.0, 31.0), (-108.0, 27.0), (-138.0, 15.0), (-156.0, 4.0)][i];
                        // Dos secciones con el centro cambiado: se unen a mano.
                        let sig: f32 = [5.0, 3.6, 2.0, 0.3][i];
                        let f = |x: f32, z: f32, w: f32| -> Vec<V3> { let m = cu(w, -3.0); m.iter().map(|p| [l * x + p[0], p[1], z]).chain(m.iter().rev().map(|p| [l * x - p[0], p[1], z])).collect() };
                        let (a, b) = (f(x, z, w), f(x2, z2, sig));
                        let d = [l * (x + x2) / 2.0, -3.0 - w, (z + z2) / 2.0];
                        for i in 0..6 { let j = (i + 1) % 6; o.cara(&[a[i], b[i], b[j], a[j]], if i == 5 { c } else { piel }, d); o.filo(a[i], b[i]); }
                    }
                }
                for l in [1.0, -1.0] {
                    o.cuerpo(l * 138.0, &[(168.0, vec![[0.6, 0.0], [1.0, -6.0]]), (190.0, vec![[0.5, 14.0], [1.0, -5.0]]), (212.0, vec![[0.3, 26.0], [0.6, 18.0]])], &[piel]);
                }
                o.cara(&[[-27.0, -9.5, 272.4], [27.0, -9.5, 272.4], [20.0, -13.5, 272.4], [-20.0, -13.5, 272.4]], Tono::Luz([0.85, 0.65, 1.0]), [0.0, -11.0, 200.0]);
                for l in [40.0, 60.0] { for s in [1.0, -1.0] { o.motor(s * l, -11.0, 246.0 - (l - 40.0) * 0.9, 5.0, VIOLETA); } }
            }
            // 5. Lanza: un cañón a lo largo de toda la nave, con el casco por anillos de blindaje.
            _ => {
                let hex = |w: f32, a: f32, b: f32| vec![[w, a], [w + 9.0, a - 11.0], [w - 4.0, b]];
                o.cuerpo(0.0, &[(-10.0, hex(31.0, D, -22.0)), (262.0, hex(31.0, D, -22.0))], &[c, n, n, n]);
                for i in 0..8 {
                    let z = -6.0 + 33.0 * i as f32;
                    o.cuerpo(0.0, &[(z, hex(36.0, -1.0, -30.0)), (z + 4.0, hex(39.0, -0.8, -33.0)), (z + 25.0, hex(39.0, -0.8, -33.0)), (z + 27.0, hex(37.0, -1.0, -31.0))], &[c, if i % 3 == 1 { Tono::Tinte([0.42, 0.12, 0.12]) } else { c }, n, n]);
                    o.luz(41.5, -11.8, z + 30.0, [2.6, 1.3], VERDE);
                }
                // Los raíles y los anillos del cañón.
                for s in [1.0, -1.0] {
                    o.cuerpo(s * 16.0, &[(-160.0, vec![[1.5, -6.0], [1.5, -16.0]]), (-144.0, vec![[3.5, -3.0], [3.5, -19.0]]), (-8.0, vec![[5.0, -2.0], [5.0, -20.0]])], &[c, n]);
                }
                o.cuerpo(0.0, &[(-152.0, vec![[3.0, -6.5], [3.0, -13.5]]), (-8.0, vec![[4.5, -5.5], [4.5, -14.5]])], &[Tono::Luz(VERDE)]);
                for i in 0..4 { o.aro(-11.0, -30.0 - 32.0 * i as f32, 24.0 - 1.5 * i as f32, 4.0, n, 8); }
                // Las baterías de los costados.
                for i in 0..4 {
                    let z = 26.0 + 58.0 * i as f32;
                    for s in [1.0, -1.0] {
                        o.cuerpo(s * 53.0, &[(z - 9.0, vec![[4.0, -4.0], [7.0, -14.0]]), (z - 5.0, vec![[6.0, -2.0], [8.0, -14.0]]), (z + 9.0, vec![[6.0, -2.0], [8.0, -14.0]])], &[c, n]);
                        for x in [-2.6, 2.6] { let c0 = s * 53.0 + x; o.caja([c0 - 0.9, -8.6, z - 31.0], [c0 + 0.9, -6.8, z - 8.0], n); }
                    }
                    o.cajas([40.0, -15.0, z - 5.0], [48.0, -11.0, z + 5.0], n);
                }
                o.cuerpo(0.0, &[(256.0, hex(40.0, -1.0, -38.0)), (266.0, hex(46.0, -1.0, -42.0)), (278.0, hex(40.0, -4.0, -38.0))], &[c, n, n, n]);
                o.motor(0.0, -20.0, 278.0, 14.0, VERDE);
                for x in [-34.0, 34.0] { o.motor(x, -17.0, 278.0, 7.0, VERDE); }
                o.bultos([33.0, 37.0], D, [10.0, 240.0], 20, 2.0, 31);
            }
        }
        o.c
    }
}
