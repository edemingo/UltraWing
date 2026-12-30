//! Lo que tienen en común el jugador y los enemigos: saltar, caer y estorbarse.

use crate::gravedad::ARRIBA;
use crate::mates::*;
use crate::mecha::{self, Mecha, Talle};
use crate::solido::{Solido, Triangulo};
use crate::torre::cohetes::Lanzadera;
use crate::torre::{CABEZA, CANON, Torre};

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

/// Otro cuerpo: su sitio, la altura de sus pies, su centro y lo que hay que separarse de él, de centro a
/// centro. Con 0, basta con no tocarlo.
#[derive(Clone, Copy)]
pub struct Estorbo {
    pub sitio: [f32; 2],
    pub pies: f32,
    pub centro: V3,
    pub margen: f32,
}

pub type Obstaculos = [Estorbo];

impl Estorbo {
    /// Hacia dónde hay que irse para separarse de él, más cuanto más cerca, si se está demasiado cerca.
    pub fn echa(&self, desde: V3) -> Option<V3> {
        let hasta = resta(desde, self.centro);
        // Un poco menos: quien está justo a la distancia no tiene que moverse.
        let parte = largo(hasta) / (0.95 * self.margen).max(1e-3);
        (parte < 1.0).then(|| por(unitario(hasta), 1.0 - parte))
    }

    /// Lo que hay que separarse de él en horizontal, para alguien con el centro a una altura.
    pub fn margen_a(&self, alto: f32) -> f32 {
        let sube = alto - self.centro[1];
        (self.margen * self.margen - sube * sube).max(0.0).sqrt()
    }
}

/// Lo que se separan los centros de dos naves así de largas, con unos cuantos cuerpos de la mayor entre las dos.
pub fn margen(cuerpos: f32, una: f32, otra: f32) -> f32 {
    if cuerpos == 0.0 {
        return 0.0;
    }
    cuerpos * una.max(otra) + (una + otra) / 2.0
}

/// Hasta dónde llega quien vuela de un sitio a otro sin acercarse de más a nadie: los rodea. De quien ya tiene
/// demasiado cerca se puede alejar.
pub fn sin_acercarse(desde: V3, hasta: V3, otros: &Obstaculos) -> V3 {
    let tope = |o: &Estorbo| o.margen.min(largo(resta(desde, o.centro)));
    let cerca = |p: V3, o: &Estorbo| largo(resta(p, o.centro)) < tope(o) - 1e-4;
    let mut sitio = hasta;
    for _ in 0..4 {
        for o in otros.iter().filter(|o| o.margen > 0.0) {
            if cerca(sitio, o) {
                sitio = suma(o.centro, por(unitario(resta(sitio, o.centro)), tope(o)));
            }
        }
    }
    if otros.iter().any(|o| cerca(sitio, o)) {
        return desde;
    }
    sitio
}

pub struct Cuerpo {
    pub solido: Solido,
    /// Posición sobre el tablero, o en su trozo del casco, y altura del punto en el que se apoya.
    pub sitio: [f32; 2],
    pub pies: f32,
    /// El trozo del casco en el que está de pie, si no es la cubierta.
    pub marco: Option<Marco>,
    subida: f32,
    en_el_aire: bool,
    /// Si es una torre, de las que vigilan desde fuera del tablero.
    pub torre: Option<Torre>,
    /// Si es un mecha, lo que hace con el cuerpo.
    pub mecha: Option<Mecha>,
    /// Si es la nave o un caza: los pies son entonces su centro.
    nave: bool,
    /// Hacia dónde tiene lo alto uno que vuela.
    alto: V3,
}

impl Cuerpo {
    pub fn new(solido: Solido, sitio: [f32; 2]) -> Self {
        Self {
            solido,
            sitio,
            pies: 0.0,
            marco: None,
            subida: 0.0,
            en_el_aire: false,
            torre: None,
            mecha: None,
            nave: false,
            alto: ARRIBA,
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

    /// Un mecha, mirando hacia donde sea.
    pub fn mecha(solido: Solido, talle: &'static Talle, sitio: [f32; 2]) -> Self {
        let mut mecha = Mecha::new(talle, sitio[0] * 1.7 + sitio[1] * 2.3);
        let mut cuerpo = Self::new(solido, sitio);
        cuerpo.solido.orientar(mecha.giro());
        mecha.animar(0.0, sitio, 0.0);
        cuerpo.mecha = Some(mecha);
        cuerpo
    }

    /// Una torre, de pie en la cubierta o en un sitio del casco.
    pub fn vigilante(
        mut solido: Solido,
        torre: Torre,
        sitio: [f32; 2],
        marco: Option<Marco>,
    ) -> Self {
        // De lado: mira a lo ancho del tablero.
        solido.girar([0.0, 1.0, 0.0], std::f32::consts::FRAC_PI_2);
        Self {
            marco,
            torre: Some(torre),
            ..Self::new(solido, sitio)
        }
    }

    /// Lo que estorba a los demás: las torres, fuera del tablero, nada.
    pub fn estorbo(&self, margen: f32) -> Option<Estorbo> {
        self.torre.is_none().then(|| Estorbo {
            sitio: self.donde(),
            pies: self.suelo()[1],
            centro: self.centro(),
            margen,
        })
    }

    /// Un punto de los suyos, donde está de verdad, y al revés.
    fn llevar(&self, punto: V3) -> V3 {
        self.marco.map_or(punto, |m| m.en(punto))
    }

    fn traer(&self, punto: V3) -> V3 {
        self.marco.map_or(punto, |m| m.desde(punto))
    }

    /// Hacia dónde tiene lo alto.
    pub fn arriba(&self) -> V3 {
        self.marco.map_or(self.alto, |m| m.e[1])
    }

    /// Lo pone como está uno que vuela.
    pub fn volando(&mut self, giro: Giro, arriba: V3) {
        self.solido.orientar(giro);
        self.alto = arriba;
    }

    /// Lo que pisa.
    pub fn suelo(&self) -> V3 {
        let [x, z] = self.sitio;
        self.llevar([x, self.pies, z])
    }

    /// Su sitio visto desde arriba.
    pub fn donde(&self) -> [f32; 2] {
        match self.marco {
            Some(_) => {
                let [x, _, z] = self.centro();
                [x, z]
            }
            None => self.sitio,
        }
    }

    /// Lo más alto que tiene: el centro, o el de la cabeza si es una torre.
    pub fn cabeza(&self) -> V3 {
        let sube = self.torre.as_ref().map_or(0.0, |t| {
            let mide = t.medidas();
            mide.eje - mide.alto / 2.0
        });
        suma(self.centro(), por(self.arriba(), sube))
    }

    /// De dónde salen sus disparos.
    pub fn boca(&self) -> V3 {
        if let Some(mecha) = &self.mecha {
            return self.llevar(mecha.boca());
        }
        if let Some((torre, lanzadera)) = self.lanzadera() {
            return self.desde_el_eje(torre.boca_de_cabeza(lanzadera.turno));
        }
        let canon = self.torre.as_ref().map_or([0.0; 3], Torre::canon);
        self.desde_el_eje(por(canon, CANON))
    }

    /// Las cabezas de una torre de cohetes.
    pub fn lanzadera(&self) -> Option<(&Torre, &Lanzadera)> {
        let torre = self.torre.as_ref()?;
        Some((torre, torre.lanzadera.as_ref()?))
    }

    /// Un punto de una torre que se mide desde el eje de lo que apunta, donde está de verdad.
    pub fn desde_el_eje(&self, punto: V3) -> V3 {
        suma(self.cabeza(), self.marco.map_or(punto, |m| m.hacia(punto)))
    }

    /// La cabeza en pie de una torre de cohetes que hay en un punto.
    pub fn cabeza_en(&self, punto: V3, margen: f32) -> Option<usize> {
        let d = resta(self.traer(punto), self.cabeza_suya());
        self.torre.as_ref()?.cabeza_en(d, margen)
    }

    /// Las de los dos cañones de una torre. La de antes queda entre ellas.
    pub fn bocas(&self) -> Option<[V3; 2]> {
        let torre = (self.torre.as_ref()).filter(|t| t.lanzadera.is_none())?;
        Some((torre.bocas()).map(|b| self.desde_el_eje(b)))
    }

    /// Lo más cercano a un punto de su línea central, o su centro si no es una torre.
    pub fn mas_cerca(&self, punto: V3) -> V3 {
        let Some(torre) = &self.torre else {
            return self.centro();
        };
        let ([x, y, z], alto) = (self.centro_suyo(), self.traer(punto)[1]);
        let medio = torre.medios()[1];
        self.llevar([x, alto.clamp(y - medio, y + medio), z])
    }

    /// Si algo que está en un punto lo toca. `radio` es el de los que no son torres.
    pub fn toca(&self, punto: V3, radio: f32, margen: f32) -> bool {
        if let Some(mecha) = &self.mecha {
            return mecha.toca(resta(self.traer(punto), self.centro_suyo()), margen);
        }
        let Some(torre) = &self.torre else {
            return largo(resta(punto, self.centro())) < radio + margen;
        };
        // La base es redonda.
        let ([radio, medio, _], [x, y, z]) =
            (torre.medios(), resta(self.traer(punto), self.centro_suyo()));
        let cabina = || {
            let d = resta(self.traer(punto), self.cabeza_suya());
            torre.lanzadera.is_some() && torre.toca_cabina(d, margen)
        };
        (x.hypot(z) < radio + margen && y.abs() < medio + margen)
            || self.toca_canon(punto, margen)
            || cabina()
    }

    /// Si algo que está en un punto toca los cañones de una torre, o la cabina en la que giran. En una de cohetes, una de
    /// las cabezas que le quedan.
    pub fn toca_canon(&self, punto: V3, margen: f32) -> bool {
        let Some(torre) = &self.torre else {
            return false;
        };
        if torre.lanzadera.is_some() {
            return self.cabeza_en(punto, margen).is_some();
        }
        let d = resta(self.traer(punto), self.cabeza_suya());
        torre.toca_canones(d, margen) || (0..3).all(|i| d[i].abs() < CABEZA[i] + margen)
    }

    /// Pierde la cara que recibe un impacto: viene de una dirección y le ha dado en un punto.
    /// Devuelve dónde está, respecto al centro, y hacia dónde miraba.
    pub fn perder(&mut self, desde: V3, punto: V3) -> Option<(V3, V3)> {
        let suya = |v: V3| self.marco.map_or(v, |m| m.traer(v));
        let perdida = if self.torre.is_some() {
            let punto = suya(resta(punto, self.centro()));
            self.solido.perder_cerca(punto)
        } else {
            let desde = suya(desde);
            self.solido.perder(desde)
        };
        let fuera = |v: V3| self.marco.map_or(v, |m| m.hacia(v));
        perdida.map(|(sitio, mira)| (fuera(sitio), fuera(mira)))
    }

    /// Los triángulos de sus caras, cada uno en su sitio. Los de un mecha son los de sus piezas.
    pub fn triangulos(&self) -> impl Iterator<Item = Triangulo> {
        let centro = self.centro_suyo();
        self.solido.triangulos().map(move |mut t| {
            t.esquinas = t.esquinas.map(|v| self.llevar(suma(v, centro)));
            t
        })
    }

    /// Altura del centro sobre los pies.
    pub fn altura(&self) -> f32 {
        if self.nave {
            return 0.0;
        }
        if self.mecha.is_some() {
            return mecha::CENTRO;
        }
        self.solido.altura()
    }

    pub fn centro(&self) -> V3 {
        self.llevar(self.centro_suyo())
    }

    /// Lo mismo y su cabeza, con los ejes de su trozo del casco.
    pub fn centro_suyo(&self) -> V3 {
        let [x, z] = self.sitio;
        [x, self.pies + self.altura(), z]
    }

    pub fn cabeza_suya(&self) -> V3 {
        self.traer(self.cabeza())
    }

    /// Un mecha que ha dado un paso mira hacia donde va.
    pub fn girar_al_andar(&mut self, paso: [f32; 2], segundos: f32) {
        if let Some(mecha) = &mut self.mecha {
            mecha.girar(paso, segundos);
            self.solido.orientar(mecha.giro());
        }
    }

    pub fn en_el_aire(&self) -> bool {
        self.en_el_aire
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
            .filter(|o| {
                self.pies > o.pies + ENCIMA - 0.12
                    && (o.sitio[0] - x).hypot(o.sitio[1] - z) < HOLGURA - 0.02
            })
            .map(|o| o.pies + ENCIMA)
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
        let (antes, alto) = (self.sitio, self.centro()[1]);
        let largo = paso[0].hypot(paso[1]);
        let veces = (largo / PASO).ceil().max(1.0);
        let lejos = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for _ in 0..veces as usize {
            // Cada eje por su lado: contra una pared, resbala a lo largo de ella.
            for eje in 0..2 {
                let mut nuevo = self.sitio;
                nuevo[eje] += paso[eje] / veces;
                // De otro cuerpo siempre se puede uno alejar.
                let choca = otros.iter().any(|o| {
                    let d = lejos(nuevo, o.sitio);
                    let toca = (o.pies - self.pies).abs() < 0.6 && d < HOLGURA;
                    (toca || d < o.margen_a(alto)) && d < lejos(self.sitio, o.sitio)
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
        self.girar_al_andar([0, 1].map(|i| self.sitio[i] - antes[i]), segundos);
    }
}
