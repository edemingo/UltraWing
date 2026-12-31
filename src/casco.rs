//! La nave que lleva el tablero en la cubierta: un casco que se ensancha hacia popa, con la proa cortada y en el
//! corte la turbina por la que tragan los motores, y el puente de mando detrás. No se toca: el borde del tablero
//! no deja llegar a ella.

use crate::capitales::Capital;
use crate::config::Config;
use crate::construcciones::{Sitio, del_casco};
use crate::flota::azar;
use crate::mates::*;
use crate::tablero::Tablero;
use crate::ventanas::{Estilo, Ventanas};
use std::f32::consts::TAU;
use std::sync::Arc;

/// Lo que se le parece al color del casco cada trozo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tono {
    Casco,
    Oscuro,
    /// Lo que da luz, de su propio color.
    Luz(V3),
    /// Chapa pintada de otro color.
    Tinte(V3),
    /// Lo que arde dentro de la turbina, y cuánto.
    Brasa(f32),
}

impl Tono {
    /// Su color, y si da luz ella misma.
    pub fn pintar(self, casco: V3, fuego: V3) -> (V3, bool) {
        match self {
            Self::Casco => (por(casco, 0.75), false),
            Self::Oscuro => (por(casco, 0.45), false),
            Self::Tinte(suyo) => (suyo, false),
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
pub const PROA: f32 = -9.0;
const POPA: f32 = 262.0;
/// Lo que se separa del centro la cubierta, de proa a popa.
const COSTADO: [[f32; 2]; 3] = [[PROA, 42.0], [150.0, 64.0], [POPA, 84.0]];
/// La placa de arriba sobresale un poco más.
const VUELO: f32 = 1.5;

pub const MOTOR: V3 = [0.47, 0.78, 1.0];
const NUCLEO: V3 = [0.92, 0.98, 1.0];
/// Las luces de los costados y de la admisión.
const AZUL: V3 = [0.35, 0.85, 1.0];
/// Lo que queda por detrás del corte el centro de una turbina embutida, por cada unidad de su radio.
pub const AL_RAS: f32 = 0.72;
/// Las palas de una turbina y los lados de sus círculos.
const PALAS: usize = 18;
const LADOS: usize = 32;

/// Una cara plana y convexa, que se ve por el lado al que mira.
type Cara = (Vec<V3>, Tono);

#[derive(Default)]
pub struct Casco {
    pub caras: Vec<Cara>,
    /// Las que encierran algo, en triángulos: todas menos las luces, que van pegadas encima.
    pub macizo: Vec<[V3; 3]>,
    /// Los filos que se marcan.
    pub filos: Vec<[V3; 2]>,
}

/// Un trozo del costado, de proa a popa: dónde está, y medio perfil de arriba abajo.
pub type Seccion = (f32, Vec<[f32; 2]>);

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

/// Las luces del puente, en la cara que da al tablero: once trozos de una sola línea.
pub fn ventanas(ancho: f32, largo: f32) -> [[V3; 2]; 11] {
    let (k, medio) = (ancho / ANCHO, ancho / 2.0);
    std::array::from_fn(|i| {
        let x = medio + (i as f32 - 5.0) * 3.8 * k;
        [
            [x - 1.9 * k, 23.7 * k, largo + 9.6 * k],
            [x + 1.9 * k, 26.5 * k, largo + 10.1 * k],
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

/// Cómo es la nave de un nivel: cuál, y lo que mide el tablero que lleva.
#[derive(Clone, Copy, Debug)]
pub struct Plano {
    pub capital: Capital,
    pub ancho: f32,
    pub largo: f32,
    /// Las construcciones y las Torres que lleva repartidas por el casco.
    pub grupos: usize,
    pub torres: usize,
    pub lanzacohetes: usize,
    /// Cómo son las ventanas y las luces de los costados.
    pub ventanas: Ventanas,
}

impl Plano {
    pub fn new(config: &Config, tablero: &Tablero) -> Self {
        let medidas = [tablero.columnas, tablero.filas].map(|n| n as f32);
        Self {
            grupos: config.construcciones_casco,
            // Donde la cubierta no las lleva, por fuera tampoco.
            torres: match config.vuelo_libre && config.torres_de_cubierta() > 0 {
                true => config.torres_fuera,
                false => 0,
            },
            lanzacohetes: match config.vuelo_libre && config.lanzacohetes_de_cubierta() > 0 {
                true => config.cohetes.fuera,
                false => 0,
            },
            ventanas: config.ventanas,
            ..Self::pelado(config.capital, medidas)
        }
    }

    /// Una nave sin construcciones ni Torres.
    pub fn pelado(capital: Capital, [ancho, largo]: [f32; 2]) -> Self {
        Self {
            capital,
            ancho,
            largo,
            grupos: 0,
            torres: 0,
            lanzacohetes: 0,
            ventanas: Ventanas::default(),
        }
    }

    /// Los sitios del casco que llevan algo.
    pub fn sitios(&self) -> Arc<Vec<Sitio>> {
        let pelado = Self::pelado(self.capital, [self.ancho, self.largo]);
        del_casco(self, &Casco::new(pelado).macizo)
    }

    /// El de sus luces.
    pub fn estilo(&self) -> Estilo {
        self.ventanas.estilo.unwrap_or(self.capital.estilo())
    }

    pub fn escala(&self) -> f32 {
        escala(self.ancho)
    }

    /// Un punto del dibujo, en la nave de verdad.
    pub fn punto(&self, [x, y, z]: V3) -> V3 {
        let k = self.escala();
        [
            self.ancho / 2.0 + x * k,
            y * k,
            estirar(z, self.ancho, self.largo),
        ]
    }

    /// Lo que ocupa a cada lado del centro, en un sitio a lo largo: el cuerpo del tablero y lo demás.
    fn trozos(&self, z: f32) -> Vec<[f32; 2]> {
        let (k, z) = (self.escala(), encoger(z, self.ancho, self.largo));
        let en = |franja: &&[[f32; 3]]| {
            let par = franja.windows(2).find(|p| p[0][0] <= z && z <= p[1][0])?;
            let parte = (z - par[0][0]) / (par[1][0] - par[0][0]);
            Some([1, 2].map(|i| (par[0][i] + (par[1][i] - par[0][i]) * parte) * k))
        };
        self.capital.franjas().iter().filter_map(en).collect()
    }

    /// Lo que se separa del centro la nave en un sitio a lo largo.
    pub fn manga(&self, z: f32) -> f32 {
        self.trozos(z).iter().fold(0.0, |m, t| m.max(t[1]))
    }

    /// La x de la nave más cercana a una, en un sitio a lo largo: entre dos cascos no hay nada.
    pub fn arrimar(&self, x: f32, z: f32) -> f32 {
        let medio = self.ancho / 2.0;
        let fuera = (x - medio).abs();
        let cerca = self.trozos(z).into_iter().map(|[a, b]| fuera.clamp(a, b));
        let cerca = cerca.min_by(|a, b| (a - fuera).abs().total_cmp(&(b - fuera).abs()));
        medio + cerca.unwrap_or(0.0).copysign(x - medio)
    }

    /// Lo que ocupa vista desde arriba: una figura convexa que la rodea.
    pub fn planta(&self) -> Vec<[f32; 2]> {
        let franjas = self.capital.franjas().iter().copied().flatten();
        let suyos = franjas.map(|[z, _, x]| [*x, *z]);
        let mut puntas: Vec<_> = suyos
            .chain(self.capital.asoma().iter().copied())
            .flat_map(|[x, z]| [[x, z], [-x, z]])
            .map(|[x, z]| {
                let [x, _, z] = self.punto([x, 0.0, z]);
                [x, z]
            })
            .collect();
        puntas.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        puntas.dedup();
        // Se le da la vuelta dos veces, quitando lo que queda hacia dentro.
        let mut planta: Vec<[f32; 2]> = Vec::new();
        for _ in 0..2 {
            let desde = planta.len();
            for p in &puntas {
                while let [.., a, b] = planta[desde..]
                    && (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) <= 1e-4
                {
                    planta.pop();
                }
                planta.push(*p);
            }
            planta.pop();
            puntas.reverse();
        }
        planta
    }

    /// El centro, el radio y el color de cada motor.
    pub fn motores(&self) -> Vec<(V3, f32, V3)> {
        let suyos = self.capital.motores().into_iter();
        suyos
            .map(|([x, y, z], radio, color)| {
                let sitio = self.punto([x, y, z + radio * 0.8]);
                (sitio, radio * self.escala(), color)
            })
            .collect()
    }

    /// El centro y el radio de cada turbina. Miran hacia -z.
    pub fn turbinas(&self) -> Vec<(V3, f32)> {
        let suyas = self.capital.turbinas().iter();
        suyas
            .map(|(centro, radio)| (self.punto(*centro), radio * self.escala()))
            .collect()
    }

    /// Si un punto está junto a la boca de una turbina o a un motor.
    pub fn junto_a_una_boca(&self, [x, y, z]: V3) -> bool {
        let motores = self.motores().into_iter().map(|(c, r, _)| (c, r));
        let mut bocas = motores.chain(self.turbinas());
        bocas.any(|([a, b, c], radio)| {
            (x - a).hypot(y - b) < 1.5 * radio && (z - c).abs() < 1.5 * radio
        })
    }

    /// Si debajo de un punto está la cubierta, y no el espacio.
    pub fn debajo(&self, [x, _, z]: V3) -> bool {
        let cuerpo = &self.capital.franjas()[0];
        let [de, a] = [cuerpo[0][0], cuerpo[cuerpo.len() - 1][0]];
        let z_suya = encoger(z, self.ancho, self.largo);
        (de..=a).contains(&z_suya)
            && (self.trozos(z).first()).is_some_and(|t| (x - self.ancho / 2.0).abs() < t[1])
    }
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

/// Los puntos de una sección, en orden, alrededor de una línea a lo largo.
fn contorno(x: f32, (z, medio): &Seccion) -> Vec<V3> {
    let lado = |signo: f32| medio.iter().map(move |[w, y]| [x + signo * w, *y, *z]);
    lado(1.0).chain(lado(-1.0).rev()).collect()
}

fn centro(anillo: &[V3]) -> V3 {
    let total = anillo.iter().fold([0.0; 3], |s, p| suma(s, *p));
    por(total, 1.0 / anillo.len() as f32)
}

/// Dibuja con las medidas del tablero de 60 x 240 y el centro en x = 0, y lo lleva a las de otro.
pub struct Obra {
    casco: Casco,
    pub plano: Plano,
}

impl Obra {
    /// Una cara en triángulos: al estirarla puede dejar de ser plana.
    pub fn cara(&mut self, cara: &[V3], tono: Tono, dentro: V3) {
        let desde = self.casco.caras.len();
        self.pegada(cara, tono, dentro);
        let nuevas = self.casco.caras[desde..].iter();
        let nuevas = nuevas.map(|(cara, _)| [cara[0], cara[1], cara[2]]);
        self.casco.macizo.extend(nuevas);
    }

    /// Una luz o un dibujo encima del casco: no encierra nada.
    pub fn pegada(&mut self, cara: &[V3], tono: Tono, dentro: V3) {
        let dentro = self.plano.punto(dentro);
        for i in 1..cara.len() - 1 {
            let t = [cara[0], cara[i], cara[i + 1]].map(|p| self.plano.punto(p));
            if largo_de(normal(&t)) > 1e-4 {
                self.casco.cara(t.to_vec(), tono, dentro);
            }
        }
    }

    pub fn filo(&mut self, a: V3, b: V3) {
        let filo = [self.plano.punto(a), self.plano.punto(b)];
        self.casco.filos.push(filo);
    }

    /// Un cuerpo de secciones simétricas alrededor de una línea a lo largo. Los tonos son el de arriba y el de cada
    /// banda de los costados, y el último vale para las que falten.
    pub fn cuerpo(&mut self, x: f32, secciones: &[Seccion], tonos: &[Tono]) {
        self.cuerpo_abierto(x, secciones, tonos);
        let tapa = contorno(x, &secciones[0]);
        self.cara(
            &tapa,
            tonos[1.min(tonos.len() - 1)],
            centro(&contorno(x, &secciones[1])),
        );
    }

    /// Un cuerpo sin la tapa de delante.
    pub fn cuerpo_abierto(&mut self, x: f32, secciones: &[Seccion], tonos: &[Tono]) {
        let n = secciones[0].1.len();
        let tono = |banda: usize| tonos[banda.min(tonos.len() - 1)];
        let anillos: Vec<Vec<V3>> = secciones.iter().map(|s| contorno(x, s)).collect();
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
                let cara = [a[i], b[i], b[j], a[j]];
                self.pegada(&cara, tono(banda), dentro);
                // En este orden ya miran hacia fuera.
                let [p, q, r, s] = cara.map(|p| self.plano.punto(p));
                self.casco.macizo.extend([[p, q, r], [p, r, s]]);
                self.filo(a[i], b[i]);
            }
        }
        let fin = anillos.len() - 1;
        self.cara(&anillos[fin], tono(1), centro(&anillos[fin - 1]));
        for anillo in &anillos {
            for (i, p) in anillo.iter().enumerate() {
                self.filo(*p, anillo[(i + 1) % anillo.len()]);
            }
        }
    }

    /// Una caja, y otra igual al otro lado.
    pub fn cajas(&mut self, min: V3, max: V3, tono: Tono) {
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
        // En el fondo de la trinchera: lo de arriba, desde la placa que sobresale, no se ve. Por eso el cristal va del
        // revés, con el filo abajo.
        let medida = match self.plano.estilo() {
            Estilo::Ventanal => [-8.0, -1.6],
            _ => [-8.75, 2.0],
        };
        let azul = self.plano.ventanas.colores()[1];
        self.tira(&|z| costado(z) - 3.8, medida, (-6.0, [-6.0, 256.0]), azul);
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
    pub fn aro(&mut self, x: f32, y: f32, bordes: [[f32; 2]; 2], tono: Tono, por_fuera: bool) {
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

    /// La boca de una turbina que asoma: el labio y su garganta.
    pub fn boca(&mut self, [x, y, proa]: V3, radio: f32) {
        let borde = |r: f32, z: f32| [r * radio, proa + z * radio];
        for (bordes, tono, por_fuera) in [
            ([borde(1.22, 0.0), borde(1.25, -0.35)], Tono::Oscuro, true),
            ([borde(1.25, -0.35), borde(1.2, -0.62)], Tono::Casco, true),
            ([borde(1.2, -0.62), borde(1.1, -0.72)], Tono::Casco, true),
            ([borde(1.1, -0.72), borde(1.0, -0.62)], Tono::Casco, false),
        ] {
            self.aro(x, y, bordes, tono, por_fuera);
        }
        let [fuera, z] = borde(1.2, -0.62);
        self.ruedo([x, y, z], fuera);
        self.garganta([x, y, proa], radio, -0.62);
    }

    /// La boca de una turbina metida en un cuerpo sin tapa: el frente, con su agujero, y la garganta. No asoma nada.
    pub fn boca_al_ras(&mut self, [x, y, z]: V3, radio: f32, seccion: &Seccion) {
        let (frente, borde) = (z - AL_RAS * radio, contorno(x, seccion));
        let aro = corona([x, y, frente], radio);
        let dentro = [x, y, z + 9.0];
        // La esquina del cuerpo que queda más lejos hacia un lado del círculo.
        let esquina = |i: usize| {
            let (s, c) = ((i as f32 + 0.5) / LADOS as f32 * TAU).sin_cos();
            let lejos = |p: &V3| p[0] * c + p[1] * s;
            (0..borde.len())
                .max_by(|a, b| lejos(&borde[*a]).total_cmp(&lejos(&borde[*b])))
                .unwrap_or(0)
        };
        for i in 0..LADOS {
            let (a, b) = (esquina(i), esquina((i + 1) % LADOS));
            let p = aro[(i + 1) % LADOS];
            self.cara(&[aro[i], p, borde[a]], Tono::Casco, dentro);
            // El contorno va al revés que el círculo.
            let mut de = a;
            while de != b {
                let a = (de + borde.len() - 1) % borde.len();
                self.cara(&[p, borde[de], borde[a]], Tono::Casco, dentro);
                de = a;
            }
        }
        self.garganta([x, y, z], radio, -AL_RAS);
    }

    /// El conducto de una turbina desde su boca, con la luz al fondo. Lo que gira va aparte.
    fn garganta(&mut self, [x, y, proa]: V3, radio: f32, desde: f32) {
        let borde = |r: f32, z: f32| [r * radio, proa + z * radio];
        let bordes = [borde(1.0, desde), borde(0.94, -0.05)];
        self.aro(x, y, bordes, Tono::Oscuro, false);
        for [radio, z] in bordes {
            self.ruedo([x, y, z], radio);
        }
        // El fondo, y un aro encendido delante.
        let detras = [x, y, proa + 59.0];
        for (r, z, luz) in [(0.96, -0.04, 0.3), (0.94, -0.05, 1.0)] {
            let [radio, z] = borde(r, z);
            let fuera = corona([x, y, z], radio);
            if r > 0.95 {
                self.cara(&fuera, Tono::Brasa(luz), detras);
                continue;
            }
            let dentro = corona([x, y, z - 0.2], radio * 0.92);
            for i in 0..LADOS {
                let j = (i + 1) % LADOS;
                let cara = [fuera[i], fuera[j], dentro[j], dentro[i]];
                self.cara(&cara, Tono::Brasa(luz), detras);
            }
        }
    }

    /// El filo de un círculo que mira a lo largo.
    pub fn ruedo(&mut self, centro: V3, radio: f32) {
        let aro = corona(centro, radio);
        for i in 0..LADOS {
            self.filo(aro[i], aro[(i + 1) % LADOS]);
        }
    }

    /// La admisión de proa de la Daga: la turbina, y una toma a cada lado.
    fn admision(&mut self) {
        for (centro, radio) in Capital::Daga.turbinas() {
            self.boca(*centro, *radio);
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
                self.pegada(&lama, Tono::Luz(AZUL), [x, y, 0.0]);
            }
        }
    }

    /// Los motores: una tobera que se abre, la llama y su centro.
    fn motores(&mut self) {
        for ([x, y, z], radio, color) in self.plano.capital.motores() {
            let fin = z + radio * 0.7;
            let tobera = [[radio * 0.95, z], [radio * 1.15, fin]];
            self.aro(x, y, tobera, Tono::Oscuro, true);
            // Por delante también se cierra: en la Manta asoman por debajo del casco.
            let tapa = corona([x, y, z], radio * 0.95);
            self.cara(&tapa, Tono::Oscuro, [x, y, fin]);
            for (parte, sale, tono) in [
                (1.15, 0.0, Tono::Oscuro),
                (0.95, 0.15, Tono::Luz(color)),
                (0.55, 0.3, Tono::Luz(NUCLEO)),
            ] {
                let cara = corona([x, y, fin + sale], radio * parte);
                self.cara(&cara, tono, [x, y, z - 5.0]);
            }
        }
    }
}

impl Casco {
    pub fn new(plano: Plano) -> Self {
        let mut obra = Obra {
            casco: Self::default(),
            plano,
        };
        match plano.capital {
            Capital::Daga => {
                obra.placas();
                obra.cubierta();
                obra.admision();
            }
            Capital::Martillo => obra.martillo(),
            Capital::Tridente => obra.tridente(),
            Capital::Manta => obra.manta(),
            Capital::Lanza => obra.lanza(),
        }
        obra.motores();
        let mut casco = obra.casco;
        // El puente de mando. Sus luces van aparte: se pueden romper.
        let tonos = [Tono::Oscuro, Tono::Oscuro, Tono::Casco];
        for ([min, max], tono) in puente(plano.ancho, plano.largo).into_iter().zip(tonos) {
            casco.caja(min, max, tono);
        }
        casco.construir(&plano);
        casco
    }

    /// La de un nivel, con lo que tiene construido encima del tablero.
    pub fn de(config: &Config, tablero: &Tablero) -> Self {
        let mut casco = Self::new(Plano::new(config, tablero));
        casco.sobre_la_cubierta(&tablero.construcciones, &config.ventanas);
        casco
    }

    /// Añade una cara, vuelta hacia el lado contrario al de un punto de dentro.
    pub fn cara(&mut self, mut cara: Vec<V3>, tono: Tono, dentro: V3) {
        if escalar(normal(&cara), resta(cara[0], dentro)) < 0.0 {
            cara.reverse();
        }
        self.caras.push((cara, tono));
    }

    /// Una caja más de las que encierran algo.
    pub fn losa(&mut self, min: V3, max: V3) {
        self.caja(min, max, Tono::Casco);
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
                // Ya vuelta hacia fuera.
                let c = &self.caras[self.caras.len() - 1].0;
                self.macizo.extend([[c[0], c[1], c[2]], [c[0], c[2], c[3]]]);
            }
            let puntas = [0, a, b, a | b];
            (self.filos).extend(puntas.map(|i| [esquina(i), esquina(i | 1 << eje)]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;

    const TABLEROS: [[f32; 2]; 5] = [
        [20.0, 80.0],
        [60.0, 240.0],
        [83.0, 332.0],
        [11.0, 11.0],
        [30.0, 60.0],
    ];

    fn planos() -> impl Iterator<Item = Plano> {
        let de = |capital| TABLEROS.map(|medidas| Plano::pelado(capital, medidas));
        CAPITALES.into_iter().flat_map(de)
    }

    #[test]
    fn el_casco_rodea_al_tablero_sin_meterse_en_el() {
        for plano in planos() {
            let Plano { ancho, largo, .. } = plano;
            let casco = Casco::new(plano);
            let puntas = || casco.caras.iter().flat_map(|(c, _)| c);
            assert!(puntas().all(|p| p.iter().all(|n| n.is_finite())));
            for (cara, _) in &casco.caras {
                assert!(largo_de(normal(cara)) > 0.0, "{cara:?}");
                // Ninguna tapa por encima el sitio en el que se juega.
                for p in cara {
                    let encima = p[0] > 0.0 && p[0] < ancho && p[2] > 0.0 && p[2] < largo;
                    assert!(!encima || p[1] < 0.0, "{plano:?} {p:?}");
                }
            }
            // Todo cabe en su planta, y no sobra mucha.
            let planta = plano.planta();
            let n = planta.len();
            let mut toca = 0;
            for i in 0..n {
                let ([ax, az], [bx, bz]) = (planta[i], planta[(i + 1) % n]);
                let borde = (bx - ax).hypot(bz - az);
                let lado = |p: &V3| {
                    ((bx - ax) * (p[2] - az) - (bz - az) * (p[0] - ax)) / borde / plano.escala()
                };
                let menor = puntas().map(lado).fold(f32::INFINITY, f32::min);
                assert!(menor > -4.0, "{plano:?} {i}: {menor}");
                toca += (menor < 4.0) as usize;
            }
            assert_eq!(toca, n, "{plano:?}");
        }
    }

    #[test]
    fn lo_que_ocupa_cada_nave_es_lo_que_mide_su_casco() {
        for capital in CAPITALES {
            let plano = Plano::pelado(capital, [60.0, 240.0]);
            let casco = Casco::new(plano);
            for i in 0..27 {
                // Lo más ancho de todo lo que pasa por ese sitio.
                let z = 1.0 + 10.0 * i as f32;
                let mut lejos = 0f32;
                for (cara, _) in &casco.caras {
                    for (i, a) in cara.iter().enumerate() {
                        let b = cara[(i + 1) % cara.len()];
                        if (a[2] - z) * (b[2] - z) < 0.0 {
                            let parte = (z - a[2]) / (b[2] - a[2]);
                            lejos = lejos.max((a[0] + (b[0] - a[0]) * parte - 30.0).abs());
                        }
                    }
                }
                let manga = plano.manga(z);
                assert!(
                    // Las baterías de la Lanza van sueltas, y cuentan como una sola franja.
                    (-6.0..22.0).contains(&(manga - lejos)),
                    "{capital:?} {z}: {manga} {lejos}"
                );
            }
        }
    }

    #[test]
    fn debajo_del_tablero_hay_nave_y_fuera_no() {
        for plano in planos() {
            let Plano { ancho, largo, .. } = plano;
            for x in [0.0, 0.5, 1.0] {
                for z in [0.0, 0.5, 1.0] {
                    assert!(plano.debajo([x * ancho, 0.0, z * largo]));
                }
            }
            for [x, z] in [[-2.0, 0.5], [3.0, 0.5], [0.5, -1.0], [0.5, 3.0]] {
                assert!(!plano.debajo([x * ancho, 0.0, z * largo]));
            }
        }
    }

    #[test]
    fn entre_los_cascos_del_tridente_no_hay_nada() {
        let plano = Plano::pelado(Capital::Tridente, [60.0, 240.0]);
        // El centro está en 30: a 45 de él está el hueco, y a 53 empieza el casco de al lado.
        for (x, donde) in [(30.0, 30.0), (-20.0, -23.0), (77.0, 83.0), (200.0, 109.0)] {
            assert!((plano.arrimar(x, 100.0) - donde).abs() < 1.0, "{x}");
        }
        assert_eq!(plano.turbinas().len(), 2);
    }

    #[test]
    fn las_turbinas_del_tridente_no_asoman_del_casco() {
        let plano = (planos().find(|p| p.capital == Capital::Tridente)).expect("está");
        let casco = Casco::new(plano);
        let puntas = || casco.caras.iter().flat_map(|(c, _)| c);
        let proa = puntas().fold(f32::INFINITY, |m, p| m.min(p[2]));
        for ([x, y, z], radio) in plano.turbinas() {
            // Las palas llegan a 0.66 por delante del centro.
            assert!(z - 0.66 * radio > proa);
            // Lo que hay en el corte: el casco rodea la boca por todos los lados.
            let corte = || puntas().filter(|p| p[2] < proa + 1e-3 && (p[0] - x).abs() < 5.0);
            for eje in [0, 1] {
                let medio = [x, y][eje];
                let lejos = |s: f32| corte().map(|p| (p[eje] - medio) * s).fold(0.0, f32::max);
                assert!(lejos(1.0) > radio && lejos(-1.0) > radio);
            }
            assert!(corte().all(|p| (p[0] - x).hypot(p[1] - y) > radio * 0.99));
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
