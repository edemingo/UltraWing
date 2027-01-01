//! Los ocho modelos de corbeta: blancas, con la maquinaria negra a la vista. Miran hacia -z y miden 2 de largo. Todas
//! llevan cuatro cañones en el morro y dos lanzaderas de cohetes.

use super::astillero::*;
use super::torretas::{Clase, Soporte};
use crate::caza::piezas::{Pieza, TONOS, Trozo, espejo, juntar_tonos};
use crate::mates::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Anvil,
    Cyclops,
    Moray,
    Sentinel,
    Mastiff,
    Javelin,
    Barracuda,
    Nautilus,
}

pub const MODELOS: [Modelo; 8] = [
    Modelo::Anvil,
    Modelo::Cyclops,
    Modelo::Moray,
    Modelo::Sentinel,
    Modelo::Mastiff,
    Modelo::Javelin,
    Modelo::Barracuda,
    Modelo::Nautilus,
];

/// Las torretas que caben en cada una: las de los costados y las cúpulas.
pub const LATERALES: usize = 4;
pub const CUPULAS: usize = 2;
pub const TORRETAS: usize = LATERALES + CUPULAS;
/// Los cañones del morro y las lanzaderas que caben.
pub const CANONES: usize = 4;
pub const LANZADERAS: usize = 2;
/// Lo que mide de largo un cañón, y una lanzadera de fondo.
const LARGO: f32 = 0.2;
const FONDO: f32 = 0.24;

/// Lo que hay que saber de cada uno, además de sus piezas: las bocas de los cañones y de las lanzaderas de la derecha,
/// y las toberas, con su radio.
struct Ficha {
    nombre: &'static str,
    clave: &'static str,
    armar: fn(&mut Astillero),
    canones: [V3; 2],
    lanzadera: V3,
    toberas: &'static [(V3, f32)],
    /// Dónde se apoyan en el casco las dos torretas de la derecha, y las cúpulas de arriba y de abajo.
    torretas: [V3; 4],
}

const FICHAS: [Ficha; 8] = [
    Ficha {
        nombre: "Anvil",
        clave: "-anvil",
        torretas: [
            [0.317, 0.0, -0.4],
            [0.355, 0.06, 0.62],
            [0.0, 0.308, -0.24],
            [0.0, -0.268, 0.0],
        ],
        armar: anvil,
        canones: [[0.17, -0.19, -1.12], [0.22, -0.13, -1.06]],
        lanzadera: [0.12, 0.325, 0.02],
        toberas: &[([0.13, 0.08, 1.05], 0.1), ([-0.13, 0.08, 1.05], 0.1)],
    },
    Ficha {
        nombre: "Cyclops",
        clave: "-cyclops",
        torretas: [
            [0.31, 0.0, -0.42],
            [0.338, 0.0, 0.17],
            [0.0, 0.335, -0.22],
            [0.0, -0.235, 0.0],
        ],
        armar: cyclops,
        canones: [[0.1, -0.2, -1.12], [0.17, -0.15, -1.05]],
        lanzadera: [0.12, 0.345, 0.3],
        toberas: &[([0.12, 0.07, 1.04], 0.1), ([-0.12, 0.07, 1.04], 0.1)],
    },
    Ficha {
        nombre: "Moray",
        clave: "-moray",
        torretas: [
            [0.328, 0.06, -0.38],
            [0.368, 0.06, 0.28],
            [0.0, 0.295, -0.2],
            [0.0, -0.27, -0.1],
        ],
        armar: moray,
        canones: [[0.11, -0.2, -1.12], [0.2, -0.17, -1.05]],
        lanzadera: [0.13, 0.305, 0.24],
        toberas: &[([0.12, 0.05, 1.0], 0.1), ([-0.12, 0.05, 1.0], 0.1)],
    },
    Ficha {
        nombre: "Sentinel",
        clave: "-sentinel",
        torretas: [
            [0.283, 0.0, -0.45],
            [0.3, 0.0, 0.03],
            [0.0, 0.325, -0.25],
            [0.0, -0.21, 0.3],
        ],
        armar: sentinel,
        canones: [[0.05, -0.1, -1.14], [0.1, -0.1, -1.08]],
        lanzadera: [0.16, 0.355, 0.22],
        toberas: &[([0.13, 0.1, 1.04], 0.11), ([-0.13, 0.1, 1.04], 0.11)],
    },
    Ficha {
        nombre: "Mastiff",
        clave: "-mastiff",
        torretas: [
            [0.31, 0.05, -0.36],
            [0.325, 0.03, 0.32],
            [0.0, 0.42, 0.27],
            [0.0, -0.2, 0.0],
        ],
        armar: mastiff,
        canones: [[0.07, -0.13, -1.13], [0.16, -0.15, -1.08]],
        lanzadera: [0.14, 0.375, -0.02],
        toberas: &[([0.14, 0.03, 1.03], 0.11), ([-0.14, 0.03, 1.03], 0.11)],
    },
    Ficha {
        nombre: "Javelin",
        clave: "-javelin",
        torretas: [
            [0.297, 0.0, -0.42],
            [0.406, 0.07, 0.4],
            [0.0, 0.317, 0.0],
            [0.0, -0.205, -0.1],
        ],
        armar: javelin,
        canones: [[0.08, -0.14, -1.13], [0.17, -0.15, -1.07]],
        lanzadera: [0.13, 0.335, 0.34],
        toberas: &[([0.13, 0.1, 1.05], 0.11), ([-0.13, 0.1, 1.05], 0.11)],
    },
    Ficha {
        nombre: "Barracuda",
        clave: "-barracuda",
        torretas: [
            [0.317, 0.0, -0.42],
            [0.518, -0.05, 0.42],
            [0.0, 0.41, 0.3],
            [0.0, -0.295, 0.0],
        ],
        armar: barracuda,
        canones: [[0.09, -0.19, -1.1], [0.18, -0.18, -1.03]],
        lanzadera: [0.13, 0.355, 0.0],
        toberas: &[
            ([0.36, -0.1, 0.92], 0.11),
            ([-0.36, -0.1, 0.92], 0.11),
            ([0.1, 0.06, 0.88], 0.08),
            ([-0.1, 0.06, 0.88], 0.08),
        ],
    },
    Ficha {
        nombre: "Nautilus",
        clave: "-nautilus",
        torretas: [
            [0.27, 0.0, -0.42],
            [0.3, 0.0, 0.06],
            [0.0, 0.278, -0.2],
            [0.0, -0.23, -0.05],
        ],
        armar: nautilus,
        canones: [[0.08, -0.03, -1.14], [0.12, -0.12, -1.08]],
        lanzadera: [0.13, 0.325, 0.1],
        toberas: &[([0.14, 0.06, 1.03], 0.12), ([-0.14, 0.06, 1.03], 0.12)],
    },
];

impl Modelo {
    fn ficha(self) -> &'static Ficha {
        &FICHAS[self as usize]
    }

    pub fn nombre(self) -> &'static str {
        self.ficha().nombre
    }

    /// Como acaban los de sus parámetros.
    pub fn clave(self) -> &'static str {
        self.ficha().clave
    }

    pub fn piezas(self) -> &'static [Pieza] {
        static PIEZAS: [OnceLock<Vec<Pieza>>; 8] = [const { OnceLock::new() }; 8];
        PIEZAS[self as usize].get_or_init(|| {
            let ficha = self.ficha();
            let mut a = self.sin_armas();
            for boca in ficha.canones {
                a.canon(boca, LARGO);
            }
            a.lanzadera(ficha.lanzadera, FONDO);
            a.0.acabar()
        })
    }

    fn sin_armas(self) -> Astillero {
        let ficha = self.ficha();
        let mut a = Astillero::new();
        (ficha.armar)(&mut a);
        for (sitio, radio) in ficha.toberas.iter().filter(|t| t.0[0] >= 0.0) {
            a.tobera(*sitio, *radio);
        }
        a
    }

    /// Lo mismo, sin los cañones del morro ni las lanzaderas: se dibujan aparte, que puede llevar menos.
    pub fn casco(self) -> Vec<Pieza> {
        self.sin_armas().0.acabar()
    }

    /// Las bocas de los cuatro cañones.
    pub fn canones(self) -> [V3; 4] {
        let [a, b] = self.ficha().canones;
        [a, b, a, b].map({
            let mut i = 0;
            move |[x, y, z]| {
                i += 1;
                [if i > 2 { -x } else { x }, y, z]
            }
        })
    }

    /// Las de las dos lanzaderas.
    pub fn lanzaderas(self) -> [V3; 2] {
        let [x, y, z] = self.ficha().lanzadera;
        [[x, y, z], [-x, y, z]]
    }

    /// Las seis torretas: las de la derecha, las de la izquierda, la de arriba y la de abajo.
    pub fn soportes(self) -> &'static [Soporte; TORRETAS] {
        static TODOS: [OnceLock<[Soporte; TORRETAS]>; 8] = [const { OnceLock::new() }; 8];
        TODOS[self as usize].get_or_init(|| {
            let [a, b, arriba, abajo] = self.ficha().torretas;
            let lateral = |[x, y, z]: V3, lado: f32| {
                let fuera = [lado, 0.0, 0.0];
                Soporte::new(Clase::Lateral, [lado * x, y, z], fuera, self.piezas())
            };
            let cupula = |apoyo: V3, lado: f32| {
                Soporte::new(Clase::Cupula, apoyo, [0.0, lado, 0.0], self.piezas())
            };
            [
                lateral(a, 1.0),
                lateral(b, 1.0),
                lateral(a, -1.0),
                lateral(b, -1.0),
                cupula(arriba, 1.0),
                cupula(abajo, -1.0),
            ]
        })
    }

    pub fn toberas(self) -> &'static [(V3, f32)] {
        self.ficha().toberas
    }

    pub fn tonos(self, color: V3, adorno: V3, brillo: f32) -> [f32; 4 * TONOS] {
        let b = 0.7 + 0.3 * brillo.min(1.0);
        juntar_tonos([
            (color, b),
            (por(color, 0.8), b),
            (por(color, 0.5), b),
            ([0.045, 0.048, 0.055], b),
            ([0.17, 0.175, 0.19], b),
            (adorno, b),
            ([0.82, 0.12, 0.1], b),
            ([1.0, 0.55, 0.18], 1.4),
        ])
    }
}

/// Lo que se dibuja aparte, igual en todas: un cañón, la lanzadera de la derecha y la de la izquierda. El origen, en la boca.
pub fn armas() -> [Vec<Pieza>; 3] {
    let piezas = |trozos: Vec<Trozo>| {
        let pieza = |(tono, triangulos): Trozo| Pieza {
            placa: 0,
            tono,
            fina: false,
            triangulos,
        };
        trozos.into_iter().map(pieza).collect::<Vec<_>>()
    };
    let lanzadera = trozos_de_lanzadera([0.0; 3], FONDO);
    let otra = lanzadera.iter().map(espejo).collect();
    [
        piezas(trozos_de_canon([0.0; 3], LARGO)),
        piezas(lanzadera),
        piezas(otra),
    ]
}

/// De morro cuadrado y ancho, con la boca negra en ocho lados, y la bodega de máquinas abierta al costado.
fn anvil(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.06, 0.2, 0.15, 0.17, 4.5],
            [-0.985, -0.06, 0.225, 0.17, 0.19, 4.5],
            [-0.72, -0.02, 0.31, 0.22, 0.25, 4.5],
            [-0.35, 0.0, 0.325, 0.27, 0.25, 4.0],
            [-0.12, 0.05, 0.31, 0.26, 0.2, 3.6],
            [0.1, 0.09, 0.27, 0.25, 0.17, 3.2],
            [0.5, 0.1, 0.25, 0.25, 0.16, 3.2],
            [0.95, 0.1, 0.24, 0.22, 0.15, 3.4],
            [0.98, 0.1, 0.22, 0.2, 0.13, 3.4],
        ],
    );
    a.cuerpo(&c, [0.07, 0.06], BLANCO);
    a.reja([-0.01, 0.14, 0.09], -0.94, 1);
    // La boca se parte en dos: el listón blanco, y la de abajo.
    a.cajas(&[(BLANCO, [-0.19, -0.115, -1.004], [0.19, -0.09, -0.93])]);
    // La cabina, en lo alto del morro.
    let cabina = Cuerpo::new(
        0.0,
        &[
            [-0.86, 0.12, 0.05, 0.03, 0.02, 2.4],
            [-0.8, 0.14, 0.13, 0.1, 0.04, 2.4],
            [-0.7, 0.17, 0.16, 0.125, 0.05, 2.4],
            [-0.5, 0.2, 0.15, 0.1, 0.05, 2.4],
            [-0.2, 0.24, 0.12, 0.07, 0.05, 2.4],
        ],
    );
    a.cuerpo(&cabina, [0.0, 0.0], BLANCO);
    a.placa(&cabina, NEGRO, [-0.84, -0.68], [-68.0, 68.0], 0.008);
    a.placa(&cabina, BLANCO, [-0.84, -0.68], [-3.0, 3.0], 0.014);
    for g in [24.0, 45.0] {
        a.placa(&cabina, MAQUINA, [-0.835, -0.685], [g, g + 3.0], 0.013);
    }
    a.placa(&c, NEGRO, [-0.95, -0.88], [-9.0, 9.0], 0.0);
    // La ventana del costado, con su marco, y las planchas.
    a.placa(&c, SOMBRA, [-0.87, -0.72], [72.0, 97.0], 0.0);
    a.placa(&c, GRIS, [-0.85, -0.76], [76.0, 92.0], 0.012);
    a.marco(&c, NEGRO, [-0.87, -0.72], [72.0, 97.0], 0.01, 0.008);
    a.ranuras(&c, [-0.63, -0.54], [50.0, 62.0], 6);
    a.marco(&c, GRIS, [-0.4, -0.22], [68.0, 104.0], 0.008, 0.012);
    a.sesgada(&c, GRIS, [-0.12, 0.06], [70.0, 88.0], 0.022, 0.05);
    a.maquinas(&c, [-0.13, 0.05], [106.0, 116.0], 3);
    a.maquinas(&c, [-0.62, -0.52], [112.0, 126.0], 4);
    a.placa(&c, NEGRO, [-0.44, -0.4], [103.0, 112.0], 0.0);
    a.maquinas(&c, [-0.24, 0.12], [40.0, 48.0], 5);
    a.maquinas(&c, [-0.45, -0.18], [22.0, 29.0], 6);
    a.juntas(
        &c,
        &[-0.68, -0.48, -0.16],
        [20.0, 128.0],
        &[([-0.68, -0.16], 58.0), ([-0.48, 0.08], 108.0)],
    );
    // La bodega abierta, con su arco: detrás, el bloque de los motores.
    a.maquinas(&c, [0.13, 0.52], [34.0, 122.0], 7);
    for (i, g) in [52.0, 64.0, 76.0, 88.0, 100.0].into_iter().enumerate() {
        a.placa(
            &c,
            [GRIS, BLANCO, SOMBRA][i % 3],
            [0.1, 0.24 + 0.05 * (i % 3) as f32],
            [g, g + 5.0],
            0.03,
        );
    }
    let popa = Cuerpo::new(
        0.0,
        &[
            [0.5, 0.1, 0.36, 0.27, 0.2, 5.0],
            [0.62, 0.1, 0.36, 0.27, 0.2, 5.0],
            [0.66, 0.1, 0.32, 0.25, 0.18, 4.5],
            [0.92, 0.1, 0.31, 0.24, 0.16, 4.5],
            [0.99, 0.1, 0.27, 0.2, 0.13, 4.5],
        ],
    );
    a.cuerpo(&popa, [0.02, 0.05], BLANCO);
    a.marco(&popa, BLANCO, [0.72, 0.87], [66.0, 88.0], 0.014, 0.03);
    a.placa(&popa, SOMBRA, [0.72, 0.87], [66.0, 88.0], 0.0);
    a.placa(&popa, GRIS, [0.7, 0.92], [97.0, 122.0], 0.024);
    a.juntas(&popa, &[0.54, 0.58], [20.0, 150.0], &[]);
    // La visera que cubre la bodega, y las costillas de arriba.
    a.cunas(&[
        (BLANCO, [0.08, 0.32, 0.06], [0.37, 0.37, 0.56], [0.1, 0.0]),
        (
            BLANCO,
            [0.26, -0.11, 0.14],
            [0.35, -0.07, 0.62],
            [0.05, 0.0],
        ),
        (GRIS, [-0.09, 0.33, 0.05], [0.09, 0.4, 0.5], [0.06, 0.04]),
        (
            SOMBRA,
            [-0.05, 0.39, 0.12],
            [0.05, 0.43, 0.36],
            [0.04, 0.04],
        ),
        (BLANCO, [0.05, -0.27, -0.14], [0.2, -0.2, 0.2], [0.03, 0.06]),
        (GRIS, [0.33, -0.1, 0.62], [0.42, -0.08, 0.86], [0.08, 0.02]),
    ]);
    a.antenas(
        &[[0.16, 0.36, 0.7], [0.2, 0.36, 0.76], [-0.18, 0.36, 0.72]],
        0.09,
    );
    a.lomo(&c, [-0.3, 0.70], 101);
    a.barriga(&c, [-0.6, 0.86], 8);
}

/// Un huevo largo con un solo ojo naranja en el morro, una franja naranja y un gran disco en cada costado.
fn cyclops(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.1, 0.11, 0.1, 0.1, 2.2],
            [-0.975, -0.1, 0.145, 0.13, 0.13, 2.2],
            [-0.85, -0.06, 0.21, 0.19, 0.17, 2.4],
            [-0.6, -0.01, 0.275, 0.26, 0.21, 2.6],
            [-0.25, 0.03, 0.315, 0.3, 0.24, 2.8],
            [0.2, 0.06, 0.33, 0.3, 0.25, 2.9],
            [0.6, 0.08, 0.31, 0.27, 0.23, 2.9],
            [0.88, 0.08, 0.255, 0.22, 0.18, 2.8],
            [0.98, 0.08, 0.21, 0.18, 0.15, 2.8],
        ],
    );
    a.cuerpo(&c, [0.05, 0.06], BLANCO);
    a.tobera_de_proa([0.0, -0.1, -1.0], 0.055);
    a.marco(&c, NEGRO, [-0.965, -0.955], [-179.0, 179.0], 0.006, 0.006);
    // Las ventanillas de arriba, y los paneles del costado.
    a.placa(&c, NEGRO, [-0.86, -0.78], [12.0, 32.0], 0.0);
    a.placa(&c, NEGRO, [-0.88, -0.79], [-5.0, 5.0], 0.0);
    a.placa(&c, NEGRO, [-0.62, -0.585], [46.0, 54.0], 0.0);
    a.hueco(&c, [-0.9, -0.82], [98.0, 114.0], 11);
    a.marco(&c, SOMBRA, [-0.55, -0.36], [86.0, 96.0], 0.008, 0.008);
    a.ranuras(&c, [-0.55, -0.36], [86.0, 96.0], 5);
    a.maquinas(&c, [-0.8, -0.55], [116.0, 124.0], 12);
    a.maquinas(&c, [-0.4, -0.24], [109.0, 114.0], 13);
    a.placa(&c, GRIS, [-0.5, -0.33], [60.0, 65.0], 0.012);
    a.maquinas(&c, [-0.3, -0.26], [74.0, 106.0], 14);
    // La franja naranja, entera alrededor del lomo y el costado.
    a.sesgada(&c, ADORNO, [-0.24, -0.15], [0.5, 60.0], 0.006, 0.09);
    a.placa(&c, ADORNO, [-0.15, -0.09], [60.0, 128.0], 0.006);
    a.placa(&c, ADORNO, [-0.03, 0.0], [106.0, 116.0], 0.006);
    a.placa(&c, ADORNO, [-0.68, -0.6], [83.0, 85.0], 0.006);
    // La escotilla, y las ranuras de encima y de debajo.
    a.hueco(&c, [-0.19, 0.16], [70.0, 93.0], 15);
    a.sesgada(&c, BLANCO, [-0.08, 0.13], [62.0, 69.0], 0.045, 0.0);
    a.maquinas(&c, [-0.2, -0.05], [50.0, 55.0], 16);
    a.maquinas(&c, [0.02, 0.18], [48.0, 53.0], 17);
    a.maquinas(&c, [-0.2, 0.24], [106.0, 111.0], 18);
    // El disco.
    a.maquinas(&c, [0.3, 0.42], [72.0, 98.0], 19);
    a.disco([0.29, 0.06, 0.53], 0.17, 0.09);
    for g in [68.0, 86.0] {
        a.hueco(&c, [0.76, 0.86], [g, g + 8.0], 20);
    }
    a.juntas(
        &c,
        &[-0.72, -0.3, 0.26, 0.34, 0.72],
        [14.0, 128.0],
        &[([-0.72, 0.72], 38.0), ([-0.9, -0.3], 72.0)],
    );
    a.cunas(&[
        (BLANCO, [0.2, -0.02, 0.86], [0.3, 0.16, 1.0], [0.02, 0.02]),
        (GRIS, [-0.1, 0.33, -0.12], [0.1, 0.38, 0.4], [0.1, 0.04]),
        (SOMBRA, [-0.04, 0.37, 0.0], [0.04, 0.41, 0.24], [0.04, 0.04]),
        (BLANCO, [-0.16, 0.3, 0.6], [0.16, 0.39, 0.82], [0.06, 0.02]),
    ]);
    a.maquinas(&c, [-0.32, -0.12], [-13.0, 13.0], 21);
    a.antenas(&[[0.1, 0.34, 0.66], [-0.13, 0.34, 0.72]], 0.1);
    a.lomo(&c, [-0.3, 0.70], 102);
    a.barriga(&c, [-0.86, 0.8], 22);
}

/// De morro redondo y todo de cristal con nervios, tomas a los costados, un ala que baja hacia atrás y cañones largos en el lomo.
fn moray(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.1, 0.2, 0.1, 0.13, 3.6],
            [-0.97, -0.09, 0.235, 0.16, 0.15, 3.6],
            [-0.86, -0.06, 0.265, 0.24, 0.19, 3.4],
            [-0.68, -0.03, 0.285, 0.28, 0.23, 3.4],
            [-0.4, 0.0, 0.3, 0.29, 0.24, 3.4],
            [0.15, 0.03, 0.305, 0.27, 0.23, 3.6],
            [0.26, 0.05, 0.27, 0.25, 0.19, 3.4],
            [0.7, 0.07, 0.23, 0.2, 0.15, 3.2],
            [0.93, 0.07, 0.2, 0.16, 0.12, 3.2],
        ],
    );
    a.cuerpo(&c, [0.0, 0.05], BLANCO);
    // El cristal: toda la cara de delante, con sus nervios a lo largo, y su marco blanco.
    a.placa(&c, NEGRO, [-0.998, -0.72], [-44.0, 44.0], 0.005);
    a.placa(&c, NEGRO, [-0.998, -0.92], [44.0, 118.0], 0.005);
    for g in [-34.0, -22.0, -11.0, 0.0, 11.0, 22.0, 34.0] {
        a.0.pon(
            true,
            [c.una(MAQUINA, [-0.99, -0.73], [g - 1.4, g + 1.4], 0.013)],
        );
    }
    for z in [-0.965, -0.88, -0.8] {
        a.placa(&c, SOMBRA, [z, z + 0.007], [-43.0, 43.0], 0.011);
    }
    a.frente_oscuro([-0.1, 0.185, 0.1], -1.0, 31);
    a.placa(&c, BLANCO, [-0.92, -0.885], [44.0, 128.0], 0.022);
    a.sesgada(&c, BLANCO, [-0.88, -0.72], [44.0, 49.0], 0.02, 0.0);
    a.placa(&c, BLANCO, [-0.72, -0.69], [-49.0, 49.0], 0.02);
    // El costado.
    a.hueco(&c, [-0.8, -0.6], [88.0, 100.0], 32);
    a.maquinas(&c, [-0.5, -0.24], [88.0, 96.0], 33);
    a.placa(&c, BLANCO, [-0.44, 0.02], [84.0, 87.5], 0.03);
    a.ranuras(&c, [-0.42, -0.32], [50.0, 60.0], 6);
    a.ranuras(&c, [-0.4, -0.3], [66.0, 78.0], 3);
    a.maquinas(&c, [-0.46, -0.24], [22.0, 28.0], 34);
    a.maquinas(&c, [-0.3, -0.18], [112.0, 122.0], 35);
    a.placa(&c, GRIS, [-0.04, 0.03], [86.0, 100.0], 0.02);
    a.juntas(
        &c,
        &[-0.52, -0.2, 0.08, 0.12, 0.16],
        [14.0, 130.0],
        &[
            ([-0.7, 0.1], 82.0),
            ([-0.52, 0.1], 104.0),
            ([-0.68, -0.2], 40.0),
        ],
    );
    // La toma de aire y su cuerpo, que sigue hasta la popa.
    let toma = Cuerpo::new(
        0.27,
        &[
            [0.2, 0.08, 0.075, 0.1, 0.12, 5.0],
            [0.24, 0.08, 0.085, 0.11, 0.13, 5.0],
            [0.42, 0.08, 0.085, 0.11, 0.11, 4.5],
            [0.55, 0.1, 0.07, 0.08, 0.07, 4.0],
            [0.96, 0.12, 0.06, 0.06, 0.05, 4.0],
        ],
    );
    a.cuerpo(&toma, [0.05, 0.03], BLANCO);
    a.hueco(&toma, [0.3, 0.38], [70.0, 116.0], 36);
    a.maquinas(&toma, [0.52, 0.72], [74.0, 98.0], 37);
    a.ranuras(&toma, [0.76, 0.9], [76.0, 94.0], 4);
    a.maquinas(&c, [0.28, 0.86], [106.0, 138.0], 38);
    // El ala.
    let ala = [
        [0.2, -0.1, 0.2],
        [0.36, -0.13, 0.42],
        [0.72, -0.2, 0.9],
        [0.72, -0.2, 0.96],
        [0.3, -0.12, 0.86],
        [0.2, -0.1, 0.7],
    ];
    a.ala(&ala, 0.018);
    a.ala(
        &[
            [0.24, -0.1, 0.32],
            [0.62, -0.165, 0.84],
            [0.32, -0.11, 0.78],
        ],
        0.024,
    );
    // El lomo, con sus dos cañones largos hacia atrás.
    a.cunas(&[
        (GRIS, [-0.12, 0.27, -0.12], [0.12, 0.33, 0.42], [0.12, 0.05]),
        (BLANCO, [-0.07, 0.32, 0.1], [0.07, 0.38, 0.3], [0.05, 0.05]),
        (SOMBRA, [0.05, 0.24, 0.5], [0.13, 0.3, 0.86], [0.05, 0.03]),
        (GRIS, [-0.05, 0.22, 0.5], [0.05, 0.29, 0.9], [0.08, 0.03]),
    ]);
    a.largas(&[([0.07, 0.29, 0.6], 0.42), ([0.11, 0.27, 0.62], 0.36)]);
    a.antenas(
        &[[0.14, 0.3, 0.1], [-0.1, 0.33, -0.05], [0.0, 0.37, 0.2]],
        0.12,
    );
    a.lomo(&c, [-0.3, 0.70], 103);
    a.barriga(&c, [-0.8, 0.82], 39);
}

/// Una bala redonda, con la boca pequeña en un morro casi cuadrado, la franja naranja y la popa más gorda.
fn sentinel(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.05, 0.115, 0.1, 0.12, 4.5],
            [-0.985, -0.05, 0.14, 0.12, 0.14, 4.2],
            [-0.82, -0.03, 0.2, 0.17, 0.18, 3.0],
            [-0.55, 0.0, 0.265, 0.23, 0.21, 2.6],
            [-0.2, 0.03, 0.3, 0.27, 0.23, 2.5],
            [0.2, 0.05, 0.305, 0.28, 0.23, 2.5],
            [0.42, 0.06, 0.29, 0.27, 0.22, 2.5],
            [0.9, 0.09, 0.24, 0.2, 0.17, 2.5],
        ],
    );
    a.cuerpo(&c, [0.07, 0.05], BLANCO);
    a.reja([-0.05, 0.085, 0.085], -0.95, 41);
    a.maquinas(&c, [-0.86, -0.68], [-24.0, 24.0], 42);
    a.placa(&c, BLANCO, [-0.8, -0.76], [-26.0, 26.0], 0.03);
    a.juntas(
        &c,
        &[-0.7, -0.42, -0.02, 0.24],
        [26.0, 130.0],
        &[([-0.7, 0.3], 52.0), ([-0.9, -0.42], 74.0)],
    );
    // Las muchas escotillas pequeñas.
    for i in 0..26 {
        let z = -0.66 + 0.058 * (i % 9) as f32 + 0.017 * (i / 9) as f32;
        let g = 62.0 + 21.0 * (i / 9) as f32 + 4.0 * (i % 4) as f32;
        let mide = [0.016, 0.03, 0.022][i % 3];
        a.placa(
            &c,
            [NEGRO, GRIS, SOMBRA, NEGRO][i % 4],
            [z, z + mide],
            [g, g + 3.0 + (i % 3) as f32],
            0.008,
        );
    }
    a.placa(&c, ROJO, [-0.44, -0.4], [101.0, 109.0], 0.007);
    a.placa(&c, ROJO, [-0.46, -0.42], [61.0, 64.0], 0.009);
    a.ranuras(&c, [-0.86, -0.78], [98.0, 106.0], 3);
    // La franja, con su escalón.
    a.sesgada(&c, ADORNO, [0.0, 0.05], [0.5, 40.0], 0.007, 0.05);
    a.placa(&c, ADORNO, [0.05, 0.105], [40.0, 92.0], 0.007);
    a.sesgada(&c, ADORNO, [0.05, 0.11], [92.0, 128.0], 0.007, -0.12);
    // La popa, más ancha, con su alerón y sus aberturas.
    let popa = Cuerpo::new(
        0.0,
        &[
            [0.5, 0.1, 0.3, 0.27, 0.22, 2.7],
            [0.54, 0.1, 0.335, 0.31, 0.25, 2.7],
            [0.8, 0.1, 0.33, 0.3, 0.24, 2.7],
            [0.93, 0.1, 0.27, 0.24, 0.19, 2.7],
            [0.97, 0.1, 0.23, 0.2, 0.16, 2.7],
        ],
    );
    a.cuerpo(&popa, [0.0, 0.05], BLANCO);
    a.hueco(&popa, [0.66, 0.76], [84.0, 98.0], 43);
    a.placa(&popa, NEGRO, [0.62, 0.65], [44.0, 50.0], 0.0);
    a.placa(&popa, NEGRO, [0.74, 0.78], [44.0, 50.0], 0.0);
    a.juntas(&popa, &[0.6, 0.83], [10.0, 150.0], &[]);
    a.hueco(&c, [0.26, 0.34], [74.0, 96.0], 44);
    a.maquinas(&c, [0.35, 0.5], [58.0, 104.0], 45);
    a.cunas(&[
        (BLANCO, [0.24, 0.14, 0.2], [0.42, 0.17, 0.44], [0.1, 0.02]),
        (GRIS, [-0.09, 0.29, -0.4], [0.09, 0.35, 0.36], [0.2, 0.05]),
        (
            NEGRO,
            [-0.06, 0.34, -0.04],
            [0.06, 0.39, 0.08],
            [0.05, 0.02],
        ),
        (
            BLANCO,
            [-0.13, 0.36, 0.54],
            [0.13, 0.43, 0.84],
            [0.08, 0.05],
        ),
        (SOMBRA, [0.03, 0.42, 0.6], [0.08, 0.46, 0.76], [0.03, 0.03]),
        (BLANCO, [0.1, -0.33, -0.2], [0.2, -0.22, 0.14], [0.03, 0.03]),
    ]);
    a.antenas(
        &[
            [0.05, 0.33, -0.1],
            [0.08, 0.36, 0.2],
            [0.11, 0.36, 0.24],
            [-0.09, 0.36, 0.22],
        ],
        0.14,
    );
    a.lomo(&c, [-0.3, 0.70], 104);
    a.barriga(&c, [-0.8, 0.84], 46);
}

/// De morro chato, lleno de máquinas a la vista, con dos focos gordos, el parabrisas atrás y una puerta enorme a popa.
fn mastiff(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-0.94, 0.0, 0.24, 0.13, 0.15, 3.6],
            [-0.92, 0.0, 0.255, 0.145, 0.165, 3.6],
            [-0.6, 0.02, 0.295, 0.2, 0.2, 3.4],
            [-0.2, 0.04, 0.315, 0.24, 0.21, 3.4],
            [-0.1, 0.04, 0.3, 0.24, 0.2, 3.4],
            [0.36, 0.04, 0.3, 0.26, 0.19, 3.6],
            [0.42, 0.04, 0.33, 0.28, 0.22, 4.4],
            [0.9, 0.03, 0.315, 0.26, 0.21, 4.4],
            [0.98, 0.03, 0.27, 0.22, 0.18, 4.4],
        ],
    );
    a.cuerpo(&c, [0.1, 0.05], BLANCO);
    a.reja([0.0, 0.2, 0.11], -0.88, 51);
    // Lo que asoma por delante del morro, y los focos.
    a.cajas(&[
        (MAQUINA, [-0.16, -0.1, -1.0], [0.16, -0.01, -0.88]),
        (SOMBRA, [-0.1, 0.01, -0.985], [0.1, 0.07, -0.88]),
        (NEGRO, [0.17, -0.13, -0.99], [0.24, 0.06, -0.86]),
        (MAQUINA, [0.06, -0.17, -0.98], [0.15, -0.11, -0.8]),
        (NEGRO, [0.01, -0.03, -1.02], [0.05, 0.03, -0.9]),
        (BLANCO, [-0.2, 0.09, -0.985], [0.2, 0.125, -0.86]),
    ]);
    let foco = Cuerpo::new(
        0.25,
        &[
            [-0.9, -0.08, 0.07, 0.07, 0.07, 2.2],
            [-0.88, -0.08, 0.08, 0.08, 0.08, 2.2],
            [-0.62, -0.08, 0.08, 0.08, 0.08, 2.2],
            [-0.54, -0.08, 0.05, 0.05, 0.05, 2.2],
        ],
    );
    a.cuerpo(&foco, [0.05, 0.0], BLANCO);
    a.placa(&foco, NEGRO, [-0.86, -0.78], [2.0, 178.0], 0.006);
    a.juntas(&foco, &[-0.7], [5.0, 175.0], &[]);
    // El visor largo del costado.
    a.hueco(&c, [-0.9, -0.5], [68.0, 86.0], 52);
    a.placa(&c, NEGRO, [-0.5, -0.46], [71.0, 83.0], 0.0);
    a.ranuras(&c, [-0.74, -0.6], [40.0, 54.0], 6);
    a.placa(&c, NEGRO, [-0.4, -0.34], [98.0, 101.0], 0.0);
    a.placa(&c, NEGRO, [-0.5, -0.47], [98.0, 105.0], 0.0);
    a.placa(&c, GRIS, [-0.36, -0.3], [68.0, 72.0], 0.012);
    a.placa(&c, BLANCO, [-0.17, -0.12], [30.0, 140.0], 0.03);
    a.juntas(&c, &[-0.44, -0.21], [16.0, 130.0], &[([-0.6, -0.2], 58.0)]);
    // La escotilla de en medio, con su visera.
    a.hueco(&c, [-0.07, 0.28], [80.0, 104.0], 53);
    a.placa(&c, BLANCO, [-0.08, 0.27], [73.0, 78.0], 0.07);
    a.placa(&c, NEGRO, [0.12, 0.2], [56.0, 62.0], 0.0);
    a.placa(&c, GRIS, [0.03, 0.08], [55.0, 62.0], 0.012);
    a.maquinas(&c, [0.32, 0.36], [58.0, 116.0], 54);
    // La puerta.
    a.maquinas(&c, [0.46, 0.62], [54.0, 116.0], 55);
    a.marco(&c, NEGRO, [0.46, 0.62], [54.0, 116.0], 0.02, 0.012);
    a.marco(&c, BLANCO, [0.44, 0.64], [51.0, 119.0], 0.022, 0.035);
    for z in [0.68, 0.72, 0.76] {
        a.placa(&c, GRIS, [z, z + 0.018], [14.0, 140.0], 0.014);
    }
    a.marco(&c, SOMBRA, [0.81, 0.89], [66.0, 98.0], 0.006, 0.006);
    // El parabrisas y lo que hay detrás.
    let cabina = Cuerpo::new(
        0.0,
        &[
            [-0.42, 0.18, 0.1, 0.03, 0.04, 3.0],
            [-0.18, 0.22, 0.18, 0.12, 0.05, 3.0],
            [-0.1, 0.24, 0.19, 0.14, 0.05, 3.0],
            [0.2, 0.25, 0.18, 0.13, 0.05, 3.0],
            [0.4, 0.26, 0.15, 0.07, 0.05, 3.0],
        ],
    );
    a.cuerpo(&cabina, [0.0, 0.0], BLANCO);
    a.placa(&cabina, NEGRO, [-0.41, -0.18], [-52.0, 52.0], 0.007);
    for g in [16.0, 34.0] {
        a.placa(&cabina, SOMBRA, [-0.4, -0.18], [g, g + 2.0], 0.012);
    }
    a.ranuras(&cabina, [-0.06, 0.06], [60.0, 74.0], 3);
    a.cunas(&[
        (
            MAQUINA,
            [-0.12, 0.37, 0.06],
            [0.12, 0.41, 0.4],
            [0.04, 0.02],
        ),
        (BLANCO, [-0.14, 0.4, 0.02], [0.14, 0.43, 0.32], [0.05, 0.05]),
        (GRIS, [-0.16, 0.29, 0.44], [0.16, 0.34, 0.72], [0.02, 0.1]),
        (
            BLANCO,
            [0.24, -0.17, -0.26],
            [0.42, -0.14, 0.02],
            [0.14, 0.02],
        ),
    ]);
    let vaina = Cuerpo::new(
        0.24,
        &[
            [-0.08, -0.2, 0.06, 0.05, 0.05, 2.4],
            [-0.02, -0.2, 0.085, 0.07, 0.07, 2.4],
            [0.36, -0.2, 0.085, 0.07, 0.07, 2.4],
            [0.42, -0.2, 0.05, 0.05, 0.05, 2.4],
        ],
    );
    a.cuerpo(&vaina, [0.0, 0.0], BLANCO);
    a.juntas(&vaina, &[0.06, 0.24, 0.3], [5.0, 175.0], &[]);
    a.placa(&vaina, SOMBRA, [0.1, 0.2], [62.0, 84.0], 0.0);
    a.antenas(
        &[[0.12, 0.17, -0.74], [-0.15, 0.34, 0.6], [0.2, 0.33, 0.7]],
        0.12,
    );
    a.lomo(&c, [-0.3, 0.70], 105);
    a.barriga(&c, [-0.84, 0.84], 56);
}

/// Una cuña fina de boca estrecha, con una gran toma cuadrada a cada costado, un puntal debajo y el motor a la vista.
fn javelin(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.09, 0.2, 0.07, 0.09, 4.4],
            [-0.985, -0.09, 0.22, 0.09, 0.11, 4.4],
            [-0.9, -0.06, 0.245, 0.17, 0.14, 3.6],
            [-0.65, -0.01, 0.275, 0.21, 0.17, 3.2],
            [-0.2, 0.05, 0.29, 0.24, 0.19, 3.0],
            [0.3, 0.09, 0.285, 0.26, 0.2, 3.0],
            [0.8, 0.11, 0.25, 0.23, 0.18, 3.0],
            [0.95, 0.11, 0.2, 0.18, 0.14, 2.6],
        ],
    );
    a.cuerpo(&c, [0.08, 0.05], BLANCO);
    a.reja([-0.09, 0.16, 0.06], -0.94, 61);
    a.sesgada(&c, SOMBRA, [-0.86, -0.8], [40.0, 56.0], 0.0, 0.04);
    a.placa(&c, NEGRO, [-0.86, -0.78], [18.0, 36.0], 0.0);
    // La fila de escotillas del lomo.
    for i in 0..5 {
        let z = -0.62 + 0.17 * i as f32;
        a.maquinas(&c, [z, z + 0.1], [20.0, 29.0], 62 + i);
    }
    a.placa(&c, ADORNO, [-0.66, -0.645], [58.0, 74.0], 0.006);
    a.placa(&c, ADORNO, [-0.62, -0.53], [90.0, 96.0], 0.006);
    a.placa(&c, NEGRO, [-0.73, -0.7], [92.0, 97.0], 0.0);
    a.placa(&c, NEGRO, [-0.82, -0.8], [104.0, 118.0], 0.0);
    a.placa(&c, NEGRO, [-0.77, -0.75], [108.0, 122.0], 0.0);
    a.ranuras(&c, [-0.55, -0.47], [64.0, 72.0], 4);
    a.maquinas(&c, [-0.68, -0.48], [112.0, 121.0], 68);
    a.placa(&c, GRIS, [-0.28, -0.1], [50.0, 58.0], 0.014);
    a.placa(&c, GRIS, [-0.46, -0.36], [84.0, 98.0], 0.02);
    a.maquinas(&c, [-0.24, 0.14], [86.0, 102.0], 69);
    a.sesgada(&c, BLANCO, [-0.3, -0.24], [62.0, 102.0], 0.04, 0.08);
    a.placa(&c, BLANCO, [-0.22, 0.12], [82.0, 87.0], 0.045);
    a.juntas(
        &c,
        &[-0.74, -0.42, 0.05],
        [14.0, 130.0],
        &[([-0.9, 0.1], 80.0), ([-0.74, 0.1], 42.0)],
    );
    // La toma cuadrada, que se afila hacia atrás.
    let toma = Cuerpo::new(
        0.29,
        &[
            [0.16, 0.14, 0.1, 0.1, 0.12, 7.0],
            [0.18, 0.14, 0.115, 0.115, 0.135, 7.0],
            [0.4, 0.15, 0.12, 0.13, 0.15, 7.0],
            [0.86, 0.14, 0.085, 0.13, 0.1, 6.0],
            [0.9, 0.14, 0.07, 0.11, 0.08, 6.0],
        ],
    );
    a.cuerpo(&toma, [0.12, 0.0], BLANCO);
    for y in [0.08, 0.14, 0.2] {
        a.cajas(&[(MAQUINA, [0.21, y, 0.19], [0.37, y + 0.014, 0.26])]);
    }
    a.ranuras(&toma, [0.38, 0.42], [58.0, 122.0], 2);
    a.placa(&toma, GRIS, [0.6, 0.72], [66.0, 69.0], 0.006);
    a.juntas(&toma, &[0.5, 0.78], [40.0, 140.0], &[]);
    a.maquinas(&c, [0.42, 0.88], [108.0, 124.0], 70);
    // El puntal de debajo, con su vaina.
    let puntal = Cuerpo::new(
        0.25,
        &[
            [-0.16, -0.09, 0.03, 0.025, 0.025, 2.4],
            [0.1, -0.1, 0.06, 0.045, 0.05, 2.4],
            [0.3, -0.11, 0.085, 0.07, 0.075, 2.4],
            [0.6, -0.12, 0.07, 0.055, 0.06, 2.4],
            [0.72, -0.12, 0.03, 0.03, 0.03, 2.4],
        ],
    );
    a.cuerpo(&puntal, [0.0, 0.0], BLANCO);
    a.maquinas(&puntal, [0.32, 0.46], [68.0, 104.0], 71);
    a.placa(&puntal, SOMBRA, [0.2, 0.24], [60.0, 90.0], 0.0);
    // El motor, desnudo en la popa.
    let motor = Cuerpo::new(
        0.0,
        &[
            [0.88, 0.11, 0.23, 0.18, 0.15, 2.3],
            [0.94, 0.11, 0.24, 0.19, 0.16, 2.3],
            [1.0, 0.11, 0.2, 0.16, 0.13, 2.3],
        ],
    );
    a.cuerpo(&motor, [0.0, 0.04], MAQUINA);
    a.maquinas(&motor, [0.89, 0.99], [2.0, 178.0], 72);
    a.cunas(&[
        (GRIS, [-0.12, 0.32, 0.16], [0.12, 0.38, 0.7], [0.16, 0.06]),
        (
            MAQUINA,
            [-0.05, 0.37, 0.36],
            [0.05, 0.41, 0.58],
            [0.04, 0.03],
        ),
        (BLANCO, [0.12, 0.3, 0.42], [0.22, 0.36, 0.8], [0.08, 0.04]),
    ]);
    a.antenas(&[[0.08, 0.36, 0.5], [-0.1, 0.36, 0.56]], 0.08);
    a.lomo(&c, [-0.3, 0.70], 106);
    a.barriga(&c, [-0.8, 0.84], 73);
}

/// Aerodinámica como un coche, con el parabrisas largo y negro, el lomo levantado, un motor redondo a cada costado y una vaina
/// cuadrada encima.
fn barracuda(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.14, 0.18, 0.06, 0.08, 4.0],
            [-0.985, -0.14, 0.205, 0.08, 0.1, 4.0],
            [-0.85, -0.12, 0.25, 0.14, 0.13, 3.2],
            [-0.6, -0.08, 0.285, 0.21, 0.17, 2.8],
            [-0.25, -0.03, 0.31, 0.28, 0.22, 2.7],
            [0.1, 0.0, 0.31, 0.29, 0.23, 2.7],
            [0.3, 0.02, 0.28, 0.27, 0.2, 2.7],
            [0.8, 0.06, 0.21, 0.19, 0.14, 2.7],
        ],
    );
    a.cuerpo(&c, [0.06, 0.05], BLANCO);
    a.reja([-0.14, 0.14, 0.05], -0.95, 81);
    a.placa(&c, NEGRO, [-0.93, -0.88], [-34.0, 34.0], 0.0);
    a.ranuras(&c, [-0.925, -0.885], [-32.0, 32.0], 2);
    // El parabrisas.
    let cabina = Cuerpo::new(
        0.0,
        &[
            [-0.68, 0.06, 0.06, 0.03, 0.05, 2.4],
            [-0.5, 0.12, 0.15, 0.07, 0.06, 2.4],
            [-0.28, 0.18, 0.18, 0.115, 0.08, 2.4],
            [-0.12, 0.2, 0.18, 0.12, 0.08, 2.4],
            [0.1, 0.22, 0.16, 0.1, 0.08, 2.4],
        ],
    );
    a.cuerpo(&cabina, [0.0, 0.0], BLANCO);
    a.placa(&cabina, NEGRO, [-0.67, -0.18], [-74.0, 74.0], 0.007);
    a.placa(&cabina, SOMBRA, [-0.42, -0.41], [-72.0, 72.0], 0.012);
    a.placa(&cabina, BLANCO, [-0.67, -0.18], [-2.5, 2.5], 0.013);
    // El costado: el faldón, el foco y la escotilla en diagonal.
    a.placa(&c, BLANCO, [-0.8, -0.36], [96.0, 110.0], 0.035);
    a.placa(&c, NEGRO, [-0.56, -0.46], [101.0, 106.0], 0.04);
    a.placa(&c, SOMBRA, [-0.76, -0.6], [102.0, 104.0], 0.04);
    a.hueco(&c, [-0.69, -0.655], [66.0, 74.0], 82);
    a.sesgada(&c, NEGRO, [-0.4, -0.22], [80.0, 108.0], 0.005, 0.06);
    a.sesgada(&c, MAQUINA, [-0.37, -0.26], [84.0, 104.0], 0.012, 0.06);
    a.sesgada(&c, BLANCO, [-0.48, -0.42], [66.0, 92.0], 0.03, 0.1);
    a.ranuras(&c, [-0.12, 0.02], [54.0, 62.0], 4);
    a.placa(&c, SOMBRA, [-0.13, 0.12], [70.0, 73.0], 0.0);
    for z in [-0.14, 0.0] {
        a.marco(&c, GRIS, [z, z + 0.09], [92.0, 104.0], 0.008, 0.012);
    }
    a.placa(&c, BLANCO, [0.14, 0.17], [12.0, 138.0], 0.02);
    a.placa(&c, BLANCO, [0.2, 0.23], [12.0, 138.0], 0.02);
    a.juntas(
        &c,
        &[-0.74, -0.18, 0.1],
        [22.0, 130.0],
        &[([-0.9, -0.2], 56.0), ([-0.18, 0.1], 84.0)],
    );
    a.maquinas(&c, [0.25, 0.78], [56.0, 126.0], 83);
    // El motor.
    let motor = Cuerpo::new(
        0.36,
        &[
            [0.12, -0.1, 0.135, 0.135, 0.135, 2.0],
            [0.15, -0.1, 0.16, 0.16, 0.16, 2.0],
            [0.62, -0.1, 0.16, 0.16, 0.16, 2.0],
            [0.7, -0.1, 0.145, 0.145, 0.145, 2.0],
            [0.86, -0.1, 0.12, 0.12, 0.12, 2.0],
        ],
    );
    a.cuerpo(&motor, [0.09, 0.0], BLANCO);
    a.placa(&motor, MAQUINA, [0.13, 0.17], [2.0, 178.0], 0.012);
    a.placa(&motor, MAQUINA, [0.13, 0.17], [182.0, 358.0], 0.012);
    a.turbina([0.36, -0.1, 0.17], 0.12);
    a.placa(&motor, BLANCO, [0.24, 0.28], [2.0, 178.0], 0.012);
    a.placa(&motor, GRIS, [0.34, 0.4], [78.0, 96.0], 0.014);
    a.placa(&motor, NEGRO, [0.46, 0.49], [92.0, 104.0], 0.0);
    a.ranuras(&motor, [0.72, 0.84], [20.0, 160.0], 4);
    a.juntas(&motor, &[0.32, 0.56, 0.6], [5.0, 175.0], &[]);
    // La vaina cuadrada, encima.
    let vaina = Cuerpo::new(
        0.25,
        &[
            [0.26, 0.2, 0.08, 0.07, 0.07, 5.0],
            [0.28, 0.2, 0.09, 0.08, 0.08, 5.0],
            [0.68, 0.21, 0.09, 0.08, 0.08, 5.0],
            [0.78, 0.21, 0.05, 0.05, 0.05, 5.0],
        ],
    );
    a.cuerpo(&vaina, [0.07, 0.0], BLANCO);
    a.maquinas(&vaina, [0.3, 0.42], [64.0, 110.0], 84);
    a.juntas(&vaina, &[0.48, 0.62], [30.0, 150.0], &[]);
    a.ranuras(&vaina, [0.52, 0.6], [80.0, 92.0], 3);
    // El lomo levantado, con sus tubos.
    a.cunas(&[
        (GRIS, [-0.14, 0.28, -0.08], [0.14, 0.35, 0.72], [0.1, 0.06]),
        (BLANCO, [-0.2, 0.33, 0.12], [0.2, 0.37, 0.66], [0.12, 0.04]),
        (MAQUINA, [-0.05, 0.36, 0.0], [0.05, 0.42, 0.42], [0.1, 0.04]),
        (GRIS, [0.1, -0.31, -0.12], [0.26, -0.2, 0.2], [0.08, 0.02]),
    ]);
    a.largas(&[([0.16, 0.33, 0.62], 0.24), ([0.08, 0.35, 0.6], 0.22)]);
    a.lomo(&c, [-0.3, 0.70], 107);
    a.barriga(&c, [-0.8, 0.72], 85);
}

/// Una cápsula larga que se afila hasta una boca alta y negra, partida por las máquinas, con un gran anillo a popa.
fn nautilus(a: &mut Astillero) {
    let c = Cuerpo::new(
        0.0,
        &[
            [-1.0, -0.08, 0.115, 0.11, 0.13, 3.4],
            [-0.985, -0.08, 0.14, 0.13, 0.15, 3.4],
            [-0.84, -0.05, 0.205, 0.17, 0.17, 2.9],
            [-0.5, 0.0, 0.265, 0.22, 0.2, 2.8],
            [0.0, 0.04, 0.29, 0.26, 0.21, 2.8],
            [0.3, 0.06, 0.28, 0.27, 0.2, 2.8],
            [0.5, 0.06, 0.25, 0.25, 0.18, 2.8],
            [0.9, 0.06, 0.22, 0.2, 0.16, 2.8],
        ],
    );
    a.cuerpo(&c, [0.08, 0.05], BLANCO);
    a.reja([-0.09, 0.085, 0.1], -0.95, 91);
    a.placa(&c, NEGRO, [-0.99, -0.965], [-30.0, 30.0], 0.006);
    a.sesgada(&c, NEGRO, [-0.86, -0.83], [14.0, 40.0], 0.0, 0.06);
    a.sesgada(&c, MAQUINA, [-0.8, -0.75], [10.0, 36.0], 0.0, 0.06);
    a.placa(&c, NEGRO, [-0.68, -0.64], [80.0, 85.0], 0.0);
    a.ranuras(&c, [-0.58, -0.46], [74.0, 78.0], 3);
    a.marco(&c, GRIS, [-0.36, -0.32], [82.0, 94.0], 0.006, 0.008);
    a.maquinas(&c, [-0.62, -0.46], [112.0, 118.0], 92);
    a.placa(&c, ROJO, [-0.4, -0.38], [112.0, 114.0], 0.006);
    a.juntas(
        &c,
        &[-0.72, -0.4, -0.12],
        [14.0, 130.0],
        &[([-0.9, -0.1], 62.0), ([-0.72, 0.1], 104.0)],
    );
    // El corte de en medio, en escalera.
    a.maquinas(&c, [-0.1, 0.12], [56.0, 78.0], 93);
    a.placa(&c, BLANCO, [-0.09, 0.05], [79.0, 84.0], 0.02);
    a.placa(&c, BLANCO, [0.14, 0.32], [48.0, 66.0], 0.045);
    a.maquinas(&c, [0.12, 0.5], [66.0, 128.0], 94);
    a.sesgada(&c, BLANCO, [0.12, 0.18], [76.0, 116.0], 0.04, 0.03);
    a.maquinas(&c, [0.36, 0.52], [30.0, 66.0], 95);
    a.vigas(
        &[
            ([0.24, -0.06, 0.24], [0.36, -0.02, 0.6]),
            ([0.24, -0.1, 0.3], [0.3, -0.12, 0.6]),
        ],
        0.03,
    );
    // El anillo.
    let anillo = Cuerpo::new(
        0.0,
        &[
            [0.52, 0.06, 0.3, 0.28, 0.27, 3.0],
            [0.56, 0.06, 0.37, 0.33, 0.32, 3.0],
            [0.66, 0.06, 0.39, 0.34, 0.33, 3.0],
            [0.9, 0.06, 0.37, 0.32, 0.3, 3.0],
            [0.97, 0.06, 0.29, 0.26, 0.24, 3.0],
        ],
    );
    a.cuerpo(&anillo, [0.0, 0.05], BLANCO);
    a.placa(&anillo, NEGRO, [0.61, 0.635], [74.0, 100.0], 0.0);
    a.placa(&anillo, NEGRO, [0.7, 0.9], [58.0, 118.0], 0.0);
    a.marco(&anillo, BLANCO, [0.7, 0.9], [58.0, 118.0], 0.016, 0.03);
    a.placa(&anillo, MAQUINA, [0.72, 0.88], [64.0, 112.0], 0.025);
    a.placa(&anillo, GRIS, [0.75, 0.86], [70.0, 106.0], 0.05);
    for g in [76.0, 86.0, 96.0] {
        a.placa(&anillo, NEGRO, [0.76, 0.85], [g, g + 3.0], 0.056);
    }
    a.placa(&anillo, GRIS, [0.62, 0.7], [24.0, 36.0], 0.014);
    a.placa(&anillo, ADORNO, [0.6, 0.615], [104.0, 107.0], 0.007);
    a.placa(&anillo, GRIS, [0.66, 0.78], [128.0, 142.0], 0.02);
    a.juntas(&anillo, &[0.585], [4.0, 176.0], &[]);
    a.cunas(&[
        (GRIS, [-0.11, 0.29, -0.08], [0.11, 0.35, 0.5], [0.14, 0.02]),
        (
            MAQUINA,
            [-0.12, 0.34, 0.14],
            [0.12, 0.38, 0.44],
            [0.04, 0.04],
        ),
        (BLANCO, [-0.14, 0.38, 0.6], [0.14, 0.42, 0.84], [0.06, 0.06]),
    ]);
    a.largas(&[([0.3, 0.04, 0.92], 0.18)]);
    a.antenas(&[[0.12, 0.38, 0.66], [-0.12, 0.38, 0.72]], 0.07);
    a.lomo(&c, [-0.3, 0.45], 108);
    a.barriga(&c, [-0.82, 0.6], 96);
}
