//! La nave del jugador: avanza siempre hacia donde mira, y se ladea al girar.

use crate::mates::*;
use crate::mundo::Ordenes;
use crate::solido::Parte;
use crate::tablero::Tablero;
use std::f32::consts::FRAC_PI_2;

/// Lo que ocupa alrededor de su centro, y lo grande que se ve, en huecos.
pub const CASCO: f32 = 0.45;
pub const TAMANO: f32 = 0.62;
/// Lo que le falta para tocar el techo al aparecer: sale lo más alta posible.
const SALIDA: f32 = 0.1;
/// Lo que corre al acelerar y al frenar, en veces su velocidad: nunca se para.
const DEPRISA: f32 = 1.6;
const DESPACIO: f32 = 0.5;
/// Lo que se desliza de lado, en veces su velocidad.
const DE_LADO: f32 = 0.6;
/// Rapidez con la que coge el rumbo, la velocidad y el balanceo, y los radianes que gira por segundo.
const RUMBO: f32 = 7.0;
const ACELERAR: f32 = 2.5;
const BALANCEO: f32 = 6.0;
const GIRO: f32 = 3.4;
/// Lo más que se ladea.
const LADEO: f32 = 1.1;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.08;
/// La parte de su velocidad que tiene que ir contra algo para que sea un golpe: de refilón, resbala.
const DE_FRENTE: f32 = 0.5;
/// Los huecos por segundo y los segundos que rebota, y lo que tarda en poder darse otro golpe.
const REBOTE: f32 = 6.0;
const REBOTANDO: f32 = 0.35;
const ATURDIDA: f32 = 0.8;

/// Los modelos de nave que se pueden elegir. Solo cambia cómo se ven.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Flecha,
    Ala,
    XWing,
}

pub const MODELOS: [Modelo; 3] = [Modelo::Flecha, Modelo::Ala, Modelo::XWing];

impl Modelo {
    /// Como se escribe en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Flecha => "Flecha",
            Self::Ala => "Ala",
            Self::XWing => "XWing",
        }
    }
}

pub struct Nave {
    /// Hacia dónde va: el ángulo en horizontal, 0 hacia el fondo, y sobre el horizonte.
    pub rumbo: f32,
    pub alza: f32,
    alabeo: f32,
    rapidez: f32,
    /// Huecos por segundo que se desliza hacia la derecha.
    deslizar: f32,
    /// Lo que la aparta un golpe, y los segundos que le quedan.
    rebote: (V3, f32),
    aturdida: f32,
    /// Lo que se ha movido de verdad, en huecos por segundo.
    pub velocidad: V3,
}

/// Hacia dónde apunta un ángulo en horizontal y otro sobre el horizonte.
pub fn direccion(rumbo: f32, alza: f32) -> V3 {
    let ((s, c), (sube, llano)) = (rumbo.sin_cos(), alza.sin_cos());
    [s * llano, sube, -c * llano]
}

/// Lo que falta de una cosa a otra al cabo de un tiempo, si se acerca con esa rapidez.
fn hacia(de: f32, a: f32, rapidez: f32, segundos: f32) -> f32 {
    a + (de - a) * (-rapidez * segundos).exp()
}

impl Nave {
    pub fn new(velocidad: f32) -> Self {
        Self {
            rumbo: 0.0,
            alza: 0.0,
            alabeo: 0.0,
            rapidez: velocidad,
            deslizar: 0.0,
            rebote: ([0.0; 3], 0.0),
            aturdida: 0.0,
            velocidad: [0.0; 3],
        }
    }

    /// Dónde aparece.
    pub fn salida(tablero: &Tablero) -> V3 {
        let [x, z] = tablero.inicio();
        [x, tablero.techo - CASCO - SALIDA, z]
    }

    /// Cómo está puesta. Sin girar mira hacia -z, con las alas en x.
    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
    }

    /// La pone como diga otro: su rumbo, su alza y su balanceo, y lo que corre.
    pub fn posar(&mut self, [rumbo, alza, alabeo]: [f32; 3], rapidez: f32) {
        (self.rumbo, self.alza, self.alabeo) = (rumbo, alza, alabeo);
        self.rapidez = rapidez;
    }

    /// Lo que corre, en veces lo normal.
    pub fn empuje(&self, normal: f32) -> f32 {
        self.rapidez / normal.max(1e-3)
    }

    /// Algo la aparta en una dirección, en huecos por segundo.
    pub fn apartar(&mut self, hacia: V3) {
        self.rebote = (hacia, REBOTANDO);
    }

    /// Un golpe con otra cosa. Dice si cuenta: justo después de uno, no hay otro.
    pub fn aturdir(&mut self) -> bool {
        let cuenta = self.aturdida == 0.0;
        if cuenta {
            self.aturdida = ATURDIDA;
        }
        cuenta
    }

    /// Vuela un instante desde un sitio. Devuelve dónde queda, y hacia dónde miraba lo que ha golpeado, si
    /// se ha dado contra algo.
    pub fn volar(
        &mut self,
        segundos: f32,
        desde: V3,
        ordenes: &Ordenes,
        velocidad: f32,
        tablero: &Tablero,
    ) -> (V3, Option<V3>) {
        let [lado, gas] = ordenes.mover;
        let tope = GIRO * segundos;
        let gira = |de: f32, a: f32| (hacia(de, a, RUMBO, segundos) - de).clamp(-tope, tope);
        let vira = gira(self.rumbo, ordenes.frente);
        self.rumbo += vira;
        self.alza += gira(self.alza, ordenes.alza);
        let quiere = if gas > 0.0 {
            DEPRISA
        } else if gas < 0.0 {
            DESPACIO
        } else {
            1.0
        };
        self.rapidez = hacia(self.rapidez, velocidad * quiere, ACELERAR, segundos);
        self.deslizar = hacia(
            self.deslizar,
            lado * velocidad * DE_LADO,
            BALANCEO,
            segundos,
        );
        let ladeo = -vira / segundos.max(1e-4) * 0.45 - 0.5 * lado;
        self.alabeo = hacia(self.alabeo, ladeo.clamp(-LADEO, LADEO), BALANCEO, segundos);
        self.aturdida = (self.aturdida - segundos).max(0.0);
        self.rebote.1 = (self.rebote.1 - segundos).max(0.0);

        let derecha = direccion(self.rumbo + FRAC_PI_2, 0.0);
        let propia = suma(
            por(direccion(self.rumbo, self.alza), self.rapidez),
            por(derecha, self.deslizar),
        );
        // Mientras rebota, el motor empuja menos.
        let queda = self.rebote.1 / REBOTANDO;
        let total = suma(por(propia, 1.0 - queda), por(self.rebote.0, queda));
        let paso = por(total, segundos);
        let veces = (largo(paso) / PASO).ceil().max(1.0);
        let (mut sitio, mut golpe) = (desde, None);
        for _ in 0..veces as usize {
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..3 {
                let mut nuevo = sitio;
                nuevo[eje] += paso[eje] / veces;
                if !tablero.choca_bola(nuevo, CASCO) {
                    sitio = nuevo;
                } else if tablero.dentro(nuevo, CASCO) && total[eje].abs() > DE_FRENTE * velocidad {
                    // Los límites del tablero solo la paran.
                    let mut normal = [0.0; 3];
                    normal[eje] = -total[eje].signum();
                    golpe = Some(normal);
                }
            }
        }
        self.velocidad = por(resta(sitio, desde), 1.0 / segundos.max(1e-4));
        let golpe = golpe.filter(|_| self.aturdida == 0.0);
        if let Some(normal) = golpe {
            self.aturdida = ATURDIDA;
            self.apartar(por(normal, REBOTE));
        }
        (sitio, golpe)
    }
}

/// Una punta a cada lado de un anillo de puntos. Cada triángulo es una placa, salvo los de un lado que se
/// pida entero, que son una sola.
pub fn huso(anillo: &[V3], puntas: [V3; 2], enteros: [bool; 2]) -> Parte {
    let n = anillo.len();
    let mut placas = Vec::new();
    for (lado, entero) in enteros.into_iter().enumerate() {
        let triangulos = (0..n).map(|i| [i, (i + 1) % n, n + lado]);
        if entero {
            placas.push(triangulos.collect());
        } else {
            placas.extend(triangulos.map(|t| vec![t]));
        }
    }
    ([anillo, &puntas].concat(), placas)
}

/// La misma pieza a la derecha y a la izquierda.
pub fn pareja(partes: &mut Vec<Parte>, anillo: &[V3], puntas: [V3; 2], enteros: [bool; 2]) {
    for signo in [1.0, -1.0] {
        let lado = |[x, y, z]: V3| [x * signo, y, z];
        let anillo: Vec<_> = anillo.iter().copied().map(lado).collect();
        partes.push(huso(&anillo, puntas.map(lado), enteros));
    }
}

/// Las piezas de una nave, de unos dos de largo y mirando hacia -z. Todas tienen veinte placas.
pub fn piezas(modelo: Modelo) -> Vec<Parte> {
    let mut partes = Vec::new();
    match modelo {
        // Un caza en flecha, con dos aletas.
        Modelo::Flecha => {
            partes.push(huso(
                &[
                    [0.0, 0.0, -1.0],
                    [0.2, 0.0, 0.2],
                    [0.0, 0.02, 0.62],
                    [-0.2, 0.0, 0.2],
                ],
                [[0.0, 0.24, 0.05], [0.0, -0.16, 0.1]],
                [false, false],
            ));
            pareja(
                &mut partes,
                &[[0.1, 0.0, -0.35], [0.95, -0.1, 0.55], [0.1, 0.0, 0.5]],
                [[0.27, 0.07, 0.2], [0.27, -0.07, 0.2]],
                [false, true],
            );
            pareja(
                &mut partes,
                &[[0.3, 0.02, 0.15], [0.46, 0.42, 0.72], [0.3, 0.02, 0.58]],
                [[0.41, 0.13, 0.48], [0.31, 0.17, 0.48]],
                [true, true],
            );
        }
        // Un ala volante, ancha y baja, con la cabina encima.
        Modelo::Ala => {
            partes.push(huso(
                &[
                    [0.0, 0.0, -0.8],
                    [0.5, 0.0, -0.05],
                    [1.05, 0.08, 0.55],
                    [0.0, 0.0, 0.42],
                    [-1.05, 0.08, 0.55],
                    [-0.5, 0.0, -0.05],
                ],
                [[0.0, 0.2, 0.08], [0.0, -0.14, 0.05]],
                [false, false],
            ));
            let mut cabina = huso(
                &[
                    [0.0, 0.06, -0.5],
                    [0.13, 0.12, -0.05],
                    [0.0, 0.18, 0.3],
                    [-0.13, 0.12, -0.05],
                ],
                [[0.0, 0.32, -0.05], [0.0, 0.05, -0.05]],
                [false, true],
            );
            // Lo de debajo no se ve.
            cabina.1.pop();
            partes.push(cabina);
            pareja(
                &mut partes,
                &[[0.86, 0.06, 0.28], [1.12, 0.42, 0.75], [1.04, 0.08, 0.62]],
                [[1.05, 0.18, 0.55], [0.97, 0.21, 0.55]],
                [true, true],
            );
        }
        // Un fuselaje largo con cuatro alas en aspa y un cañón en cada punta.
        Modelo::XWing => {
            partes.push(huso(
                &[
                    [0.0, 0.0, -1.0],
                    [0.17, 0.0, 0.3],
                    [0.0, 0.0, 0.7],
                    [-0.17, 0.0, 0.3],
                ],
                [[0.0, 0.2, 0.2], [0.0, -0.17, 0.25]],
                [false, false],
            ));
            for alto in [1.0, -1.0] {
                pareja(
                    &mut partes,
                    &[
                        [0.08, 0.04 * alto, -0.05],
                        [0.8, 0.42 * alto, 0.3],
                        [0.8, 0.42 * alto, 0.5],
                        [0.08, 0.04 * alto, 0.6],
                    ],
                    [[0.38, 0.26 * alto, 0.32], [0.42, 0.16 * alto, 0.32]],
                    [true, true],
                );
                let punta = |x: f32, y: f32| [0.8 + x, 0.42 * alto + y, 0.35];
                pareja(
                    &mut partes,
                    &[
                        punta(0.05, 0.0),
                        punta(0.0, 0.05),
                        punta(-0.05, 0.0),
                        punta(0.0, -0.05),
                    ],
                    [[0.8, 0.42 * alto, -0.4], [0.8, 0.42 * alto, 0.62]],
                    [true, true],
                );
                // Cada cañón es una sola placa.
                for (_, placas) in partes.iter_mut().rev().take(2) {
                    *placas = vec![placas.concat()];
                }
            }
        }
    }
    partes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solido::{Forma, Solido};

    #[test]
    fn las_tres_naves_tienen_veinte_placas_y_son_simetricas() {
        for cual in MODELOS {
            let forma = Forma::nave(&piezas(cual));
            let nave = Solido::new(forma, 1.0);
            assert_eq!(nave.total(), 20, "{cual:?}");
            let puntos: Vec<V3> = piezas(cual).into_iter().flat_map(|p| p.0).collect();
            for [x, y, z] in &puntos {
                let otro = |p: &V3| largo(resta(*p, [-x, *y, *z])) < 1e-4;
                assert!(puntos.iter().any(otro), "{cual:?} {x} {y} {z}");
                // El morro, hacia -z, y caben en los túneles.
                assert!(z.abs() <= 1.0 && x.abs() * TAMANO < 1.0);
            }
        }
    }
}
