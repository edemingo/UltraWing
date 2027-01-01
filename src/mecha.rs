//! El mecha: anda, trepa por los edificios y da grandes saltos. Cada pie y cada mano se apoya en un sitio y ahí
//! se queda hasta que le toca moverse: las rodillas y los codos se doblan solos para llegar.

use crate::mates::*;
use crate::nave::direccion;
use crate::solido::Forma;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub mod acorazado;
pub mod bipedo;
pub mod ligero;
pub mod pesado;
pub mod piezas;
pub mod pilotables;
mod taller;

use piezas::*;

/// Lo que mide el pesado, en veces el modelo: en pie, 1,6 huecos.
const TAMANO: f32 = 0.9;
/// La altura de su centro, que es la de la cadera de pie. La de los demás, igual.
pub const CENTRO: f32 = 0.95 * TAMANO;
/// Lo que mide de lado a lado.
pub const ANCHO: f32 = 1.12;

/// Los mechas que hay.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hechura {
    Pesado,
    Ligero,
    /// El tanque bípedo, con patas de pájaro.
    Bipedo,
    /// El tanque bípedo pesado, con las rodillas hacia delante.
    Acorazado,
}

impl Hechura {
    /// Las piezas de cada uno, en el mismo orden.
    pub const PIEZAS: [fn() -> &'static [Pieza]; 4] = [
        pesado::piezas,
        ligero::piezas,
        bipedo::piezas,
        acorazado::piezas,
    ];

    /// Los que no se agarran: trepan solo con las patas, con la panza contra la pared.
    fn sin_manos(self) -> bool {
        self != Self::Pesado
    }
}

/// Lo que distingue a un mecha de otro. Los largos, ya a su tamaño.
#[derive(Debug)]
pub struct Talle {
    pub hechura: Hechura,
    /// Lo graves o agudos que suenan sus pasos.
    pub tono: f32,
    /// Lo que mide, en veces su modelo.
    pub tamano: f32,
    /// Desde su centro hasta cada lado, para recibir los disparos.
    medios: V3,
    /// Los largos del muslo y de la espinilla, y del tobillo a la suela.
    pierna: [f32; 2],
    tobillo: f32,
    /// Lo que se separan del centro la cadera y el pie, y lo que pisa por delante de ella.
    cadera: f32,
    paso: f32,
    delante: f32,
    /// Hacia dónde se dobla la rodilla de la derecha, y si es hacia atrás, como las de un pájaro.
    dobla: V3,
    reves: bool,
    /// Radianes por segundo que giran las piernas y el torso.
    giros: [f32; 2],
    /// Lo que tarda como poco en dar un paso.
    prisa: f32,
    /// Lo que se agacha para saltar, y lo que baja el cañón como mucho.
    agacha: f32,
    baja: f32,
    /// En veces el modelo: dónde empieza el torso sobre la cadera, los ejes del cañón y de la antena, y la boca.
    torso: f32,
    eje_del_canon: V3,
    antena: V3,
    boca: f32,
    /// La boca de la ráfaga, desde donde empieza el torso, si tiene otra para ella.
    rafaga: Option<V3>,
    /// De dónde sale el fuego de los propulsores de la derecha, y hacia dónde.
    tobera: [V3; 2],
}

pub static PESADO: Talle = Talle {
    hechura: Hechura::Pesado,
    tono: 1.0,
    tamano: pesado::TAMANO,
    medios: [0.42, 0.84, 0.36],
    pierna: pesado::PATA,
    tobillo: pesado::SUELA,
    cadera: pesado::LADOS[0],
    paso: pesado::LADOS[1],
    delante: 0.0,
    dobla: [0.16, 0.0, -1.0],
    reves: false,
    giros: [5.0, 4.0],
    prisa: 0.2,
    agacha: 0.3,
    // Al que tiene justo encima no le llega.
    baja: -0.75,
    torso: pesado::TORSO_SOBRE_LA_CADERA,
    eje_del_canon: pesado::EN_RISTRE,
    antena: pesado::CABEZA,
    boca: pesado::BOCA,
    rafaga: None,
    tobera: [pesado::TOBERA, [0.0, -1.0, 0.25]],
};

/// Las rodillas, hacia atrás; sin manos: trepa solo con las patas.
pub static LIGERO: Talle = Talle {
    hechura: Hechura::Ligero,
    tono: 1.45,
    tamano: ligero::TAMANO,
    medios: [0.5, 0.82, 0.5],
    pierna: ligero::PATA,
    tobillo: ligero::SUELA,
    cadera: ligero::LADOS[0],
    paso: ligero::LADOS[1],
    delante: 0.03,
    dobla: [0.0, 0.0, 1.0],
    reves: true,
    giros: [7.0, 5.5],
    prisa: 0.15,
    agacha: 0.27,
    baja: -0.6,
    torso: 0.0,
    eje_del_canon: ligero::EJE_DEL_CANON,
    antena: ligero::BASE_DE_ANTENA,
    boca: ligero::BOCA,
    rafaga: None,
    tobera: [ligero::TOBERA, [0.0, -0.8, 0.6]],
};

pub static BIPEDO: Talle = Talle {
    hechura: Hechura::Bipedo,
    tono: 0.9,
    tamano: 1.0,
    medios: [0.5, 0.86, 0.46],
    pierna: bipedo::PATA,
    tobillo: bipedo::SUELA,
    cadera: bipedo::LADO,
    paso: bipedo::LADO,
    delante: bipedo::DELANTE,
    dobla: [0.0, 0.0, 1.0],
    reves: true,
    giros: [4.6, 3.4],
    prisa: 0.2,
    agacha: 0.25,
    baja: -0.6,
    torso: bipedo::TORSO_SOBRE_LA_CADERA,
    eje_del_canon: bipedo::EJE_DEL_CANON,
    antena: bipedo::BASE_DE_ANTENA,
    boca: bipedo::BOCA,
    rafaga: Some(bipedo::RAFAGA),
    tobera: [bipedo::TOBERA, [0.0, -0.5, 0.8]],
};

/// Lo que mide el pesado de los dos tanques: su cadera queda a la altura de las demás.
const DEL_ACORAZADO: f32 = CENTRO / acorazado::ALTO_DE_LA_CADERA;

pub static ACORAZADO: Talle = Talle {
    hechura: Hechura::Acorazado,
    tono: 0.7,
    tamano: DEL_ACORAZADO,
    medios: [0.68, 0.86, 0.55],
    pierna: [
        acorazado::PATA[0] * DEL_ACORAZADO,
        acorazado::PATA[1] * DEL_ACORAZADO,
    ],
    tobillo: acorazado::SUELA * DEL_ACORAZADO,
    cadera: acorazado::LADOS[0] * DEL_ACORAZADO,
    paso: acorazado::LADOS[1] * DEL_ACORAZADO,
    delante: acorazado::DELANTE * DEL_ACORAZADO,
    dobla: acorazado::DOBLA,
    reves: false,
    giros: [3.8, 2.8],
    prisa: 0.26,
    agacha: 0.25,
    baja: -0.6,
    torso: acorazado::TORSO_SOBRE_LA_CADERA,
    eje_del_canon: acorazado::EJE_DEL_CANON,
    antena: acorazado::BASE_DE_ANTENA,
    boca: acorazado::BOCA,
    rafaga: Some(acorazado::RAFAGA),
    tobera: [acorazado::TOBERA, [0.0, -0.5, 0.8]],
};

impl Talle {
    /// Dónde está cada hueso de pie y quieto, desde el centro de la cadera: los de las patas, los del torso y los del cañón.
    fn en_reposo(&self) -> [Hueso; HUESOS] {
        let recto = Ejes::rumbo(0.0);
        let torso = [0.0, self.torso * self.tamano, 0.0];
        let en = |p: V3| suma(torso, por(p, self.tamano));
        let mut huesos = [(recto, torso); HUESOS];
        huesos[PELVIS] = (recto, [0.0; 3]);
        huesos[ANTENA] = (recto, en(self.antena));
        for hueso in [CANON, TUBO] {
            huesos[hueso] = (recto, en(self.eje_del_canon));
        }
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let cadera = [s * self.cadera, 0.0, 0.0];
            let pie = [s * self.paso, self.tobillo - CENTRO, -self.delante];
            let [x, y, z] = self.dobla;
            let ([muslo, tibia], tobillo) =
                doblar(cadera, pie, self.pierna, [s * x, y, z], self.reves);
            huesos[FALDON + i] = (Ejes::alza(faldon(resta(tibia.1, cadera))), cadera);
            huesos[MUSLO + i] = muslo;
            huesos[TIBIA + i] = tibia;
            huesos[PIE + i] = (recto, tobillo);
        }
        huesos
    }
}

/// Lo que se abre el faldón, que sigue al muslo solo a medias.
fn faldon([_, y, z]: V3) -> f32 {
    0.55 * (-z).atan2(-y)
}

/// Lo que levanta el morro el que no tiene manos para subir por una pared, y al acercarse a ella.
const MORRO_ARRIBA: f32 = 1.25;
const SE_ACERCA: f32 = 0.7;
/// La parte de su velocidad que no pierde el ligero ni al dar media vuelta.
const AL_DOBLAR: f32 = 0.4;
/// Lo que se separa de la pared al trepar.
pub const A_LA_PARED: f32 = 0.6;
/// Lo que se tuerce el torso como mucho, y lo que sube el cañón.
const TORCER: f32 = 2.5;
const SUBE: f32 = 1.35;
/// Lo que baja el arma quien la lleva en la mano, cuando no apunta a nadie.
const COLGANDO: f32 = -1.2;
/// Lo que se puede desviar para disparar.
const PUNTERIA: f32 = 0.04;
/// Lo que mide de lado a lado a lo que apunta, más o menos.
const BLANCO: f32 = 0.22;
/// Lo más que se avanza de una vez, en segundos: los muelles se descontrolarían.
const TROZO: f32 = 1.0 / 60.0;

/// Un giro, como las tres direcciones a las que van los ejes.
#[derive(Clone, Copy, Debug)]
pub struct Ejes([V3; 3]);

impl Ejes {
    /// Alrededor de la vertical: 0 mira hacia -z.
    fn rumbo(angulo: f32) -> Self {
        let (s, c) = angulo.sin_cos();
        Self([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])
    }

    /// Hacia arriba.
    fn alza(angulo: f32) -> Self {
        let (s, c) = angulo.sin_cos();
        Self([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]])
    }

    /// Hacia su izquierda.
    fn ladeo(angulo: f32) -> Self {
        let (s, c) = angulo.sin_cos();
        Self([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]])
    }

    fn llevar(&self, v: V3) -> V3 {
        let [x, y, z] = self.0;
        suma(suma(por(x, v[0]), por(y, v[1])), por(z, v[2]))
    }

    /// Lo contrario.
    fn traer(&self, v: V3) -> V3 {
        self.0.map(|eje| escalar(eje, v))
    }

    /// Este giro, aplicado a lo que ya ha girado el otro.
    fn con(&self, otro: Self) -> Self {
        Self(otro.0.map(|eje| self.llevar(eje)))
    }
}

/// Un hueso: cómo está girado y dónde empieza.
pub type Hueso = (Ejes, V3);

/// Lo que se estiran como mucho los dos huesos, y desde cuánto antes se va frenando.
const ESTIRADA: f32 = 0.997;
const SUAVE: f32 = 0.055;

/// De una cadera a un pie, o de un hombro a una mano: los dos huesos, doblados hacia un lado. Si no llega, se
/// estira hasta donde puede, y cerca de ese punto se va frenando para no dar un tirón. `reves` es que se dobla
/// hacia atrás: la bisagra va al contrario.
fn doblar(desde: V3, hasta: V3, [a, b]: [f32; 2], hacia: V3, reves: bool) -> ([Hueso; 2], V3) {
    let tope = (a + b) * ESTIRADA;
    let d = resta(hasta, desde);
    let mut lejos = largo(d);
    if lejos > tope - SUAVE {
        lejos = tope - SUAVE * (-(lejos - tope + SUAVE) / SUAVE).exp();
    }
    let lejos = lejos.max((a - b).abs() + 0.02);
    let u = unitario(d);
    let coseno = ((a * a + lejos * lejos - b * b) / (2.0 * a * lejos)).clamp(-1.0, 1.0);
    let p = unitario(resta(hacia, por(u, escalar(hacia, u))));
    let seno = (1.0 - coseno * coseno).sqrt();
    let codo = suma(desde, suma(por(u, a * coseno), por(p, a * seno)));
    let fin = suma(desde, por(u, lejos));
    // Cada hueso va hacia -y, y la bisagra es x.
    let x = por(unitario(vectorial(u, p)), if reves { -1.0 } else { 1.0 });
    let ejes = |hueso: V3| {
        let y = por(unitario(hueso), -1.0);
        Ejes([x, y, unitario(vectorial(x, y))])
    };
    let huesos = [
        (ejes(resta(codo, desde)), desde),
        (ejes(resta(fin, codo)), codo),
    ];
    (huesos, fin)
}

/// Hacia dónde va un brazo o una pierna, y hacia dónde se dobla.
#[derive(Clone, Copy, Default)]
struct Doblez {
    va: V3,
    dobla: V3,
}

impl Doblez {
    /// Sigue al miembro y se va girando hacia donde tendría que doblarse, sin pasar de un ángulo: si no, al
    /// alinearse con ello, el codo cambiaría de lado de golpe.
    fn seguir(&mut self, miembro: V3, hacia: V3, tope: f32) -> V3 {
        let u = unitario(miembro);
        let de_lado = |v: V3| resta(v, por(u, escalar(v, u)));
        let quiere = de_lado(hacia);
        if self.va == [0.0; 3] {
            self.dobla = unitario(quiere);
        } else {
            let gira = escalar(u, self.dobla) / (1.0 + escalar(self.va, u)).max(0.05);
            let p = unitario(de_lado(resta(self.dobla, por(suma(self.va, u), gira))));
            let q = vectorial(u, p);
            // Casi alineado no sabe hacia dónde: se queda como está.
            let falta =
                escalar(quiere, q).atan2(escalar(quiere, p)) * (3.0 * largo(quiere)).min(1.0);
            let (s, c) = (0.3 * falta).clamp(-tope, tope).sin_cos();
            self.dobla = suma(por(p, c), por(q, s));
        }
        self.va = u;
        self.dobla
    }
}

/// De 0 a 1, arrancando y parando despacio.
pub fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

fn entre(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mezcla(a: V3, b: V3, t: f32) -> V3 {
    suma(a, por(resta(b, a), t))
}

/// Un ángulo, entre -PI y PI.
fn recortar(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

/// La parte de lo que falta que se recorre en un tiempo.
fn arrimo(prisa: f32, segundos: f32) -> f32 {
    1.0 - (-prisa * segundos).exp()
}

/// Un pie o una mano: dónde se apoya o, si va de camino, de dónde viene.
#[derive(Clone, Copy, Default)]
struct Apoyo {
    punto: V3,
    /// Hacia dónde miraba al apoyarse, y lo que se levanta la punta: contra una pared, del todo.
    rumbo: f32,
    cabeceo: f32,
    de: V3,
    de_cabeceo: f32,
    /// Lo que lleva de camino, de 0 a 1, y los segundos que tarda.
    parte: f32,
    dura: f32,
    /// Desde la cadera, para cuando va por el aire.
    suelto: V3,
}

impl Apoyo {
    fn quieto(&self) -> bool {
        self.parte >= 1.0
    }

    fn levantar(&mut self, dura: f32) {
        (self.de, self.de_cabeceo) = (self.punto, self.cabeceo);
        (self.parte, self.dura) = (0.0, dura);
    }

    /// Sigue hacia su próximo apoyo, que se puede mover. Devuelve si acaba de llegar.
    fn llevar(&mut self, segundos: f32, hasta: V3, cabeceo: f32, alza: V3) -> bool {
        self.parte += segundos / self.dura;
        if self.quieto() {
            (self.punto, self.cabeceo) = (hasta, cabeceo);
            return true;
        }
        let t = self.parte;
        let u = 0.75 * suave(t) + 0.25 * t;
        let sube = (PI * t.powf(0.85)).sin();
        self.punto = suma(mezcla(self.de, hasta, u), por(alza, sube));
        self.cabeceo = entre(self.de_cabeceo, cabeceo, u);
        if self.de_cabeceo == 0.0 && cabeceo == 0.0 {
            // Despega el talón primero, y pisa con él.
            self.cabeceo += if t < 0.53 {
                -0.55 * (PI * t * 1.9).sin()
            } else {
                0.3 * (PI * (t - 0.53) / 0.47).sin()
            };
        }
        false
    }
}

/// Un edificio por el que trepa: un punto de la pared, a ras de suelo, hacia dónde mira y lo que mide.
#[derive(Clone, Copy, Debug)]
pub struct Pared {
    pub punto: [f32; 2],
    pub normal: [f32; 2],
    pub alto: f32,
}

/// Lo que está haciendo con el cuerpo.
#[derive(Clone, Copy, Debug)]
pub enum Modo {
    /// De pie o andando.
    Suelo,
    /// Se agacha para saltar: cuánto lleva, de 0 a 1.
    Carga(f32),
    /// Por el aire: cuánto lleva del salto, de 0 a 1.
    Aire(f32),
    Trepa(Pared),
    /// Sube a la azotea: cuánto lleva, y dónde acaba.
    Corona(Pared, f32, [f32; 2]),
}

/// Lo que se oye de él.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ruido {
    Pisa,
    Agarra,
    Despega,
    Cae,
}

/// Un muelle: dónde está y a qué velocidad va.
#[derive(Clone, Copy, Default)]
struct Muelle(f32, f32);

impl Muelle {
    fn avanzar(&mut self, segundos: f32, [fuerza, freno]: [f32; 2], hacia: f32, empuje: f32) {
        self.1 += (fuerza * (hacia - self.0) - freno * self.1 + empuje) * segundos;
        self.0 += self.1 * segundos;
    }
}

#[derive(Clone)]
pub struct Mecha {
    pub talle: &'static Talle,
    /// Hacia dónde van las piernas; 0 es hacia -z.
    rumbo: f32,
    /// Hacia dónde apunta el cañón: el ángulo en horizontal, que es el del torso, y sobre el horizonte.
    torso: f32,
    alza: f32,
    /// Hacia dónde está a quien apunta, y si anda hacia atrás para no perderlo.
    apunta: Option<f32>,
    de_espaldas: bool,
    pub modo: Modo,
    pies: [Apoyo; 2],
    manos: [Apoyo; 2],
    /// Hacia dónde se doblan las rodillas y los codos, desde el cuerpo.
    dobleces: [Doblez; 4],
    /// Dónde estaba en el último instante, y a qué velocidad iba.
    antes: Option<V3>,
    velocidad: V3,
    /// Lo que baja la cadera al amortiguar, y lo que tiene que bajar para que lleguen los pies.
    hunde: Muelle,
    baja: f32,
    /// Lo que se echa a un lado, hacia el pie que se apoya.
    lado: f32,
    inclina: f32,
    /// Por la inercia: el torso y la antena, hacia delante y a los lados.
    cabeceo: Muelle,
    antena: [Muelle; 2],
    /// Segundos desde el último disparo: el cañón retrocede.
    disparo: f32,
    /// Del que no tiene manos: lo que levanta el morro para subir por una pared, si va hacia ella.
    morro: f32,
    se_acerca: bool,
    /// Del que lleva un cañón a cada lado: por cuál va a salir el disparo siguiente.
    por_cual: usize,
    /// Del que lleva el arma en la mano: cuánto la levanta para apuntar, y cuánto se la echa a la espalda para trepar.
    en_ristre: f32,
    a_la_espalda: f32,
    /// El color de la munición que está a punto de disparar.
    pub carga: Option<u32>,
    /// La fuerza de los propulsores, de 0 a 1.
    pub chorro: f32,
    pub ruidos: Vec<Ruido>,
    huesos: [Hueso; HUESOS],
    boca: V3,
    boca_de_rafaga: V3,
}

impl Mecha {
    pub fn new(talle: &'static Talle, rumbo: f32) -> Self {
        let rumbo = recortar(rumbo);
        let quieto = Apoyo {
            parte: 1.0,
            rumbo,
            ..Default::default()
        };
        Self {
            talle,
            rumbo,
            torso: rumbo,
            alza: 0.05,
            apunta: None,
            de_espaldas: false,
            modo: Modo::Suelo,
            pies: [quieto; 2],
            manos: [quieto; 2],
            dobleces: [Doblez::default(); 4],
            antes: None,
            velocidad: [0.0; 3],
            hunde: Muelle::default(),
            baja: 0.0,
            lado: 0.0,
            inclina: 0.0,
            cabeceo: Muelle::default(),
            antena: [Muelle::default(); 2],
            disparo: f32::INFINITY,
            morro: 0.0,
            se_acerca: false,
            por_cual: 0,
            en_ristre: 0.0,
            a_la_espalda: 0.0,
            carga: None,
            chorro: 0.0,
            ruidos: Vec::new(),
            huesos: [(Ejes::rumbo(rumbo), [0.0; 3]); HUESOS],
            boca: [0.0; 3],
            boca_de_rafaga: [0.0; 3],
        }
    }

    /// Hacia dónde mira, sin contar lo que sube o baja.
    pub fn frente(&self) -> V3 {
        direccion(self.rumbo, 0.0)
    }

    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 1.0, 0.0], -self.rumbo)
    }

    /// Si se agarra con las manos: no puede disparar.
    pub fn trepa(&self) -> bool {
        matches!(self.modo, Modo::Trepa(_) | Modo::Corona(..))
    }

    /// Gira las piernas hacia donde se mueve. Si se aleja de a quien apunta, anda hacia atrás sin darle la
    /// espalda.
    pub fn girar(&mut self, [dx, dz]: [f32; 2], segundos: f32) {
        if dx.hypot(dz) > 0.2 * segundos {
            let desde = if self.de_espaldas { 1.5 } else { 2.0 };
            self.de_espaldas =
                (self.apunta).is_some_and(|a| recortar(dx.atan2(-dz) - a).abs() > desde);
            let s = if self.de_espaldas { -1.0 } else { 1.0 };
            self.encarar([s * dx, s * dz], segundos);
        }
    }

    /// La parte de su velocidad a la que puede ir hacia un lado: el ligero, que corre, frena al doblar hasta que mira
    /// hacia allí.
    pub fn al_doblar(&self, [dx, dz]: [f32; 2]) -> f32 {
        if self.talle.hechura != Hechura::Ligero {
            return 1.0;
        }
        let espalda = if self.de_espaldas { PI } else { 0.0 };
        let falta = recortar(dx.atan2(-dz) - self.rumbo + espalda);
        AL_DOBLAR + (1.0 - AL_DOBLAR) * falta.cos().max(0.0)
    }

    /// Las gira hacia una dirección. Devuelve si ya mira hacia ella.
    pub fn encarar(&mut self, [dx, dz]: [f32; 2], segundos: f32) -> bool {
        let falta = recortar(dx.atan2(-dz) - self.rumbo);
        let tope = self.talle.giros[0] * segundos;
        self.rumbo = recortar(self.rumbo + falta.clamp(-tope, tope));
        falta.abs() <= tope + 0.01
    }

    /// Gira el torso y el cañón hacia un punto, o hacia el frente si no hay ninguno. Devuelve si ya le apunta.
    pub fn apuntar(&mut self, blanco: Option<V3>, segundos: f32) -> bool {
        let trepa = self.trepa();
        let blanco = blanco.filter(|_| !trepa);
        let hacia = blanco.map(|b| resta(b, self.huesos[CANON].1));
        // Al trepar lo levanta, para no dar con él en la pared.
        let reposo = match self.talle.hechura {
            _ if trepa => 1.3,
            // Mientras no ve a nadie lleva el arma colgando.
            Hechura::Pesado => COLGANDO,
            _ => 0.05,
        };
        let (quiere, alza) = hacia.map_or((self.rumbo, reposo), |[x, y, z]| {
            (x.atan2(-z), y.atan2(x.hypot(z)))
        });
        self.apunta = blanco.map(|_| quiere);
        let tope = self.talle.giros[1] * segundos * if trepa { 2.0 } else { 1.0 };
        let torcido = recortar(self.torso - self.rumbo);
        let hasta = recortar(quiere - self.rumbo).clamp(-TORCER, TORCER);
        let ahora = torcido + (hasta - torcido).clamp(-tope, tope);
        self.torso = recortar(self.rumbo + ahora.clamp(-TORCER, TORCER));
        let baja = blanco.map_or(reposo, |_| self.talle.baja);
        self.alza += (alza.clamp(baja, SUBE) - self.alza).clamp(-tope, tope);
        let desvio = recortar(quiere - self.torso).abs() * alza.cos();
        // De cerca lo ve más grande.
        let vale = hacia.map_or(0.0, |v| (BLANCO / largo(v).max(0.3)).clamp(PUNTERIA, 0.5));
        desvio < vale && (alza - self.alza).abs() < vale
    }

    /// Levanta el cañón: va a trepar.
    pub fn levantar_canon(&mut self, segundos: f32) {
        self.alza += (1.3 - self.alza).clamp(0.0, 2.0 * self.talle.giros[1] * segundos);
        self.se_acerca = true;
    }

    /// La boca del cañón.
    pub fn boca(&self) -> V3 {
        self.boca
    }

    /// Por donde sale la ráfaga: la del cañón, si no tiene otra.
    pub fn boca_de_rafaga(&self) -> V3 {
        self.boca_de_rafaga
    }

    /// Acaba de disparar.
    pub fn retroceder(&mut self) {
        self.disparo = 0.0;
        self.por_cual = 1 - self.por_cual;
        self.cabeceo.1 += 1.5;
        self.antena[0].1 -= 4.0;
    }

    /// Si algo que está en un punto, desde su centro, lo toca.
    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        let suyo = Ejes::rumbo(self.rumbo).traer(punto);
        (0..3).all(|i| suyo[i].abs() < self.talle.medios[i] + margen) && suyo[1] > -CENTRO - margen
    }

    pub fn huesos(&self) -> &[Hueso; HUESOS] {
        &self.huesos
    }

    /// Las llamas de los propulsores: de dónde salen y hacia dónde.
    pub fn toberas(&self) -> [[V3; 2]; 2] {
        let hueso = self.huesos[TORSO];
        let [[x, y, z], hacia] = self.talle.tobera;
        [-x, x].map(|x| {
            let sale = [x, y, z];
            [sale, suma(sale, hacia)].map(|p| llevar(&hueso, p, self.talle.tamano))
        })
    }

    /// Mueve el cuerpo entero con lo que ha hecho en este instante: su sitio y la altura a la que pisa.
    pub fn animar(&mut self, segundos: f32, [x, z]: [f32; 2], pies: f32) {
        let ahora = [x, pies, z];
        let Some(antes) = self.antes else {
            self.plantar(ahora);
            return;
        };
        if segundos <= 0.0 {
            return;
        }
        if largo(resta(ahora, antes)) > 1.5 {
            // Lo han llevado a otro sitio.
            self.plantar(ahora);
            return;
        }
        let trozos = (segundos / TROZO).ceil().max(1.0);
        for i in 1..=trozos as usize {
            let en = mezcla(antes, ahora, i as f32 / trozos);
            self.un_trozo(segundos / trozos, en);
        }
        self.se_acerca = false;
    }

    /// De pie en un sitio, quieto.
    fn plantar(&mut self, ahora: V3) {
        self.antes = Some(ahora);
        self.velocidad = [0.0; 3];
        let giro = Ejes::rumbo(self.rumbo);
        let Talle {
            paso,
            tobillo,
            delante,
            ..
        } = *self.talle;
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            self.pies[i].punto = suma(ahora, giro.llevar([s * paso, tobillo, -delante - s * 0.12]));
            (self.pies[i].parte, self.pies[i].cabeceo) = (1.0, 0.0);
            self.pies[i].rumbo = self.rumbo;
            self.manos[i].suelto = mano_en_reposo(s, 0.0);
            self.manos[i].parte = 1.0;
        }
        self.un_trozo(TROZO, ahora);
    }

    fn un_trozo(&mut self, segundos: f32, ahora: V3) {
        let antes = self.antes.replace(ahora).unwrap_or(ahora);
        let iba = self.velocidad;
        let va = por(resta(ahora, antes), 1.0 / segundos);
        self.velocidad = mezcla(iba, va, arrimo(12.0, segundos));
        let acelera = por(resta(self.velocidad, iba), 1.0 / segundos).map(|a| a.clamp(-14.0, 14.0));
        let giro = Ejes::rumbo(self.rumbo);
        let [_, _, atras] = giro.traer(acelera);
        self.disparo += segundos;

        let (hacia, inclina, chorro) = match self.modo {
            Modo::Suelo => (0.0, -0.035 * -giro.traer(self.velocidad)[2], 0.0),
            Modo::Carga(t) => (-self.talle.agacha * suave(t), -0.42 * suave(t), 0.0),
            // Empuja al salir, y otra vez para no caer a plomo.
            Modo::Aire(t) if !(0.4..0.68).contains(&t) => (0.0, -0.16, 1.0),
            Modo::Aire(_) => (0.0, -0.16, 0.0),
            // El que no tiene manos se ayuda con los propulsores.
            Modo::Trepa(_) if self.talle.hechura.sin_manos() => (0.0, 0.0, 0.55),
            Modo::Trepa(_) => (0.0, 0.03, 0.0),
            Modo::Corona(_, t, _) => (0.0, -0.28 * (PI * t).sin(), 0.0),
        };
        if self.talle.hechura.sin_manos() {
            // Por la pared va con el morro hacia arriba y la panza contra ella.
            let morro = match self.modo {
                Modo::Trepa(_) => MORRO_ARRIBA,
                Modo::Corona(_, t, _) if t < 0.4 => MORRO_ARRIBA,
                _ if self.se_acerca => SE_ACERCA,
                _ => 0.0,
            };
            self.morro += (morro - self.morro) * arrimo(8.0, segundos);
        }
        (self.hunde).avanzar(segundos, [190.0, 19.0], hacia, 0.0);
        self.inclina += (inclina - self.inclina) * arrimo(9.0, segundos);
        self.chorro += (chorro - self.chorro) * arrimo(16.0, segundos);
        let empuje = 0.9 * atras - 0.55 * acelera[1];
        (self.cabeceo).avanzar(segundos, [130.0, 14.0], 0.0, empuje);
        self.cabeceo.0 = self.cabeceo.0.clamp(-0.16, 0.2);
        let lados = giro.traer(acelera)[0];
        self.antena[0].avanzar(segundos, [90.0, 5.0], 0.0, 4.0 * atras);
        self.antena[1].avanzar(segundos, [90.0, 5.0], 0.0, 4.0 * lados);
        for m in &mut self.antena {
            m.0 = m.0.clamp(-1.2, 1.2);
        }

        let alto = CENTRO + self.hunde.0.max(-0.45);
        let base = suma(ahora, [0.0, alto, 0.0]);
        self.mover_pies(segundos, ahora, base);
        // Baja lo que haga falta para que lleguen los pies que pisan.
        let mut baja: f32 = 0.0;
        let mut lado = 0.0;
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let pie = &self.pies[i];
            if !pie.quieto() {
                lado = -s * 0.045;
            } else if matches!(self.modo, Modo::Suelo | Modo::Carga(_)) {
                let cadera = suma(base, giro.llevar([s * self.talle.cadera, 0.0, 0.0]));
                let [dx, _, dz] = resta(pie.punto, cadera);
                // Con las patas cortas, sin llegar a lo que ya se frena: si no, se le iría el pie.
                let pata = self.talle.pierna[0] + self.talle.pierna[1];
                let llega = (0.95 * pata).min(ESTIRADA * pata - 1.3 * SUAVE);
                let tope = (llega * llega - dx * dx - dz * dz).max(0.04).sqrt();
                baja = baja.min(pie.punto[1] + tope - base[1]);
            }
        }
        self.baja += (baja.max(-0.4) - self.baja) * arrimo(20.0, segundos);
        self.lado += (lado - self.lado) * arrimo(9.0, segundos);
        let pelvis = suma(base, giro.llevar([self.lado, self.baja, 0.0]));
        self.poner_huesos(segundos, giro, pelvis);
    }

    fn mover_pies(&mut self, segundos: f32, ahora: V3, base: V3) {
        let giro = Ejes::rumbo(self.rumbo);
        let Talle {
            hechura,
            tamano,
            tobillo,
            paso,
            delante,
            prisa,
            ..
        } = *self.talle;
        match self.modo {
            Modo::Suelo | Modo::Carga(_) => {
                let [vx, _, vz] = self.velocidad;
                let rapidez = vx.hypot(vz);
                let dura = (0.36 - 0.06 * rapidez).clamp(prisa, 0.36);
                // Con el pie en el suelo, el cuerpo le pasa por encima: pisa por delante.
                let bajo_el = |s: f32| suma(ahora, giro.llevar([s * paso, tobillo, -delante]));
                let pisa = [bajo_el(1.0), bajo_el(-1.0)];
                let camina = |i: usize, queda: f32| {
                    let adelanto = queda + 0.45 * dura;
                    suma(pisa[i], [vx * adelanto, 0.0, vz * adelanto])
                };
                if self.pies.iter().all(Apoyo::quieto) {
                    let lejos = |p: &Apoyo, i: usize| {
                        let [dx, dy, dz] = resta(p.punto, pisa[i]);
                        // El que se ha quedado atrás, antes que el que va por delante.
                        let atras = -(dx * vx + dz * vz) / rapidez.max(1e-3);
                        let cuenta = if rapidez > 0.4 { atras } else { dx.hypot(dz) };
                        cuenta + dy.abs() + 0.2 * recortar(p.rumbo - self.rumbo).abs()
                    };
                    let falta = [0, 1].map(|i| lejos(&self.pies[i], i));
                    let i = (falta[1] > falta[0]) as usize;
                    let aguanta = if rapidez > 0.4 {
                        0.3 * dura * rapidez
                    } else {
                        0.17
                    };
                    if falta[i] > aguanta {
                        self.pies[i].levantar(dura);
                    }
                }
                for i in 0..2 {
                    let pie = &mut self.pies[i];
                    if !pie.quieto() {
                        let hasta = camina(i, (1.0 - pie.parte) * dura);
                        pie.rumbo = self.rumbo;
                        let alza = [0.0, 0.1 + 0.03 * rapidez.min(2.5), 0.0];
                        if pie.llevar(segundos, hasta, 0.0, alza) && rapidez > 0.4 {
                            self.ruidos.push(Ruido::Pisa);
                        }
                    }
                }
            }
            Modo::Aire(t) => {
                let sueltos = if hechura.sin_manos() {
                    let x = paso / tamano;
                    match t {
                        ..0.12 => [([x, -0.86, 0.1], -0.6), ([-x, -0.86, 0.2], -0.7)],
                        ..0.7 => [([x, -0.52, -0.25], -0.2), ([-x, -0.62, 0.2], -0.7)],
                        _ => [([x, -0.72, -0.28], 0.1), ([-x, -0.72, -0.04], 0.0)],
                    }
                } else if t < 0.12 {
                    [([0.27, -0.88, 0.04], -0.6), ([-0.29, -0.88, 0.16], -0.7)]
                } else if t < 0.7 {
                    [([0.27, -0.55, -0.3], -0.35), ([-0.29, -0.7, 0.28], -0.75)]
                } else {
                    [([0.31, -0.86, -0.2], 0.1), ([-0.31, -0.84, 0.12], 0.0)]
                };
                for (pie, (hacia, cabeceo)) in self.pies.iter_mut().zip(sueltos) {
                    if pie.parte != 2.0 {
                        // Acaba de despegar: desde donde estaba.
                        pie.suelto = giro.traer(resta(pie.punto, base));
                        pie.parte = 2.0;
                    }
                    let cuanto = arrimo(11.0, segundos);
                    pie.suelto = mezcla(pie.suelto, por(hacia, tamano), cuanto);
                    pie.cabeceo += (cabeceo - pie.cabeceo) * cuanto;
                    pie.punto = suma(base, giro.llevar(pie.suelto));
                    // Al llegar no se mete en el suelo.
                    if t > 0.9 {
                        pie.punto[1] = pie.punto[1].max(ahora[1] + tobillo);
                    }
                    pie.rumbo = self.rumbo;
                }
            }
            Modo::Trepa(pared) => self.agarrarse(segundos, &pared, base),
            Modo::Corona(pared, t, [x, z]) => {
                for (i, cuando) in [0.12, 0.5].into_iter().enumerate() {
                    let s = 1.0 - 2.0 * i as f32;
                    let pie = &mut self.pies[i];
                    if t > cuando && pie.cabeceo > 1.0 && pie.quieto() {
                        pie.levantar(0.32);
                    }
                    if !pie.quieto() {
                        let hasta = suma(
                            [x, pared.alto + tobillo, z],
                            giro.llevar([s * paso, 0.0, -delante]),
                        );
                        let [nx, nz] = pared.normal;
                        if pie.llevar(segundos, hasta, 0.0, [0.16 * nx, 0.34, 0.16 * nz]) {
                            self.ruidos.push(Ruido::Pisa);
                        }
                    }
                }
            }
        }
    }

    /// Trepa: una mano y el pie contrario cada vez.
    fn agarrarse(&mut self, segundos: f32, pared: &Pared, base: V3) {
        let [nx, nz] = pared.normal;
        // A lo largo de la pared, hacia su derecha.
        let lado = [nz, 0.0, -nx];
        let sube = self.velocidad[1].max(0.0);
        let dura = (0.36 - 0.05 * sube).clamp(self.talle.prisa, 0.32);
        let en = |s: f32, fuera: f32, y: f32| {
            let [x, z] = pared.punto;
            suma([x + nx * fuera, y, z + nz * fuera], por(lado, s))
        };
        let mano = |s: f32, mas: f32| {
            let y = base[1] + (0.74 + mas) * TAMANO;
            if y < pared.alto {
                en(s * 0.47 * TAMANO, 0.05, y)
            } else {
                // Por encima del borde.
                en(s * 0.47 * TAMANO, -0.09, pared.alto + 0.05)
            }
        };
        let pie = |s: f32, mas: f32| {
            if self.talle.hechura.sin_manos() {
                // Debajo de él, que va tumbado contra la pared; en lo alto, hasta el borde.
                let y = (base[1] + mas * TAMANO).min(pared.alto - 0.08);
                return en(s * self.talle.paso, self.talle.tobillo, y);
            }
            let y = base[1] + (mas - 0.56) * TAMANO;
            en(s * 0.33 * TAMANO, 0.115 * TAMANO, y)
        };
        let signo = |i: usize| 1.0 - 2.0 * i as f32;
        let quietos = (0..2).all(|i| self.manos[i].quieto() && self.pies[i].quieto());
        if quietos {
            // La pareja que más se ha quedado abajo.
            let falta = [0, 1].map(|i| {
                let [a, b] = [
                    mano(signo(i), 0.0)[1] - self.manos[i].punto[1],
                    pie(signo(1 - i), 0.0)[1] - self.pies[1 - i].punto[1],
                ];
                a.max(b)
            });
            let i = (falta[1] > falta[0]) as usize;
            if falta[i] > 0.12 {
                self.manos[i].levantar(dura);
                self.pies[1 - i].levantar(dura);
            }
        }
        let mut agarra = false;
        for i in 0..2 {
            let adelanto = |a: &Apoyo| sube * ((1.0 - a.parte) * dura + 0.5 * dura) / TAMANO;
            let alza = |n: f32| [nx * n, 0.02, nz * n];
            let a = &mut self.manos[i];
            if !a.quieto() {
                let hasta = mano(signo(i), adelanto(a));
                agarra |= a.llevar(segundos, hasta, FRAC_PI_2, alza(0.15));
            }
            let a = &mut self.pies[i];
            if !a.quieto() {
                let hasta = pie(signo(i), adelanto(a));
                a.rumbo = self.rumbo;
                let abre = match self.talle.hechura.sin_manos() {
                    // Hacia fuera: si pasara junto a la cadera, la pata no se podría doblar tanto.
                    true => por(lado, signo(i) * 0.24),
                    false => alza(0.13),
                };
                a.llevar(segundos, hasta, FRAC_PI_2, abre);
            }
        }
        if agarra {
            self.ruidos.push(Ruido::Agarra);
        }
    }

    /// Empieza a hacer otra cosa.
    pub fn cambiar(&mut self, modo: Modo) {
        match (&self.modo, &modo) {
            (Modo::Aire(_), Modo::Suelo) => {
                // Cae: los pies se quedan donde pisan, y el cuerpo sigue bajando.
                if let Some([_, y, _]) = self.antes {
                    for pie in &mut self.pies {
                        pie.punto[1] = y + self.talle.tobillo;
                        (pie.parte, pie.cabeceo) = (1.0, 0.0);
                    }
                }
                self.hunde.1 -= 3.6;
                self.ruidos.push(Ruido::Cae);
            }
            (Modo::Suelo, Modo::Trepa(_)) => {
                // El que iba de camino sale hacia la pared desde donde está.
                for pie in self.pies.iter_mut().filter(|p| !p.quieto()) {
                    pie.levantar(1.5 * self.talle.prisa);
                }
            }
            (Modo::Trepa(_), Modo::Corona(..)) => {
                // El que iba de camino se queda ahí hasta que le toque subir a la azotea.
                for pie in self.pies.iter_mut().filter(|p| !p.quieto()) {
                    (pie.parte, pie.cabeceo) = (1.0, pie.cabeceo.max(1.01));
                }
            }
            (Modo::Carga(_), Modo::Aire(_)) => self.ruidos.push(Ruido::Despega),
            (Modo::Corona(..), Modo::Suelo) => {
                for pie in &mut self.pies {
                    pie.cabeceo = 0.0;
                }
            }
            _ => {}
        }
        self.modo = modo;
    }

    fn poner_huesos(&mut self, segundos: f32, giro: Ejes, pelvis: V3) {
        let talle = self.talle;
        let en = |(ejes, sitio): &Hueso, p: V3| suma(*sitio, ejes.llevar(por(p, talle.tamano)));
        let cuerpo = giro
            .con(Ejes::ladeo(self.lado * 0.9))
            .con(Ejes::alza(0.55 * self.inclina + self.morro));
        self.huesos[PELVIS] = (cuerpo, pelvis);
        let tope = 9.0 * segundos;
        // Las piernas.
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let cadera = suma(pelvis, cuerpo.llevar([s * talle.cadera, 0.0, 0.0]));
            let pie = self.pies[i];
            let [x, y, z] = talle.dobla;
            let hacia = cuerpo.llevar([s * x, y, z]);
            let pierna = resta(pie.punto, cadera);
            let hacia = self.dobleces[i].seguir(giro.traer(pierna), giro.traer(hacia), tope);
            let hacia = giro.llevar(hacia);
            let ([muslo, tibia], tobillo) =
                doblar(cadera, pie.punto, talle.pierna, hacia, talle.reves);
            let abre = faldon(cuerpo.traer(resta(tibia.1, cadera)));
            self.huesos[FALDON + i] = (cuerpo.con(Ejes::alza(abre)), cadera);
            self.huesos[MUSLO + i] = muslo;
            self.huesos[TIBIA + i] = tibia;
            let suela = Ejes::rumbo(pie.rumbo).con(Ejes::alza(pie.cabeceo));
            self.huesos[PIE + i] = (suela, tobillo);
        }
        // El torso, que gira como una torreta.
        let mut echado = 0.45 * self.inclina + self.cabeceo.0;
        if talle.hechura == Hechura::Ligero {
            // Sin cuello: para mirar arriba o abajo ladea el cuerpo entero, un poco.
            let mira = self.alza * (1.0 - self.morro / MORRO_ARRIBA).max(0.0);
            echado += (0.35 * mira).clamp(-0.3, 0.35) - 0.05;
        }
        let torso = cuerpo
            .con(Ejes::rumbo(recortar(self.torso - self.rumbo)))
            .con(Ejes::alza(echado));
        let hueso = (torso, en(&self.huesos[PELVIS], [0.0, talle.torso, 0.0]));
        self.huesos[TORSO] = hueso;
        // El cañón apunta de verdad adonde tiene que apuntar, se incline lo que se incline el cuerpo.
        let sitio = self.sitio_del_arma(segundos);
        // Colgada, la boca va hacia fuera: así no le da en las piernas.
        let abre = match talle.hechura {
            Hechura::Pesado => -0.32 * (1.0 - self.en_ristre),
            _ => 0.0,
        };
        let canon = Ejes::rumbo(self.torso)
            .con(Ejes::ladeo(abre))
            .con(Ejes::alza(self.alza + 0.4 * self.cabeceo.0));
        let eje = en(&hueso, sitio);
        self.huesos[CANON] = (canon, eje);
        let retrocede = if talle.hechura == Hechura::Pesado {
            0.12
        } else {
            0.26
        };
        let culata = if self.disparo < 0.035 {
            retrocede * self.disparo / 0.035
        } else {
            retrocede * (-self.disparo / 0.2).exp()
        };
        let atras = en(&(canon, eje), [0.0, 0.0, culata]);
        self.huesos[TUBO] = (canon, atras);
        self.boca = en(&(canon, eje), [0.0, 0.0, talle.boca]);
        self.boca_de_rafaga = talle.rafaga.map_or(self.boca, |p| en(&hueso, p));
        let cimbreo = torso
            .con(Ejes::alza(0.35 * self.antena[0].0))
            .con(Ejes::ladeo(0.35 * self.antena[1].0));
        // La del mecha es la cabeza, que mira adonde apunta.
        let antena = match talle.hechura {
            Hechura::Pesado => torso.con(Ejes::alza(
                (0.6 * self.alza).clamp(-0.3, 0.45) * self.en_ristre,
            )),
            _ => cimbreo,
        };
        self.huesos[ANTENA] = (antena, en(&hueso, talle.antena));
        match talle.hechura {
            Hechura::Pesado => {}
            Hechura::Ligero => return self.canones_a_los_lados(culata),
            Hechura::Bipedo | Hechura::Acorazado => return self.sin_brazos(),
        }
        // Los brazos: agarrados o sueltos.
        let sueltas = match self.modo {
            Modo::Trepa(_) => false,
            Modo::Corona(_, t, _) => t > 0.55,
            _ => true,
        };
        let llano = Ejes::rumbo(self.torso);
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let espejo = |[x, y, z]: V3| [s * x, y, z];
            if sueltas {
                let hacia = match self.modo {
                    Modo::Carga(_) => [s * 0.68, 0.0, 0.32],
                    Modo::Aire(t) if t < 0.45 => [s * 0.62, 0.3, -0.42],
                    Modo::Aire(_) => [s * 0.9, 0.42, -0.05],
                    // Al andar, con el pie contrario.
                    _ => {
                        let pie = giro.traer(resta(self.pies[1 - i].punto, pelvis))[2];
                        mano_en_reposo(s, -pie / TAMANO)
                    }
                };
                let mano = &mut self.manos[i];
                mano.suelto = mezcla(mano.suelto, hacia, arrimo(13.0, segundos));
                mano.punto = suma(pelvis, llano.llevar(por(mano.suelto, TAMANO)));
                if i == 1 {
                    // La izquierda no suelta el arma, si no la lleva a la espalda.
                    let agarre = en(&(canon, eje), pesado::AGARRE);
                    mano.punto = mezcla(agarre, mano.punto, self.a_la_espalda);
                }
                (mano.parte, mano.cabeceo) = (1.0, 0.0);
            } else {
                let mano = &mut self.manos[i];
                mano.suelto = por(llano.traer(resta(mano.punto, pelvis)), 1.0 / TAMANO);
            }
            let hombro = en(&hueso, espejo(pesado::EN_EL_HOMBRO));
            let hacia = torso.llevar([s * 0.55, -0.25, 0.8]);
            // Al alzarla no la pasa pegada al hombro, que el codo daría un latigazo: por delante.
            let brazo = resta(self.manos[i].punto, hombro);
            // La del arma no se aparta, o no llegaría a la empuñadura.
            let suelta = if i == 1 { self.a_la_espalda } else { 1.0 };
            let aparta = 0.5 * suelta * (-escalar(brazo, brazo) / 0.09).exp();
            let brazo = suma(brazo, torso.llevar([0.4 * s * aparta, 0.0, -aparta]));
            let hacia = self.dobleces[2 + i].seguir(giro.traer(brazo), giro.traer(hacia), tope);
            let hacia = giro.llevar(hacia);
            let ([brazo, ante], _) =
                doblar(hombro, suma(hombro, brazo), pesado::BRAZOS, hacia, true);
            let sube = escalar(torso.llevar([0.0, 1.0, 0.0]), brazo.0.0[1])
                .clamp(-1.0, 1.0)
                .acos();
            let abre = s * (0.06 + 0.21 * sube);
            self.huesos[HOMBRERA + i] = (torso.con(Ejes::ladeo(abre)), hombro);
            self.huesos[BRAZO + i] = brazo;
            self.huesos[ANTEBRAZO + i] = ante;
        }
    }

    /// El eje del cañón, desde donde empieza el torso. El de quien lleva el arma en la mano cambia: cuelga, apunta o va a la
    /// espalda.
    fn sitio_del_arma(&mut self, segundos: f32) -> V3 {
        if self.talle.hechura != Hechura::Pesado {
            return self.talle.eje_del_canon;
        }
        let trepa = match self.modo {
            Modo::Trepa(_) => true,
            Modo::Corona(_, t, _) => t < 0.55,
            _ => self.se_acerca,
        };
        let apunta = self.apunta.is_some() || trepa;
        let pasa = arrimo(9.0, segundos);
        self.en_ristre += (apunta as u8 as f32 - self.en_ristre) * pasa;
        self.a_la_espalda += (trepa as u8 as f32 - self.a_la_espalda) * pasa;
        let delante = mezcla(pesado::COLGADA, pesado::EN_RISTRE, self.en_ristre);
        mezcla(delante, pesado::A_LA_ESPALDA, self.a_la_espalda)
    }

    /// Los tanques no tienen: todo va con el torso.
    fn sin_brazos(&mut self) {
        let hueso = self.huesos[TORSO];
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            for brazo in [HOMBRERA, BRAZO, ANTEBRAZO] {
                self.huesos[brazo + i] = hueso;
            }
            if !matches!(self.modo, Modo::Trepa(_)) {
                let punto = suma(hueso.1, hueso.0.llevar([0.45 * s, 0.1, 0.0]));
                (self.manos[i].punto, self.manos[i].parte) = (punto, 1.0);
            }
        }
    }

    /// El ligero lleva uno a cada lado, que suben y bajan a la vez y disparan por turnos: solo retrocede el que acaba de hacerlo.
    fn canones_a_los_lados(&mut self, culata: f32) {
        let torso = self.huesos[TORSO];
        let (canon, eje) = self.huesos[CANON];
        let tamano = self.talle.tamano;
        for (i, s) in [1.0, -1.0].into_iter().enumerate() {
            let atras = if i == self.por_cual { 0.0 } else { culata };
            let sitio = |z: f32| llevar(&(canon, eje), [s * ligero::AL_LADO, 0.0, z], tamano);
            self.huesos[HOMBRERA + i] = torso;
            self.huesos[BRAZO + i] = (canon, sitio(0.0));
            self.huesos[ANTEBRAZO + i] = (canon, sitio(atras));
            if i == self.por_cual {
                self.boca = sitio(self.talle.boca);
                self.boca_de_rafaga = self.boca;
            }
            // Por si trepa: de ahí saldrían las manos que no tiene.
            if !matches!(self.modo, Modo::Trepa(_)) {
                (self.manos[i].punto, self.manos[i].parte) = (sitio(0.0), 1.0);
            }
        }
    }
}

/// Dónde cuelga una mano desde la cadera, según lo adelantado que vaya el pie contrario.
fn mano_en_reposo(s: f32, delante: f32) -> V3 {
    let d = delante.clamp(-0.5, 0.5);
    [s * 0.5, -0.1 + 0.12 * d.abs(), -0.1 - 0.5 * d]
}

/// Un punto de una pieza, donde está.
pub fn llevar((ejes, sitio): &Hueso, punto: V3, tamano: f32) -> V3 {
    suma(*sitio, ejes.llevar(por(punto, tamano)))
}

/// Un hueso de un mecha que está en un trozo del casco, donde está de verdad.
pub fn en(marco: &Marco, (Ejes(ejes), sitio): &Hueso) -> Hueso {
    (Ejes(ejes.map(|eje| marco.hacia(eje))), marco.en(*sitio))
}

/// Un hueso de algo que está en un sitio, girado, donde está de verdad.
pub fn girado((Ejes(ejes), sitio): &Hueso, giro: Giro, desde: V3) -> Hueso {
    (
        Ejes(ejes.map(|eje| giro.girar(eje))),
        suma(desde, giro.girar(*sitio)),
    )
}

/// Lo mismo que hace `llevar`, como lo quiere la tarjeta gráfica.
pub fn matriz((Ejes([x, y, z]), sitio): &Hueso, tamano: f32) -> [f32; 16] {
    let mut m = [0.0; 16];
    for (i, (eje, w)) in [(x, 0.0), (y, 0.0), (z, 0.0), (sitio, 1.0)]
        .into_iter()
        .enumerate()
    {
        let t = if i < 3 { tamano } else { 1.0 };
        m[4 * i..4 * i + 3].copy_from_slice(&por(*eje, t));
        m[4 * i + 3] = w;
    }
    m
}

/// Las placas que pierde, cuatro o seis, cada una donde está con el mecha de pie: lo que se ve lo llevan los huesos.
pub fn forma(hechura: Hechura) -> Forma {
    let placa = |centro: V3, normal: V3| {
        let u = unitario(vectorial(normal, [0.3, 0.2, 1.0]));
        let v = vectorial(normal, u);
        let esquina = |a: f32, b: f32| suma(centro, suma(por(u, 0.1 * a), por(v, 0.1 * b)));
        let borde = vec![
            esquina(-1.0, -1.0),
            esquina(1.0, -1.0),
            esquina(1.0, 1.0),
            esquina(-1.0, 1.0),
        ];
        (vec![borde], normal)
    };
    Forma::de_placas(match hechura {
        Hechura::Ligero => vec![
            placa([0.0, 0.2, -0.55], [0.0, 0.2, -0.98]),
            placa([0.45, 0.3, 0.1], [0.98, 0.2, 0.0]),
            placa([-0.45, 0.3, 0.1], [-0.98, 0.2, 0.0]),
            placa([0.0, 0.35, 0.5], [0.0, 0.3, 0.95]),
        ],
        Hechura::Bipedo => vec![
            placa([0.0, 0.25, -0.3], [0.0, 0.2, -0.98]),
            placa([0.42, 0.3, 0.1], [0.98, 0.2, 0.0]),
            placa([-0.42, 0.3, 0.1], [-0.98, 0.2, 0.0]),
            placa([0.0, -0.4, 0.15], [0.0, -0.6, 0.8]),
        ],
        Hechura::Acorazado => vec![
            placa([0.0, 0.3, -0.45], [0.0, 0.2, -0.98]),
            placa([0.68, 0.35, 0.15], [0.98, 0.2, 0.0]),
            placa([-0.68, 0.35, 0.15], [-0.98, 0.2, 0.0]),
            placa([0.0, 0.5, 0.65], [0.0, 0.4, 0.9]),
            placa([0.46, -0.4, 0.0], [0.5, -0.8, 0.0]),
            placa([-0.46, -0.4, 0.0], [-0.5, -0.8, 0.0]),
        ],
        Hechura::Pesado => vec![
            placa([0.0, 0.35, -0.35], [0.0, 0.2, -0.98]),
            placa([0.5, 0.3, 0.0], [0.98, 0.2, 0.0]),
            placa([0.0, 0.45, 0.42], [0.0, 0.2, 0.98]),
            placa([-0.5, 0.3, 0.0], [-0.98, 0.2, 0.0]),
            placa([0.0, -0.4, 0.0], [0.0, -1.0, 0.0]),
            placa([0.0, 0.65, 0.0], [0.0, 1.0, 0.0]),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_piezas_de_los_tanques_bipedos_encajan_en_sus_huesos() {
        for (talle, todas, placas) in [
            (&BIPEDO, bipedo::piezas(), 4),
            (&ACORAZADO, acorazado::piezas(), 6),
        ] {
            let cual = talle.hechura;
            let (mut total, mut de_lejos) = (0, 0);
            let (mut vistas, mut suelo, mut punta) = ([false; 6], 0f32, 0f32);
            let huesos = talle.en_reposo();
            for pieza in todas {
                let hay = pieza.triangulos.len();
                total += hay;
                de_lejos += if pieza.fina { 0 } else { hay };
                assert!(pieza.hueso < HUESOS && pieza.placa < placas);
                vistas[pieza.placa] = true;
                let (ejes, sitio) = &huesos[pieza.hueso];
                for p in pieza.triangulos.iter().flat_map(|t| t.0) {
                    assert!(p.iter().all(|n| n.is_finite()));
                    let [_, y, _] = suma(*sitio, ejes.llevar(por(p, talle.tamano)));
                    suelo = suelo.min(y);
                    if pieza.hueso == TUBO {
                        punta = punta.min(p[2]);
                    }
                }
            }
            assert!(total < 17_000 && de_lejos < 11_000, "{total} {de_lejos}");
            assert!(vistas[..placas].iter().all(|v| *v), "{cual:?}");
            // Pisa el suelo, y el disparo sale por la punta.
            assert!((suelo + CENTRO).abs() < 0.02, "{cual:?} {suelo}");
            assert!((punta - talle.boca).abs() < 0.03, "{cual:?} {punta}");
            // De pie, las patas llegan justo: los largos son los de las piezas.
            for i in 0..2 {
                let [muslo, tibia, pie] = [MUSLO, TIBIA, PIE].map(|h| huesos[h + i].1);
                let mide = [largo(resta(tibia, muslo)), largo(resta(pie, tibia))];
                for (mide, dice) in mide.into_iter().zip(talle.pierna) {
                    assert!((mide - dice).abs() < 2e-3, "{cual:?} {mide} {dice}");
                }
            }
        }
    }

    #[test]
    fn el_ligero_dispara_por_turnos_por_la_punta_de_sus_dos_canones() {
        let mut mecha = Mecha::new(&LIGERO, 0.0);
        let mut bocas = Vec::new();
        for blanco in [[0.5, 0.8, -8.0], [3.0, 6.0, -4.0], [-5.0, -2.0, 4.0]] {
            for _ in 0..180 {
                mecha.apuntar(Some(blanco), TROZO);
                mecha.animar(TROZO, [0.0; 2], 0.0);
            }
            for _ in 0..2 {
                // Recién disparado uno, el otro está quieto en su sitio: por ahí sale el siguiente.
                mecha.retroceder();
                for _ in 0..4 {
                    mecha.animar(TROZO, [0.0; 2], 0.0);
                }
                let punta = [0.0, 0.0, ligero::BOCA];
                let puntas = [0, 1]
                    .map(|i| llevar(&mecha.huesos[ANTEBRAZO + i], punta, ligero::TAMANO))
                    .map(|p| largo(resta(p, mecha.boca())));
                let cual = (puntas[1] < puntas[0]) as usize;
                assert!(puntas[cual] < 0.001, "{blanco:?}: {puntas:?}");
                let atras = [0, 1].map(|i| {
                    largo(resta(
                        mecha.huesos[BRAZO + i].1,
                        mecha.huesos[ANTEBRAZO + i].1,
                    ))
                });
                assert!(atras[cual] < 1e-4 && atras[1 - cual] > 0.05, "{atras:?}");
                bocas.push(cual);
            }
        }
        assert!(bocas.windows(2).all(|par| par[0] != par[1]), "{bocas:?}");
    }

    #[test]
    fn el_mecha_no_suelta_su_arma_y_dispara_por_la_punta() {
        let mut mecha = Mecha::new(&PESADO, 0.0);
        let punta = |mecha: &Mecha| {
            let hueso = &mecha.huesos[TUBO];
            (pesado::piezas().iter())
                .filter(|p| p.hueso == TUBO)
                .flat_map(|p| p.triangulos.iter().flat_map(|t| t.0))
                .min_by(|a, b| a[2].total_cmp(&b[2]))
                .map(|p| llevar(hueso, [0.0, 0.0, p[2]], pesado::TAMANO))
                .unwrap()
        };
        let puno = |mecha: &Mecha, i: usize| {
            llevar(
                &mecha.huesos[ANTEBRAZO + i],
                [0.0, -pesado::BRAZOS[1], 0.0],
                1.0,
            )
        };
        // Quieto, apuntando al frente, arriba, abajo y a los lados, y otra vez quieto.
        let blancos = [
            None,
            Some([0.5, 0.8, -8.0]),
            Some([3.0, 9.0, -4.0]),
            Some([-5.0, -2.0, -4.0]),
            Some([6.0, 1.0, 5.0]),
            None,
        ];
        for blanco in blancos {
            for _ in 0..180 {
                mecha.apuntar(blanco, TROZO);
                mecha.animar(TROZO, [0.0; 2], 0.0);
            }
            let agarre = llevar(&mecha.huesos[CANON], pesado::AGARRE, pesado::TAMANO);
            let lejos = largo(resta(puno(&mecha, 1), agarre));
            assert!(lejos < 0.05, "{blanco:?}: la mano, a {lejos}");
            let lejos = largo(resta(punta(&mecha), mecha.boca()));
            assert!(lejos < 0.02, "{blanco:?}: la boca, a {lejos}");
            // Nada por debajo del suelo, tampoco el arma colgando.
            for pieza in pesado::piezas() {
                for p in pieza.triangulos.iter().flat_map(|t| t.0) {
                    let [_, y, _] = llevar(&mecha.huesos[pieza.hueso], p, pesado::TAMANO);
                    assert!(y > -0.03, "{blanco:?}: {} a {y}", pieza.hueso);
                }
            }
        }
        // Al trepar se la echa a la espalda y se agarra con las dos manos.
        mecha.cambiar(Modo::Trepa(Pared {
            punto: [0.0, -A_LA_PARED],
            normal: [0.0, 1.0],
            alto: 9.0,
        }));
        for i in 0..120 {
            mecha.levantar_canon(TROZO);
            mecha.animar(TROZO, [0.0; 2], TROZO * i as f32);
        }
        let pelvis = mecha.huesos[PELVIS].1;
        for i in 0..2 {
            let mano = puno(&mecha, i);
            assert!(mano[2] < -0.3 && mano[1] > pelvis[1], "{mano:?}");
        }
        assert!(mecha.huesos[CANON].1[2] > 0.15);
    }
}
