//! Lo que se ve al destruir la nave de un nivel: la del jugador escapa sola, la cámara la adelanta y mira
//! atrás mientras la otra revienta, y pone rumbo a la siguiente. No llega: ese vuelo hace de pantalla de carga.

use crate::casco;
use crate::flota::{self, Camino};
use crate::mates::*;
use crate::mecha::pilotables::Animo;
use crate::nave::{CASCO, Nave, direccion};
use crate::sonido::Sonido;
use crate::tablero::Tablero;
use std::f32::consts::{PI, TAU};

/// Los segundos en los que pasa cada cosa: revienta, la cámara se vuelve, la nave acelera y se acaba.
pub const REVIENTA: f32 = 4.2;
const VUELVE: f32 = 6.8;
pub const ACELERA: f32 = 7.6;
pub const LLEGA: f32 = 12.2;
/// Lo que tarda en oscurecerse al final.
const FUNDIDO: f32 = 0.6;
/// Después de la última no hay adónde ir: se acaba mirándola arder.
const ULTIMA: f32 = 8.0;
/// Los grados que se ven, menos que jugando: es una escena.
pub const APERTURA: f32 = 58.0;
/// Segundos que tarda en perder el impulso que traía.
const IMPULSO: f32 = 0.35;
/// Los grados del centro de la imagen a los que puede quedar la nave, como mucho.
const SE_VE: f32 = 23.0;
/// Segundos que tarda en frenarse la turbina de la nave que revienta.
const FRENA: f32 = 1.4;
/// Las explosiones de antes de la grande, y las de después.
const ANTES: usize = 26;
const DESPUES: usize = 16;

const FUEGO: V3 = [1.0, 0.5, 0.14];
const CLARO: V3 = [1.0, 0.9, 0.66];

/// Las maneras de contarlo. Cambian la ruta y la cámara, y por eso la salida y la llegada.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Escena {
    /// La cámara adelanta a la nave, mira atrás y vuelve.
    Adelanto,
    /// Cámaras fijas: la nave viene de frente con la explosión detrás, y llega a la otra pasando al lado.
    Cruce,
    /// Sube girando, todo se ve desde arriba, y cae en picado sobre la otra.
    Picado,
    /// Se tira por la borda, todo se ve desde abajo, y remonta por delante de la otra.
    Quilla,
    /// Las de los mechas: cada una va por la ruta y con la cámara de una de las de antes. Se agacha, despega de pie, se
    /// da la vuelta para verla reventar y se tiende para irse.
    Despegue,
    /// Viene de frente, y la onda lo alcanza y le hace dar volteretas.
    Onda,
    /// Sube de pie, girando como una barrena, y cae de cabeza sobre la otra para ponerse de pie al llegar.
    Barrena,
    /// Salta por la borda con una voltereta, y pasa de espaldas por debajo del casco.
    Borda,
}

pub const ESCENAS: [Escena; 4] = [
    Escena::Adelanto,
    Escena::Cruce,
    Escena::Picado,
    Escena::Quilla,
];

pub const DE_LOS_MECHAS: [Escena; 4] = [
    Escena::Despegue,
    Escena::Onda,
    Escena::Barrena,
    Escena::Borda,
];

impl Escena {
    /// La que le presta la ruta y la cámara.
    fn base(self) -> Self {
        match self {
            Self::Despegue => Self::Adelanto,
            Self::Onda => Self::Cruce,
            Self::Barrena => Self::Picado,
            Self::Borda => Self::Quilla,
            otra => otra,
        }
    }

    fn de_mecha(self) -> bool {
        self.base() != self
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Adelanto => "Adelanto",
            Self::Cruce => "Cruce",
            Self::Picado => "Picado",
            Self::Quilla => "Quilla",
            Self::Despegue => "Despegue",
            Self::Onda => "Onda",
            Self::Barrena => "Barrena",
            Self::Borda => "Borda",
        }
    }

    /// Una cualquiera que no sea la última que se vio, de las de las naves o de las de los mechas.
    pub fn sortear(ultima: Option<Self>, mecha: bool, azar: &mut Azar) -> Self {
        let suyas = if mecha { DE_LOS_MECHAS } else { ESCENAS };
        let otras: Vec<_> = (suyas.into_iter()).filter(|e| Some(*e) != ultima).collect();
        otras[azar.menor(otras.len())]
    }
}

/// Lo que tarda un mecha en despegar: antes se agacha, y los repulsores cogen fuerza.
const DESPEGA: f32 = 0.75;
/// Lo que se aparta de más la cámara de un mecha, que es más alto que una nave.
const MAS_LEJOS: f32 = 1.3;

/// Cómo lleva el cuerpo un mecha.
#[derive(Default)]
pub struct Pose {
    pub animo: Animo,
    /// Lo que gira entero alrededor de su centro, además de lo que hace con el cuerpo.
    pub giro: Giro,
}

/// Los cortes del cruce: a la cámara que la espera, a la de su costado y a la que la ve llegar.
const CORTES: [f32; 3] = [2.6, 6.0, 8.7];
/// Cuándo pasa al lado de la que la ve llegar.
const PASA: f32 = 10.1;

pub struct Viaje {
    escena: Escena,
    /// Cuándo ha dejado atrás el casco de la que revienta.
    fuera: f32,
    pub hace: f32,
    /// La nave a la que va: el centro de su cubierta. Después de la última, ninguna.
    destino: Option<V3>,
    /// La nave que revienta: cuál es de las de la serie, y lo que mide.
    nave: usize,
    medidas: [f32; 2],
    escala: f32,
    /// De dónde sale y dónde está al reventar la otra, lo que corre entonces, y lo que la lleva todavía el
    /// impulso que traía.
    desde: V3,
    hasta: V3,
    corre: f32,
    /// Lo que avanza de más al acelerar, y lo que sube o baja para ponerse a la altura de la otra.
    acelera: f32,
    baja: f32,
    impulso: V3,
    /// Los ángulos que traía, y los de ahora.
    traia: [f32; 3],
    rumbo: f32,
    alabeo: f32,
    /// Si la nave está en medio, lo que se aparta antes de subir.
    rodea: Option<V3>,
    /// De un mecha: cómo estaba puesto, y si tenía los pies en algo.
    venia: Giro,
    de_pie: bool,
}

/// Un resplandor en la escena.
pub struct Resplandor {
    pub sitio: V3,
    pub radio: f32,
    pub color: V3,
    pub fuerza: f32,
}

/// De 0 a 1 entre dos momentos, sin tirones.
fn suave(t: f32, de: f32, a: f32) -> f32 {
    let parte = ((t - de) / (a - de)).clamp(0.0, 1.0);
    parte * parte * (3.0 - 2.0 * parte)
}

fn entre(a: V3, b: V3, parte: f32) -> V3 {
    suma(a, por(resta(b, a), parte))
}

impl Viaje {
    /// Empieza donde está la nave, con el camino que hay hasta la siguiente.
    pub fn new(
        desde: V3,
        nave: &Nave,
        tablero: &Tablero,
        cual: usize,
        camino: Option<&Camino>,
        escena: Escena,
    ) -> Self {
        let medidas @ [ancho, largo] = [tablero.columnas, tablero.filas].map(|n| n as f32);
        let k = casco::escala(ancho);
        // Sube por encima del puente, y se va derecha hacia la otra; de la última se aleja por la popa.
        let sube = 80.0 * k;
        let (rumbo, primero, corre, resto) = match camino {
            Some(c) => {
                // Se queda cerca de su casco.
                let hueco = (c.llega - c.sale).max(1.0);
                let primero = (125.0 * k).min(0.35 * hueco);
                // En el picado no se aparta tanto: sube.
                let primero = match escena.base() {
                    Escena::Picado => primero * 0.35,
                    _ => primero,
                };
                let resto = (hueco - primero - 30.0 * k).max(0.4 * hueco);
                let corre = (34.0 * k).min(0.8 * resto / (LLEGA - REVIENTA));
                (c.rumbo, c.sale + primero, corre, resto)
            }
            None => {
                let popa = [ancho / 2.0, 0.0, largo];
                let hasta = suma(popa, por(direccion(tablero.rumbo() + 0.6, 0.0), 125.0 * k));
                let [x, _, z] = resta(hasta, desde);
                (x.atan2(-z), x.hypot(z), 42.0 * k, 0.0)
            }
        };
        let mut hasta = suma(desde, por(direccion(rumbo, 0.0), primero));
        hasta[1] = sube;
        // El impulso que traía la lleva un poco más, si no hay nada delante.
        let lleva = |parte: f32| por(nave.velocidad, IMPULSO * parte);
        let libre = [0.5, 1.0].map(|p| !tablero.choca_bola(suma(desde, lleva(p)), CASCO));
        let mut viaje = Self {
            escena,
            fuera: REVIENTA,
            hace: 0.0,
            destino: camino.map(|c| c.centro),
            nave: cual,
            medidas,
            escala: k,
            desde,
            hasta,
            corre,
            acelera: (resto - corre * (LLEGA - REVIENTA)).max(0.0),
            baja: camino.map_or(0.0, |c| c.centro[1] + 45.0 * k - sube),
            impulso: if libre == [true; 2] {
                lleva(1.0)
            } else {
                [0.0; 3]
            },
            traia: [nave.rumbo, nave.alza, 0.0],
            rumbo,
            alabeo: 0.0,
            rodea: None,
            venia: Giro::NINGUNO,
            de_pie: true,
        };
        viaje.rodea = viaje.salida(tablero);
        if let Some(c) = camino {
            let lejos = |t: f32| {
                let [x, _, z] = resta(viaje.recta(t), desde);
                x.hypot(z)
            };
            let pasos = (0..100).map(|i| REVIENTA * i as f32 / 100.0);
            let fuera = pasos.into_iter().find(|t| lejos(*t) > c.sale + 12.0 * k);
            viaje.fuera = fuera.unwrap_or(REVIENTA);
        }
        viaje
    }

    /// Si al subir atravesaría la nave, porque está debajo o a un lado, por dónde rodearla.
    fn salida(&self, tablero: &Tablero) -> Option<V3> {
        let chapa = &tablero.fuera.as_ref()?.chapa;
        // Lo que recorre dentro del casco, en pasos.
        let mete = |rodea: Option<V3>| {
            let en = |i: usize| self.recta_por(REVIENTA * i as f32 / 80.0, rodea);
            (0..80)
                .filter(|i| {
                    let hasta = resta(en(i + 1), en(*i));
                    let da = chapa.alcanza(en(*i), unitario(hasta), largo(hasta));
                    da.is_some() || chapa.dentro(en(i + 1))
                })
                .count()
        };
        if mete(None) == 0 {
            return None;
        }
        let aire = 10.0 * self.escala;
        let mut lados = [chapa.min[0] - aire, chapa.max[0] + aire].map(|x| x - self.desde[0]);
        lados.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        let lados = lados.map(|x| [x, 0.0, 0.0]);
        lados.into_iter().min_by_key(|lado| mete(Some(*lado)))
    }

    pub fn avanzar(&mut self, segundos: f32) {
        self.hace += segundos;
        let vira = self.rumbo_en(self.hace + 0.15) - self.rumbo_en(self.hace);
        let quiere = (-vira * 3.0).clamp(-0.9, 0.9);
        self.alabeo = quiere + (self.alabeo - quiere) * (-4.0 * segundos).exp();
    }

    /// Pasa al final sin ver el resto.
    pub fn saltar(&mut self) {
        self.hace = self.hace.max(self.dura());
    }

    fn dura(&self) -> f32 {
        if self.destino.is_none() {
            ULTIMA
        } else {
            LLEGA
        }
    }

    pub fn acabado(&self) -> bool {
        self.hace >= self.dura()
    }

    pub fn ha_reventado(&self) -> bool {
        self.hace >= REVIENTA
    }

    /// Si ya va lanzada hacia la siguiente.
    pub fn de_camino(&self) -> bool {
        self.destino.is_some() && self.hace >= ACELERA
    }

    /// Dónde está la nave: la ruta de siempre, y lo que sube o baja de más cada escena.
    fn sitio_en(&self, t: f32) -> V3 {
        let k = self.escala;
        let mas = match (self.escena.base(), self.destino) {
            (Escena::Picado, None) => 90.0 * suave(t, 0.8, REVIENTA + 1.0),
            (Escena::Picado, _) => {
                100.0 * (suave(t, 0.8, REVIENTA + 1.0) - suave(t, 8.4, LLEGA + 1.6))
            }
            // Por debajo del casco, y al llegar, arriba.
            (Escena::Quilla, Some(_)) => {
                let hondo = 165.0 * suave(t, self.fuera, REVIENTA + 2.4);
                hondo * -(1.0 - 0.85 * suave(t, 9.6, LLEGA + 0.7))
            }
            // Tras la última, ya lejos de ella.
            (Escena::Quilla, None) => -150.0 * suave(t, REVIENTA, ULTIMA + 1.0),
            _ => 0.0,
        };
        suma(self.recta(t), [0.0, mas * k, 0.0])
    }

    /// Las vueltas que da sobre sí misma, en radianes.
    fn tirabuzon(&self, t: f32) -> f32 {
        match self.escena.base() {
            Escena::Picado => TAU * (suave(t, 1.6, 3.6) - suave(t, 8.6, 10.2)),
            Escena::Quilla if self.destino.is_some() => {
                TAU * suave(t, self.fuera - 0.2, self.fuera + 1.8)
            }
            _ => 0.0,
        }
    }

    fn recta(&self, t: f32) -> V3 {
        self.recta_por(t, self.rodea)
    }

    fn recta_por(&self, t: f32, rodea: Option<V3>) -> V3 {
        let camino = resta(self.hasta, self.desde);
        let llano = [camino[0], 0.0, camino[2]];
        if t > REVIENTA {
            // Sigue recta a la velocidad con la que llegó, y después acelera.
            let lanzada = ((t - ACELERA) / (LLEGA - ACELERA)).max(0.0).powi(2);
            let mas = self.corre * (t - REVIENTA) + self.acelera * lanzada;
            let baja = [0.0, self.baja * suave(t, VUELVE, LLEGA + 1.0), 0.0];
            let sitio = suma(suma(self.hasta, self.impulso), baja);
            return suma(sitio, por(unitario(llano), mas));
        }
        // Un mecha se agacha antes, sin moverse del sitio.
        let espera = self.espera();
        let dura = REVIENTA - espera;
        let u = (t - espera).max(0.0) / dura;
        // Primero sube, y después se aleja: así no se da contra el puente.
        let sube = match rodea {
            Some(_) => suave(u, 0.3, 0.9),
            None => 1.0 - (1.0 - u.powf(1.5)).powi(3),
        };
        let aparta = suave(u, 0.0, 0.42) - suave(u, 0.72, 1.0);
        let aparta = por(rodea.unwrap_or_default(), aparta);
        let acaba = self.corre * dura / largo(llano).max(1.0);
        let aleja = (4.0 - acaba) * u.powi(3) + (acaba - 3.0) * u.powi(4);
        let lleva = 1.0 - (-t / IMPULSO).exp();
        let sitio = suma(suma(self.desde, por(llano, aleja)), aparta);
        suma(
            suma(sitio, [0.0, camino[1] * sube, 0.0]),
            por(self.impulso, lleva),
        )
    }

    fn espera(&self) -> f32 {
        if self.escena.de_mecha() { DESPEGA } else { 0.0 }
    }

    /// Lo que hace un mecha con el cuerpo. Los repulsores, los mismos con los que salta, van aquí con mucha más fuerza.
    pub fn pose(&self) -> Pose {
        let t = self.hace;
        let va = resta(self.sitio_en(t + 0.05), self.sitio_en(t));
        // Cuándo va tendido, cuánto se da la vuelta de pie y lo que voltea hacia delante.
        let (tendido, vuelta, voltea) = match (self.escena, self.destino) {
            (Escena::Despegue, Some(_)) => {
                let de_cara = suave(t, REVIENTA - 1.3, REVIENTA - 0.3);
                (
                    suave(t, 1.9, 2.5) - de_cara + suave(t, VUELVE, VUELVE + 0.9),
                    PI * (de_cara - suave(t, VUELVE - 0.2, VUELVE + 0.7)),
                    0.0,
                )
            }
            (Escena::Despegue, None) => {
                let de_cara = suave(t, REVIENTA - 1.3, REVIENTA - 0.3);
                (suave(t, 1.9, 2.5) - de_cara, PI * de_cara, 0.0)
            }
            (Escena::Onda, _) => {
                let da = [REVIENTA + 0.35, REVIENTA + 2.3];
                let encoge = suave(t, da[0], da[0] + 0.4) - suave(t, da[1] - 0.5, da[1] + 0.2);
                (
                    suave(t, 1.2, 2.0) - encoge,
                    0.0,
                    2.0 * TAU * suave(t, da[0], da[1]),
                )
            }
            (Escena::Barrena, _) => {
                let arriba = suave(t, REVIENTA + 1.0, REVIENTA + 2.0);
                let llega = match self.destino {
                    Some(_) => suave(t, 11.0, 11.7),
                    None => 0.0,
                };
                (arriba - llega, 3.0 * TAU * suave(t, 1.1, REVIENTA), 0.0)
            }
            (Escena::Borda, _) => {
                let salta = self.fuera - 0.3;
                (suave(t, 1.2, 2.0), 0.0, TAU * suave(t, salta, salta + 1.5))
            }
            _ => (0.0, 0.0, 0.0),
        };
        // Por debajo del casco va de espaldas, mirándolo.
        let rueda = match (self.escena, self.destino) {
            (Escena::Borda, Some(_)) => {
                let salta = self.fuera + 1.0;
                PI * (suave(t, salta, salta + 1.0) + suave(t, 9.4, 10.6))
            }
            _ => 0.0,
        };
        let rumbo = self.rumbo_en(t);
        let fuerza = suave(t, 0.25, DESPEGA) + 0.5 * suave(t, DESPEGA, DESPEGA + 0.3);
        let de_cara = suave(t, REVIENTA - 1.0, REVIENTA) - suave(t, VUELVE, VUELVE + 0.5);
        let fuerza = match self.escena {
            // Mirándola arder solo se sostiene.
            Escena::Despegue => fuerza - 0.7 * de_cara,
            _ => fuerza,
        };
        let lanzado = if self.destino.is_some() {
            0.9 * suave(t, ACELERA - 0.2, ACELERA + 0.4)
        } else {
            0.0
        };
        let animo = Animo {
            va: por(va, 2.0),
            mira: [rumbo, 0.0],
            pisa: t < DESPEGA && self.de_pie,
            empuja: fuerza + lanzado,
            tendido,
            agacha: suave(t, 0.0, 0.4) - suave(t, DESPEGA - 0.05, DESPEGA + 0.25),
            ..Animo::default()
        };
        // Tendido, la cabeza va hacia donde se mueve.
        let sube = self.alza_en(t) * tendido.clamp(0.0, 1.0) * (1.0 - self.queda(t));
        let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let giro = (Giro::new(y, rumbo))
            .luego(Giro::new(y, vuelta))
            .luego(Giro::new(z, self.alabeo * tendido + rueda))
            .luego(Giro::new(x, sube - voltea))
            .luego(Giro::new(y, -rumbo));
        // Al empezar está como estaba: puede ser en un costado, o boca abajo.
        let giro = giro.luego(self.venia.parte(1.0 - suave(t, DESPEGA, DESPEGA + 1.2)));
        Pose { animo, giro }
    }

    /// Cómo estaba un mecha al empezar: con los pies hacia dónde, y si en algo.
    pub fn que_venia(mut self, venia: Giro, de_pie: bool) -> Self {
        (self.venia, self.de_pie) = (venia, de_pie);
        self
    }

    /// Lo que queda de cómo venía la nave, de 1 a 0.
    fn queda(&self, t: f32) -> f32 {
        1.0 - suave(t, 0.0, 1.5)
    }

    fn rumbo_en(&self, t: f32) -> f32 {
        let vira = (self.traia[0] - self.rumbo + PI).rem_euclid(TAU) - PI;
        self.rumbo + vira * self.queda(t)
    }

    /// Lo que levanta el morro: hacia donde va, sin quedarse vertical.
    fn alza_en(&self, t: f32) -> f32 {
        let [x, y, z] = resta(self.sitio_en(t + 0.1), self.sitio_en(t));
        let sube = y.atan2(x.hypot(z)).clamp(-0.8, 0.8);
        sube + (self.traia[1] - sube) * self.queda(t)
    }

    fn frente_en(&self, t: f32) -> V3 {
        direccion(self.rumbo_en(t), self.alza_en(t))
    }

    /// Dónde está la nave del jugador, y su rumbo, su alza y su balanceo.
    pub fn nave(&self) -> (V3, [f32; 3]) {
        let t = self.hace;
        let sitio = self.sitio_en(t);
        (
            sitio,
            [
                self.rumbo_en(t),
                self.alza_en(t),
                self.alabeo + self.tirabuzon(t),
            ],
        )
    }

    /// Desde dónde se mira y hacia dónde. `antes` es donde estaba la cámara al empezar.
    pub fn camara(&self, antes: (V3, V3)) -> (V3, V3) {
        let t = self.hace;
        let sitio = self.sitio_en(t);
        let rumbo = self.rumbo_en(t);
        // Alrededor de la nave: detrás, por delante mirando atrás, y detrás otra vez.
        let delante = suave(t, 0.5, 2.2);
        let vuelta = if self.destino.is_none() {
            0.0
        } else {
            suave(t, VUELVE, VUELVE + 1.3)
        };
        let angulo = rumbo + PI + (PI - 0.3) * (delante - vuelta);
        let lejos = 3.0 + 1.6 * delante * (1.0 - vuelta);
        let alto = 0.95 + 0.75 * delante * (1.0 - vuelta);
        // De lado, por encima o por debajo.
        let (angulo, lejos, alto) = match self.escena.base() {
            Escena::Picado => {
                let arriba = delante * (1.0 - vuelta);
                let cae = suave(t, 8.6, 10.4);
                let lejos = lejos - 2.9 * arriba - 0.5 * cae;
                (
                    angulo + 0.25 * arriba,
                    lejos,
                    0.95 + 3.6 * arriba + 0.75 * cae,
                )
            }
            Escena::Quilla => {
                let bajo = suave(t, self.fuera, self.fuera + 1.2);
                let sube = suave(t, 10.2, LLEGA);
                (
                    angulo - 0.35 * delante * (1.0 - vuelta),
                    lejos,
                    alto - (alto + 1.0) * bajo * (1.0 - sube),
                )
            }
            _ => (angulo, lejos, alto),
        };
        let (lejos, alto) = match self.escena.de_mecha() {
            true => (MAS_LEJOS * lejos, MAS_LEJOS * alto),
            false => (lejos, alto),
        };
        // El despegue se ve casi desde el suelo.
        let bajo = match self.escena {
            Escena::Despegue => 1.35 * (suave(t, 0.2, 0.7) - suave(t, 1.3, 2.4)),
            _ => 0.0,
        };
        let ojo = suma(sitio, por(direccion(angulo, 0.0), lejos));
        let ojo = suma(ojo, [0.0, alto - bajo, 0.0]);
        if self.escena.base() == Escena::Cruce && t > CORTES[0] {
            return self.fijas(t);
        }
        // Mira al frente, o a la nave que revienta con la suya a un lado.
        let al_frente = unitario(resta(suma(sitio, por(self.frente_en(t), 12.0)), ojo));
        // Al volver, a la que va.
        let al_frente = match self.destino {
            Some(d) if t > VUELVE => unitario(resta(d, ojo)),
            _ => al_frente,
        };
        let a_la_otra = unitario(resta(self.centro(), ojo));
        let atras = delante * (1.0 - vuelta);
        // Al pasar de un lado a otro, lo que se ve es la nave.
        let medio = suave(4.0 * atras * (1.0 - atras), 0.0, 0.7);
        let lejana = if atras < 0.5 { al_frente } else { a_la_otra };
        let propia = unitario(resta(sitio, ojo));
        let mut mira = unitario(entre(lejana, propia, medio));
        // La suya no se sale de la imagen.
        // Desde abajo queda al pie de la imagen, donde están las franjas.
        let se_ve = match self.escena.base() {
            Escena::Quilla => SE_VE - 6.0,
            _ => SE_VE,
        };
        while escalar(mira, propia) < se_ve.to_radians().cos() {
            mira = unitario(entre(mira, propia, 0.02));
        }
        let blanco = suma(ojo, por(mira, 12.0));
        // Tiembla al llegar la onda.
        let sacude = (-(t - REVIENTA - 0.35).abs() * 2.6).exp() * 0.16;
        let sacude = if self.ha_reventado() { sacude } else { 0.0 };
        let tiembla = [(t * 61.0).sin(), (t * 73.0).sin(), (t * 53.0).sin()];
        let ojo = suma(ojo, por(tiembla, sacude));
        // Al empezar viene de donde estaba.
        let viene = suave(t, 0.0, 0.5);
        (entre(antes.0, ojo, viene), entre(antes.1, blanco, viene))
    }

    /// Las cámaras del cruce.
    fn fijas(&self, t: f32) -> (V3, V3) {
        let lado = direccion(self.rumbo + PI / 2.0, 0.0);
        let junto = |t: f32, aparte: f32, alto: f32| {
            suma(self.sitio_en(t), suma(por(lado, aparte), [0.0, alto, 0.0]))
        };
        let sitio = self.sitio_en(t);
        let hacia = |ojo: V3, a: V3| unitario(resta(a, ojo));
        let aparte = if self.escena.de_mecha() {
            MAS_LEJOS
        } else {
            1.0
        };
        let (ojo, mira) = if t < CORTES[1] {
            // Por delante y un poco más baja: la otra revienta detrás. La nave la va alcanzando, y la pasa.
            let queda = 1.0 - suave(t, CORTES[0], CORTES[1] + 0.4);
            let ojo = junto(t, 1.7 * aparte, -0.6);
            let ojo = suma(ojo, por(direccion(self.rumbo, 0.0), 13.0 * queda));
            let medio = entre(hacia(ojo, self.centro()), hacia(ojo, sitio), 0.62);
            (ojo, unitario(medio))
        } else if t < CORTES[2] || self.destino.is_none() {
            // De costado, por delante, dando la vuelta despacio: detrás se ve lo que arde.
            let gira = self.rumbo + 0.75 + 0.22 * (t - CORTES[1]);
            let ojo = suma(
                suma(sitio, por(direccion(gira, 0.0), 3.4 * aparte)),
                [0.0, 0.7, 0.0],
            );
            let mira = entre(hacia(ojo, sitio), hacia(ojo, self.centro()), 0.3);
            (ojo, unitario(mira))
        } else {
            // Con la otra delante: la nave entra por un lado, la pasa y se va hacia ella.
            let sigue = if t < PASA { 0.5 } else { 0.93 };
            let ojo = junto(PASA + (t - PASA) * sigue, 1.3 * aparte, 0.6);
            let mira = hacia(ojo, self.destino.unwrap_or(sitio));
            let parte = 0.35 * suave(t, PASA + 0.1, PASA + 1.0);
            (ojo, unitario(entre(mira, hacia(ojo, sitio), parte)))
        };
        let sacude = (-(t - REVIENTA - 0.6).abs() * 2.2).exp() * 0.12;
        let sacude = if self.ha_reventado() { sacude } else { 0.0 };
        let tiembla = [(t * 61.0).sin(), (t * 73.0).sin(), (t * 53.0).sin()];
        let ojo = suma(ojo, por(tiembla, sacude));
        (ojo, suma(ojo, por(mira, 12.0)))
    }

    /// Los grados que se ven, y si cambian de golpe: hay un corte.
    pub fn apertura(&self) -> (f32, bool) {
        match self.escena.base() {
            // De lejos, con teleobjetivo: la otra se ve enorme detrás.
            Escena::Cruce if (CORTES[0]..CORTES[1]).contains(&self.hace) => {
                (44.0 + 18.0 * suave(self.hace, 3.8, CORTES[1]), true)
            }
            Escena::Cruce if self.hace >= CORTES[1] => (APERTURA, true),
            Escena::Picado => (APERTURA + 8.0, false),
            _ => (APERTURA, false),
        }
    }

    /// El centro de la nave que revienta.
    fn centro(&self) -> V3 {
        let [ancho, largo] = self.medidas;
        [ancho / 2.0, 0.0, largo * 0.55]
    }

    /// Segundos desde que ha reventado.
    pub fn tras_reventar(&self) -> f32 {
        (self.hace - REVIENTA).max(0.0)
    }

    /// Los que habría girado en ese tiempo la turbina, que se va parando.
    pub fn inercia(&self) -> f32 {
        FRENA * (1.0 - (-self.tras_reventar() / FRENA).exp())
    }

    /// Lo separados que están los trozos, de 0 a 1: salen deprisa y se van parando.
    pub fn separados(&self) -> f32 {
        1.0 - (-(self.hace - REVIENTA).max(0.0) * 0.75).exp()
    }

    /// Lo que tapa la imagen la luz de la explosión, de 0 a 1.
    pub fn fogonazo(&self) -> f32 {
        if self.ha_reventado() {
            0.9 * (-(self.hace - REVIENTA) * 2.6).exp()
        } else {
            0.0
        }
    }

    /// Lo que se ha oscurecido al final, de 0 a 1.
    pub fn fundido(&self) -> f32 {
        if self.destino.is_none() {
            return 0.0;
        }
        suave(self.hace, LLEGA - FUNDIDO, LLEGA - 0.05)
    }

    /// Las explosiones: una cadena por toda la cubierta, la grande y las que la siguen.
    pub fn resplandores(&self) -> Vec<Resplandor> {
        let k = self.escala;
        let [ancho, largo] = self.medidas;
        let azar = |cosa: usize| flota::azar(self.nave, 5000 + cosa);
        let mut luces = Vec::new();
        let mut estalla = |cuando: f32, dura: f32, sitio: V3, radio: f32| {
            let edad = (self.hace - cuando) / dura;
            if !(0.0..1.0).contains(&edad) {
                return;
            }
            let crece = 1.0 - (1.0 - edad).powi(3);
            let queda = (1.0 - edad).powf(1.4);
            let halo = |radio, color, fuerza| Resplandor {
                sitio,
                radio,
                color,
                fuerza,
            };
            luces.push(halo(radio * (0.4 + 0.6 * crece), FUEGO, 1.1 * queda));
            let claro = (1.0 - 2.2 * edad).max(0.0);
            luces.push(halo(radio * 0.5, CLARO, 1.3 * claro));
        };
        for i in 0..ANTES {
            // Cada vez más seguidas.
            let cuando = 0.5 + (REVIENTA - 0.6) * (i as f32 / ANTES as f32).sqrt();
            let sitio = [
                ancho * azar(3 * i),
                4.0 * k,
                largo * (0.05 + 1.05 * azar(3 * i + 1)),
            ];
            estalla(cuando, 0.9, sitio, (12.0 + 16.0 * azar(3 * i + 2)) * k);
        }
        estalla(REVIENTA, 2.6, self.centro(), 340.0 * k);
        for i in 0..DESPUES {
            let n = |cosa: usize| azar(200 + 4 * i + cosa);
            let sitio = [
                ancho * (1.6 * n(0) - 0.3),
                (30.0 * n(1) - 14.0) * k,
                largo * (1.2 * n(2) - 0.1),
            ];
            let cuando = REVIENTA + 0.1 + 0.11 * i as f32;
            estalla(cuando, 1.5, sitio, (45.0 + 60.0 * n(3)) * k);
        }
        luces
    }

    /// La onda, un aro que crece: su radio, su grueso y su fuerza.
    pub fn onda(&self) -> Option<(V3, [f32; 3])> {
        let edad = (self.hace - REVIENTA) / 2.6;
        (0.0..1.0).contains(&edad).then(|| {
            let radio = 460.0 * self.escala * (1.0 - (1.0 - edad).powi(2));
            let grueso = (5.0 + 9.0 * edad) * self.escala;
            (self.centro(), [radio, grueso, 1.5 * (1.0 - edad).powi(2)])
        })
    }

    /// Las chispas que salen de la explosión: de dónde a dónde va cada una, su grueso y su fuerza.
    pub fn chispas(&self) -> Vec<([V3; 2], f32, f32)> {
        const CHISPAS: usize = 140;
        let edad = (self.hace - REVIENTA) / 2.8;
        if !(0.0..1.0).contains(&edad) {
            return Vec::new();
        }
        let k = self.escala;
        (0..CHISPAS)
            .map(|i| {
                let n = |cosa: usize| flota::azar(self.nave, 7000 + 4 * i + cosa);
                let alza = (1.7 * n(0) - 0.7).clamp(-1.0, 1.0).asin();
                let hacia = direccion(n(1) * TAU, alza);
                let nace = suma(self.centro(), [0.0, 0.0, (n(2) - 0.5) * self.medidas[1]]);
                let llega = (70.0 + 260.0 * n(3)) * k;
                let en = |e: f32| suma(nace, por(hacia, llega * (1.0 - (1.0 - e).powi(2))));
                let cola = (edad - 0.05).max(0.0);
                ([en(cola), en(edad)], 0.9 * k, 1.6 * (1.0 - edad))
            })
            .collect()
    }

    /// Lo que suena entre dos momentos: qué, su tono y lo lejos que se oye.
    pub fn sonidos(&self, antes: f32) -> Vec<(Sonido, f32, f32)> {
        let mut todos = vec![(0.0, Sonido::Superado, 1.0, 0.0)];
        if self.escena.de_mecha() {
            todos.push((DESPEGA, Sonido::SaltaMecha, 0.8, 0.0));
        }
        for i in (0..ANTES).step_by(2) {
            let cuando = 0.5 + (REVIENTA - 0.6) * (i as f32 / ANTES as f32).sqrt();
            let tono = 0.55 + 0.35 * flota::azar(self.nave, i);
            todos.push((cuando, Sonido::EstallaBomba, tono, 11.0));
        }
        todos.push((REVIENTA, Sonido::EstallaNave, 1.0, 0.0));
        if self.destino.is_some() {
            todos.push((ACELERA, Sonido::Acelera, 1.0, 0.0));
        }
        let ahora = self.hace;
        (todos.into_iter())
            .filter(|(cuando, ..)| *cuando < ahora && (*cuando >= antes))
            .map(|(_, sonido, tono, lejos)| (sonido, tono, lejos))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;
    use crate::casco::{Casco, Plano};
    use crate::config::Config;
    use crate::flota::Flota;

    const TODAS: [Escena; 8] = [
        Escena::Adelanto,
        Escena::Cruce,
        Escena::Picado,
        Escena::Quilla,
        Escena::Despegue,
        Escena::Onda,
        Escena::Barrena,
        Escena::Borda,
    ];

    /// Dos naves, y lo que hay de una a otra.
    fn niveles(ancho: usize, metros: f32) -> Vec<(Config, Tablero)> {
        let nivel = || {
            let config = Config {
                columnas: ancho,
                filas: ancho * 4,
                distancia_flota: metros,
                ..Config::default()
            };
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        vec![nivel(), nivel()]
    }

    fn volando(tablero: &Tablero) -> Nave {
        let mut nave = Nave::new(7.0);
        nave.rumbo = tablero.rumbo() - 2.0;
        nave.velocidad = por(direccion(nave.rumbo, 0.0), 7.0);
        nave
    }

    fn nuevo(niveles: &[(Config, Tablero)], nivel: usize, desde: V3) -> Viaje {
        con(niveles, nivel, desde, Escena::Adelanto)
    }

    fn con(niveles: &[(Config, Tablero)], nivel: usize, desde: V3, escena: Escena) -> Viaje {
        let tablero = &niveles[nivel].1;
        let camino = Camino::new(niveles, nivel, desde);
        assert_eq!(camino.is_some(), nivel == 0);
        Viaje::new(
            desde,
            &volando(tablero),
            tablero,
            nivel,
            camino.as_ref(),
            escena,
        )
    }

    #[test]
    fn escapa_sin_atravesar_el_puente_y_sin_tirones() {
        for (ancho, metros) in [
            (20, 2000.0),
            (60, 500.0),
            (60, 2000.0),
            (83, 2000.0),
            (60, 10000.0),
        ] {
            let niveles = niveles(ancho, metros);
            let (w, l) = (ancho as f32, ancho as f32 * 4.0);
            for (x, y, z) in [
                (0.5, 2.0, 0.99),
                (0.5, 14.0, 0.9),
                (0.1, 8.0, 0.5),
                (0.9, 3.0, 0.02),
            ] {
                for (nivel, escena) in (0..2).flat_map(|n| TODAS.map(|e| (n, e))) {
                    let mut v = con(&niveles, nivel, [w * x, y, l * z], escena);
                    let (mut antes, mut paso_antes) = (v.nave().0, 0.0);
                    while !v.acabado() {
                        v.avanzar(1.0 / 60.0);
                        let (sitio, angulos) = v.nave();
                        assert!(sitio.iter().chain(&angulos).all(|n| n.is_finite()));
                        for [min, max] in casco::puente(w, l) {
                            let dentro = (0..3).all(|i| sitio[i] > min[i] && sitio[i] < max[i]);
                            assert!(!dentro, "{ancho} {nivel}: {sitio:?}");
                        }
                        // Por fuera del tablero va por encima de lo que hay en la cubierta.
                        let fuera = sitio[0] < 0.0 || sitio[0] > w || sitio[2] < 0.0;
                        // La quilla se tira por la borda, pero ya lejos del casco.
                        let cae = escena.base() == Escena::Quilla && v.hace > v.fuera;
                        assert!(!fuera || cae || sitio[1] > 10.5 * w / 60.0, "{sitio:?}");
                        // Ni un salto: cada fotograma avanza casi lo mismo que el anterior.
                        let paso = largo(resta(sitio, antes));
                        let salto = (paso - paso_antes).abs();
                        assert!(salto < 0.004 * w + 0.12, "{escena:?} {} {salto}", v.hace);
                        (antes, paso_antes) = (sitio, paso);
                    }
                }
            }
        }
    }

    /// Si un tramo atraviesa un triángulo.
    fn atraviesa([a, b]: [V3; 2], [p, q, r]: [V3; 3]) -> bool {
        let (u, v, d) = (resta(q, p), resta(r, p), resta(b, a));
        let n = vectorial(d, v);
        let fondo = escalar(u, n);
        if fondo.abs() < 1e-9 {
            return false;
        }
        let s = resta(a, p);
        let x = escalar(s, n) / fondo;
        let m = vectorial(s, u);
        let (y, t) = (escalar(d, m) / fondo, escalar(v, m) / fondo);
        x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&t)
    }

    #[test]
    fn ni_la_nave_ni_la_camara_atraviesan_ninguna_nave_capital() {
        for (i, capital) in CAPITALES.into_iter().enumerate() {
            let mut niveles = niveles(20, 2000.0);
            niveles[0].0.capital = capital;
            niveles[1].0.capital = CAPITALES[(i + 1) % 5];
            let plano = Plano::new(&niveles[0].0, &niveles[0].1);
            let suyas = Casco::new(plano).caras.into_iter().map(|(c, _)| c);
            let otras = Flota::new(&niveles, 0).caras.into_iter().map(|c| c.puntas);
            let caras: Vec<_> = suyas.chain(otras).collect();
            let otro = Plano::new(&niveles[1].0, &niveles[1].1);
            let ultima: Vec<_> = Casco::new(otro).caras.into_iter().map(|(c, _)| c).collect();
            let sitios = [[2.0, 8.0, 40.0], [18.0, 3.0, 2.0], [10.0, 10.0, 78.0]];
            let todos = (sitios.into_iter()).flat_map(|d| TODAS.map(|e| (d, e)));
            for ((desde, escena), nivel) in todos.flat_map(|t| [(t, 0), (t, 1)]) {
                // Tras la última no se va a ninguna, y la que revienta es la segunda.
                let caras = if nivel == 0 { &caras } else { &ultima };
                let mut v = con(&niveles, nivel, desde, escena);
                let antes = (suma(desde, [0.0, 1.0, 0.5]), suma(desde, [0.0, 0.0, 5.0]));
                let en = |v: &Viaje| [v.nave().0, v.camara(antes).0];
                let mut estaban = en(&v);
                while !v.acabado() {
                    let hacia_atras = v.hace;
                    v.avanzar(1.0 / 20.0);
                    let estan = en(&v);
                    // En un corte la cámara no va de un sitio a otro.
                    let corta = escena.base() == Escena::Cruce
                        && (CORTES.iter()).any(|c| (hacia_atras..=v.hace).contains(c));
                    for (a, b) in (estaban.into_iter().zip(estan)).take(2 - corta as usize) {
                        for c in caras {
                            for i in 1..c.len() - 1 {
                                let da = atraviesa([a, b], [c[0], c[i], c[i + 1]]);
                                assert!(
                                    !da,
                                    "{capital:?} {escena:?} {nivel} {}: {a:?} {b:?}",
                                    v.hace
                                );
                            }
                        }
                    }
                    estaban = estan;
                }
            }
        }
    }

    #[test]
    fn la_nave_se_ve_en_todas_las_escenas() {
        let niveles = niveles(60, 2000.0);
        for (nivel, escena) in [0, 1].into_iter().flat_map(|n| TODAS.map(|e| (n, e))) {
            let desde = [30.0, 12.0, 230.0];
            let mut v = con(&niveles, nivel, desde, escena);
            let antes = ([30.0, 13.0, 227.0], [30.0, 12.0, 240.0]);
            while v.hace < v.dura() - 0.1 {
                v.avanzar(0.05);
                // La que la ve llegar la espera; y al pasarle al lado sale un momento de la imagen.
                let espera =
                    escena.base() == Escena::Cruce && (CORTES[2]..PASA + 0.5).contains(&v.hace);
                if v.hace < 0.5 || espera && nivel == 0 {
                    continue;
                }
                let (ojo, blanco) = v.camara(antes);
                let (sitio, _) = v.nave();
                let propia = resta(sitio, ojo);
                assert!(largo(propia) > 0.9, "{escena:?} {}: encima", v.hace);
                let parte = escalar(unitario(resta(blanco, ojo)), unitario(propia));
                // Lo que se ve a los lados, que es más que a lo alto.
                let grados = parte.clamp(-1.0, 1.0).acos().to_degrees();
                assert!(
                    grados < 0.8 * v.apertura().0,
                    "{escena:?} {nivel} {}: {grados}",
                    v.hace
                );
            }
        }
    }

    #[test]
    fn el_mecha_se_agacha_despega_y_no_da_tirones_al_girar() {
        let niveles = niveles(60, 2000.0);
        for (nivel, escena) in [0, 1]
            .into_iter()
            .flat_map(|n| DE_LOS_MECHAS.map(|e| (n, e)))
        {
            let desde = [30.0, 0.8, 230.0];
            let cae = Giro::new([0.0, 0.0, 1.0], 1.5);
            let mut v = con(&niveles, nivel, desde, escena).que_venia(cae, true);
            let gira = |v: &Viaje| v.pose().giro.girar([0.36, 0.48, 0.8]);
            let mut antes = gira(&v);
            assert!(largo(resta(antes, cae.girar([0.36, 0.48, 0.8]))) < 0.01);
            let (mut agachado, mut mas) = (0.0_f32, 0.0_f32);
            while !v.acabado() {
                v.avanzar(1.0 / 60.0);
                let pose = v.pose();
                if v.hace < DESPEGA - 0.1 {
                    // Solo lo lleva lo que corría.
                    let va = largo(resta(v.nave().0, desde));
                    assert!(va < 7.0 * IMPULSO + 0.1, "espera en el suelo: {va}");
                    agachado = agachado.max(pose.animo.agacha);
                }
                mas = mas.max(pose.animo.empuja);
                assert!((-0.01..=1.01).contains(&pose.animo.tendido), "{escena:?}");
                let ahora = gira(&v);
                assert!(largo(resta(ahora, antes)) < 0.3, "{escena:?} {}", v.hace);
                antes = ahora;
            }
            assert!(agachado > 0.9 && mas >= 1.5, "más fuerza que al saltar");
        }
    }

    #[test]
    fn se_sortea_una_distinta_de_la_ultima_y_salen_todas() {
        for (mecha, suyas) in [(false, ESCENAS), (true, DE_LOS_MECHAS)] {
            let (mut azar, mut ultima, mut veces) = (Azar::new(), None, [0; 4]);
            for _ in 0..400 {
                let sale = Escena::sortear(ultima, mecha, &mut azar);
                assert!(Some(sale) != ultima && sale.de_mecha() == mecha);
                veces[suyas.iter().position(|e| *e == sale).unwrap()] += 1;
                ultima = Some(sale);
            }
            assert!(veces.iter().all(|v| *v > 40), "{veces:?}");
        }
    }

    #[test]
    fn va_hacia_la_siguiente_nave_y_no_llega() {
        for (ancho, metros) in [(20, 2000.0), (60, 500.0), (60, 2000.0), (60, 10000.0)] {
            let niveles = niveles(ancho, metros);
            for (z, escena) in [0.1, 0.5, 0.95]
                .into_iter()
                .flat_map(|z| TODAS.map(|e| (z, e)))
            {
                let w = ancho as f32;
                let desde = [w / 2.0, 8.0, w * 4.0 * z];
                let camino = Camino::new(&niveles, 0, desde).unwrap();
                assert!(camino.sale < camino.llega);
                let mut v = con(&niveles, 0, desde, escena);
                let falta = |v: &Viaje| {
                    let [x, _, z] = resta(camino.centro, v.nave().0);
                    (x.hypot(z), x.atan2(-z))
                };
                v.hace = VUELVE;
                let (antes, _) = falta(&v);
                v.hace = LLEGA - 0.01;
                let (queda, hacia) = falta(&v);
                let centro = resta(camino.centro, desde);
                let casco = centro[0].hypot(centro[2]) - camino.llega;
                assert!(queda < antes * 0.85, "se acerca: {antes} {queda}");
                assert!(queda > casco, "no llega: {queda} {casco}");
                let desvio = (hacia - v.nave().1[0] + PI).rem_euclid(TAU) - PI;
                assert!(desvio.abs() < 0.1, "{desvio}");
            }
        }
    }

    #[test]
    fn la_camara_adelanta_a_la_nave_mira_atras_y_vuelve() {
        let niveles = niveles(60, 2000.0);
        let mut v = nuevo(&niveles, 0, [30.0, 12.0, 230.0]);
        let antes = ([30.0, 13.0, 227.0], [30.0, 12.0, 240.0]);
        let mira = |v: &Viaje| {
            let (ojo, blanco) = v.camara(antes);
            let delante = escalar(resta(ojo, v.nave().0), v.frente_en(v.hace));
            (delante, unitario(resta(blanco, ojo)), ojo)
        };
        // La nave propia no se sale nunca de la imagen, una vez que la cámara ha llegado.
        for i in 5..122 {
            v.hace = i as f32 * 0.1;
            let (_, hacia, ojo) = mira(&v);
            let propia = unitario(resta(v.nave().0, ojo));
            assert!(escalar(hacia, propia) > 26_f32.to_radians().cos(), "{i}");
        }
        v.hace = REVIENTA + 1.5;
        let (delante, hacia, ojo) = mira(&v);
        assert!(delante > 1.0, "va por delante");
        let a_la_otra = unitario(resta(v.centro(), ojo));
        assert!(escalar(hacia, a_la_otra) > 0.97, "mira a la que revienta");
        // Al final, detrás de la suya y mirando a la siguiente.
        v.hace = LLEGA - 0.5;
        let (delante, hacia, ojo) = mira(&v);
        let siguiente = unitario(resta(v.destino.unwrap(), ojo));
        assert!(delante < -1.0 && escalar(hacia, siguiente) > 0.97);
    }

    #[test]
    fn cada_sonido_suena_una_vez_y_se_puede_saltar() {
        let niveles = niveles(20, 2000.0);
        for nivel in 0..2 {
            let mut v = nuevo(&niveles, nivel, [10.0, 5.0, 70.0]);
            let mut suenan = Vec::new();
            while !v.acabado() {
                let antes = v.hace;
                v.avanzar(0.021);
                suenan.extend(v.sonidos(antes).into_iter().map(|s| s.0));
                assert!((0.0..=1.0).contains(&v.fogonazo()));
            }
            // La carga queda tapada.
            assert_eq!(v.fundido(), (nivel == 0) as u8 as f32);
            let veces = |s: Sonido| suenan.iter().filter(|o| **o == s).count();
            assert_eq!(
                (veces(Sonido::Superado), veces(Sonido::EstallaNave)),
                (1, 1)
            );
            assert_eq!(veces(Sonido::Acelera), 1 - nivel);
            let mut otra = nuevo(&niveles, nivel, [10.0, 5.0, 70.0]);
            otra.saltar();
            assert!(otra.acabado());
        }
    }

    #[test]
    fn ganando_por_debajo_de_la_nave_sale_sin_atravesarla() {
        for capital in crate::capitales::CAPITALES {
            for medidas in [[20, 80], [60, 240]] {
                let [columnas, filas] = medidas;
                let mut config = Config {
                    columnas,
                    filas,
                    ..Config::default()
                };
                config.poner_capital(capital);
                let mut tablero = Tablero::new(&config, Some("")).unwrap();
                tablero.rodear(&config);
                let chapa = tablero.fuera.clone().unwrap().chapa;
                let [ancho, largo] = medidas.map(|n| n as f32);
                for [x, z] in [[0.5, 0.3], [0.2, 0.6], [0.9, 0.9]] {
                    let desde = [x * ancho, chapa.min[1] - 6.0, z * largo];
                    let nave = Nave::new(6.0);
                    let viaje = Viaje::new(desde, &nave, &tablero, 0, None, Escena::Adelanto);
                    assert!(viaje.rodea.is_some());
                    let dentro = (0..=200)
                        .map(|i| viaje.recta(REVIENTA * i as f32 / 200.0))
                        .filter(|p| chapa.dentro(*p))
                        .count();
                    assert!(dentro == 0, "{capital:?} {medidas:?} {x} {z}: {dentro}");
                }
                // Por encima, como siempre.
                let nave = Nave::new(6.0);
                let desde = [ancho / 2.0, 15.0, largo / 2.0];
                let viaje = Viaje::new(desde, &nave, &tablero, 0, None, Escena::Adelanto);
                assert!(viaje.rodea.is_none(), "{capital:?}");
            }
        }
    }
}
