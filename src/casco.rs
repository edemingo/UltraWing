//! La nave que lleva el tablero en la cubierta: el casco, con la proa en punta, el puente de mando a popa y
//! los motores. No se toca: el borde del tablero no deja llegar a ella.

use crate::mates::*;
use std::f32::consts::TAU;

/// Lo que se le parece al color del casco cada trozo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tono {
    Casco,
    Oscuro,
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
