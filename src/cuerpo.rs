//! Lo que tienen en común el jugador y los enemigos: flotar, saltar, caer y estorbarse.

use crate::mates::*;
use crate::solido::{Solido, Triangulo};
use crate::tanque::{self, Tanque};
use crate::torre::{ALTO, ALTURA, CABEZA, CANON, GRUESO, Torre};

/// Altura del salto, en huecos, y segundos que dura.
const ALTURA_SALTO: f32 = 0.6;
const TIEMPO_SALTO: f32 = 0.55;
const GRAVEDAD: f32 = 8.0 * ALTURA_SALTO / (TIEMPO_SALTO * TIEMPO_SALTO);
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.05;
/// Lo que sube o baja como mucho en cada paso sin saltar ni caer: así se sigue una cuesta.
pub const ESCALON: f32 = 0.04;
/// Lo que queda por encima de otro cuerpo el que se le apoya encima.
const ENCIMA: f32 = 0.62;
/// Lo más cerca que están los centros de dos cuerpos.
pub const HOLGURA: f32 = 0.64;
/// Los que flotan: lo que se separa su punta del suelo, lo que sube y baja, y los radianes por
/// segundo de ese vaivén y de sus vueltas.
const FLOTA: f32 = 0.12;
const VAIVEN: f32 = 0.05;
const MECERSE: f32 = 2.4;
const VUELTAS: f32 = 1.1;

/// Sitio y altura de los pies de los otros cuerpos.
pub type Obstaculos = [([f32; 2], f32)];

pub struct Cuerpo {
    pub solido: Solido,
    /// Posición sobre el tablero y altura del punto en el que se apoya.
    pub sitio: [f32; 2],
    pub pies: f32,
    subida: f32,
    en_el_aire: bool,
    /// Si flota: por dónde va su vaivén.
    flota: Option<f32>,
    /// Si es una torre, de las que vigilan desde fuera del tablero.
    pub torre: Option<Torre>,
    /// Si es un tanque, que va sobre orugas.
    pub tanque: Option<Tanque>,
    /// Si es la nave o un caza: los pies son entonces su centro.
    nave: bool,
}

impl Cuerpo {
    pub fn new(solido: Solido, sitio: [f32; 2]) -> Self {
        Self {
            solido,
            sitio,
            pies: 0.0,
            subida: 0.0,
            en_el_aire: false,
            flota: None,
            torre: None,
            tanque: None,
            nave: false,
        }
    }

    /// La nave o un caza, con el centro en un sitio.
    pub fn nave(solido: Solido, centro: V3) -> Self {
        let mut cuerpo = Self {
            nave: true,
            ..Self::new(solido, [0.0; 2])
        };
        cuerpo.poner(centro);
        cuerpo
    }

    /// Lleva el centro de la nave a un sitio.
    pub fn poner(&mut self, [x, y, z]: V3) {
        (self.sitio, self.pies) = ([x, z], y);
    }

    /// Un tanque, mirando hacia donde sea.
    pub fn tanque(modelo: tanque::Modelo, solido: Solido, sitio: [f32; 2]) -> Self {
        let tanque = Tanque::new(modelo, sitio[0] * 1.7 + sitio[1] * 2.3);
        let mut cuerpo = Self::new(solido, sitio);
        cuerpo.solido.orientar(tanque.giro());
        cuerpo.tanque = Some(tanque);
        cuerpo
    }

    /// Una torre que flota de pie.
    pub fn vigilante(mut solido: Solido, torre: Torre, sitio: [f32; 2]) -> Self {
        // De lado: mira a lo ancho del tablero.
        solido.girar([0.0, 1.0, 0.0], std::f32::consts::FRAC_PI_2);
        Self {
            pies: ALTURA - FLOTA,
            flota: Some(sitio[0] * 1.7 + sitio[1] * 2.3),
            torre: Some(torre),
            ..Self::new(solido, sitio)
        }
    }

    /// Lo que estorba a los demás: las torres, fuera del tablero, nada.
    pub fn estorbos(&self) -> Option<([f32; 2], f32)> {
        self.torre.is_none().then_some((self.sitio, self.pies))
    }

    /// Los centros de sus partes: uno, o varios a lo alto si es una torre.
    pub fn centros(&self) -> Vec<V3> {
        let centro = self.centro();
        if self.torre.is_none() {
            return vec![centro];
        }
        [-0.4, -0.2, 0.0, 0.2, 0.4]
            .map(|parte| suma(centro, [0.0, ALTO * parte, 0.0]))
            .to_vec()
    }

    /// Lo más alto que tiene: el centro, o el de la cabeza si es una torre.
    pub fn cabeza(&self) -> V3 {
        let alto = ALTO / 2.0 + CABEZA[1];
        let sube = self.torre.as_ref().map_or(0.0, |_| alto);
        suma(self.centro(), [0.0, sube, 0.0])
    }

    /// De dónde salen sus disparos.
    pub fn boca(&self) -> V3 {
        if let Some(tanque) = &self.tanque {
            return suma(self.centro(), tanque.boca());
        }
        let canon = self.torre.as_ref().map_or([0.0; 3], |t| t.canon);
        suma(self.cabeza(), por(canon, CANON))
    }

    /// Lo más cercano a un punto de su línea central, o su centro si no es una torre.
    pub fn mas_cerca(&self, punto: V3) -> V3 {
        let [x, y, z] = self.centro();
        if self.torre.is_none() {
            return [x, y, z];
        }
        [x, punto[1].clamp(y - ALTO / 2.0, y + ALTO / 2.0), z]
    }

    /// Si algo que está en un punto lo toca. `radio` es el de los que no son torres.
    pub fn toca(&self, punto: V3, radio: f32, margen: f32) -> bool {
        if let Some(tanque) = &self.tanque {
            return tanque.toca(resta(punto, self.centro()), margen);
        }
        let Some(torre) = &self.torre else {
            return largo(resta(punto, self.centro())) < radio + margen;
        };
        let dentro = |centro: V3, medios: V3| {
            let d = resta(punto, centro);
            (0..3).all(|i| d[i].abs() < medios[i] + margen)
        };
        dentro(self.centro(), torre.medios()) || self.toca_canon(punto, margen)
    }

    /// Si algo que está en un punto toca el cañón de una torre, o la cabeza en la que gira.
    pub fn toca_canon(&self, punto: V3, margen: f32) -> bool {
        let Some(torre) = &self.torre else {
            return false;
        };
        let d = resta(punto, self.cabeza());
        let a_lo_largo = escalar(d, torre.canon).clamp(0.0, CANON);
        largo(resta(d, por(torre.canon, a_lo_largo))) < GRUESO + margen
            || (0..3).all(|i| d[i].abs() < CABEZA[i] + margen)
    }

    /// Pierde la cara que recibe un impacto: viene de una dirección y le ha dado en un punto.
    /// Devuelve dónde está, respecto al centro, y hacia dónde miraba.
    pub fn perder(&mut self, desde: V3, punto: V3) -> Option<(V3, V3)> {
        if self.torre.is_some() {
            self.solido.perder_cerca(resta(punto, self.centro()))
        } else {
            self.solido.perder(desde)
        }
    }

    /// Los triángulos de sus caras, cada uno en su sitio.
    pub fn triangulos(&self) -> impl Iterator<Item = Triangulo> {
        let centro = self.centro();
        self.solido.triangulos().map(move |mut t| {
            if let Some(tanque) = &self.tanque
                && t.cara == tanque::TORRETA
            {
                t.esquinas = t.esquinas.map(|v| tanque.con_la_torreta(v));
            }
            t.esquinas = t.esquinas.map(|v| suma(v, centro));
            t
        })
    }

    /// Se mece y da vueltas despacio, si es de los que flotan.
    pub fn flotar(&mut self, segundos: f32) {
        if let Some(fase) = &mut self.flota {
            *fase = (*fase + MECERSE * segundos) % std::f32::consts::TAU;
            if self.torre.is_none() {
                self.solido.girar([0.0, 1.0, 0.0], VUELTAS * segundos);
            }
        }
    }

    /// Altura del centro sobre los pies.
    pub fn altura(&self) -> f32 {
        if self.nave {
            return 0.0;
        }
        if self.tanque.is_some() {
            return tanque::CENTRO;
        }
        let flota = (self.flota).map_or(0.0, |fase| FLOTA + VAIVEN * fase.sin());
        self.solido.altura() + flota
    }

    pub fn centro(&self) -> V3 {
        let [x, z] = self.sitio;
        [x, self.pies + self.altura(), z]
    }

    /// Salta si está en el suelo.
    pub fn saltar(&mut self) -> bool {
        let puede = !self.en_el_aire;
        if puede {
            self.en_el_aire = true;
            self.subida = GRAVEDAD * TIEMPO_SALTO / 2.0;
        }
        puede
    }

    /// La altura de lo que tiene debajo: el suelo, u otro cuerpo si le ha caído encima.
    pub fn debajo(&self, suelo: f32, otros: &Obstaculos) -> f32 {
        let [x, z] = self.sitio;
        (otros.iter())
            .filter(|(sitio, pies)| {
                self.pies > pies + ENCIMA - 0.12
                    && (sitio[0] - x).hypot(sitio[1] - z) < HOLGURA - 0.02
            })
            .map(|(_, pies)| pies + ENCIMA)
            .fold(suelo, f32::max)
    }

    /// Sube o cae hasta lo que tenga debajo.
    pub fn caer(&mut self, segundos: f32, suelo: f32) {
        if !self.en_el_aire && (self.pies..self.pies + 0.2).contains(&suelo) {
            // Quien tiene debajo se levanta.
            self.pies = suelo;
        }
        if !self.en_el_aire && suelo < self.pies {
            // Se ha salido de encima de algo.
            self.en_el_aire = true;
            self.subida = 0.0;
        }
        if self.en_el_aire {
            self.pies += self.subida * segundos - GRAVEDAD * segundos * segundos / 2.0;
            self.subida -= GRAVEDAD * segundos;
            if self.pies <= suelo {
                self.pies = suelo;
                self.subida = 0.0;
                self.en_el_aire = false;
            }
        }
    }

    /// Se mueve ese desplazamiento, o lo que le dejen. `tope` es la altura de lo que hay en un
    /// sitio.
    pub fn mover(
        &mut self,
        paso: [f32; 2],
        segundos: f32,
        tope: impl Fn([f32; 2]) -> f32,
        otros: &Obstaculos,
    ) {
        let antes = self.sitio;
        let largo = paso[0].hypot(paso[1]);
        let veces = (largo / PASO).ceil().max(1.0);
        let lejos = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for _ in 0..veces as usize {
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..2 {
                let mut nuevo = self.sitio;
                nuevo[eje] += paso[eje] / veces;
                // De otro cuerpo siempre se puede uno alejar.
                let choca = otros.iter().any(|(sitio, pies)| {
                    let d = lejos(nuevo, *sitio);
                    (pies - self.pies).abs() < 0.6 && d < HOLGURA && d < lejos(self.sitio, *sitio)
                });
                let altura = tope(nuevo);
                if !choca && altura <= self.pies + ESCALON {
                    self.sitio = nuevo;
                    let sigue = !self.en_el_aire && altura >= self.pies - ESCALON;
                    if altura > self.pies || sigue {
                        self.pies = altura;
                    }
                }
            }
        }
        if let Some(tanque) = &mut self.tanque {
            tanque.girar([0, 1].map(|i| self.sitio[i] - antes[i]), segundos);
            self.solido.orientar(tanque.giro());
        }
    }
}
