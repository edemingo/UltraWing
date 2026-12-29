//! La nave que lleva el tablero en la cubierta: un casco que se ensancha hacia popa, con la proa cortada y en el
//! corte la turbina por la que tragan los motores, y el puente de mando detrás. No se toca: el borde del tablero
//! no deja llegar a ella.

use crate::flota::azar;
use crate::mates::*;
use std::f32::consts::TAU;

/// Lo que se le parece al color del casco cada trozo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tono {
    Casco,
    Oscuro,
    /// Lo que da luz, de su propio color.
    Luz(V3),
    /// Lo que arde dentro de la turbina, y cuánto.
    Brasa(f32),
}

impl Tono {
    /// Su color, y si da luz ella misma.
    pub fn pintar(self, casco: V3, fuego: V3) -> (V3, bool) {
        match self {
            Self::Casco => (por(casco, 0.75), false),
            Self::Oscuro => (por(casco, 0.45), false),
            Self::Luz(suya) => (suya, true),
            Self::Brasa(cuanto) => (por(fuego, cuanto), true),
        }
    }
}

/// El ancho del tablero con el que está dibujada. Con otro, crece o encoge a la vez.
const ANCHO: f32 = 60.0;
/// Y su largo: la proa y la popa miden siempre lo mismo, y lo de en medio se estira.
const LARGO: f32 = 240.0;
/// La altura de su cubierta: justo por debajo del tablero, que mide eso de grueso.
const CUBIERTA: f32 = -0.3;
/// Dónde está el corte de proa y dónde acaba la popa.
const PROA: f32 = -9.0;
const POPA: f32 = 262.0;
/// Lo que se separa del centro la cubierta, de proa a popa.
const COSTADO: [[f32; 2]; 3] = [[PROA, 42.0], [150.0, 64.0], [POPA, 84.0]];
/// La placa de arriba sobresale un poco más.
const VUELO: f32 = 1.5;

pub const MOTOR: V3 = [0.47, 0.78, 1.0];
/// Cada motor: lo que se separa del centro, su altura y su radio.
const MOTORES: [V3; 5] = [
    [0.0, -20.0, 10.0],
    [-27.0, -20.0, 10.0],
    [27.0, -20.0, 10.0],
    [-50.0, -16.0, 5.0],
    [50.0, -16.0, 5.0],
];
const NUCLEO: V3 = [0.92, 0.98, 1.0];
/// Las luces de los costados y de la admisión.
const AZUL: V3 = [0.35, 0.85, 1.0];
const AMBAR: V3 = [1.0, 0.72, 0.3];
/// La turbina: su altura, su radio, sus palas y los lados de sus círculos.
const TURBINA: [f32; 2] = [-21.0, 17.0];
const PALAS: usize = 18;
const LADOS: usize = 32;

/// Una cara plana y convexa, que se ve por el lado al que mira.
type Cara = (Vec<V3>, Tono);

#[derive(Default)]
pub struct Casco {
    pub caras: Vec<Cara>,
    /// Los filos que se marcan.
    pub filos: Vec<[V3; 2]>,
}

/// Un trozo del costado, de proa a popa: dónde está, y medio perfil de arriba abajo.
type Seccion = (f32, Vec<[f32; 2]>);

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

/// Lo que se separa del centro la cubierta a cierta altura del casco, con las medidas del dibujo.
fn costado(z: f32) -> f32 {
    let i = (z > COSTADO[1][0]) as usize;
    let ([z0, w0], [z1, w1]) = (COSTADO[i], COSTADO[i + 1]);
    w0 + (w1 - w0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0)
}

/// De una nave dibujada a una de verdad, a lo largo.
fn estirar(z: f32, ancho: f32, largo: f32) -> f32 {
    let k = escala(ancho);
    if z < 0.0 {
        z * k
    } else if z < LARGO {
        z / LARGO * largo
    } else {
        largo + (z - LARGO) * k
    }
}

/// Al revés que `estirar`.
fn encoger(z: f32, ancho: f32, largo: f32) -> f32 {
    let k = escala(ancho);
    if z < 0.0 {
        z / k
    } else if z < largo {
        z / largo * LARGO
    } else {
        LARGO + (z - largo) / k
    }
}

/// Lo que se separa del centro la nave en un sitio a lo largo.
pub fn manga(ancho: f32, largo: f32, z: f32) -> f32 {
    (costado(encoger(z, ancho, largo)) + VUELO) * escala(ancho)
}

/// Las esquinas de lo que ocupa vista desde arriba.
pub fn planta(ancho: f32, largo: f32) -> [[f32; 2]; 4] {
    let (k, medio) = (escala(ancho), ancho / 2.0);
    // Con la turbina, que asoma por delante, y los motores, por detrás.
    let (z0, z1) = ((PROA - 13.0) * k, largo + (POPA + 8.0 - LARGO) * k);
    let [w0, w1] = [COSTADO[0], COSTADO[2]].map(|c| (c[1] + VUELO) * k);
    [
        [medio - w0, z0],
        [medio + w0, z0],
        [medio + w1, z1],
        [medio - w1, z1],
    ]
}

/// El centro y el radio de cada motor.
pub fn motores(ancho: f32, largo: f32) -> [(V3, f32); 5] {
    let k = escala(ancho);
    MOTORES.map(|[x, y, radio]| {
        let z = estirar(POPA + radio * 0.8, ancho, largo);
        ([ancho / 2.0 + x * k, y * k, z], radio * k)
    })
}

/// El centro y el radio de la turbina, que mira hacia -z.
pub fn turbina(ancho: f32) -> (V3, f32) {
    let k = escala(ancho);
    ([ancho / 2.0, TURBINA[0] * k, PROA * k], TURBINA[1] * k)
}

/// Si debajo de un punto hay nave, y no espacio.
pub fn debajo(ancho: f32, largo: f32, [x, _, z]: V3) -> bool {
    let dentro = PROA * escala(ancho)..estirar(POPA, ancho, largo);
    dentro.contains(&z) && (x - ancho / 2.0).abs() < manga(ancho, largo, z)
}

/// Un círculo alrededor de un punto, mirando a lo largo.
fn corona([x, y, z]: V3, radio: f32) -> [V3; LADOS] {
    std::array::from_fn(|i| {
        let (s, c) = (i as f32 / LADOS as f32 * TAU).sin_cos();
        [x + c * radio, y + s * radio, z]
    })
}

/// Lo que gira de la turbina, las palas y el cono, con el centro en el origen y de radio 1.
pub fn palas() -> Casco {
    let mut casco = Casco::default();
    let paso = TAU / PALAS as f32;
    for i in 0..PALAS {
        // Retorcidas: más tumbadas en la punta.
        let p = [
            (0.24, 0.0, -0.36),
            (0.60, 0.10, -0.32),
            (0.93, 0.26, -0.26),
            (0.93, 0.26 + paso * 0.72, -0.12),
            (0.60, 0.10 + paso * 0.66, -0.14),
            (0.24, paso * 0.6, -0.18),
        ]
        .map(|(radio, vira, z): (f32, f32, f32)| {
            let (s, c) = (i as f32 * paso + vira).sin_cos();
            [c * radio, s * radio, z]
        });
        for [a, b, c, d] in [[0, 1, 4, 5], [1, 2, 3, 4]].map(|c| c.map(|i| p[i])) {
            for t in [vec![a, b, c], vec![a, c, d]] {
                // Se ven por los dos lados.
                casco.cara(t.clone(), Tono::Casco, [0.0, 0.0, 9.0]);
                casco.cara(t, Tono::Oscuro, [0.0, 0.0, -9.0]);
            }
        }
        (casco.filos).extend([[p[0], p[1]], [p[1], p[2]], [p[2], p[3]]]);
    }
    let cono = [(0.27, -0.2), (0.24, -0.42), (0.15, -0.58), (0.02, -0.66)];
    for par in cono.windows(2) {
        let [a, b] = [par[0], par[1]].map(|(radio, z)| corona([0.0, 0.0, z], radio));
        for i in 0..LADOS {
            let j = (i + 1) % LADOS;
            let tono = if i % 8 < 2 {
                Tono::Brasa(1.0)
            } else {
                Tono::Casco
            };
            for t in [vec![a[i], a[j], b[j]], vec![a[i], b[j], b[i]]] {
                casco.cara(t, tono, [0.0; 3]);
            }
        }
    }
    casco
}

fn largo_de(v: V3) -> f32 {
    crate::mates::largo(v)
}

fn normal(cara: &[V3]) -> V3 {
    vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0]))
}

/// Dibuja con las medidas del tablero de 60 x 240 y el centro en x = 0, y lo lleva a las de otro.
struct Obra {
    casco: Casco,
    ancho: f32,
    largo: f32,
}

impl Obra {
    fn punto(&self, [x, y, z]: V3) -> V3 {
        let k = escala(self.ancho);
        let z = estirar(z, self.ancho, self.largo);
        [self.ancho / 2.0 + x * k, y * k, z]
    }

    /// Una cara en triángulos: al estirarla puede dejar de ser plana.
    fn cara(&mut self, cara: &[V3], tono: Tono, dentro: V3) {
        let dentro = self.punto(dentro);
        for i in 1..cara.len() - 1 {
            let t = [cara[0], cara[i], cara[i + 1]].map(|p| self.punto(p));
            if largo_de(normal(&t)) > 1e-4 {
                self.casco.cara(t.to_vec(), tono, dentro);
            }
        }
    }

    fn filo(&mut self, a: V3, b: V3) {
        let filo = [self.punto(a), self.punto(b)];
        self.casco.filos.push(filo);
    }

    /// Un cuerpo de secciones simétricas alrededor de una línea a lo largo. Los tonos son el de arriba y el de cada
    /// banda de los costados, y el último vale para las que falten.
    fn cuerpo(&mut self, x: f32, secciones: &[Seccion], tonos: &[Tono]) {
        let n = secciones[0].1.len();
        let tono = |banda: usize| tonos[banda.min(tonos.len() - 1)];
        let anillos: Vec<Vec<V3>> = (secciones.iter())
            .map(|(z, medio)| {
                let lado = |signo: f32| medio.iter().map(move |[w, y]| [x + signo * w, *y, *z]);
                lado(1.0).chain(lado(-1.0).rev()).collect()
            })
            .collect();
        let centro = |anillo: &[V3]| {
            let total = anillo.iter().fold([0.0; 3], |s, p| suma(s, *p));
            por(total, 1.0 / anillo.len() as f32)
        };
        for par in anillos.windows(2) {
            let (a, b) = (&par[0], &par[1]);
            let dentro = por(suma(centro(a), centro(b)), 0.5);
            for i in 0..2 * n {
                let j = (i + 1) % (2 * n);
                // La que cierra el anillo es la de arriba.
                let banda = if j == 0 {
                    0
                } else {
                    (i + 1).min(2 * n - 1 - i)
                };
                self.cara(&[a[i], b[i], b[j], a[j]], tono(banda), dentro);
                self.filo(a[i], b[i]);
            }
        }
        let fin = anillos.len() - 1;
        for (tapa, otra) in [(0, 1), (fin, fin - 1)] {
            self.cara(&anillos[tapa], tono(1), centro(&anillos[otra]));
        }
        for anillo in &anillos {
            for (i, p) in anillo.iter().enumerate() {
                self.filo(*p, anillo[(i + 1) % anillo.len()]);
            }
        }
    }

    /// Una caja, y otra igual al otro lado.
    fn cajas(&mut self, min: V3, max: V3, tono: Tono) {
        let (x, w) = ((min[0] + max[0]) / 2.0, (max[0] - min[0]) / 2.0);
        let perfil = vec![[w, max[1]], [w, min[1]]];
        for signo in [1.0, -1.0] {
            let secciones = [(min[2], perfil.clone()), (max[2], perfil.clone())];
            self.cuerpo(signo * x, &secciones, &[tono]);
        }
    }

    /// El casco: dos placas con una trinchera de luces entre ellas.
    fn placas(&mut self) {
        let en = |perfil: &dyn Fn(usize, f32) -> Vec<[f32; 2]>| -> Vec<Seccion> {
            let secciones = COSTADO.iter().enumerate();
            secciones.map(|(i, [z, w])| (*z, perfil(i, *w))).collect()
        };
        let arriba = en(&|_, w| vec![[w, CUBIERTA], [w + VUELO, -6.0]]);
        self.cuerpo(0.0, &arriba, &[Tono::Casco, Tono::Oscuro]);
        let trinchera = en(&|_, w| vec![[w - 4.0, -6.0], [w - 4.0, -10.0]]);
        self.cuerpo(0.0, &trinchera, &[Tono::Oscuro]);
        let abajo = en(&|_, w| vec![[w + VUELO, -10.0], [w * 0.92, -16.0], [w * 0.42, -40.0]]);
        self.cuerpo(0.0, &abajo, &[Tono::Oscuro]);
        for i in 0..33 {
            let z = 8.0 * i as f32 - 3.0;
            let color = if i % 5 == 0 { AMBAR } else { AZUL };
            for signo in [1.0, -1.0] {
                let en = |y: f32, z: f32| [signo * (costado(z) - 3.8), y, z];
                let cara = [
                    en(-9.4, z - 2.8),
                    en(-9.4, z + 2.8),
                    en(-6.6, z + 2.8),
                    en(-6.6, z - 2.8),
                ];
                self.cara(&cara, Tono::Luz(color), [0.0, -8.0, z]);
            }
        }
        // El conducto que lleva a los motores lo que traga la turbina.
        let conducto = [
            (PROA, 15.0, 10.0),
            (30.0, 15.0, 16.0),
            (225.0, 12.0, 14.0),
            (258.0, 7.5, 7.0),
        ]
        .map(|(z, w, h)| {
            let perfil = vec![[w, -30.0], [w, -30.0 - h * 0.6], [w * 0.5, -30.0 - h]];
            (z, perfil)
        });
        self.cuerpo(0.0, &conducto, &[Tono::Oscuro]);
    }

    /// Lo que hay a los lados del tablero: unas terrazas a popa y bultos por la cubierta.
    fn cubierta(&mut self) {
        for (x, alto, z) in [(46.0, 3.0, 110.0), (53.0, 6.0, 165.0), (58.0, 10.0, 205.0)] {
            let ancho = alto * 0.5 + 10.0;
            let perfil = |w: f32| vec![[w, alto], [w + 2.0, CUBIERTA]];
            for signo in [1.0, -1.0] {
                let secciones = [
                    (z, perfil(ancho * 0.2)),
                    (z + 30.0, perfil(ancho * 0.5)),
                    (258.0, perfil(ancho * 0.5)),
                ];
                self.cuerpo(signo * x, &secciones, &[Tono::Casco, Tono::Oscuro]);
            }
        }
        const BULTOS: usize = 26;
        for i in 0..BULTOS {
            let n = |cosa: usize| azar(3, i * 7 + cosa);
            let x = 36.0 + 5.0 * n(0);
            let z = 16.0 + 224.0 * (i as f32 + n(1)) / BULTOS as f32;
            let (ancho, largo) = (0.8 + 1.8 * n(2), 2.0 + 5.0 * n(3));
            let alto = CUBIERTA + 2.5 * (0.3 + 0.7 * n(4));
            let tono = if n(5) < 0.5 {
                Tono::Oscuro
            } else {
                Tono::Casco
            };
            self.cajas(
                [x - ancho, CUBIERTA, z - largo],
                [x + ancho, alto, z + largo],
                tono,
            );
        }
        // Las antenas del puente.
        self.cajas([24.0, 22.0, 252.0], [28.0, 40.0, 256.0], Tono::Oscuro);
    }

    /// Una superficie redonda alrededor de una línea a lo largo: el radio y el sitio de cada borde.
    fn aro(&mut self, x: f32, y: f32, bordes: [[f32; 2]; 2], tono: Tono, por_fuera: bool) {
        let [a, b] = bordes.map(|[radio, z]| corona([x, y, z], radio));
        let medio = (bordes[0][1] + bordes[1][1]) / 2.0;
        for i in 0..LADOS {
            let j = (i + 1) % LADOS;
            let dentro = if por_fuera {
                [x, y, medio]
            } else {
                // Por dentro, lo macizo es lo que queda alrededor.
                let p = por(suma(a[i], a[j]), 0.5);
                [2.0 * p[0] - x, 2.0 * p[1] - y, medio]
            };
            self.cara(&[a[i], a[j], b[j], b[i]], tono, dentro);
        }
    }

    /// La admisión de proa: el labio de la turbina, su conducto con la luz al fondo, y una toma a cada lado. Lo que
    /// gira va aparte.
    fn admision(&mut self) {
        let [y, radio] = TURBINA;
        let borde = |r: f32, z: f32| [r * radio, PROA + z * radio];
        for (bordes, tono, por_fuera) in [
            ([borde(1.22, 0.0), borde(1.25, -0.35)], Tono::Oscuro, true),
            ([borde(1.25, -0.35), borde(1.2, -0.62)], Tono::Casco, true),
            ([borde(1.2, -0.62), borde(1.1, -0.72)], Tono::Casco, true),
            ([borde(1.1, -0.72), borde(1.0, -0.62)], Tono::Casco, false),
            ([borde(1.0, -0.62), borde(0.94, -0.05)], Tono::Oscuro, false),
        ] {
            self.aro(0.0, y, bordes, tono, por_fuera);
        }
        for [radio, z] in [borde(1.2, -0.62), borde(1.0, -0.62), borde(0.94, -0.05)] {
            let aro = corona([0.0, y, z], radio);
            for i in 0..LADOS {
                self.filo(aro[i], aro[(i + 1) % LADOS]);
            }
        }
        // El fondo, y un aro encendido delante.
        let detras = [0.0, y, 50.0];
        for (r, z, luz) in [(0.96, -0.04, 0.3), (0.94, -0.05, 1.0)] {
            let [radio, z] = borde(r, z);
            let fuera = corona([0.0, y, z], radio);
            if r > 0.95 {
                self.cara(&fuera, Tono::Brasa(luz), detras);
                continue;
            }
            let dentro = corona([0.0, y, z - 0.2], radio * 0.92);
            for i in 0..LADOS {
                let j = (i + 1) % LADOS;
                let cara = [fuera[i], fuera[j], dentro[j], dentro[i]];
                self.cara(&cara, Tono::Brasa(luz), detras);
            }
        }
        for signo in [1.0, -1.0] {
            let x = signo * 31.5;
            let toma = [
                (PROA - 6.0, vec![[7.5, -3.0], [7.5, -17.0]]),
                (PROA, vec![[8.5, -2.0], [8.5, -19.0]]),
            ];
            self.cuerpo(x, &toma, &[Tono::Oscuro]);
            for i in 0..4 {
                let y = -5.0 - 3.2 * i as f32;
                let en = |x: f32, y: f32| [x, y, PROA - 6.3];
                let lama = [
                    en(x - 6.3, y),
                    en(x + 6.3, y),
                    en(x + 6.3, y - 1.2),
                    en(x - 6.3, y - 1.2),
                ];
                self.cara(&lama, Tono::Luz(AZUL), [x, y, 0.0]);
            }
        }
    }

    /// Los motores: una tobera que se abre, la llama y su centro.
    fn motores(&mut self) {
        for [x, y, radio] in MOTORES {
            let fin = POPA + radio * 0.7;
            let tobera = [[radio * 0.95, POPA], [radio * 1.15, fin]];
            self.aro(x, y, tobera, Tono::Oscuro, true);
            for (parte, sale, tono) in [
                (1.15, 0.0, Tono::Oscuro),
                (0.95, 0.15, Tono::Luz(MOTOR)),
                (0.55, 0.3, Tono::Luz(NUCLEO)),
            ] {
                let cara = corona([x, y, fin + sale], radio * parte);
                self.cara(&cara, tono, [x, y, POPA - 5.0]);
            }
        }
    }
}

impl Casco {
    /// La que le corresponde a un tablero de tantos huecos de ancho y de largo.
    pub fn new(ancho: f32, largo: f32) -> Self {
        let mut obra = Obra {
            casco: Self::default(),
            ancho,
            largo,
        };
        obra.placas();
        obra.cubierta();
        obra.admision();
        obra.motores();
        let mut casco = obra.casco;
        // El puente de mando. Sus luces van aparte: se pueden romper.
        let tonos = [Tono::Oscuro, Tono::Oscuro, Tono::Casco];
        for ([min, max], tono) in puente(ancho, largo).into_iter().zip(tonos) {
            casco.caja(min, max, tono);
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

    fn caja(&mut self, min: V3, max: V3, tono: Tono) {
        let dentro = por(suma(min, max), 0.5);
        // Cada esquina, según el lado de cada eje en el que está.
        let esquina = |i: usize| [0, 1, 2].map(|eje| [min, max][i >> eje & 1][eje]);
        for eje in 0..3 {
            let [a, b] = [1 << ((eje + 1) % 3), 1 << ((eje + 2) % 3)];
            for lado in [0, 1 << eje] {
                let cara = [0, a, a | b, b].map(|i| esquina(lado | i));
                self.cara(cara.to_vec(), tono, dentro);
            }
            let puntas = [0, a, b, a | b];
            (self.filos).extend(puntas.map(|i| [esquina(i), esquina(i | 1 << eje)]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLEROS: [[f32; 2]; 5] = [
        [20.0, 80.0],
        [60.0, 240.0],
        [83.0, 332.0],
        [11.0, 11.0],
        [30.0, 60.0],
    ];

    #[test]
    fn el_casco_rodea_al_tablero_sin_meterse_en_el() {
        for [ancho, largo] in TABLEROS {
            let casco = Casco::new(ancho, largo);
            let puntas = || casco.caras.iter().flat_map(|(c, _)| c);
            assert!(puntas().all(|p| p.iter().all(|n| n.is_finite())));
            for (cara, _) in &casco.caras {
                assert!(largo_de(normal(cara)) > 0.0, "{cara:?}");
                // Ninguna tapa por encima el sitio en el que se juega.
                for p in cara {
                    let encima = p[0] > 0.0 && p[0] < ancho && p[2] > 0.0 && p[2] < largo;
                    assert!(!encima || p[1] < 0.0, "{p:?}");
                }
            }
            // La proa está cortada: apenas asoma, con la turbina.
            let k = escala(ancho);
            let proa = puntas().map(|p| p[2]).fold(0.0, f32::min);
            assert!((-23.0 * k..-9.0 * k).contains(&proa), "{proa}");
            // Todo cabe en su planta.
            let planta = planta(ancho, largo);
            for p in puntas() {
                for i in 0..4 {
                    let ([ax, az], [bx, bz]) = (planta[i], planta[(i + 1) % 4]);
                    let lado = (bx - ax) * (p[2] - az) - (bz - az) * (p[0] - ax);
                    let borde = (bx - ax).hypot(bz - az);
                    assert!(lado / borde > -4.0 * k, "{p:?} {}", lado / borde);
                }
            }
        }
    }

    #[test]
    fn debajo_del_tablero_hay_nave_y_fuera_no() {
        for [ancho, largo] in TABLEROS {
            for x in [0.0, 0.5, 1.0] {
                for z in [0.0, 0.5, 1.0] {
                    assert!(debajo(ancho, largo, [x * ancho, 0.0, z * largo]));
                }
            }
            for [x, z] in [[-2.0, 0.5], [3.0, 0.5], [0.5, -1.0], [0.5, 3.0]] {
                assert!(!debajo(ancho, largo, [x * ancho, 0.0, z * largo]));
            }
            // Más ancha a popa.
            assert!(manga(ancho, largo, largo) > 1.5 * manga(ancho, largo, 0.0));
        }
    }

    #[test]
    fn las_palas_caben_en_la_turbina_y_se_ven_por_delante() {
        let palas = palas();
        let puntas = palas.caras.iter().flat_map(|(c, _)| c);
        for p in puntas.chain(palas.filos.iter().flatten()) {
            assert!(p[0].hypot(p[1]) < 0.94 && (-0.72..-0.05).contains(&p[2]));
        }
        let delante = palas.caras.iter().filter(|(c, _)| normal(c)[2] < 0.0);
        assert!(delante.count() * 2 > palas.caras.len());
    }
}
