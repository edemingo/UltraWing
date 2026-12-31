//! La nave del jugador: avanza siempre hacia donde mira, y se ladea al girar.

use crate::gravedad::Base;
use crate::mates::*;
use crate::mundo::Ordenes;
use crate::solido::Parte;
use crate::tablero::Tablero;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Lo que ocupa alrededor de su centro, y lo grande que se ve, en huecos.
pub const CASCO: f32 = 0.45;
pub const TAMANO: f32 = 0.62;
/// Lo que le falta para tocar el techo al aparecer: sale lo más alta posible.
const SALIDA: f32 = 0.1;
/// Lo que corre al acelerar y al frenar, en veces su velocidad: nunca se para.
pub const DEPRISA: f32 = 1.6;
const DESPACIO: f32 = 0.5;
/// Lo que se desliza de lado, en veces su velocidad.
const DE_LADO: f32 = 0.6;
/// Rapidez con la que coge el rumbo, la velocidad y el balanceo, y los radianes que gira por segundo.
const RUMBO: f32 = 7.0;
const ACELERAR: f32 = 2.5;
/// Con la que entra el turbo, que se nota al momento.
const ARRANCAR: f32 = 6.0;
const BALANCEO: f32 = 6.0;
const GIRO: f32 = 3.4;
/// Lo más que se ladea.
const LADEO: f32 = 1.1;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.08;
/// Lo que se separa del casco de la nave capital: algo más que de lo demás, para que no metan las alas.
const ALEROS: f32 = 0.75;
/// La parte de su velocidad que tiene que ir contra algo para que sea un golpe: de refilón, resbala.
const DE_FRENTE: f32 = 0.5;
/// Los huecos por segundo y los segundos que rebota, y lo que tarda en poder darse otro golpe.
const REBOTE: f32 = 6.0;
const REBOTANDO: f32 = 0.35;
const ATURDIDA: f32 = 0.8;

/// Las naves que se pueden elegir. Cada una tiene su ficha, con lo que corre, lo que aguanta y sus armas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Arrow,
    Claw,
    Gunner,
    Harpoon,
    Falcon,
    Kross,
    FlatWing,
}

pub const MODELOS: [Modelo; 7] = [
    Modelo::Arrow,
    Modelo::Claw,
    Modelo::Gunner,
    Modelo::Harpoon,
    Modelo::Falcon,
    Modelo::Kross,
    Modelo::FlatWing,
];

/// Hasta donde llegan los brazos de la Harpoon, y lo que lleva debajo.
const PUNTAS: [V3; 3] = [[0.44, 0.03, -1.4], [-0.44, 0.03, -1.4], [0.0, -0.24, -1.4]];

impl Modelo {
    /// Como se escribe en la configuración, y como se lee en la pantalla.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Claw => "Claw",
            Self::Gunner => "Gunner",
            Self::Harpoon => "Harpoon",
            Self::Falcon => "Falcon",
            Self::Kross => "Kross",
            Self::FlatWing => "FlatWing",
        }
    }

    /// Como acaban los nombres de sus parámetros.
    pub fn clave(self) -> &'static str {
        match self {
            Self::Arrow => "-arrow",
            Self::Claw => "-claw",
            Self::Gunner => "-gunner",
            Self::Harpoon => "-harpoon",
            Self::Falcon => "-falcon",
            Self::Kross => "-kross",
            Self::FlatWing => "-flatwing",
        }
    }

    /// El que se llamaba de otra manera en las versiones de antes.
    pub fn de_antes(nombre: &str) -> Option<Self> {
        match nombre.to_lowercase().as_str() {
            "xwing" => Some(Self::Kross),
            "ala" => Some(Self::FlatWing),
            "flecha" => Some(Self::Arrow),
            "garra" => Some(Self::Claw),
            "bastion" | "bastión" => Some(Self::Gunner),
            "arpon" | "arpón" => Some(Self::Harpoon),
            "halcon" | "halcón" => Some(Self::Falcon),
            _ => None,
        }
    }

    /// La que se llama así, ahora o en las versiones de antes.
    pub fn llamado(nombre: &str) -> Option<Self> {
        (MODELOS.into_iter().find(|m| m.nombre() == nombre)).or_else(|| Self::de_antes(nombre))
    }

    /// Los cañones que se ven en su diseño, en las medidas de sus piezas: de cada uno sale un proyectil en cada
    /// disparo.
    pub fn canones(self) -> &'static [V3] {
        match self {
            // En la punta de cada ala.
            Self::Arrow => &[[0.95, -0.1, 0.55], [-0.95, -0.1, 0.55]],
            // Los dos tubos de cada ala.
            Self::Claw => &[
                [0.68, -0.05, -0.08],
                [-0.68, -0.05, -0.08],
                [0.34, -0.07, -0.45],
                [-0.34, -0.07, -0.45],
            ],
            // Los lanzadores de misiles de sus cajas.
            Self::Gunner => &[
                [0.59, 0.09, -0.36],
                [-0.59, 0.09, -0.36],
                [0.59, -0.05, -0.36],
                [-0.59, -0.05, -0.36],
            ],
            Self::Harpoon => &PUNTAS,
            // El tubo de debajo de cada ala.
            Self::Falcon => &[[0.5, -0.06, -0.42], [-0.5, -0.06, -0.42]],
            // En la punta de cada una de sus cuatro alas.
            Self::Kross => &[
                [0.86, 0.0, -0.4],
                [-0.86, 0.0, -0.4],
                [0.0, 0.7, -0.4],
                [0.0, -0.7, -0.4],
            ],
            // No lleva tubos: en las puntas del ala.
            Self::FlatWing => &[[1.05, 0.08, 0.55], [-1.05, 0.08, 0.55]],
        }
    }

    /// Si su cañón lanza misiles. Hacen lo mismo: solo cambia cómo se ven.
    pub fn con_misiles(self) -> bool {
        self == Self::Gunner
    }

    /// Lo que sobresale tanto del casco que tampoco puede entrar en las paredes.
    fn puntas(self) -> &'static [V3] {
        match self {
            Self::Harpoon => &PUNTAS,
            _ => &[],
        }
    }

    /// La punta del ala derecha, en las medidas de sus piezas: de ella sale la estela, y de la otra.
    pub fn ala(self) -> V3 {
        let puntos = piezas(self).into_iter().flat_map(|(puntos, _)| puntos);
        // La más lejana y, si hay varias, la de más atrás.
        let cuanto = |p: &V3| p[0] + 0.01 * p[2];
        puntos
            .max_by(|a, b| cuanto(a).total_cmp(&cuanto(b)))
            .unwrap_or_default()
    }

    /// El centro de cada motor, por donde salen las llamas, y su radio.
    pub fn motores(self) -> &'static [([f32; 3], f32)] {
        match self {
            Self::Arrow | Self::Kross | Self::FlatWing => {
                &[([0.13, 0.02, 0.5], 0.08), ([-0.13, 0.02, 0.5], 0.08)]
            }
            Self::Claw => &[([0.0, 0.04, 0.74], 0.11)],
            Self::Gunner => &[([0.59, 0.02, 0.62], 0.11), ([-0.59, 0.02, 0.62], 0.11)],
            Self::Harpoon => &[([0.0, 0.02, 0.6], 0.1)],
            Self::Falcon => &[([0.105, 0.05, 0.72], 0.095), ([-0.105, 0.05, 0.72], 0.095)],
        }
    }
}

pub struct Nave {
    /// Hacia dónde tiene lo alto. Los ángulos se cuentan desde ella.
    pub base: Base,
    /// Cada cuántos segundos mira hacia dónde cae.
    pub cada: f32,
    /// Hacia dónde va: el ángulo en horizontal, 0 hacia el fondo, y sobre el horizonte.
    pub rumbo: f32,
    pub alza: f32,
    alabeo: f32,
    /// Lo que le queda de ladeada de cuando se acabó la partida.
    volcada: f32,
    rapidez: f32,
    /// Huecos por segundo que se desliza hacia la derecha.
    deslizar: f32,
    /// Lo que la aparta un golpe, y los segundos que le quedan.
    rebote: (V3, f32),
    aturdida: f32,
    /// Lo que se ha movido de verdad, en huecos por segundo.
    pub velocidad: V3,
    /// Hacia dónde mira lo que ha tocado en este instante, si ha tocado algo.
    pub toca: Option<V3>,
    /// Lo que corre con el turbo, en veces lo que corre al acelerar, mientras empuja.
    pub turbo: Option<f32>,
    /// Lo que sobresale por delante, sin girar y en huecos.
    puntas: Vec<V3>,
}

/// Hacia dónde apunta un ángulo en horizontal y otro sobre el horizonte.
pub fn direccion(rumbo: f32, alza: f32) -> V3 {
    let ((s, c), (sube, llano)) = (rumbo.sin_cos(), alza.sin_cos());
    [s * llano, sube, -c * llano]
}

/// Lo que está ladeado algo que mira a un lado, si su derecha no está en el horizonte.
pub fn ladeo_de(rumbo: f32, frente: V3, derecha: V3) -> f32 {
    let recta = direccion(rumbo + FRAC_PI_2, 0.0);
    escalar(derecha, vectorial(recta, frente)).atan2(escalar(derecha, recta))
}

/// Segundos por delante a los que mira hacia dónde va a tener el casco.
const ANTICIPA: f32 = 0.35;

/// Lo rápido que se endereza lo que acaba la partida ladeado.
pub const ENDEREZA: f32 = 2.5;

/// Lo que falta de una cosa a otra al cabo de un tiempo, si se acerca con esa rapidez.
fn hacia(de: f32, a: f32, rapidez: f32, segundos: f32) -> f32 {
    a + (de - a) * (-rapidez * segundos).exp()
}

impl Nave {
    pub fn new(velocidad: f32) -> Self {
        Self {
            base: Base::RECTA,
            cada: 0.0,
            rumbo: 0.0,
            alza: 0.0,
            alabeo: 0.0,
            volcada: 0.0,
            rapidez: velocidad,
            deslizar: 0.0,
            rebote: ([0.0; 3], 0.0),
            aturdida: 0.0,
            velocidad: [0.0; 3],
            toca: None,
            turbo: None,
            puntas: Vec::new(),
        }
    }

    /// La de un modelo.
    pub fn de(modelo: Modelo, velocidad: f32) -> Self {
        Self {
            puntas: (modelo.puntas().iter()).map(|p| por(*p, TAMANO)).collect(),
            ..Self::new(velocidad)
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
            .luego(self.base.giro())
    }

    /// Hacia dónde mira.
    pub fn frente(&self) -> V3 {
        self.base.hacia(direccion(self.rumbo, self.alza))
    }

    /// Vuelve a contar sus ángulos desde la cubierta, sin dejar de mirar a donde mira. Lo que queda ladeada se le
    /// va pasando.
    pub fn enderezar(&mut self) {
        let (frente, derecha) = (
            self.frente(),
            self.base.hacia(direccion(self.rumbo + FRAC_PI_2, 0.0)),
        );
        [self.rumbo, self.alza] = crate::caza::angulos(frente);
        self.volcada = ladeo_de(self.rumbo, frente, derecha);
        self.base = Base::RECTA;
    }

    /// La pone como diga otro: su rumbo, su alza y su balanceo, y lo que corre.
    pub fn posar(&mut self, [rumbo, alza, alabeo]: [f32; 3], rapidez: f32, segundos: f32) {
        self.volcada = hacia(self.volcada, 0.0, ENDEREZA, segundos);
        (self.rumbo, self.alza, self.alabeo) = (rumbo, alza, alabeo + self.volcada);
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
        // Por fuera mira un poco por delante: así dobla los bordes sin perder de vista el casco.
        let mut mira = desde;
        if !tablero.a_bordo(desde) {
            let delante = suma(desde, por(self.velocidad, ANTICIPA));
            if !tablero.choca(delante) {
                mira = delante;
            }
        }
        (self.base).volando(tablero, mira, segundos, self.cada);
        let vira = gira(self.rumbo, ordenes.frente);
        self.rumbo += vira;
        self.alza += gira(self.alza, ordenes.alza);
        let quiere = if let Some(veces) = self.turbo {
            DEPRISA * veces
        } else if gas > 0.0 {
            DEPRISA
        } else if gas < 0.0 {
            DESPACIO
        } else {
            1.0
        };
        let coge = match self.turbo {
            Some(_) => ARRANCAR,
            None => ACELERAR,
        };
        self.rapidez = hacia(self.rapidez, velocidad * quiere, coge, segundos);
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

        let derecha = self.base.hacia(direccion(self.rumbo + FRAC_PI_2, 0.0));
        let propia = suma(
            por(self.frente(), self.rapidez),
            por(derecha, self.deslizar),
        );
        // Mientras rebota, el motor empuja menos.
        let queda = self.rebote.1 / REBOTANDO;
        let total = suma(por(propia, 1.0 - queda), por(self.rebote.0, queda));
        let paso = por(total, segundos);
        let veces = (largo(paso) / PASO).ceil().max(1.0);
        let giro = self.giro();
        let puntas: Vec<_> = self.puntas.iter().map(|p| giro.girar(*p)).collect();
        let clavada = |en: V3| {
            puntas
                .iter()
                .any(|p| tablero.choca_a_bordo(suma(en, *p)) && tablero.a_bordo(en))
        };
        let choca = |en: V3| tablero.topa(en, CASCO) || clavada(en);
        let (mut sitio, mut golpe) = (desde, None);
        self.toca = None;
        if clavada(sitio) {
            // Al girar ha metido la punta en algo: se echa atrás hasta que sale.
            let atras = |i: i32| resta(sitio, por(self.frente(), i as f32 * 0.05));
            sitio = (1..=18).map(atras).find(|en| !choca(*en)).unwrap_or(sitio);
        }
        // Si ni así sale, que al menos no se quede atascada.
        let metida = clavada(sitio);
        let choca = |en: V3| tablero.topa(en, CASCO) || !metida && clavada(en);
        for _ in 0..veces as usize {
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..3 {
                let mut nuevo = sitio;
                nuevo[eje] += paso[eje] / veces;
                if !choca(nuevo) {
                    sitio = nuevo;
                } else if tablero.dentro(nuevo, CASCO) && total[eje] != 0.0 {
                    // Los límites del tablero solo la paran.
                    let mut normal = [0.0; 3];
                    normal[eje] = -total[eje].signum();
                    self.toca = Some(normal);
                    if total[eje].abs() > DE_FRENTE * velocidad {
                        golpe = Some(normal);
                    }
                }
            }
            // El casco es liso y curvo: la echa hacia fuera, y así resbala por él.
            let radio = if tablero.a_bordo(sitio) {
                CASCO
            } else {
                ALEROS
            };
            for _ in 0..3 {
                let Some((fuera, mete)) = tablero.sale(sitio, radio) else {
                    break;
                };
                let nuevo = suma(sitio, por(fuera, mete.min(PASO)));
                if choca(nuevo) {
                    break;
                }
                sitio = nuevo;
                if escalar(total, fuera) < 0.0 {
                    self.toca = Some(fuera);
                }
                if escalar(total, fuera) < -DE_FRENTE * velocidad {
                    golpe = Some(fuera);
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

/// Lo mismo, pero todo es una sola placa.
fn bloque(anillo: &[V3], puntas: [V3; 2]) -> Parte {
    de_una_pieza(huso(anillo, puntas, [true, true]))
}

fn de_una_pieza((puntos, placas): Parte) -> Parte {
    (puntos, vec![placas.concat()])
}

/// Una cabina: su lado de abajo, que no se ve, no está.
fn cabina(anillo: &[V3], [arriba, abajo]: [V3; 2], entera: bool) -> Parte {
    let mut cabina = huso(anillo, [arriba, abajo], [entera, true]);
    cabina.1.pop();
    cabina
}

/// Un tubo a lo largo, de una sola placa: su centro, dónde empieza y dónde acaba, su radio, y lo que sale la
/// punta de delante.
fn tubo([x, y]: [f32; 2], [desde, hasta]: [f32; 2], radio: f32, morro: f32) -> Parte {
    const LADOS: usize = 6;
    let aro = |z: f32| {
        (0..LADOS).map(move |i| {
            let (s, c) = ((i as f32 + 0.5) * TAU / LADOS as f32).sin_cos();
            [x + radio * c, y + radio * s, z]
        })
    };
    let mut puntos: Vec<V3> = aro(desde).chain(aro(hasta)).collect();
    puntos.extend([[x, y, desde - morro], [x, y, hasta]]);
    let lado = |i: usize| {
        let j = (i + 1) % LADOS;
        [
            [i, j, LADOS + j],
            [i, LADOS + j, LADOS + i],
            [i, j, 2 * LADOS],
            [LADOS + i, LADOS + j, 2 * LADOS + 1],
        ]
    };
    (puntos, vec![(0..LADOS).flat_map(lado).collect()])
}

/// Una caja: dos placas, o una sola.
fn caja([x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2], dos: bool) -> Parte {
    let puntos = [z0, z1].map(|z| [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]);
    let cara = |[a, b, c, d]: [usize; 4]| [[a, b, c], [a, c, d]];
    let arriba = [[3, 2, 6, 7], [1, 2, 6, 5], [0, 1, 2, 3]];
    let abajo = [[0, 1, 5, 4], [0, 3, 7, 4], [4, 5, 6, 7]];
    let placas = [arriba, abajo]
        .map(|caras| caras.into_iter().flat_map(cara).collect())
        .to_vec();
    let partes = (puntos.concat(), placas);
    if dos { partes } else { de_una_pieza(partes) }
}

/// El borde de un ala corta con la punta redonda.
fn ala_redonda([x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2]) -> Vec<V3> {
    const TRAMOS: usize = 5;
    let (centro, radio) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
    (0..=TRAMOS)
        .map(|i| {
            // El seno de media vuelta no es cero justo.
            let (s, c) = (i as f32 * PI / TRAMOS as f32).sin_cos();
            let s = if i == TRAMOS { 0.0 } else { s };
            [
                x0 + (x1 - x0) * s.powf(0.8),
                y0 + (y1 - y0) * s,
                centro - radio * c,
            ]
        })
        .collect()
}

/// Las mismas piezas al otro lado.
fn a_los_dos_lados(partes: &mut Vec<Parte>, unas: Vec<Parte>) {
    let otras = unas.iter().map(|(puntos, placas)| {
        let puntos = puntos.iter().map(|[x, y, z]| [-x, *y, *z]).collect();
        (puntos, placas.clone())
    });
    let otras: Vec<_> = otras.collect();
    partes.extend(unas);
    partes.extend(otras);
}

/// Las piezas de una nave, de unos dos de largo y mirando hacia -z. Todas tienen veinte placas.
pub fn piezas(modelo: Modelo) -> Vec<Parte> {
    let mut partes = Vec::new();
    match modelo {
        // Un caza en flecha, con dos aletas.
        Modelo::Arrow => {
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
        // Un caza con las alas cortas en flecha y dos cañones en cada una.
        Modelo::Claw => {
            partes.push(huso(
                &[
                    [0.0, -0.05, -1.0],
                    [0.22, 0.0, -0.05],
                    [0.14, 0.02, 0.6],
                    [-0.14, 0.02, 0.6],
                    [-0.22, 0.0, -0.05],
                ],
                [[0.0, 0.22, 0.12], [0.0, -0.16, 0.1]],
                [false, true],
            ));
            partes.push(cabina(
                &[
                    [0.0, 0.02, -0.72],
                    [0.1, 0.09, -0.3],
                    [0.0, 0.2, 0.05],
                    [-0.1, 0.09, -0.3],
                ],
                [[0.0, 0.24, -0.28], [0.0, 0.05, -0.3]],
                false,
            ));
            partes.push(tubo([0.0, 0.04], [0.5, 0.74], 0.11, 0.0));
            partes.push(bloque(
                &[[0.0, 0.18, 0.2], [0.0, 0.46, 0.66], [0.0, 0.12, 0.56]],
                [[0.035, 0.22, 0.46], [-0.035, 0.22, 0.46]],
            ));
            let ala = huso(
                &[
                    [0.14, 0.0, -0.28],
                    [0.74, -0.05, 0.46],
                    [0.62, -0.05, 0.6],
                    [0.14, 0.0, 0.4],
                ],
                [[0.3, 0.08, 0.18], [0.3, -0.07, 0.18]],
                [true, true],
            );
            let canones = [
                tubo([0.34, -0.07], [-0.45, 0.12], 0.035, 0.0),
                tubo([0.68, -0.05], [-0.08, 0.5], 0.035, 0.0),
            ];
            a_los_dos_lados(&mut partes, [vec![ala], canones.to_vec()].concat());
        }
        // Dos grandes cajas con misiles y motores, unidas a un fuselaje corto.
        Modelo::Gunner => {
            partes.push(huso(
                &[
                    [0.0, -0.06, -1.0],
                    [0.2, 0.0, -0.05],
                    [0.0, 0.02, 0.72],
                    [-0.2, 0.0, -0.05],
                ],
                [[0.0, 0.2, 0.12], [0.0, -0.15, 0.1]],
                [false, true],
            ));
            partes.push(cabina(
                &[
                    [0.0, 0.01, -0.74],
                    [0.09, 0.08, -0.32],
                    [0.0, 0.18, 0.0],
                    [-0.09, 0.08, -0.32],
                ],
                [[0.0, 0.23, -0.3], [0.0, 0.05, -0.3]],
                true,
            ));
            let lado = vec![
                caja([0.44, 0.74], [-0.13, 0.17], [-0.16, 0.62], true),
                tubo([0.59, 0.09], [-0.2, -0.16], 0.055, 0.16),
                tubo([0.59, -0.05], [-0.2, -0.16], 0.055, 0.16),
                caja([0.1, 0.44], [-0.03, 0.07], [0.12, 0.36], false),
                bloque(
                    &[[0.6, 0.17, 0.02], [0.68, 0.6, 0.6], [0.6, 0.17, 0.5]],
                    [[0.655, 0.29, 0.38], [0.595, 0.29, 0.38]],
                ),
                bloque(
                    &[[0.6, -0.13, 0.02], [0.68, -0.52, 0.56], [0.6, -0.13, 0.5]],
                    [[0.655, -0.25, 0.38], [0.595, -0.25, 0.38]],
                ),
            ];
            a_los_dos_lados(&mut partes, lado);
        }
        // Dos brazos muy largos hacia delante, y las alas cortas y redondas.
        Modelo::Harpoon => {
            partes.push(huso(
                &[
                    [0.19, 0.0, 0.12],
                    [0.0, 0.19, 0.12],
                    [-0.19, 0.0, 0.12],
                    [0.0, -0.17, 0.12],
                ],
                [[0.0, 0.0, -0.55], [0.0, 0.02, 0.74]],
                [false, false],
            ));
            partes.push(cabina(
                &[
                    [0.0, 0.03, -0.45],
                    [0.08, 0.07, -0.2],
                    [0.0, 0.17, 0.02],
                    [-0.08, 0.07, -0.2],
                ],
                [[0.0, 0.18, -0.2], [0.0, 0.05, -0.2]],
                true,
            ));
            partes.push(bloque(
                &[
                    [-0.06, -0.2, 0.1],
                    [0.06, -0.2, 0.1],
                    [0.05, -0.3, -0.35],
                    [0.0, -0.24, -1.4],
                    [-0.05, -0.3, -0.35],
                ],
                [[0.0, -0.2, -0.35], [0.0, -0.37, -0.25]],
            ));
            let mut lado = vec![
                bloque(
                    &[
                        [0.1, 0.05, -0.02],
                        [0.44, 0.13, -0.08],
                        [0.5, 0.13, 0.16],
                        [0.1, 0.05, 0.32],
                    ],
                    [[0.28, 0.15, 0.1], [0.28, 0.03, 0.1]],
                ),
                huso(
                    &[
                        [0.5, 0.13, 0.16],
                        [0.58, 0.12, -0.25],
                        [0.44, 0.03, -1.4],
                        [0.44, 0.12, -0.3],
                        [0.4, 0.12, -0.05],
                    ],
                    [[0.5, 0.18, -0.2], [0.5, 0.06, -0.2]],
                    [true, true],
                ),
            ];
            lado.extend([[0.08, 0.3], [-0.07, -0.27]].map(|alto| {
                let medio = (alto[0] + alto[1]) / 2.0;
                bloque(
                    &ala_redonda([0.08, 0.44], alto, [0.04, 0.66]),
                    [[0.23, medio + 0.05, 0.36], [0.28, medio - 0.05, 0.36]],
                )
            }));
            a_los_dos_lados(&mut partes, lado);
        }
        // Ancho y macizo, con las alas en flecha y los dos motores juntos.
        Modelo::Falcon => {
            partes.push(huso(
                &[
                    [0.0, -0.05, -0.9],
                    [0.32, 0.0, -0.3],
                    [0.4, 0.0, 0.25],
                    [0.2, 0.02, 0.62],
                    [-0.2, 0.02, 0.62],
                    [-0.4, 0.0, 0.25],
                    [-0.32, 0.0, -0.3],
                ],
                [[0.0, 0.24, 0.1], [0.0, -0.18, 0.05]],
                [false, true],
            ));
            partes.push(cabina(
                &[
                    [0.0, 0.03, -0.62],
                    [0.11, 0.09, -0.38],
                    [0.0, 0.17, -0.14],
                    [-0.11, 0.09, -0.38],
                ],
                [[0.0, 0.24, -0.36], [0.0, 0.06, -0.38]],
                false,
            ));
            let ala = huso(
                &[
                    [0.3, 0.0, -0.32],
                    [0.92, -0.03, 0.44],
                    [0.84, -0.03, 0.66],
                    [0.3, 0.0, 0.42],
                ],
                [[0.5, 0.09, 0.16], [0.5, -0.07, 0.16]],
                [true, true],
            );
            let lado = vec![
                ala,
                tubo([0.105, 0.05], [0.42, 0.72], 0.095, 0.0),
                tubo([0.5, -0.06], [-0.42, 0.05], 0.035, 0.0),
            ];
            a_los_dos_lados(&mut partes, lado);
        }
        // Un fuselaje largo con cuatro alas en cruz y un cañón en cada punta.
        Modelo::Kross => {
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
            for ([c, s], largo) in [
                ([1.0, 0.0], 0.86),
                ([0.0, 1.0], 0.7),
                ([-1.0, 0.0], 0.86),
                ([0.0, -1.0], 0.7),
            ] {
                let en = |[x, y, z]: V3| [x * c - y * s, x * s + y * c, z];
                let medio = 0.42 * largo / 0.86;
                partes.push(huso(
                    &[
                        [0.08, 0.0, -0.05],
                        [largo, 0.0, 0.3],
                        [largo, 0.0, 0.5],
                        [0.08, 0.0, 0.6],
                    ]
                    .map(en),
                    [[medio, 0.055, 0.32], [medio, -0.055, 0.32]].map(en),
                    [true, true],
                ));
                partes.push(bloque(
                    &[
                        [largo + 0.05, 0.0, 0.35],
                        [largo, 0.05, 0.35],
                        [largo - 0.05, 0.0, 0.35],
                        [largo, -0.05, 0.35],
                    ]
                    .map(en),
                    [[largo, 0.0, -0.4], [largo, 0.0, 0.62]].map(en),
                ));
            }
        }
        // Un ala volante, ancha y baja, con la cabina encima y dos aletas detrás.
        Modelo::FlatWing => {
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
            partes.push(cabina(
                &[
                    [0.0, 0.06, -0.5],
                    [0.13, 0.12, -0.05],
                    [0.0, 0.18, 0.3],
                    [-0.13, 0.12, -0.05],
                ],
                [[0.0, 0.32, -0.05], [0.0, 0.05, -0.05]],
                false,
            ));
            pareja(
                &mut partes,
                &[[0.1, 0.1, 0.12], [0.22, 0.5, 0.44], [0.1, 0.01, 0.43]],
                [[0.165, 0.2, 0.34], [0.1, 0.22, 0.34]],
                [true, true],
            );
        }
    }
    partes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solido::{Forma, Solido};

    #[test]
    fn las_siete_naves_tienen_veinte_placas_y_son_simetricas() {
        for cual in MODELOS {
            let forma = Forma::nave(&piezas(cual));
            let nave = Solido::new(forma, 1.0);
            assert_eq!(nave.total(), 20, "{cual:?}");
            let puntos: Vec<V3> = piezas(cual).into_iter().flat_map(|p| p.0).collect();
            for [x, y, z] in &puntos {
                let otro = |p: &V3| largo(resta(*p, [-x, *y, *z])) < 1e-4;
                assert!(puntos.iter().any(otro), "{cual:?} {x} {y} {z}");
                // El morro, hacia -z, y caben en los túneles. Lo que sale más, no entra en las paredes.
                let sale = cual
                    .puntas()
                    .iter()
                    .any(|p| largo(resta(*p, [*x, *y, *z])) < 1e-4);
                assert!((z.abs() <= 1.0 || sale) && x.abs() * TAMANO < 1.0);
            }
        }
    }
}
