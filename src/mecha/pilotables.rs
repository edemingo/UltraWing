//! Los cuatro mechas que maneja el jugador: sus diseños y cómo mueven el cuerpo. Andan, se deslizan y vuelan con los
//! repulsores de la espalda, y apuntan con los cañones de los hombros y con las armas de los brazos.

mod bruiser;
mod bullhorn;
mod dibujo;
mod rampart;
mod warden;

use super::{Doblez, Ejes, Hueso, Muelle, Ruido, arrimo, doblar, entre, faldon, mezcla};
use super::{piezas::*, recortar, suave};
use crate::armas::Arma;
use crate::mates::*;
use crate::solido::Forma;
use dibujo::Esqueleto;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Lo que miden, en veces su modelo: de pie, 1,6 huecos, como los mechas enemigos.
pub const TAMANO: f32 = 0.78;
/// Lo que hay de los pies a su centro, y hasta lo alto de la cabeza.
pub const CENTRO: f32 = 0.8;
pub const ALTO: f32 = 1.6;
/// El hueso de los cañones que giran, detrás de los de los demás mechas.
pub const GIRA: usize = HUESOS;
pub const SUS_HUESOS: usize = HUESOS + 1;
/// Lo que pierden con los impactos: el pecho, la espalda, los brazos, las piernas y las armas.
pub const PLACAS: usize = 6;

/// Segundos que se queda con el arma en alto después de disparar.
const EN_ALTO: f32 = 1.6;
/// Lo más que se tuerce el torso sobre las piernas, parado, y lo que se apartan ellas de la mira al andar de lado.
const TORCER: f32 = 0.7;
const DE_LADO: f32 = 1.05;
/// Lo que se adelanta y se atrasa un pie como mucho en cada paso, en veces lo que mide la pierna.
const ZANCADA: f32 = 1.12;
/// Lo más que se avanza de una vez, en segundos: los muelles se descontrolarían.
const TROZO: f32 = 1.0 / 60.0;

/// Cómo lleva un hueso: lo que sube, lo que se abre a la izquierda y hacia dónde gira.
type Angulos = [f32; 3];

/// Cómo pone los brazos y los cañones: el brazo y el antebrazo de la derecha y de la izquierda, y los cañones.
struct Postura {
    brazos: [[Angulos; 2]; 2],
    canones: [Angulos; 2],
}

/// Lo que distingue a un mecha de otro.
pub struct Molde {
    esqueleto: fn() -> Esqueleto,
    piezas: fn() -> Vec<Pieza>,
    /// Los de sus tonos, en su orden. El primero es el general; del segundo, lo que se aclara el general si sale de él.
    tonos: [u32; TONOS],
    aclara: Option<f32>,
    /// Los brazos que llevan un arma.
    armados: [bool; 2],
    /// Si lleva los cañones plegados a la espalda: lo que se levantan para disparar por encima de los hombros.
    plegados: Option<[V3; 2]>,
    descansa: Postura,
    apunta: Postura,
    /// Lo graves que suenan sus pasos.
    pub tono: f32,
}

/// Los colores con los que salen, y los de sus aristas.
pub const COLORES: [[u32; 2]; 4] = [
    [0x444C58, 0x24272C],
    [0x9E2A35, 0x24272C],
    [0xD8B41C, 0x24272C],
    [0x459C52, 0x24272C],
];

pub static MOLDES: [Molde; 4] = [
    Molde {
        esqueleto: bullhorn::e,
        piezas: bullhorn::piezas,
        tonos: [
            0x444C58, 0x59626E, 0x25272C, 0x131417, 0x6C7078, 0xC4F0FF, 0xE2401F, 0xFF4A1E,
            0x85888F,
        ],
        aclara: Some(0.11),
        armados: [false, true],
        plegados: Some([[0.16, 0.24, 0.02], [0.0, 0.24, 0.05]]),
        descansa: Postura {
            brazos: [
                [[-0.1, 0.24, 0.0], [0.35, -0.1, 0.0]],
                [[0.12, -0.2, 0.1], [0.55, 0.24, 0.1]],
            ],
            canones: [[0.25, -0.12, 0.0], [0.25, 0.3, 0.0]],
        },
        apunta: Postura {
            brazos: [
                [[-0.1, 0.25, 0.0], [0.5, 0.0, 0.0]],
                [[0.5, -0.12, 0.0], [1.0, 0.05, 0.0]],
            ],
            canones: [[-1.55, 0.0, 0.0]; 2],
        },
        tono: 0.95,
    },
    Molde {
        esqueleto: bruiser::e,
        piezas: bruiser::piezas,
        tonos: [
            0x9E2A35, 0xD9DCE0, 0x303338, 0x484C53, 0x0D0E10, 0x8FE2FA, 0x245A99, 0xFFC24A,
            0xB07F3C,
        ],
        aclara: None,
        armados: [true, true],
        plegados: None,
        descansa: Postura {
            brazos: [
                [[-0.16, 0.42, 0.0], [0.5, -0.2, 0.2]],
                [[0.02, -0.42, 0.0], [0.4, 0.22, -0.35]],
            ],
            canones: [[0.24, 0.0, 0.08]; 2],
        },
        apunta: Postura {
            brazos: [
                [[0.5, 0.15, 0.0], [1.05, 0.0, 0.0]],
                [[0.5, -0.15, 0.0], [1.05, 0.0, 0.0]],
            ],
            canones: [[0.0; 3]; 2],
        },
        tono: 1.05,
    },
    Molde {
        esqueleto: rampart::e,
        piezas: rampart::piezas,
        tonos: [
            0xD8B41C, 0xEBD35A, 0x303238, 0x4C5057, 0x0D0E10, 0xC4F0FF, 0x484B53, 0xFF2418,
            0x7E828A,
        ],
        aclara: Some(0.35),
        armados: [true, false],
        plegados: None,
        descansa: Postura {
            brazos: [
                [[-0.08, 0.3, 0.0], [0.62, -0.22, -0.1]],
                [[0.0, -0.36, 0.0], [0.3, 0.2, -0.2]],
            ],
            canones: [[0.12, 0.0, 0.05]; 2],
        },
        apunta: Postura {
            brazos: [
                [[0.5, 0.12, 0.0], [1.05, 0.0, 0.0]],
                [[0.0, -0.3, 0.0], [0.5, 0.1, 0.0]],
            ],
            canones: [[0.0; 3]; 2],
        },
        tono: 0.8,
    },
    Molde {
        esqueleto: warden::e,
        piezas: warden::piezas,
        tonos: [
            0x459C52, 0x7CC285, 0x33373B, 0x565C62, 0x0D0E10, 0xC4F0FF, 0x7E888F, 0xFF2A18,
            0x9AA0A5,
        ],
        aclara: Some(0.3),
        armados: [true, false],
        plegados: None,
        descansa: Postura {
            brazos: [
                [[-0.12, 0.3, 0.0], [0.62, -0.18, -0.1]],
                [[0.0, -0.38, 0.0], [0.28, 0.22, -0.2]],
            ],
            canones: [[0.06, 0.0, 0.1]; 2],
        },
        apunta: Postura {
            brazos: [
                [[0.5, 0.12, 0.0], [1.05, 0.0, 0.0]],
                [[0.0, -0.3, 0.0], [0.5, 0.1, 0.0]],
            ],
            canones: [[0.0; 3]; 2],
        },
        tono: 1.1,
    },
];

/// Lo que se mide una vez de las piezas de un mecha.
struct Medidas {
    piezas: Vec<Pieza>,
    /// Cada hueso, de pie y estirado, sin escalar.
    sitios: [V3; HUESOS],
    /// Los largos del muslo y de la espinilla, y del tobillo a la suela, a su tamaño.
    pierna: [f32; 2],
    suela: f32,
    /// Las bocas de los dos cañones y de las armas de los brazos, desde su hueso.
    bocas: [V3; 4],
    /// Los repulsores, desde el torso: su centro y hacia dónde echan la luz.
    repulsores: [[V3; 2]; 2],
    /// El eje de los cañones que giran, desde el antebrazo.
    eje: V3,
}

/// Los huesos de las bocas, en su orden.
const CON_BOCA: [usize; 4] = [CANON, TUBO, ANTEBRAZO, ANTEBRAZO + 1];

fn puntos<'a>(
    piezas: &'a [Pieza],
    vale: impl Fn(&Pieza) -> bool + 'a,
) -> impl Iterator<Item = V3> + 'a {
    (piezas.iter().filter(move |p| vale(p)))
        .flat_map(|p| &p.triangulos)
        .flat_map(|t| t.0)
}

fn centro_de(puntos: impl Iterator<Item = V3>) -> V3 {
    let (total, cuantos) = puntos.fold(([0.0; 3], 0), |(t, n), p| (suma(t, p), n + 1));
    por(total, 1.0 / cuantos.max(1) as f32)
}

impl Medidas {
    fn new(molde: &Molde) -> Self {
        let (e, piezas) = ((molde.esqueleto)(), (molde.piezas)());
        let sitios: [V3; HUESOS] = std::array::from_fn(|h| {
            let ([x, y, z], s) = e.sitio(h);
            [s * x, y, -z]
        });
        let mide = |a: usize, b: usize| TAMANO * largo(resta(sitios[a], sitios[b]));
        let suela = puntos(&piezas, |p| p.hueso == PIE).fold(0.0f32, |m, p| m.min(p[1]));
        let bocas = CON_BOCA.map(|hueso| {
            // Los cañones miran hacia delante; plegados, hacia arriba. Las armas de los brazos, hacia abajo.
            let (eje, signo) = match hueso {
                CANON | TUBO if molde.plegados.is_some() => (1, 1.0),
                CANON | TUBO => (2, -1.0),
                _ => (1, -1.0),
            };
            let suyas = |p: &Pieza| p.hueso == hueso || p.hueso == GIRA && hueso == ANTEBRAZO + 1;
            let punta = puntos(&piezas, suyas).fold(f32::MIN, |m, p| m.max(signo * p[eje]));
            centro_de(puntos(&piezas, suyas).filter(|p| signo * p[eje] > punta - 0.02))
        });
        let repulsores = [1.0, -1.0].map(|lado| {
            let detras = |p: &Pieza| {
                let [x, _, z] = centro_de(p.triangulos.iter().flat_map(|t| t.0));
                p.hueso == TORSO && p.tono == Tono::Luz && z > 0.08 && x * lado > 0.02
            };
            let hacia = (piezas.iter().filter(|p| detras(p)))
                .flat_map(|p| &p.triangulos)
                .map(|([a, b, c], _)| vectorial(resta(*b, *a), resta(*c, *a)))
                .filter(|n| n[2] > 0.0)
                .fold([0.0; 3], suma);
            [centro_de(puntos(&piezas, detras)), unitario(hacia)]
        });
        let eje = centro_de(puntos(&piezas, |p| p.hueso == GIRA));
        Self {
            pierna: [mide(MUSLO, TIBIA), mide(TIBIA, PIE)],
            suela: -suela * TAMANO,
            sitios,
            bocas,
            repulsores,
            eje,
            piezas,
        }
    }

    /// La cadera, de pie, con las rodillas un poco dobladas.
    fn cadera(&self) -> f32 {
        0.965 * (self.pierna[0] + self.pierna[1]) + self.suela
    }
}

fn medidas(cual: usize) -> &'static Medidas {
    static TODAS: [OnceLock<Medidas>; 4] = [const { OnceLock::new() }; 4];
    TODAS[cual].get_or_init(|| Medidas::new(&MOLDES[cual]))
}

/// Si un arma dispara por los cañones de los hombros, y no por las de los brazos: las gordas. El tridente, por todas.
pub fn de_hombros(arma: Arma) -> bool {
    matches!(arma, Arma::Canon | Arma::Bombas)
}

pub fn cuantas_bocas(cual: usize, de_hombros: bool) -> usize {
    match de_hombros {
        true => 2,
        false => MOLDES[cual].armados.into_iter().filter(|a| *a).count(),
    }
}

/// Las piezas de uno.
pub fn piezas(cual: usize) -> &'static [Pieza] {
    &medidas(cual).piezas
}

/// Los colores de sus tonos, con su brillo, según el general.
pub fn tonos(cual: usize, color: V3, brillo: f32) -> [f32; 4 * TONOS] {
    let molde = &MOLDES[cual];
    let rgb = |c: u32| [16, 8, 0].map(|bits| (c >> bits & 0xFF) as f32 / 255.0);
    let mut tonos = [0.0; 4 * TONOS];
    for (i, suyos) in tonos.chunks_exact_mut(4).enumerate() {
        let ([r, g, b], brillo) = match i {
            0 => (color, 0.9 * brillo),
            1 => match molde.aclara {
                Some(t) => (mezcla(color, [1.0; 3], t), 0.9 * brillo),
                None => (rgb(molde.tonos[1]), 0.9 * brillo),
            },
            i if i == Tono::Luz as usize => (rgb(molde.tonos[i]), 1.4),
            i if i == Tono::Ojo as usize => (rgb(molde.tonos[i]), 1.3),
            i => (rgb(molde.tonos[i]), 0.9),
        };
        suyos.copy_from_slice(&[r, g, b, brillo]);
    }
    tonos
}

/// Lo que cuenta para los impactos: dónde está cada placa, de pie, y hacia dónde mira.
pub fn forma() -> Forma {
    let placas: [(V3, V3); PLACAS] = [
        ([0.0, 0.35, -0.25], [0.0, 0.2, -1.0]),
        ([0.45, 0.25, 0.0], [1.0, 0.0, 0.0]),
        ([0.0, 0.35, 0.25], [0.0, 0.2, 1.0]),
        ([-0.45, 0.25, 0.0], [-1.0, 0.0, 0.0]),
        ([0.0, -0.45, -0.1], [0.0, -1.0, -0.3]),
        ([0.0, 0.75, 0.0], [0.0, 1.0, 0.0]),
    ];
    Forma::de_placas(
        (placas.into_iter())
            .map(|(c, n)| (vec![vec![c; 3]], n))
            .collect(),
    )
}

/// Lo que hace con el cuerpo en un instante. Las direcciones, con lo alto hacia arriba y el frente hacia -z.
#[derive(Clone, Copy, Debug, Default)]
pub struct Animo {
    /// Hacia dónde va, en huecos por segundo.
    pub va: V3,
    /// Hacia dónde apunta, en horizontal y sobre el horizonte.
    pub mira: [f32; 2],
    /// Si tiene los pies en algo, y si se desliza con los repulsores sin despegarse.
    pub pisa: bool,
    pub patina: bool,
    /// La fuerza de los repulsores: 1 es la de siempre.
    pub empuja: f32,
    /// Lo que se tiende para volar lejos, y lo que se agacha, de 0 a 1.
    pub tendido: f32,
    pub agacha: f32,
    /// Si el arma elegida va en los hombros.
    pub de_hombros: bool,
}

/// Uno de los cuatro, con el cuerpo en marcha.
#[derive(Clone)]
pub struct Animado {
    cual: usize,
    reloj: f32,
    /// Hacia dónde van las piernas; 0 es hacia -z.
    rumbo: f32,
    girando: bool,
    de_espaldas: bool,
    velocidad: V3,
    /// Por dónde va de los dos pasos, de 0 a 1, y cuánto anda: parado, 0.
    fase: f32,
    anda: f32,
    /// Cuánto va por el aire, deslizándose y tendido, de 0 a 1.
    aire: f32,
    patina: f32,
    /// Lo que mide cada paso, y hacia dónde.
    paso: V3,
    tendido: f32,
    inclina: f32,
    ladea: f32,
    hunde: Muelle,
    dobleces: [Doblez; 2],
    /// Cuánto levanta cada arma: los cañones y los brazos. Y los segundos desde el último disparo de cada una.
    levanta: [f32; 2],
    disparo: [f32; 2],
    /// Lo que han girado los cañones del brazo, y lo deprisa que van.
    giran: [f32; 2],
    /// La fuerza de los repulsores.
    pub chorro: f32,
    pub ruidos: Vec<Ruido>,
    huesos: [Hueso; SUS_HUESOS],
}

impl Animado {
    pub fn new(cual: usize, rumbo: f32) -> Self {
        let mut nuevo = Self {
            cual,
            reloj: 0.0,
            rumbo,
            girando: false,
            de_espaldas: false,
            velocidad: [0.0; 3],
            fase: 0.0,
            anda: 0.0,
            aire: 0.0,
            patina: 0.0,
            paso: [0.0; 3],
            tendido: 0.0,
            inclina: 0.0,
            ladea: 0.0,
            hunde: Muelle::default(),
            dobleces: [Doblez::default(); 2],
            levanta: [0.0; 2],
            disparo: [f32::INFINITY; 2],
            giran: [0.0; 2],
            chorro: 0.0,
            ruidos: Vec::new(),
            huesos: [(Ejes::rumbo(rumbo), [0.0; 3]); SUS_HUESOS],
        };
        nuevo.avanzar(
            TROZO,
            &Animo {
                mira: [rumbo, 0.0],
                pisa: true,
                ..Animo::default()
            },
        );
        nuevo
    }

    /// Los huesos, desde el suelo que tiene bajo el centro.
    pub fn huesos(&self) -> &[Hueso; SUS_HUESOS] {
        &self.huesos
    }

    pub fn tono(&self) -> f32 {
        MOLDES[self.cual].tono
    }

    /// Las bocas de un arma: las de los hombros, o las de los brazos que llevan algo.
    pub fn bocas(&self, de_hombros: bool) -> Vec<V3> {
        let (suyas, armados) = (medidas(self.cual), MOLDES[self.cual].armados);
        (0..4)
            .filter(|i| match de_hombros {
                true => *i < 2,
                false => *i >= 2 && armados[*i - 2],
            })
            .map(|i| super::llevar(&self.huesos[CON_BOCA[i]], suyas.bocas[i], TAMANO))
            .collect()
    }

    /// Los repulsores: dónde están, y hacia dónde echan la luz.
    pub fn repulsores(&self) -> [[V3; 2]; 2] {
        medidas(self.cual).repulsores.map(|[sitio, hacia]| {
            let hueso = &self.huesos[TORSO];
            // En el suelo la echan hacia atrás; por el aire, hacia los pies.
            let hacia = unitario(suma(hacia, [0.0, -2.2 * self.aire, -0.3 * self.aire]));
            [super::llevar(hueso, sitio, TAMANO), hueso.0.llevar(hacia)]
        })
    }

    /// Acaba de disparar con una de sus armas.
    pub fn dispara(&mut self, de_hombros: bool) {
        self.disparo[!de_hombros as usize] = 0.0;
    }

    /// Cae de pie, a una velocidad.
    pub fn caer(&mut self, rapidez: f32) {
        self.hunde.1 -= (0.62 * rapidez).min(4.2);
        self.ruidos.push(Ruido::Cae);
    }

    pub fn avanzar(&mut self, segundos: f32, animo: &Animo) {
        let trozos = (segundos / TROZO).ceil().max(1.0);
        for _ in 0..trozos as usize {
            self.un_trozo(segundos / trozos, animo);
        }
    }

    fn un_trozo(&mut self, segundos: f32, animo: &Animo) {
        self.reloj += segundos;
        let tira = |de: f32, a: f32, prisa: f32| de + (a - de) * arrimo(prisa, segundos);
        let si = |b: bool| b as u8 as f32;
        self.velocidad = mezcla(self.velocidad, animo.va, arrimo(11.0, segundos));
        let [vx, _, vz] = self.velocidad;
        let rapidez = vx.hypot(vz);
        let [mira, alza] = animo.mira;

        // Las piernas van hacia donde se mueve, sin apartarse mucho de la mira; parado, la siguen a trechos.
        let mut quiere = self.rumbo;
        if !animo.pisa || animo.tendido > 0.0 {
            quiere = mira;
            self.girando = false;
        } else if rapidez > 0.35 {
            let va = recortar(vx.atan2(-vz) - mira);
            self.de_espaldas = va.abs() > if self.de_espaldas { 1.5 } else { 1.9 };
            let va = if self.de_espaldas {
                recortar(va + PI)
            } else {
                va
            };
            quiere = mira + va.clamp(-DE_LADO, DE_LADO);
            self.girando = false;
        } else {
            let falta = recortar(mira - self.rumbo).abs();
            self.girando = falta > if self.girando { 0.06 } else { TORCER };
            if self.girando {
                quiere = mira;
            }
        }
        let falta = recortar(quiere - self.rumbo);
        let prisa = if self.girando { 4.2 } else { 8.0 };
        self.rumbo = recortar(
            self.rumbo
                + (falta * arrimo(14.0, segundos)).clamp(-prisa * segundos, prisa * segundos),
        );

        self.aire = tira(
            self.aire,
            si(!animo.pisa),
            if animo.pisa { 16.0 } else { 9.0 },
        );
        self.patina = tira(self.patina, si(animo.patina), 7.0);
        self.tendido = tira(self.tendido, animo.tendido, 5.0);
        let andando = animo.pisa && !animo.patina && (rapidez > 0.3 || self.girando);
        self.anda = tira(self.anda, si(andando), 9.0);
        self.chorro = tira(self.chorro, animo.empuja, 13.0);

        // Cada paso, más corto y más seguido cuanto más corre.
        let medidas = medidas(self.cual);
        let pata = medidas.pierna[0] + medidas.pierna[1];
        let corre = ((rapidez - 0.5) / 4.5).clamp(0.0, 1.0);
        let periodo = if self.girando {
            0.62
        } else {
            entre(0.95, 0.5, corre)
        };
        let antes = self.fase;
        if andando || self.anda > 0.05 {
            self.fase = (self.fase + segundos / periodo).rem_euclid(1.0);
        }
        // La parte de la vuelta que cada pie está en el suelo: la que aguanta la pierna.
        let pisa = (ZANCADA * pata / (rapidez * periodo).max(1e-3)).clamp(0.28, 0.6);
        let largo_paso = rapidez * periodo * pisa;
        if andando {
            for i in 0..2 {
                let suya = |f: f32| (f + 0.5 * i as f32).rem_euclid(1.0);
                if suya(self.fase) < suya(antes) && self.anda > 0.4 {
                    self.ruidos.push(Ruido::Pisa);
                }
            }
        }

        let giro = Ejes::rumbo(self.rumbo);
        let [lado, _, atras] = giro.traer(self.velocidad);
        let volando = self.aire * (1.0 - self.tendido);
        let inclina = -0.03 * -atras * (1.0 - self.patina) * (1.0 - volando)
            - 0.34 * self.patina
            - (0.055 * -atras).clamp(-0.25, 0.42) * volando
            - 1.2 * self.tendido
            - 0.45 * animo.agacha;
        self.inclina = tira(self.inclina, inclina, 7.0);
        let ladea = -(0.05 * lado).clamp(-0.3, 0.3) * (volando + self.patina).min(1.0);
        self.ladea = tira(self.ladea, ladea, 6.0);
        (self.hunde).avanzar(segundos, [150.0, 17.0], -0.3 * animo.agacha * pata, 0.0);
        self.hunde.0 = self.hunde.0.clamp(-0.42 * pata, 0.05);

        // Cuánto levanta cada arma.
        for (i, hace) in self.disparo.iter_mut().enumerate() {
            *hace += segundos;
            let elegida = animo.de_hombros == (i == 0);
            let arriba = match i {
                0 => elegida || *hace < EN_ALTO,
                _ => *hace < EN_ALTO,
            };
            let prisa = if *hace < 0.3 { 26.0 } else { 7.0 };
            self.levanta[i] += (si(arriba) - self.levanta[i]) * arrimo(prisa, segundos);
        }
        let quiere = if self.disparo[1] < 0.35 { 34.0 } else { 0.0 };
        self.giran[1] = tira(self.giran[1], quiere, 5.0);
        self.giran[0] = (self.giran[0] + self.giran[1] * segundos).rem_euclid(TAU);

        // Los pies.
        let bota = (2.0 * TAU * self.fase).cos() * self.anda * entre(0.018, 0.045, corre);
        let baja = self.anda * entre(0.01, 0.05, corre) + 0.1 * self.patina + 0.03 * self.aire;
        let respira = 0.006 * (1.7 * self.reloj).sin() * (1.0 - self.anda);
        let mut alto = medidas.cadera() - baja + bota + respira + self.hunde.0;
        // Al dejar de andar, el paso se queda como estaba y se apaga: si no, los pies darían un tirón.
        if andando {
            let paso = por(unitario([vx, 0.0, vz]), largo_paso);
            self.paso = mezcla(self.paso, paso, arrimo(24.0, segundos));
        }
        let cadera = medidas.sitios[MUSLO][0] * TAMANO;
        let abre = cadera + 0.1;
        let mut pies = [([0.0; 3], 0.0); 2];
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let quieto =
                giro.llevar([s * abre, medidas.suela, 0.05 - s * 0.09 * (1.0 - self.anda)]);
            let suya = (self.fase + 0.5 * i as f32).rem_euclid(1.0);
            let (avanza, alza, cabeceo) = if suya < pisa {
                let t = suya / pisa;
                (
                    0.5 - t,
                    0.0,
                    0.22 * (1.0 - 5.0 * t).max(0.0) - 0.4 * (4.0 * t - 3.0).max(0.0),
                )
            } else {
                let t = (suya - pisa) / (1.0 - pisa);
                let sube = (PI * t).sin();
                let cabeceo = 0.22 * (4.0 * t - 3.0).max(0.0) - 0.75 * (PI * t.sqrt()).sin();
                (suave(t) - 0.5, sube * entre(0.1, 0.25, corre), cabeceo)
            };
            // Parado, el que gira levanta los pies, sin moverlos de debajo.
            let anda = suma(
                por(self.paso, avanza * self.anda),
                [0.0, alza * self.anda, 0.0],
            );
            let vuelta = if self.de_espaldas { -0.5 } else { 1.0 };
            let marcha = cabeceo * self.anda * corre.max(0.35) * vuelta;
            // Deslizándose, uno delante y otro detrás, casi sin tocar.
            let desliza = giro.llevar([
                s * (abre + 0.03),
                medidas.suela + 0.06 + if s > 0.0 { 0.0 } else { 0.1 },
                if s > 0.0 { -0.3 } else { 0.36 },
            ]);
            let sitio = mezcla(suma(quieto, anda), desliza, self.patina);
            let cabeceo = entre(marcha, if s > 0.0 { 0.12 } else { -0.6 }, self.patina);
            pies[i] = (sitio, cabeceo);
        }
        // Que la pierna llegue al pie que pisa.
        let llega = 0.985 * pata;
        for (sitio, _) in &pies {
            let aparte = giro.traer(*sitio);
            let lejos = (aparte[0].abs() - cadera).hypot(aparte[2]);
            let tope = sitio[1] + (llega * llega - lejos * lejos).max(0.05).sqrt();
            alto = alto.min(entre(tope, alto.max(tope), self.aire));
        }
        let cuerpo = giro
            .con(Ejes::ladeo(self.ladea))
            .con(Ejes::alza(self.inclina));
        // Tendido, gira alrededor de su centro.
        let pelvis = mezcla(
            [0.0, alto, 0.0],
            [0.0, CENTRO + 0.02, 0.0],
            self.tendido.min(1.0),
        );
        self.poner_huesos(segundos, cuerpo, pelvis, pies, [mira, alza], corre);
    }

    /// Dónde queda cada hueso.
    fn poner_huesos(
        &mut self,
        segundos: f32,
        cuerpo: Ejes,
        pelvis: V3,
        pies: [(V3, f32); 2],
        [mira, alza]: [f32; 2],
        corre: f32,
    ) {
        let (molde, medidas) = (&MOLDES[self.cual], medidas(self.cual));
        let desde = |hijo: usize, padre: usize| {
            por(resta(medidas.sitios[hijo], medidas.sitios[padre]), TAMANO)
        };
        let gira = |[alza, ladeo, rumbo]: Angulos| {
            Ejes::rumbo(rumbo)
                .con(Ejes::ladeo(ladeo))
                .con(Ejes::alza(alza))
        };
        let pata = medidas.pierna[0] + medidas.pierna[1];
        self.huesos[PELVIS] = (cuerpo, pelvis);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let cadera = suma(pelvis, cuerpo.llevar(desde(MUSLO + i, PELVIS)));
            // Por el aire, las piernas cuelgan del cuerpo, una algo más doblada.
            let (encoge, atras) = if s > 0.0 { (0.86, -0.16) } else { (0.93, 0.12) };
            let encoge = entre(
                encoge,
                0.985,
                self.tendido.max(0.7 * (self.chorro - 0.3).clamp(0.0, 1.0)),
            );
            let atras = entre(atras, 0.04 * s, self.tendido);
            let suelto = suma(
                cadera,
                cuerpo.llevar([s * 0.06, -encoge * pata, atras * pata]),
            );
            let (pisa, cabeceo) = pies[i];
            let aire = self.aire.max(self.tendido);
            let pie = mezcla(pisa, suelto, aire);
            let miembro = resta(pie, cadera);
            let dobla = cuerpo.llevar([s * 0.22, 0.0, -1.0]);
            let dobla = self.dobleces[i].seguir(miembro, dobla, 14.0 * segundos);
            let ([muslo, tibia], tobillo) = doblar(cadera, pie, medidas.pierna, dobla, false);
            let falda = faldon(cuerpo.traer(resta(tibia.1, cadera)));
            let suyo = desde(FALDON + i, PELVIS);
            self.huesos[FALDON + i] = (
                cuerpo.con(Ejes::alza(0.6 * falda)),
                suma(pelvis, cuerpo.llevar(suyo)),
            );
            (self.huesos[MUSLO + i], self.huesos[TIBIA + i]) = (muslo, tibia);
            let suela = Ejes::rumbo(self.rumbo + 0.14 * s).con(Ejes::alza(cabeceo));
            // La punta de los pies, hacia abajo.
            let colgado = tibia.0.con(Ejes::alza(entre(-0.3, -0.85, self.tendido)));
            self.huesos[PIE + i] = (entre_ejes(suela, colgado, aire), tobillo);
        }

        // El torso mira a donde apunta, y el resto de lo que se echa adelante lo compensa a medias.
        let vaiven = (TAU * self.fase).sin() * self.anda * entre(0.05, 0.13, corre);
        let tuerce = recortar(mira - self.rumbo).clamp(-1.35, 1.35) * (1.0 - self.tendido);
        let endereza = -0.45 * self.inclina * (1.0 - self.tendido);
        let mira_arriba = (0.25 * alza).clamp(-0.22, 0.25) * (1.0 - self.tendido);
        let torso = cuerpo.con(gira([endereza + mira_arriba, 0.0, tuerce + vaiven]));
        let hueso = (torso, suma(pelvis, cuerpo.llevar(desde(TORSO, PELVIS))));
        self.huesos[TORSO] = hueso;
        // Lo que le falta a las armas para apuntar de verdad: lo que ya se ha inclinado el torso no cuenta.
        let ya = torso.llevar([0.0, 0.0, -1.0])[1].clamp(-1.0, 1.0).asin();
        let apunta = (alza - ya).clamp(-1.0, 1.1);
        let cuello = suma(hueso.1, torso.llevar(desde(ANTENA, TORSO)));
        let cabeza = gira([(0.75 * (alza - ya)).clamp(-0.45, 0.75), 0.0, -0.8 * vaiven]);
        self.huesos[ANTENA] = (torso.con(cabeza), cuello);

        let mezclar = |a: Angulos, b: Angulos, t: f32| mezcla(a, b, t);
        let [hombros, brazos] = self.levanta.map(suave);
        let retroceso = |hace: f32| {
            if hace < 0.03 {
                hace / 0.03
            } else {
                (-(hace - 0.03) / 0.12).exp()
            }
        };
        for (i, h) in [CANON, TUBO].into_iter().enumerate() {
            let apuntando = suma(molde.apunta.canones[i], [apunta, 0.0, 0.0]);
            let suyo = gira(mezclar(molde.descansa.canones[i], apuntando, hombros));
            let sube = molde.plegados.map_or([0.0; 3], |p| p[i]);
            let atras = [0.0, 0.0, 0.09 * retroceso(self.disparo[0])];
            let sitio = suma(
                desde(h, TORSO),
                suma(por(sube, TAMANO * hombros), por(atras, hombros)),
            );
            self.huesos[h] = (torso.con(suyo), suma(hueso.1, torso.llevar(sitio)));
        }
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let armado = molde.armados[i];
            let levanta = brazos;
            let [brazo, ante] = molde.descansa.brazos[i];
            // Al andar, con el pie contrario. El que lleva un arma, menos.
            let balancea = (TAU * self.fase).cos() * s * self.anda * entre(0.16, 0.6, corre);
            let balancea = balancea * if armado { 0.45 } else { 1.0 };
            let dobla = self.anda * corre * if armado { 0.35 } else { 0.85 };
            let brazo = suma(brazo, [balancea, 0.0, 0.0]);
            let ante = suma(ante, [dobla + 0.3 * balancea, 0.0, 0.0]);
            // Por el aire los abre hacia atrás, y tendido los pega al cuerpo.
            let aire = self.aire.max(0.7 * self.patina) * (1.0 - self.tendido);
            let brazo = mezclar(brazo, [-0.42, 0.55 * s, 0.0], 0.85 * aire);
            let ante = mezclar(ante, [0.42, -0.1 * s, 0.0], 0.7 * aire);
            let brazo = mezclar(brazo, [-0.3, 0.26 * s, 0.0], self.tendido);
            let ante = mezclar(ante, [0.12, 0.0, 0.0], self.tendido);
            let [hasta_brazo, hasta_ante] = molde.apunta.brazos[i];
            let sube = if armado { apunta } else { 0.0 };
            let coz = if armado {
                0.1 * retroceso(self.disparo[1])
            } else {
                0.0
            };
            let hasta_brazo = suma(hasta_brazo, [0.45 * sube - coz, 0.0, 0.0]);
            let hasta_ante = suma(hasta_ante, [0.55 * sube + 1.6 * coz, 0.0, 0.0]);
            let (brazo, ante) = (
                mezclar(brazo, hasta_brazo, levanta),
                mezclar(ante, hasta_ante, levanta),
            );
            let hombro = suma(hueso.1, torso.llevar(desde(BRAZO + i, TORSO)));
            let abre = 0.07 * s + 0.35 * brazo[1];
            let hombrera = torso.con(gira([0.3 * brazo[0], abre, 0.0]));
            let donde = suma(hueso.1, torso.llevar(desde(HOMBRERA + i, TORSO)));
            self.huesos[HOMBRERA + i] = (hombrera, donde);
            let suyo = torso.con(gira(brazo));
            self.huesos[BRAZO + i] = (suyo, hombro);
            let codo = suma(hombro, suyo.llevar(desde(ANTEBRAZO + i, BRAZO + i)));
            self.huesos[ANTEBRAZO + i] = (suyo.con(gira(ante)), codo);
        }
        // Los cañones que giran, alrededor de su eje.
        let (ejes, sitio) = self.huesos[ANTEBRAZO + 1];
        let eje = por(medidas.eje, TAMANO);
        let vuelta = Ejes::rumbo(self.giran[0]);
        let centro = resta(eje, vuelta.llevar(eje));
        self.huesos[GIRA] = (ejes.con(vuelta), suma(sitio, ejes.llevar(centro)));
    }
}

/// Un giro entre otros dos que no están muy lejos.
fn entre_ejes(a: Ejes, b: Ejes, t: f32) -> Ejes {
    let y = unitario(mezcla(a.0[1], b.0[1], t));
    let z = mezcla(a.0[2], b.0[2], t);
    let x = unitario(vectorial(y, z));
    Ejes([x, y, vectorial(x, y)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mates::Azar;

    const DT: f32 = 1.0 / 60.0;

    fn andando(va: V3) -> Animo {
        Animo {
            va,
            pisa: true,
            ..Animo::default()
        }
    }

    #[test]
    fn disparan_hacia_delante_y_los_repulsores_van_detras() {
        for cual in 0..4 {
            let mut m = Animado::new(cual, 0.0);
            let mut animo = andando([0.0; 3]);
            for de_hombros in [false, true] {
                animo.de_hombros = de_hombros;
                for _ in 0..40 {
                    m.dispara(de_hombros);
                    m.avanzar(DT, &animo);
                }
                let bocas = m.bocas(de_hombros);
                assert_eq!(bocas.len(), cuantas_bocas(cual, de_hombros));
                for [x, y, z] in bocas {
                    // Los cañones de los hombros nacen en la espalda.
                    let tope = if de_hombros { 0.0 } else { -0.25 };
                    assert!(z < tope && x.abs() < 0.75, "{cual}: {x} {y} {z}");
                    assert!((0.7..1.8).contains(&y), "{cual}: {y}");
                }
            }
            for ([x, y, z], [_, _, hacia]) in m.repulsores().map(|[a, b]| (a, b)) {
                assert!(x.abs() > 0.05 && (0.9..1.5).contains(&y) && z > 0.1);
                assert!(hacia > 0.7, "echa la luz hacia atrás");
            }
        }
    }

    #[test]
    fn el_pie_que_pisa_no_resbala() {
        for cual in 0..4 {
            for va in [[0.0, 0.0, -1.2], [0.0, 0.0, -4.0], [1.5, 0.0, -1.5]] {
                let mut m = Animado::new(cual, 0.0);
                let animo = andando(va);
                for _ in 0..120 {
                    m.avanzar(DT, &animo);
                }
                let (mut pisando, mut resbala) = (0, 0.0_f32);
                for _ in 0..240 {
                    let antes = [0, 1].map(|i| m.huesos()[PIE + i].1);
                    m.avanzar(DT, &animo);
                    for (i, a) in antes.iter().enumerate() {
                        let b = m.huesos()[PIE + i].1;
                        let suelo = medidas(cual).suela + 0.004;
                        if a[1] < suelo && b[1] < suelo {
                            let de_verdad = suma(resta(b, *a), por(va, DT));
                            pisando += 1;
                            resbala += de_verdad[0].hypot(de_verdad[2]) / DT;
                        }
                    }
                }
                let media = resbala / pisando.max(1) as f32;
                assert!(pisando > 60, "{cual}: {pisando}");
                assert!(media < 0.2 * largo(va), "{cual} {va:?}: {media}");
            }
        }
    }

    #[test]
    fn haga_lo_que_haga_no_da_tirones_ni_se_descoyunta() {
        let mut azar = Azar::new();
        for cual in 0..4 {
            let mut m = Animado::new(cual, 0.0);
            let mut animo = andando([0.0; 3]);
            let mut mira = 0.0;
            for i in 0..3600 {
                if i % 40 == 0 {
                    // Lo que andan los más rápidos.
                    let n = |azar: &mut Azar| 6.4 * (azar.parte() - 0.5);
                    animo.va = [n(&mut azar), 0.0, n(&mut azar)];
                    animo.pisa = azar.parte() < 0.6;
                    animo.patina = animo.pisa && azar.parte() < 0.3;
                    animo.empuja = azar.parte();
                    mira = n(&mut azar);
                    animo.tendido = if azar.parte() < 0.2 { 1.0 } else { 0.0 };
                    m.dispara(azar.parte() < 0.5);
                }
                let falta = recortar(mira - animo.mira[0]);
                animo.mira[0] = recortar(animo.mira[0] + falta.clamp(-0.07, 0.07));
                let antes = *m.huesos();
                m.avanzar(DT, &animo);
                let pata = medidas(cual).pierna;
                for (h, ((Ejes(e), sitio), (_, estaba))) in
                    m.huesos().iter().zip(&antes).enumerate()
                {
                    assert!(e.iter().flatten().chain(sitio).all(|n| n.is_finite()));
                    let salto = largo(resta(*sitio, *estaba));
                    assert!(salto < 0.36, "{cual} hueso {h}: {salto}");
                }
                for i in 0..2 {
                    let [cadera, rodilla, tobillo] =
                        [MUSLO, TIBIA, PIE].map(|h| m.huesos()[h + i].1);
                    assert!((largo(resta(rodilla, cadera)) - pata[0]).abs() < 0.02);
                    assert!((largo(resta(tobillo, rodilla)) - pata[1]).abs() < 0.02);
                }
            }
        }
    }
}
