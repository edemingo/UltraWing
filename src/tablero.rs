//! El tablero: huecos partidos en cuadros, y lo que hay en cada cuadro.
//!
//! Un hueco mide 1 x 1. La columna crece hacia +x y la fila hacia +z.

use crate::casco::Plano;
use crate::chapa::Chapa;
use crate::config::Config;
use crate::construcciones::{self, ESCALONES, Puesto};
use crate::gravedad::{ARRIBA, Gravedad};
use crate::hangares::{self, Hangar, RUINA};
use crate::mates::*;
use crate::mundo::RADIO;
use crate::objetivos::{self, Objetivo};
use crate::torre::TECHO;
use std::ops::RangeInclusive;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cuadro {
    Libre,
    /// Se puede saltar por encima.
    Obstaculo,
    Muro,
    /// Un edificio, más alto que los muros.
    Bloque,
    /// Un punto estratégico: tapa como un edificio, y su vida se lleva aparte.
    Pedestal,
    /// Lo que queda de uno destruido.
    Tocon,
    /// Un túnel que atraviesa un muro o, si es verdad, un edificio.
    Tunel(bool),
    /// Una construcción de la nave, con su altura en escalones. La dibuja el casco.
    Chapa(u8),
    /// Donde el casco de la nave asoma por encima de la cubierta, con su altura en escalones. Por el suelo no se pasa;
    /// lo que vuela y los disparos miran el casco, que no va a cuadros.
    Casco(u8),
}

/// Por dónde entra un túnel: el tramo de cuadros que lleva a un edificio y hacia dónde.
struct Acceso {
    cols: RangeInclusive<usize>,
    fils: RangeInclusive<usize>,
    /// 0 si va a lo ancho y 1 si va a lo largo; y si lo hace hacia donde crece.
    eje: usize,
    crece: bool,
}

#[derive(Clone, Debug)]
pub struct Tablero {
    /// Tamaño en huecos.
    pub columnas: usize,
    pub filas: usize,
    /// Cuadros por lado de cada hueco.
    pub divisiones: usize,
    altura_muro: f32,
    pub altura_obstaculo: f32,
    altura_bloque: f32,
    /// La de la construcción más alta.
    mas_alta: f32,
    /// Lo que mide de alto un túnel por dentro.
    altura_tunel: f32,
    /// Lo más alto que se puede volar.
    pub techo: f32,
    cuadros: Vec<Cuadro>,
    /// Dónde están los puntos estratégicos, de proa a popa.
    pub puntos: Vec<[f32; 2]>,
    /// La altura de lo que queda en pie de uno destruido.
    pub altura_tocon: f32,
    /// Altura a la que se está en cada cuadro; infinita si un muro lo impide.
    apoyos: Vec<f32>,
    /// Las construcciones que tiene encima.
    pub construcciones: Vec<Puesto>,
    /// Los hangares de los que salen los enemigos que reponen a los eliminados.
    pub hangares: Vec<Hangar>,
    /// Si se puede volar alrededor de la nave que lo lleva.
    pub fuera: Option<Fuera>,
}

/// Lo que hay por fuera del tablero cuando se puede salir de él.
#[derive(Clone, Debug)]
pub struct Fuera {
    pub chapa: Arc<Chapa>,
    /// Lo más alto que asoma el casco por encima de la cubierta; cero si no asoma.
    asoma: f32,
    /// Los huecos que hay alrededor de la nave hasta donde se puede llegar.
    pub margen: f32,
    /// Los objetivos que hay pegados al casco y siguen en pie: su centro. Son macizos.
    pub nudos: Vec<V3>,
    /// Si el casco es abajo para todos, hacia dónde tira.
    pub gravedad: Option<Arc<Gravedad>>,
}

/// Los huecos desde el borde de la cubierta en los que lo alto pasa de ser el de ella a ser el del casco.
const BORDE: f32 = 4.0;

/// Lo que se puede hundir una bola en la cubierta antes de que la eche fuera: así pasa por su borde sin engancharse.
const HUNDIRSE: f32 = 0.02;
/// A lo que se queda del casco, como poco, el centro de lo que vuela.
const PEGADA: f32 = 0.35;

/// Las veces que tiene que ser más larga que ancha una cubierta para que sea la de una nave, y los huecos
/// que hay desde la proa hasta la salida.
const ALARGADA: usize = 2;
const PROA: usize = 3;
/// Los puntos estratégicos que hay, el sitio que se despeja alrededor de cada uno, si cabe, y el que hace falta.
const PUNTOS: usize = 4;
const CLAROS: [f32; 2] = [3.2, 2.7];
/// Lo más cerca de la salida que se pone uno.
const LEJOS_DE_LA_SALIDA: f32 = 5.0;
/// Lo que ocupa un enemigo por el suelo alrededor de su centro, en huecos.
pub const CUERPO: f32 = 0.3;
/// Lo más que se acerca al peligro quien busca refugio: más cerca, chocaría con él.
pub const PEGADO: f32 = 1.0;

impl Fuera {
    /// De dónde a dónde se puede volar, en cada eje.
    pub fn limites(&self) -> [[f32; 2]; 3] {
        let Chapa { min, max, .. } = &*self.chapa;
        std::array::from_fn(|i| [min[i] - self.margen, max[i] + self.margen])
    }
}

impl Tablero {
    /// Con un mapa, lo que diga; si no, muros y obstáculos al azar.
    pub fn new(config: &Config, mapa: Option<&str>) -> Result<Self, String> {
        let d = config.divisiones;
        let mut tablero = Self {
            columnas: config.columnas,
            filas: config.filas,
            divisiones: d,
            altura_muro: config.altura_muros,
            altura_obstaculo: config.altura_obstaculos,
            altura_bloque: 2.0 * RADIO * config.altura_bloques,
            mas_alta: 0.0,
            altura_tunel: config.altura_tuneles,
            techo: TECHO,
            cuadros: vec![Cuadro::Libre; config.columnas * config.filas * d * d],
            puntos: Vec::new(),
            altura_tocon: Objetivo::tocon(config.rotura_puntos),
            apoyos: Vec::new(),
            construcciones: Vec::new(),
            hangares: Vec::new(),
            fuera: None,
        };
        let con_puntos = config.objetivos && tablero.alargado();
        // El que sale al azar es un laberinto siempre: es lo que se ha elegido.
        let con_muros = config.laberinto || mapa.is_none();
        match mapa {
            Some(texto) => {
                tablero
                    .leer(texto, config.con_obstaculos)
                    .map_err(|e| format!("{}, {e}", config.mapa))?;
                if !con_muros {
                    tablero.despejar();
                }
                if con_puntos {
                    tablero.plantar();
                }
            }
            None => {
                // Antes que lo demás: así siempre tienen sitio.
                if con_puntos {
                    tablero.plantar();
                }
                let obstaculos = if config.con_obstaculos {
                    config.obstaculos
                } else {
                    0
                };
                tablero.sortear(config.edificios, config.bloqueados, obstaculos)
            }
        }
        if !con_muros && tablero.alargado() {
            tablero.construir(config);
        }
        if tablero.tope(tablero.inicio(), CUERPO) > 0.0 {
            let [x, z] = tablero.inicio();
            return Err(format!(
                "{}: la nave empieza en el hueco {},{}, que tiene que quedar libre",
                config.mapa,
                x as usize + 1,
                z as usize + 1
            ));
        }
        tablero.apoyar();
        Ok(tablero)
    }

    pub fn ancho(&self) -> usize {
        self.columnas * self.divisiones
    }

    pub fn largo(&self) -> usize {
        self.filas * self.divisiones
    }

    /// Centro del hueco del que se sale: en una cubierta alargada, junto a la proa; si no, en medio.
    pub fn inicio(&self) -> [f32; 2] {
        let fila = if self.alargado() {
            PROA
        } else {
            self.filas / 2
        };
        [(self.columnas / 2) as f32 + 0.5, fila as f32 + 0.5]
    }

    /// Si es la cubierta de una nave, con su proa y su puente, y no un tablero cualquiera.
    pub fn alargado(&self) -> bool {
        self.filas >= ALARGADA * self.columnas.max(8)
    }

    /// Hacia dónde mira la nave al salir: en una cubierta, hacia el puente.
    pub fn rumbo(&self) -> f32 {
        if self.alargado() {
            std::f32::consts::PI
        } else {
            0.0
        }
    }

    /// Quita los muros y los edificios de un mapa.
    fn despejar(&mut self) {
        for c in &mut self.cuadros {
            if matches!(c, Cuadro::Muro | Cuadro::Bloque | Cuadro::Tunel(_)) {
                *c = Cuadro::Libre;
            }
        }
    }

    /// Levanta las construcciones de la nave donde no estorban a los puntos estratégicos ni a la salida.
    fn construir(&mut self, config: &Config) {
        let medidas = [self.columnas, self.filas].map(|n| n as f32);
        let nave = config.capital as usize;
        // Primero los hangares, que son más grandes y necesitan sitio para que se salga.
        if config.hangares {
            self.hangares = hangares::de_la_cubierta(nave, medidas, &self.puntos, self.inicio());
        }
        for hangar in self.hangares.clone() {
            self.despejar_salida(&hangar);
            self.ocupar(hangar.rectangulo(), |p| hangar.altura(p));
        }
        self.construcciones = construcciones::de_la_cubierta(
            config.construcciones,
            nave,
            medidas,
            &self.puntos,
            self.inicio(),
            &self.hangares,
        );
        for puesto in std::mem::take(&mut self.construcciones) {
            self.ocupar(puesto.rectangulo(), |p| puesto.altura(p));
            self.construcciones.push(puesto);
        }
    }

    /// Los cuadros que caen en un rectángulo.
    fn en_rectangulo(&self, rectangulo: [[f32; 2]; 2]) -> impl Iterator<Item = usize> + use<> {
        let d = self.divisiones as f32;
        let [min, max] = rectangulo.map(|p| p.map(|n| (n * d).max(0.0) as usize));
        let (ancho, largo) = (self.ancho(), self.largo());
        (min[1]..=max[1].min(largo - 1))
            .flat_map(move |f| (min[0]..=max[0].min(ancho - 1)).map(move |c| f * ancho + c))
    }

    /// Hace macizo un rectángulo, en cada punto hasta la altura que tenga.
    fn ocupar(&mut self, rectangulo: [[f32; 2]; 2], altura: impl Fn([f32; 2]) -> f32) {
        for i in self.en_rectangulo(rectangulo) {
            let alto = altura(self.centro_de(i % self.ancho(), i / self.ancho()));
            if alto > 0.0 {
                self.mas_alta = self.mas_alta.max(alto);
                self.cuadros[i] = Cuadro::Chapa((alto * ESCALONES).round().max(1.0) as u8);
            }
        }
    }

    /// Quita lo que haya por el suelo delante de una puerta.
    fn despejar_salida(&mut self, hangar: &Hangar) {
        for i in self.en_rectangulo(hangar.con_su_salida()) {
            if self.cuadros[i] == Cuadro::Obstaculo {
                self.cuadros[i] = Cuadro::Libre;
            }
        }
    }

    /// El hangar que hay en un punto, si es suyo lo macizo.
    pub fn hangar_en(&self, [x, y, z]: V3) -> Option<usize> {
        if y <= 0.0 {
            return None;
        }
        let d = self.divisiones as f32;
        let cuadro = [x, z].map(|n| ((n * d).floor() + 0.5) / d);
        (self.hangares.iter()).position(|h| {
            let [min, max] = h.rectangulo();
            (0..2).all(|i| cuadro[i] >= min[i] && cuadro[i] <= max[i]) && h.altura(cuadro) > 0.0
        })
    }

    /// Un hangar ha reventado: solo quedan sus escombros.
    pub fn arrasar(&mut self, cual: usize) {
        let hangar = self.hangares[cual];
        self.ocupar(hangar.rectangulo(), |p| match hangar.altura(p) {
            0.0 => 0.0,
            alto => RUINA.min(alto),
        });
    }

    /// Pone un punto estratégico en cada cuarto de la nave, a un lado y a otro, donde menos muros haya que
    /// quitar. A su alrededor queda sitio para pasar: así no corta el paso a ninguna parte. Los edificios
    /// no se tocan.
    fn plantar(&mut self) {
        let (ancho, largo) = (self.columnas as f32, self.filas as f32);
        for i in 0..PUNTOS {
            let lado = if i % 2 == 0 { -0.15 } else { 0.15 };
            let medio = [
                ancho * (0.5 + lado),
                (i as f32 + 0.5) * largo / PUNTOS as f32,
            ];
            let trozo = largo / PUNTOS as f32 * 0.4;
            let mejor = (CLAROS.into_iter())
                .find_map(|claro| Some((self.mejor_sitio(medio, trozo, claro)?, claro)));
            let Some((sitio, claro)) = mejor else {
                eprintln!("aviso: no hay sitio para el punto estratégico {}", i + 1);
                continue;
            };
            for (cual, radio) in [(Cuadro::Libre, claro), (Cuadro::Pedestal, objetivos::RADIO)] {
                for i in self.en_circulo(sitio, radio) {
                    self.cuadros[i] = cual;
                }
            }
            self.puntos.push(sitio);
        }
    }

    /// El centro de hueco con sitio alrededor que está más cerca de otro, contando los muros que habría que
    /// quitar, sin irse más de un trozo hacia la proa o la popa.
    fn mejor_sitio(&self, medio: [f32; 2], trozo: f32, claro: f32) -> Option<[f32; 2]> {
        let medidas = [self.columnas, self.filas].map(|n| n as f32);
        let de = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let salida = self.inicio();
        let filas = (medio[1] - trozo) as usize..=(medio[1] + trozo) as usize;
        let mut sitios: Vec<_> = filas
            .flat_map(|f| (0..self.columnas).map(move |c| [c as f32 + 0.5, f as f32 + 0.5]))
            .filter(|s| (0..2).all(|i| s[i] >= claro && s[i] <= medidas[i] - claro))
            .filter(|s| de(*s, salida) >= LEJOS_DE_LA_SALIDA)
            .map(|s| (de(s, medio), s))
            .collect();
        sitios.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut mejor: Option<(f32, [f32; 2])> = None;
        for (aparta, sitio) in sitios {
            // Los que quedan están más lejos: ya no puede haber otro mejor.
            if mejor.is_some_and(|(menos, _)| aparta >= menos) {
                break;
            }
            if let Some(muros) = self.muros_cerca(sitio, claro) {
                let cuesta = aparta + 0.4 * muros as f32 / self.divisiones.pow(2) as f32;
                if mejor.is_none_or(|(menos, _)| cuesta < menos) {
                    mejor = Some((cuesta, sitio));
                }
            }
        }
        mejor.map(|(_, sitio)| sitio)
    }

    /// Un punto estratégico ha reventado: lo de arriba ya no está, y se puede pasar por encima.
    pub fn derribar(&mut self, sitio: [f32; 2]) {
        for i in self.en_circulo(sitio, objetivos::RADIO) {
            self.cuadros[i] = Cuadro::Tocon;
        }
    }

    /// Lo que hay de un rectángulo de huecos al punto estratégico más cercano.
    fn a_un_punto(&self, min: [usize; 2], max: [usize; 2]) -> f32 {
        let lejos = |p: &[f32; 2]| {
            let [x, z] = [0, 1].map(|i| p[i] - p[i].clamp(min[i] as f32, max[i] as f32));
            x.hypot(z)
        };
        self.puntos.iter().map(lejos).fold(f32::MAX, f32::min)
    }

    /// Los cuadros que tienen el centro en un círculo.
    fn en_circulo(&self, [x, z]: [f32; 2], radio: f32) -> Vec<usize> {
        let d = self.divisiones as f32;
        let tramo = |n: f32, total: usize| {
            let hasta = (((n + radio) * d) as usize).min(total - 1);
            ((n - radio) * d).max(0.0) as usize..=hasta
        };
        let mut dentro = Vec::new();
        for f in tramo(z, self.largo()) {
            for c in tramo(x, self.ancho()) {
                let [a, b] = self.centro_de(c, f);
                if (a - x).hypot(b - z) < radio {
                    dentro.push(f * self.ancho() + c);
                }
            }
        }
        dentro
    }

    /// Los cuadros de muro que hay en un círculo, si no hay nada que no se pueda quitar.
    fn muros_cerca(&self, sitio: [f32; 2], radio: f32) -> Option<usize> {
        let mut muros = 0;
        for i in self.en_circulo(sitio, radio) {
            match self.cuadros[i] {
                Cuadro::Bloque
                | Cuadro::Tunel(_)
                | Cuadro::Pedestal
                | Cuadro::Tocon
                | Cuadro::Chapa(_)
                | Cuadro::Casco(_) => {
                    return None;
                }
                Cuadro::Muro => muros += 1,
                Cuadro::Libre | Cuadro::Obstaculo => {}
            }
        }
        Some(muros)
    }

    pub fn cuadro(&self, x: usize, z: usize) -> Cuadro {
        self.cuadros[z * self.ancho() + x]
    }

    /// Altura de lo que hay en un cuadro para quien va por el suelo.
    pub fn altura_de(&self, cuadro: Cuadro) -> f32 {
        match cuadro {
            Cuadro::Libre => 0.0,
            Cuadro::Obstaculo => self.altura_obstaculo,
            Cuadro::Muro => self.altura_muro,
            Cuadro::Bloque => self.altura_bloque,
            Cuadro::Pedestal => objetivos::ALTO,
            Cuadro::Tocon => self.altura_tocon,
            Cuadro::Chapa(escalones) | Cuadro::Casco(escalones) => escalones as f32 / ESCALONES,
            // Por el suelo se pasa.
            Cuadro::Tunel(_) => 0.0,
        }
    }

    /// Altura de lo que hay en un punto; `None` fuera del tablero.
    pub fn altura(&self, x: f32, z: f32) -> Option<f32> {
        let d = self.divisiones as f32;
        let (c, f) = ((x * d).floor(), (z * d).floor());
        let dentro = c >= 0.0 && f >= 0.0 && c < self.ancho() as f32 && f < self.largo() as f32;
        dentro.then(|| match self.cuadro(c as usize, f as usize) {
            // Debajo del casco sigue estando la cubierta.
            Cuadro::Casco(_) => 0.0,
            cuadro => self.altura_de(cuadro),
        })
    }

    /// De qué altura a qué altura es macizo un cuadro.
    pub fn macizo(&self, cuadro: Cuadro) -> [f32; 2] {
        match cuadro {
            Cuadro::Tunel(true) => self.con_techo(self.altura_bloque),
            Cuadro::Tunel(false) => self.con_techo(self.altura_muro),
            Cuadro::Casco(_) => [0.0; 2],
            _ => [0.0, self.altura_de(cuadro)],
        }
    }

    /// Lo que hay en la cubierta, en cajas: junta los cuadros iguales en rectángulos, primero a lo ancho y
    /// luego hacia abajo. Dos esquinas opuestas de cada una, y qué es.
    pub fn cajas(&self) -> Vec<(V3, V3, Cuadro)> {
        let (w, h) = (self.ancho(), self.largo());
        let mut hechos = vec![false; w * h];
        let d = self.divisiones as f32;
        let mut cajas = Vec::new();
        for z in 0..h {
            for x in 0..w {
                let cuadro = self.cuadro(x, z);
                let libre = |hechos: &[bool], c: usize, f: usize| {
                    self.cuadro(c, f) == cuadro && !hechos[f * w + c]
                };
                if matches!(
                    cuadro,
                    Cuadro::Libre
                        | Cuadro::Pedestal
                        | Cuadro::Tocon
                        | Cuadro::Chapa(_)
                        | Cuadro::Casco(_)
                ) || hechos[z * w + x]
                {
                    continue;
                }
                let c = (x..w).find(|c| !libre(&hechos, *c, z)).unwrap_or(w);
                let f = (z..h)
                    .find(|f| (x..c).any(|c| !libre(&hechos, c, *f)))
                    .unwrap_or(h);
                for fila in z..f {
                    hechos[fila * w + x..fila * w + c].fill(true);
                }
                let [desde, hasta] = self.macizo(cuadro);
                cajas.push((
                    [x as f32 / d, desde, z as f32 / d],
                    [c as f32 / d, hasta, f as f32 / d],
                    cuadro,
                ));
            }
        }
        cajas
    }

    /// Las aristas de los muros y de los edificios, también donde tocan el suelo: de un punto a otro. Entre
    /// dos cuadros iguales no hay ninguna.
    pub fn aristas(&self) -> Vec<[V3; 2]> {
        let (w, h, d) = (self.ancho(), self.largo(), self.divisiones as f32);
        let macizo = |c: usize, f: usize| {
            let cuadro = (c < w && f < h).then(|| self.cuadro(c, f))?;
            let alto = matches!(cuadro, Cuadro::Muro | Cuadro::Bloque | Cuadro::Tunel(_));
            alto.then(|| self.macizo(cuadro))
        };
        // Antes del primero hay un hueco, como después del último.
        let lleno = |c: usize, f: usize, y: f32| {
            let (c, f) = (c.wrapping_sub(1), f.wrapping_sub(1));
            if y < 0.0 {
                return c < w && f < h;
            }
            macizo(c, f).is_some_and(|[desde, hasta]| y > desde && y < hasta)
        };
        // Lo que hay en los cuatro lados de una línea. Si es liso, no es una arista.
        let hay = |[a, b, c, d]: [bool; 4]| match [a, b, c, d].iter().filter(|l| **l).count() {
            1 | 3 => true,
            2 => a == d,
            _ => false,
        };
        let mut alturas: Vec<f32> = [Cuadro::Muro, Cuadro::Bloque]
            .into_iter()
            .chain([Cuadro::Tunel(false), Cuadro::Tunel(true)])
            .flat_map(|cuadro| self.macizo(cuadro))
            .chain([0.0])
            .collect();
        alturas.sort_by(f32::total_cmp);
        alturas.dedup();
        let poco = 1e-3;

        let mut aristas = Vec::new();
        // Junta los trozos seguidos de una línea.
        let mut linea = |trozos: &mut dyn Iterator<Item = (V3, bool)>| {
            let mut desde = None;
            for (punto, hay) in trozos {
                match (desde, hay) {
                    (None, true) => desde = Some(punto),
                    (Some(inicio), false) => {
                        aristas.push([inicio, punto]);
                        desde = None;
                    }
                    _ => {}
                }
            }
        };
        for &y in &alturas {
            // Al lado de algo: el borde del suelo no es una arista.
            let borde = |uno: (usize, usize), otro: (usize, usize)| {
                let [a, b] = [uno, otro].map(|(c, f)| lleno(c, f, y + poco));
                let [c, d] = [uno, otro].map(|(c, f)| lleno(c, f, y - poco));
                hay([a, b, c, d]) && (y > 0.0 || a || b)
            };
            for f in 0..=h {
                let punto = |c: usize| [c as f32 / d, y, f as f32 / d];
                let trozo = |c| (punto(c), borde((c + 1, f), (c + 1, f + 1)));
                linea(&mut (0..=w).map(trozo));
            }
            for c in 0..=w {
                let punto = |f: usize| [c as f32 / d, y, f as f32 / d];
                let trozo = |f| (punto(f), borde((c, f + 1), (c + 1, f + 1)));
                linea(&mut (0..=h).map(trozo));
            }
        }
        for f in 0..=h {
            for c in 0..=w {
                let trozo = |i: usize| {
                    let y = alturas[i];
                    let medio = alturas.get(i + 1).map(|otra| (y + otra) / 2.0);
                    let lados = [(c, f), (c + 1, f), (c, f + 1), (c + 1, f + 1)];
                    let es = |medio| hay(lados.map(|(c, f)| lleno(c, f, medio)));
                    ([c as f32 / d, y, f as f32 / d], medio.is_some_and(es))
                };
                linea(&mut (0..alturas.len()).map(trozo));
            }
        }
        aristas
    }

    /// Deja volar alrededor de la nave que lo lleva.
    pub fn rodear(&mut self, config: &Config) {
        self.fuera = config.vuelo_libre.then(|| {
            let plano = Plano::new(config, self);
            let chapa = Chapa::new(plano);
            let giro = config.giro_gravedad.to_radians();
            let tira = (config.gravedad_casco).then(|| Gravedad::new(&plano, &chapa, giro));
            Fuera {
                chapa: Arc::new(chapa),
                asoma: 0.0,
                margen: config.margen_vuelo,
                nudos: Vec::new(),
                gravedad: tira.map(Arc::new),
            }
        });
        self.cerrar_bordes();
    }

    /// Cierra el paso por el suelo donde el casco asoma por encima de la cubierta.
    fn cerrar_bordes(&mut self) {
        let Some(chapa) = self.fuera.as_ref().map(|f| f.chapa.clone()) else {
            return;
        };
        let (ancho, mut asoma) = (self.ancho(), 0.0f32);
        for i in 0..self.cuadros.len() {
            let alto = chapa.asoma(self.centro_de(i % ancho, i / ancho));
            asoma = asoma.max(alto);
            if alto > 0.0 && matches!(self.cuadros[i], Cuadro::Libre | Cuadro::Obstaculo) {
                self.cuadros[i] = Cuadro::Casco((alto * ESCALONES).ceil() as u8);
            }
        }
        if asoma > 0.0 {
            // Entre dos cuadros puede haber algo más.
            self.fuera.as_mut().unwrap().asoma = asoma + 0.5;
            self.apoyar();
        }
    }

    /// Apunta la altura a la que se está en cada cuadro.
    fn apoyar(&mut self) {
        let ancho = self.ancho();
        self.apoyos = (0..self.cuadros.len())
            .map(|i| self.apoyo(self.centro_de(i % ancho, i / ancho)))
            .collect();
    }

    /// Hacia dónde está lo alto en un punto. Encima de la cubierta, siempre donde siempre; por fuera, al otro lado del
    /// casco. Dentro de él y donde se compensa lo que tira a cada lado, cero.
    pub fn arriba(&self, punto: V3) -> V3 {
        let Some(gravedad) = self.fuera.as_ref().and_then(|f| f.gravedad.as_ref()) else {
            return ARRIBA;
        };
        let [x, y, z] = punto;
        let sale = |n: f32, total: usize| n - n.clamp(0.0, total as f32);
        let aparta = largo([sale(x, self.columnas), y.min(0.0), sale(z, self.filas)]);
        if aparta == 0.0 {
            return ARRIBA;
        }
        let parte = (aparta / BORDE).min(1.0);
        let parte = parte * parte * (3.0 - 2.0 * parte);
        let suya = suma(por(gravedad.arriba(punto), parte), por(ARRIBA, 1.0 - parte));
        if largo(suya) < 0.05 {
            [0.0; 3]
        } else {
            unitario(suya)
        }
    }

    /// Lo que gira como mucho quien pasa de una cara a otra del casco, en radianes por segundo.
    pub fn giro_gravedad(&self) -> f32 {
        let gravedad = self.fuera.as_ref().and_then(|f| f.gravedad.as_ref());
        gravedad.map_or(std::f32::consts::PI, |g| g.giro)
    }

    /// El sitio de la cubierta más cercano a uno que puede quedar por fuera.
    pub fn meter(&self, [x, z]: [f32; 2]) -> [f32; 2] {
        let cabe = |n: f32, total: usize| n.clamp(0.5, total as f32 - 0.5);
        [cabe(x, self.columnas), cabe(z, self.filas)]
    }

    /// Si un punto está sobre la cubierta, a la altura que sea: ahí no hay casco.
    pub fn a_bordo(&self, [x, y, z]: V3) -> bool {
        let cabe = |n: f32, total: usize| n >= 0.0 && n <= total as f32;
        y >= 0.0 && cabe(x, self.columnas) && cabe(z, self.filas)
    }

    /// Si un punto está dentro de algo, o bajo el suelo. Fuera del tablero no hay nada más que el casco, si se
    /// puede salir de él.
    pub fn choca(&self, punto: V3) -> bool {
        match &self.fuera {
            Some(f) if !self.a_bordo(punto) => {
                let cerca = |n: &V3| largo(resta(punto, *n)) < objetivos::RADIO;
                f.chapa.dentro(punto) || f.nudos.iter().any(cerca)
            }
            Some(f) if punto[1] < f.asoma && f.chapa.dentro(punto) => true,
            _ => self.choca_a_bordo(punto),
        }
    }

    /// Lo mismo, solo con lo que hay encima del tablero.
    pub fn choca_a_bordo(&self, [x, y, z]: V3) -> bool {
        let d = self.divisiones as f32;
        let (c, f) = ((x * d).floor(), (z * d).floor());
        let dentro = c >= 0.0 && f >= 0.0 && c < self.ancho() as f32 && f < self.largo() as f32;
        dentro && {
            let [desde, hasta] = self.macizo(self.cuadro(c as usize, f as usize));
            y <= hasta && y >= desde || y <= 0.0
        }
    }

    /// Lo que se avanza desde un punto, en una dirección que mide 1, hasta dar con algo macizo o con el
    /// suelo, si es antes de tanto. Va de cuadro en cuadro.
    pub fn alcanza(&self, desde: V3, rumbo: V3, lejos: f32) -> Option<f32> {
        let suyo = self.alcanza_a_bordo(desde, rumbo, lejos);
        let Some(f) = &self.fuera else {
            return suyo;
        };
        // Si no sale de encima de la cubierta, no puede dar con el casco.
        let hasta = suma(desde, por(rumbo, suyo.unwrap_or(lejos) - 1e-3));
        let bajo = desde[1].min(hasta[1]) < f.asoma;
        if self.a_bordo(desde) && self.a_bordo(hasta) && !bajo {
            return suyo;
        }
        let casco = f.chapa.alcanza(desde, rumbo, lejos);
        // Lo que hay por debajo de la cubierta es casco, no suelo.
        let suyo = suyo.filter(|_| self.a_bordo(hasta));
        [suyo, casco].into_iter().flatten().reduce(f32::min)
    }

    fn alcanza_a_bordo(&self, desde: V3, rumbo: V3, lejos: f32) -> Option<f32> {
        // El trozo que pasa por encima del tablero, sin subir más que los edificios.
        let (mut t, mut fin) = (0.0f32, lejos);
        let alto = self
            .altura_muro
            .max(self.altura_bloque)
            .max(objetivos::ALTO)
            .max(self.mas_alta);
        let lados = [
            (0, self.columnas as f32),
            (1, alto.max(self.altura_obstaculo)),
            (2, self.filas as f32),
        ];
        for (eje, total) in lados {
            let (p, v) = (desde[eje], rumbo[eje]);
            // Por debajo no hay límite: el suelo es lo que para.
            let bajo = if eje == 1 { -1.0 } else { 0.0 };
            if v.abs() < 1e-9 {
                if p < bajo || p > total {
                    return None;
                }
                continue;
            }
            let (a, b) = ((bajo - p) / v, (total - p) / v);
            (t, fin) = (t.max(a.min(b)), fin.min(a.max(b)));
        }
        if t > fin {
            return None;
        }
        let d = self.divisiones as f32;
        // En qué cuadro está, hacia dónde pasa al siguiente y cuánto tarda.
        let eje = |eje: usize, total: usize| {
            let (p, v) = (desde[eje], rumbo[eje]);
            let cuadro = (((p + v * t) * d).floor()).clamp(0.0, total as f32 - 1.0) as isize;
            let (signo, sale) = (v.signum() as isize, cuadro + (v > 0.0) as isize);
            if v.abs() < 1e-9 {
                (cuadro, 0, f32::INFINITY, f32::INFINITY)
            } else {
                (
                    cuadro,
                    signo,
                    (sale as f32 / d - p) / v,
                    1.0 / (d * v.abs()),
                )
            }
        };
        let (mut c, pasa_c, mut hasta_c, cada_c) = eje(0, self.ancho());
        let (mut f, pasa_f, mut hasta_f, cada_f) = eje(2, self.largo());
        let (y, sube) = (desde[1], rumbo[1]);
        // Cuándo pasa por una altura.
        let en = |altura: f32| (altura - y) / sube;
        while t <= fin {
            let sale = hasta_c.min(hasta_f).min(fin);
            let [abajo, arriba] = self.macizo(self.cuadro(c as usize, f as usize));
            let [a, b] = [y + sube * t, y + sube * sale];
            if a <= 0.0 || a >= abajo && a <= arriba && arriba > 0.0 {
                return Some(t);
            }
            if a > arriba && b <= arriba {
                return Some(en(arriba));
            }
            if a < abajo && b >= abajo {
                return Some(en(abajo));
            }
            if b <= 0.0 {
                return Some(en(0.0));
            }
            if hasta_c < hasta_f {
                (t, c, hasta_c) = (hasta_c, c + pasa_c, hasta_c + cada_c);
            } else {
                (t, f, hasta_f) = (hasta_f, f + pasa_f, hasta_f + cada_f);
            }
            if c < 0 || f < 0 || c >= self.ancho() as isize || f >= self.largo() as isize {
                return None;
            }
        }
        None
    }

    /// La altura de lo que hay debajo de un punto: por encima de algo macizo, su tapa.
    pub fn debajo(&self, [x, y, z]: V3) -> f32 {
        if let Some(f) = &self.fuera
            && !self.a_bordo([x, y, z])
        {
            return f.chapa.suelo([x, y, z]);
        }
        let d = self.divisiones as f32;
        let (c, f) = ((x * d).floor(), (z * d).floor());
        if c < 0.0 || f < 0.0 || c >= self.ancho() as f32 || f >= self.largo() as f32 {
            return 0.0;
        }
        let cuadro = self.cuadro(c as usize, f as usize);
        if let (Cuadro::Casco(_), Some(f)) = (cuadro, &self.fuera) {
            return f.chapa.suelo([x, y, z]).max(0.0);
        }
        let [_, hasta] = self.macizo(cuadro);
        if y >= hasta { hasta } else { 0.0 }
    }

    /// Lo que hay debajo de unos pies que se apoyan en un círculo: lo más alto que toca, sin contar lo que les pase de un
    /// escalón.
    pub fn bajo_los_pies(&self, [x, y, z]: V3, radio: f32, escalon: f32) -> f32 {
        let llega = y + escalon;
        let casco = || (self.fuera.as_ref()).map_or(0.0, |f| f.chapa.suelo([x, llega, z]).max(0.0));
        (self.cuadros_cerca([x, z], radio))
            .map(|(cuadro, _)| match cuadro {
                Cuadro::Casco(_) => casco(),
                _ => match self.macizo(cuadro)[1] {
                    alto if alto <= llega => alto,
                    _ => 0.0,
                },
            })
            .fold(0.0, f32::max)
    }

    /// Si el casco tira hacia él también por fuera de la cubierta.
    pub fn con_gravedad(&self) -> bool {
        self.fuera.as_ref().is_some_and(|f| f.gravedad.is_some())
    }

    /// Si una bola está dentro de los límites para volar: el borde del tablero y el techo o, si se puede salir, un
    /// margen alrededor de toda la nave.
    pub fn dentro(&self, punto: V3, radio: f32) -> bool {
        match &self.fuera {
            Some(f) => (0..3).all(|i| {
                let [a, b] = f.limites()[i];
                punto[i] >= a + radio && punto[i] <= b - radio
            }),
            None => self.en_la_cubierta(punto, radio),
        }
    }

    /// Lo que falta para el límite más cercano, si se puede salir del tablero.
    pub fn al_limite(&self, punto: V3) -> Option<f32> {
        let limites = self.fuera.as_ref()?.limites();
        let falta = (0..3).map(|i| (punto[i] - limites[i][0]).min(limites[i][1] - punto[i]));
        falta.reduce(f32::min)
    }

    /// Si una bola está encima del tablero y por debajo de su techo.
    pub fn en_la_cubierta(&self, [x, y, z]: V3, radio: f32) -> bool {
        let cabe = |n: f32, total: f32| n >= radio && n <= total - radio;
        y <= self.techo - radio && cabe(x, self.columnas as f32) && cabe(z, self.filas as f32)
    }

    /// Si una bola toca algo, el suelo, el techo o el borde del tablero.
    pub fn choca_bola(&self, punto: V3, radio: f32) -> bool {
        self.topa(punto, radio)
            || self.sale(punto, radio - HUNDIRSE).is_some()
            || self.fuera.is_some() && self.choca(punto)
    }

    /// Lo mismo, sin contar el casco: de él ya sale sola con `sale`.
    pub fn topa(&self, [x, y, z]: V3, radio: f32) -> bool {
        if !self.dentro([x, y, z], radio) {
            return true;
        }
        if self.fuera.is_some() {
            if !self.a_bordo([x, y, z]) {
                return false;
            }
            if y < radio - HUNDIRSE {
                return true;
            }
        } else if y < radio {
            return true;
        }
        self.cuadros_cerca([x, z], radio).any(|(cuadro, lejos)| {
            let [desde, hasta] = self.macizo(cuadro);
            let alcance = (radio * radio - lejos * lejos).max(0.0).sqrt();
            hasta > 0.0 && y - alcance < hasta && y + alcance > desde
        })
    }

    /// Hacia dónde hay que apartar una bola que se ha metido en el casco, y cuánto.
    pub fn sale(&self, punto: V3, radio: f32) -> Option<(V3, f32)> {
        let f = self.fuera.as_ref()?;
        let nudo = |n: &V3| {
            let hasta = resta(punto, *n);
            let mete = objetivos::RADIO + radio - largo(hasta);
            (mete > 0.0).then(|| (unitario(hasta), mete))
        };
        if let Some(sale) = f.nudos.iter().find_map(nudo) {
            return Some(sale);
        }
        // También encima de la cubierta: hay naves con el casco más alto que ella por los bordes.
        let toca = f.chapa.roza(punto, radio)?;
        let hasta = resta(punto, toca);
        Some((unitario(hasta), radio - largo(hasta)))
    }

    /// El punto del casco más cercano, si hay alguno a esa distancia.
    pub fn casco_cerca(&self, punto: V3, radio: f32) -> Option<V3> {
        self.fuera.as_ref()?.chapa.roza(punto, radio)
    }

    /// Si un punto está dentro del casco o casi pegado a él, también donde asoma por encima de la cubierta.
    pub fn en_el_casco(&self, punto: V3) -> bool {
        self.fuera
            .as_ref()
            .is_some_and(|f| f.chapa.dentro(punto) || f.chapa.roza(punto, PEGADA).is_some())
    }

    /// Los cuadros que toca un círculo que está dentro del tablero, y lo lejos que están de su centro.
    fn cuadros_cerca(&self, [x, z]: [f32; 2], radio: f32) -> impl Iterator<Item = (Cuadro, f32)> {
        let d = self.divisiones as f32;
        let tramo = move |c: f32, total: usize| {
            let hasta = (((c + radio) * d) as usize).min(total - 1);
            ((c - radio) * d) as usize..=hasta
        };
        let (cols, fils) = (tramo(x, self.ancho()), tramo(z, self.largo()));
        fils.flat_map(move |f| cols.clone().map(move |c| (c, f)))
            .filter_map(move |(c, f)| {
                let cerca = |n: f32, i: usize| n - n.clamp(i as f32 / d, (i + 1) as f32 / d);
                let lejos = cerca(x, c).hypot(cerca(z, f));
                (lejos < radio - 1e-4).then(|| (self.cuadro(c, f), lejos))
            })
    }

    /// Altura de lo más alto que toca un círculo. Fuera del tablero no se puede estar.
    pub fn tope(&self, sitio: [f32; 2], radio: f32) -> f32 {
        self.lo_mas_alto(sitio, radio).0
    }

    /// La altura de la azotea que hay en un sitio, si es llana en todo un círculo. Encima de un túnel no vale.
    pub fn azotea(&self, [x, z]: [f32; 2], radio: f32) -> Option<f32> {
        if !self.en_la_cubierta([x, 0.0, z], radio) {
            return None;
        }
        let mut alto = None;
        for (cuadro, _) in self.cuadros_cerca([x, z], radio) {
            let suyo = match cuadro {
                Cuadro::Muro | Cuadro::Bloque | Cuadro::Chapa(_) => self.altura_de(cuadro),
                _ => return None,
            };
            if *alto.get_or_insert(suyo) != suyo {
                return None;
            }
        }
        alto
    }

    /// Altura a la que se está en un sitio; infinita si un muro lo impide.
    fn apoyo(&self, sitio: [f32; 2]) -> f32 {
        match self.lo_mas_alto(sitio, CUERPO) {
            (
                _,
                Cuadro::Muro
                | Cuadro::Bloque
                | Cuadro::Pedestal
                | Cuadro::Tocon
                | Cuadro::Chapa(_)
                | Cuadro::Casco(_),
            ) => f32::INFINITY,
            (altura, _) => altura,
        }
    }

    /// Lo más alto que toca un círculo: su altura y qué es.
    fn lo_mas_alto(&self, [x, z]: [f32; 2], radio: f32) -> (f32, Cuadro) {
        if x < radio
            || z < radio
            || x > self.columnas as f32 - radio
            || z > self.filas as f32 - radio
        {
            return (f32::INFINITY, Cuadro::Muro);
        }
        let altos = (self.cuadros_cerca([x, z], radio)).map(|(c, _)| (self.altura_de(c), c));
        altos.fold((0.0, Cuadro::Libre), |a, b| if b.0 > a.0 { b } else { a })
    }

    /// Lee las coordenadas de un mapa. Las líneas con '=' son parámetros de `Config`. Los
    /// obstáculos se comprueban siempre, aunque no se pongan.
    fn leer(&mut self, texto: &str, con_obstaculos: bool) -> Result<(), String> {
        let d = self.divisiones;
        let mut accesos = Vec::new();
        for (i, linea) in texto.lines().enumerate() {
            if linea.trim_start().starts_with('#') || linea.contains('=') {
                continue;
            }
            for palabra in linea.split_whitespace() {
                let error = |motivo: String| format!("línea {}: '{palabra}' {motivo}", i + 1);
                // El acceso a un túnel se escribe con la flecha de hacia dónde entra.
                let entra = match palabra.as_bytes()[0] {
                    b'>' => Some((0, true)),
                    b'<' => Some((0, false)),
                    b'v' => Some((1, true)),
                    b'^' => Some((1, false)),
                    _ => None,
                };
                let (cuadro, resto) = match palabra.as_bytes()[0] {
                    _ if entra.is_some() => (Cuadro::Libre, &palabra[1..]),
                    b'o' => (Cuadro::Obstaculo, &palabra[1..]),
                    b'b' => (Cuadro::Bloque, &palabra[1..]),
                    _ => (Cuadro::Muro, palabra),
                };
                let (cols, fils) = (resto.split_once(','))
                    .and_then(|(c, f)| Some((leer_tramo(c, d)?, leer_tramo(f, d)?)))
                    .ok_or_else(|| {
                        error(format!(
                            "no es una coordenada columna,fila (cuadros de .1 a .{d})"
                        ))
                    })?;
                if *cols.end() >= self.ancho() || *fils.end() >= self.largo() {
                    return Err(error(format!(
                        "queda fuera del tablero de {}x{}",
                        self.columnas, self.filas
                    )));
                }
                if let Some((eje, crece)) = entra {
                    accesos.push(Acceso {
                        cols: cols.clone(),
                        fils: fils.clone(),
                        eje,
                        crece,
                    });
                }
                if cuadro != Cuadro::Obstaculo || con_obstaculos {
                    self.poner(cols, fils, cuadro);
                }
            }
        }
        // Cuando ya está todo puesto.
        for acceso in accesos {
            self.perforar(&acceso);
        }
        Ok(())
    }

    /// Abre un túnel en el edificio al que lleva un acceso. Lo cruza entero, y el muro que tenga pegado
    /// detrás; si por ahí se sale del tablero, dobla a un lado o a los dos.
    fn perforar(&mut self, acceso: &Acceso) {
        let (cols, fils) = (acceso.cols.clone(), acceso.fils.clone());
        let recto = self.excavar(cols, fils, acceso.eje, acceso.crece);
        let (hechos, sale) = recto;
        if sale || hechos.is_empty() {
            return self.abrir(hechos);
        }
        // Solo hasta la mitad del edificio, y desde ahí a los lados.
        let e = 1 - acceso.eje;
        let coordenada = |(c, f): (usize, usize), eje: usize| if eje == 0 { c } else { f };
        let lados = hechos.iter().map(|h| coordenada(*h, acceso.eje));
        let (min, max) = (lados.clone().min(), lados.max());
        let (Some(min), Some(max)) = (min, max) else {
            return;
        };
        let ancho = [&acceso.cols, &acceso.fils][e].clone().count();
        let medio = (min + max).div_ceil(2).saturating_sub(ancho / 2);
        let cruce = medio..=medio + ancho - 1;
        let mut abiertos: Vec<_> = (hechos.iter().copied())
            .filter(|h| {
                let c = coordenada(*h, acceso.eje);
                if acceso.crece {
                    c <= *cruce.end()
                } else {
                    c >= *cruce.start()
                }
            })
            .collect();
        let centro = [&acceso.cols, &acceso.fils][e].clone();
        for crece in [true, false] {
            let (cols, fils) = if e == 0 {
                (centro.clone(), cruce.clone())
            } else {
                (cruce.clone(), centro.clone())
            };
            let (mas, sale) = self.excavar(cols, fils, e, crece);
            if sale {
                abiertos.extend(mas);
            }
        }
        self.abrir(abiertos);
    }

    /// Los cuadros macizos que hay desde un tramo hacia un lado, y si detrás queda libre.
    fn excavar(
        &self,
        cols: RangeInclusive<usize>,
        fils: RangeInclusive<usize>,
        eje: usize,
        crece: bool,
    ) -> (Vec<(usize, usize)>, bool) {
        let (total, tramo, ancho) = if eje == 0 {
            (self.ancho(), cols, fils)
        } else {
            (self.largo(), fils, cols)
        };
        let mut hechos = Vec::new();
        let mut en = if crece { *tramo.end() } else { *tramo.start() };
        loop {
            let sigue = if crece { en + 1 } else { en.wrapping_sub(1) };
            if sigue >= total {
                return (hechos, false);
            }
            en = sigue;
            let fila = ancho
                .clone()
                .map(|a| if eje == 0 { (en, a) } else { (a, en) });
            let macizos: Vec<_> = fila
                .filter(|(c, f)| matches!(self.cuadro(*c, *f), Cuadro::Muro | Cuadro::Bloque))
                .collect();
            if macizos.is_empty() {
                return (hechos, true);
            }
            hechos.extend(macizos);
        }
    }

    fn abrir(&mut self, cuadros: Vec<(usize, usize)>) {
        let ancho = self.ancho();
        for (c, f) in cuadros {
            let cuadro = &mut self.cuadros[f * ancho + c];
            if let Cuadro::Muro | Cuadro::Bloque = cuadro {
                *cuadro = Cuadro::Tunel(*cuadro == Cuadro::Bloque);
            }
        }
    }

    fn poner(&mut self, cols: RangeInclusive<usize>, fils: RangeInclusive<usize>, cuadro: Cuadro) {
        let ancho = self.ancho();
        for f in fils {
            self.cuadros[f * ancho + cols.start()..=f * ancho + cols.end()].fill(cuadro);
        }
    }

    fn poner_hueco(&mut self, (c, f): (usize, usize), cuadro: Cuadro) {
        let d = self.divisiones;
        self.poner(c * d..=(c + 1) * d - 1, f * d..=(f + 1) * d - 1, cuadro);
    }

    /// Lo que mide un túnel y hasta dónde llega lo que tiene encima, que siempre es algo.
    fn con_techo(&self, alto: f32) -> [f32; 2] {
        [self.altura_tunel.min(alto * 0.8), alto]
    }

    /// Pone edificios de cuatro a seis huecos por lado, con un túnel que los cruza. Quedan
    /// separados entre sí y del borde: no cortan el paso. Devuelve los huecos que ocupan y los de
    /// las bocas de los túneles, que tienen que quedar libres.
    fn edificar(&mut self, edificios: usize, azar: &mut Azar) -> [Vec<(usize, usize)>; 2] {
        let inicio = {
            let [x, z] = self.inicio();
            (x as usize, z as usize)
        };
        let (mut ocupados, mut bocas) = (Vec::<(usize, usize)>::new(), Vec::new());
        let (mut puestos, mut intentos) = (0, 0);
        while puestos < edificios && intentos < 60 * edificios {
            intentos += 1;
            let (w, h) = (4 + azar.menor(3), 4 + azar.menor(3));
            if w + 2 > self.columnas || h + 2 > self.filas {
                continue;
            }
            let c = 1 + azar.menor(self.columnas - w - 1);
            let f = 1 + azar.menor(self.filas - h - 1);
            let cerca = |(x, z): (usize, usize), margen: usize| {
                x + margen >= c && x < c + w + margen && z + margen >= f && z < f + h + margen
            };
            let a_un_punto = self.a_un_punto([c, f], [c + w, f + h]);
            if cerca(inicio, 2) || a_un_punto < CLAROS[0] || ocupados.iter().any(|h| cerca(*h, 1)) {
                continue;
            }
            for z in f..f + h {
                for x in c..c + w {
                    ocupados.push((x, z));
                    self.poner_hueco((x, z), Cuadro::Bloque);
                }
            }
            // El túnel, por el centro: de dos o tres huecos, para que quepa la nave.
            let d = self.divisiones;
            let eje = azar.menor(2);
            let (desde, lado) = if eje == 0 { (f, h) } else { (c, w) };
            let ancho = if lado == 4 { 2 } else { 3 };
            let desde = desde + (lado - ancho) / 2;
            let tramo = desde * d..=(desde + ancho) * d - 1;
            let entrada = if eje == 0 { c } else { f } * d - 1;
            let (cols, fils) = if eje == 0 {
                (entrada..=entrada, tramo)
            } else {
                (tramo, entrada..=entrada)
            };
            let crece = true;
            self.perforar(&Acceso {
                cols,
                fils,
                eje,
                crece,
            });
            // Dos huecos libres delante de cada boca.
            for i in desde..desde + ancho {
                bocas.extend(if eje == 0 {
                    [
                        (c - 1, i),
                        (c.saturating_sub(2), i),
                        (c + w, i),
                        (c + w + 1, i),
                    ]
                } else {
                    [
                        (i, f - 1),
                        (i, f.saturating_sub(2)),
                        (i, f + h),
                        (i, f + h + 1),
                    ]
                });
            }
            puestos += 1;
        }
        if puestos < edificios {
            eprintln!("aviso: solo caben {puestos} edificios de {edificios}");
        }
        [ocupados, bocas]
    }

    /// Pone edificios, muros de un hueco sin cortar el paso a ninguna parte, y vallas en huecos
    /// libres.
    fn sortear(&mut self, edificios: usize, muros: usize, obstaculos: usize) {
        let mut azar = Azar::new();
        let inicio = {
            let [x, z] = self.inicio();
            (x as usize, z as usize)
        };
        let [ocupados, bocas] = self.edificar(edificios, &mut azar);
        let mut huecos: Vec<_> = (0..self.columnas * self.filas)
            .map(|i| (i % self.columnas, i / self.columnas))
            .filter(|h| *h != inicio && !ocupados.contains(h) && !bocas.contains(h))
            .filter(|&(c, f)| self.a_un_punto([c, f], [c + 1, f + 1]) >= CLAROS[0])
            .collect();
        azar.barajar(&mut huecos);
        let mut bloqueados = vec![false; self.columnas * self.filas];
        for (c, f) in ocupados {
            bloqueados[f * self.columnas + c] = true;
        }
        for (i, bloqueado) in bloqueados.iter_mut().enumerate() {
            let [x, z] = [i % self.columnas, i / self.columnas].map(|n| n as f32 + 0.5);
            let dentro = |p: &[f32; 2]| (p[0] - x).hypot(p[1] - z) < objetivos::RADIO;
            *bloqueado |= self.puntos.iter().any(dentro);
        }
        let mut puestos = 0;
        huecos.retain(|&(c, f)| {
            let i = f * self.columnas + c;
            if puestos < muros {
                bloqueados[i] = true;
                puestos += 1;
                if comunicados(&bloqueados, self.columnas, inicio) {
                    self.poner_hueco((c, f), Cuadro::Muro);
                    return false;
                }
                bloqueados[i] = false;
                puestos -= 1;
            }
            true
        });
        if puestos < muros {
            eprintln!("aviso: solo caben {puestos} muros de {muros}");
        }
        let d = self.divisiones;
        for &(c, f) in huecos.iter().take(obstaculos) {
            let (cols, fils) = (c * d..=(c + 1) * d - 1, f * d..=(f + 1) * d - 1);
            if azar.menor(2) == 0 {
                self.poner(cols, f * d + d / 2..=f * d + d / 2, Cuadro::Obstaculo);
            } else {
                self.poner(c * d + d / 2..=c * d + d / 2, fils, Cuadro::Obstaculo);
            }
        }
    }

    /// Por cada cuadro, si la nave puede llegar a tener el centro ahí.
    pub fn alcanzables(&self) -> Vec<bool> {
        let (ancho, largo) = (self.ancho(), self.largo());
        let [x, z] = self.inicio().map(|c| (c * self.divisiones as f32) as usize);
        let mut vistos = vec![false; ancho * largo];
        vistos[z * ancho + x] = true;
        let mut pendientes = vec![(x, z)];
        while let Some((x, z)) = pendientes.pop() {
            for (c, f) in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                if c < ancho && f < largo && !vistos[f * ancho + c] && self.sube((x, z), (c, f)) {
                    vistos[f * ancho + c] = true;
                    pendientes.push((c, f));
                }
            }
        }
        vistos
    }

    pub fn centro_de(&self, x: usize, z: usize) -> [f32; 2] {
        [x, z].map(|c| (c as f32 + 0.5) / self.divisiones as f32)
    }

    /// Altura a la que se está en un cuadro; infinita si un muro lo impide.
    fn apoyo_en(&self, x: usize, z: usize) -> f32 {
        self.apoyos[z * self.ancho() + x]
    }

    fn cabe(&self, x: usize, z: usize) -> bool {
        self.apoyo_en(x, z).is_finite()
    }

    /// Si se puede pasar de un cuadro al de al lado: los obstáculos se saltan.
    fn sube(&self, desde: (usize, usize), hasta: (usize, usize)) -> bool {
        let sube = self.apoyo_en(hasta.0, hasta.1) - self.apoyo_en(desde.0, desde.1);
        sube <= self.altura_obstaculo + 1e-4
    }

    /// Si un enemigo puede estar en un sitio.
    pub fn cabe_en(&self, sitio: [f32; 2]) -> bool {
        self.apoyo(sitio).is_finite()
    }

    /// Si un enemigo puede ir de un sitio a otro en línea recta.
    pub fn recto(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let pasos = ((a[0] - b[0]).hypot(a[1] - b[1]) / 0.1).ceil().max(1.0);
        let mut altura = self.tope(a, CUERPO);
        (1..=pasos as usize).all(|i| {
            let parte = i as f32 / pasos;
            let sitio = [0, 1].map(|e| a[e] + (b[e] - a[e]) * parte);
            let ahora = self.apoyo(sitio);
            let antes = std::mem::replace(&mut altura, ahora);
            altura - antes <= self.altura_obstaculo + 1e-4
        })
    }

    /// El cuadro más cercano a un sitio en el que puede estar un enemigo, a ser posible a la
    /// misma altura.
    fn cuadro_cerca(&self, sitio: [f32; 2]) -> Option<(usize, usize)> {
        let sitio = self.meter(sitio);
        // Al que vuela por encima de un edificio se le acercan lo que pueden.
        let ancho = self.ancho().max(self.largo()) as isize;
        (self.cuadro_a(sitio, 2))
            .or_else(|| self.cuadro_a(sitio, 6))
            .or_else(|| self.cuadro_a(sitio, ancho))
    }

    fn cuadro_a(&self, sitio: [f32; 2], radio: isize) -> Option<(usize, usize)> {
        let [x, z] = sitio.map(|c| (c * self.divisiones as f32) as isize);
        let mut mejor: Option<(f32, (usize, usize))> = None;
        let altura = self.tope(sitio, CUERPO).min(self.altura_bloque);
        for f in (z - radio).max(0)..=(z + radio).min(self.largo() as isize - 1) {
            for c in (x - radio).max(0)..=(x + radio).min(self.ancho() as isize - 1) {
                let (c, f) = (c as usize, f as usize);
                let [a, b] = self.centro_de(c, f);
                let lejos =
                    (a - sitio[0]).hypot(b - sitio[1]) + (self.apoyo_en(c, f) - altura).abs();
                if self.cabe(c, f) && mejor.is_none_or(|(d, _)| lejos < d) {
                    mejor = Some((lejos, (c, f)));
                }
            }
        }
        mejor.map(|(_, cuadro)| cuadro)
    }

    /// El camino más corto de un enemigo de un sitio a otro, de cuadro en cuadro y sin salir de
    /// donde se permita. Vacío si no lo hay.
    pub fn camino(
        &self,
        desde: [f32; 2],
        hasta: [f32; 2],
        permitido: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let cerca = |sitio| self.cuadro_cerca(sitio);
        let (Some(desde), Some(hasta)) = (cerca(desde), cerca(hasta)) else {
            return Vec::new();
        };
        // Se busca desde el final, y así cada cuadro sabe cuál es el siguiente.
        let (ancho, largo) = (self.ancho(), self.largo());
        let indice = |(x, z): (usize, usize)| z * ancho + x;
        let mut siguiente = vec![usize::MAX; ancho * largo];
        siguiente[indice(hasta)] = indice(hasta);
        let mut pendientes = std::collections::VecDeque::from([hasta]);
        while let Some((x, z)) = pendientes.pop_front() {
            if (x, z) == desde {
                break;
            }
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && siguiente[indice(vecino)] == usize::MAX
                    && self.cabe(c, f)
                    && self.sube(vecino, (x, z))
                    && permitido(self.centro_de(c, f))
                {
                    siguiente[indice(vecino)] = indice((x, z));
                    pendientes.push_back(vecino);
                }
            }
        }
        let mut camino = Vec::new();
        let mut i = indice(desde);
        while siguiente[i] != usize::MAX {
            camino.push(self.centro_de(i % ancho, i / ancho));
            if i == indice(hasta) {
                return camino;
            }
            i = siguiente[i];
        }
        Vec::new()
    }

    /// El camino de un enemigo al sitio más cercano que lo oculte de un peligro, sin acercarse
    /// mucho a él si puede evitarlo. Si no hay ninguno, al más alejado del peligro.
    pub fn refugio(
        &self,
        desde: [f32; 2],
        peligro: [f32; 2],
        alcance: f32,
        oculto: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let apoyos = &self.apoyos;
        let Some(desde) = self.cuadro_cerca(desde) else {
            return Vec::new();
        };
        let (ancho, largo) = (self.ancho(), self.largo());
        let indice = |(x, z): (usize, usize)| z * ancho + x;
        let lejos = |(x, z): (usize, usize)| {
            let [a, b] = self.centro_de(x, z);
            (a - peligro[0]).hypot(b - peligro[1])
        };
        let alcance = (alcance * self.divisiones as f32) as usize;
        let prudente = lejos(desde) * 0.6;
        let mut anterior = vec![usize::MAX; ancho * largo];
        anterior[indice(desde)] = indice(desde);
        let mut pendientes = std::collections::VecDeque::from([(desde, 0)]);
        let (mut elegido, mut expuesto, mut ultimo) = (None, None, desde);
        while let Some(((x, z), pasos)) = pendientes.pop_front() {
            // Mirar si se ve es lento: basta con uno de cada cuatro cuadros.
            if x % 2 == 0 && z % 2 == 0 {
                let cerca = lejos((x, z)) < prudente;
                if !(cerca && expuesto.is_some()) && oculto(self.centro_de(x, z)) {
                    if !cerca {
                        elegido = Some((x, z));
                        break;
                    }
                    expuesto = Some((x, z));
                }
            }
            if lejos((x, z)) > lejos(ultimo) {
                ultimo = (x, z);
            }
            if pasos == alcance {
                continue;
            }
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && anterior[indice(vecino)] == usize::MAX
                    && self.cabe(c, f)
                    && apoyos[indice(vecino)] - apoyos[indice((x, z))]
                        <= self.altura_obstaculo + 1e-4
                    && (lejos(vecino) > PEGADO || lejos(vecino) > lejos((x, z)))
                {
                    anterior[indice(vecino)] = indice((x, z));
                    pendientes.push_back((vecino, pasos + 1));
                }
            }
        }
        let mut i = indice(elegido.or(expuesto).unwrap_or(ultimo));
        let mut camino = Vec::new();
        while i != indice(desde) {
            camino.push(self.centro_de(i % ancho, i / ancho));
            i = anterior[i];
        }
        // Primero al centro de donde está: pegado a una esquina quizá no pueda ir recto al siguiente.
        camino.push(self.centro_de(desde.0, desde.1));
        camino.reverse();
        camino
    }

    /// Un paseo de un enemigo a un sitio al azar de los que alcanza sin salir de donde se permita, de
    /// los más alejados. Vacío si no puede ir a ninguno.
    pub fn paseo(
        &self,
        desde: [f32; 2],
        azar: &mut Azar,
        permitido: impl Fn([f32; 2]) -> bool,
    ) -> Vec<[f32; 2]> {
        let Some(desde) = self.cuadro_cerca(desde) else {
            return Vec::new();
        };
        let (ancho, largo) = (self.ancho(), self.largo());
        let mut anterior = std::collections::HashMap::from([(desde, desde)]);
        // Por orden de lo que se tarda en llegar.
        let mut vistos = vec![desde];
        let mut i = 0;
        while let Some(&(x, z)) = vistos.get(i) {
            i += 1;
            for vecino in [
                (x.wrapping_sub(1), z),
                (x + 1, z),
                (x, z.wrapping_sub(1)),
                (x, z + 1),
            ] {
                let (c, f) = vecino;
                if c < ancho
                    && f < largo
                    && !anterior.contains_key(&vecino)
                    && self.cabe(c, f)
                    && self.sube((x, z), vecino)
                    && permitido(self.centro_de(c, f))
                {
                    anterior.insert(vecino, (x, z));
                    vistos.push(vecino);
                }
            }
        }
        // Uno de la mitad más lejana.
        let mitad = vistos.len() / 2;
        let elegido = mitad + (azar.parte() * (vistos.len() - mitad) as f32) as usize;
        let mut cuadro = vistos[elegido.min(vistos.len() - 1)];
        let mut camino = Vec::new();
        while cuadro != desde {
            camino.push(self.centro_de(cuadro.0, cuadro.1));
            cuadro = anterior[&cuadro];
        }
        let centro = self.centro_de(desde.0, desde.1);
        if !camino.is_empty() && permitido(centro) {
            camino.push(centro);
        }
        camino.reverse();
        camino
    }

    /// Si hay sitios donde cabría la nave pero a los que no puede llegar.
    pub fn aislados(&self) -> bool {
        let vistos = self.alcanzables();
        (0..vistos.len()).any(|i| !vistos[i] && self.cabe(i % self.ancho(), i / self.ancho()))
    }
}

/// Lee "5", "3-8", "5.2" o "5.2-6.1" como un tramo de cuadros. "5" es el hueco 5 entero y
/// "5.2", el segundo cuadro del hueco 5.
fn leer_tramo(texto: &str, divisiones: usize) -> Option<RangeInclusive<usize>> {
    let leer = |texto: &str| {
        let (hueco, cuadro) = match texto.split_once('.') {
            Some((hueco, cuadro)) => (hueco, Some(cuadro.parse::<usize>().ok()?)),
            None => (texto, None),
        };
        let base = hueco
            .parse::<usize>()
            .ok()?
            .checked_sub(1)?
            .checked_mul(divisiones)?;
        match cuadro {
            None => Some((base, base + divisiones - 1)),
            Some(n) => (1..=divisiones)
                .contains(&n)
                .then(|| (base + n - 1, base + n - 1)),
        }
    };
    let (desde, hasta) = texto.split_once('-').unwrap_or((texto, texto));
    let (desde, hasta) = (leer(desde)?.0, leer(hasta)?.1);
    (desde <= hasta).then_some(desde..=hasta)
}

/// Si se puede ir de un hueco libre a todos los demás.
fn comunicados(bloqueados: &[bool], columnas: usize, inicio: (usize, usize)) -> bool {
    let filas = bloqueados.len() / columnas;
    let mut vistos = bloqueados.to_vec();
    vistos[inicio.1 * columnas + inicio.0] = true;
    let mut pendientes = vec![inicio];
    while let Some((x, z)) = pendientes.pop() {
        for (c, f) in [
            (x.wrapping_sub(1), z),
            (x + 1, z),
            (x, z.wrapping_sub(1)),
            (x, z + 1),
        ] {
            if c < columnas && f < filas && !vistos[f * columnas + c] {
                vistos[f * columnas + c] = true;
                pendientes.push((c, f));
            }
        }
    }
    vistos.iter().all(|v| *v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mates::{largo, por, resta, suma};

    fn con(mapa: &str) -> Result<Tablero, String> {
        let config = Config {
            columnas: 9,
            filas: 7,
            con_obstaculos: true,
            ..Config::default().con_mapa()
        };
        Tablero::new(&config, Some(mapa))
    }

    #[test]
    fn las_aristas_perfilan_los_muros_y_los_edificios_sin_juntas() {
        let config = Config {
            columnas: 9,
            filas: 9,
            con_obstaculos: true,
            ..Config::default().con_mapa()
        };
        let aristas = |mapa: &str| Tablero::new(&config, Some(mapa)).unwrap().aristas();
        assert!(aristas("").is_empty());
        // Un bloque, sea como sea de grande, tiene las doce de una caja.
        for (mapa, [x, y, z]) in [
            ("3,3", [1.0, config.altura_muros, 1.0]),
            ("2-4,2-3", [3.0, config.altura_muros, 2.0]),
        ] {
            let todas = aristas(mapa);
            assert_eq!(todas.len(), 12, "{mapa}");
            let total: f32 = todas.iter().map(|[a, b]| largo(resta(*b, *a))).sum();
            assert!((total - 4.0 * (x + y + z)).abs() < 1e-2, "{mapa} {total}");
        }
        // Dos bloques que solo se tocan por una esquina: ahí comparten una de las de pie, y
        // las cuatro parejas que quedan en línea son una sola.
        assert_eq!(aristas("2,2\n3,3").len(), 19);
    }

    #[test]
    fn todas_las_aristas_de_los_niveles_estan_en_el_borde_de_algo() {
        let config = Config::default().con_mapa();
        for _ in 0..5 {
            let t = Tablero::new(&config, None).unwrap();
            for [a, b] in t.aristas() {
                let medio = por(suma(a, b), 0.5);
                // Alrededor hay algo macizo y algo que no lo es.
                let cerca = |i: usize| {
                    let lado = |n: usize| if i >> n & 1 == 1 { 0.01 } else { -0.01 };
                    t.choca(suma(medio, [lado(0), lado(1), lado(2)]))
                };
                let macizos = (0..8).filter(|i| cerca(*i)).count();
                assert!((1..8).contains(&macizos), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn alcanza_lo_mismo_que_yendo_pasito_a_pasito() {
        let config = Config {
            con_obstaculos: true,
            ..Config::default().con_mapa()
        };
        let t = Tablero::new(&config, None).unwrap();
        let mut azar = Azar::new();
        let mut dan = 0;
        for _ in 0..3000 {
            let sitio = |azar: &mut Azar| {
                [
                    azar.parte() * 30.0 - 5.0,
                    azar.parte() * 18.0,
                    azar.parte() * 90.0 - 5.0,
                ]
            };
            let (a, b) = (sitio(&mut azar), sitio(&mut azar));
            let (lejos, rumbo) = (largo(resta(b, a)), crate::mates::unitario(resta(b, a)));
            let da = t.alcanza(a, rumbo, lejos);
            let hasta = da.unwrap_or(lejos);
            // Hasta ahí no hay nada, salvo lo que se roce en una esquina.
            let en = |d: f32| suma(a, por(rumbo, d));
            let choca = (0..(hasta / 0.01) as usize)
                .filter(|i| t.choca(en(*i as f32 * 0.01)) && hasta - *i as f32 * 0.01 > 0.02)
                .count();
            assert!(choca == 0, "{a:?} {b:?} {da:?}: {choca}");
            if let Some(d) = da {
                dan += 1;
                // Puede rozar una esquina en menos de lo que mide un pasito: se mira también al lado.
                let al_lado = |p: V3| {
                    [-0.002, 0.0, 0.002].into_iter().any(|x| {
                        [-0.002, 0.0, 0.002]
                            .iter()
                            .any(|z| t.choca(suma(p, [x, 0.0, *z])))
                    })
                };
                let cerca = (-20..20).any(|i| al_lado(en(d + i as f32 * 0.0005)));
                assert!(cerca, "{a:?} {b:?} {d}");
            }
        }
        assert!(dan > 1000, "{dan}");
    }

    #[test]
    fn lee_huecos_y_cuadros() {
        let t = con("# nota\nvelocidad = 3\n1-2,1 o9.2-9.4,7.3\n").unwrap();
        let cuenta = |que| {
            (0..45 * 35)
                .filter(|i| t.cuadro(i % 45, i / 45) == que)
                .count()
        };
        assert_eq!((cuenta(Cuadro::Muro), cuenta(Cuadro::Obstaculo)), (50, 3));
        assert_eq!(t.cuadro(9, 4), Cuadro::Muro);
        assert_eq!(t.cuadro(41, 32), Cuadro::Obstaculo);
    }

    #[test]
    fn rechaza_mapas_no_validos() {
        for mapa in [
            "10,1", "1,8", "0,1", "1", "3-2,1", "1.6,1", "1.0,1", "x1,1", "5,4", "o5.3,4.3",
        ] {
            assert!(con(mapa).is_err(), "{mapa}");
        }
        assert!(con("\n10,1").unwrap_err().contains("línea 2"));
    }

    #[test]
    fn sin_activarlos_no_hay_obstaculos_ni_en_el_mapa_ni_al_azar() {
        for mapa in [Some(include_str!("../levels/default/mapa1.txt")), None] {
            let cuantos = |con_obstaculos| {
                let config = Config {
                    columnas: 60,
                    filas: 240,
                    con_obstaculos,
                    objetivos: false,
                    ..Config::default().con_mapa()
                };
                let t = Tablero::new(&config, mapa).unwrap();
                assert!(!t.aislados());
                let hay = |que| t.cuadros.iter().filter(|c| **c == que).count();
                (hay(Cuadro::Obstaculo), hay(Cuadro::Muro))
            };
            let ((ninguno, muros), (varios, iguales)) = (cuantos(false), cuantos(true));
            assert!(ninguno == 0 && varios > 0 && muros == iguales && muros > 0);
        }
        assert!(!Config::default().con_obstaculos);
    }

    #[test]
    fn se_llega_a_todas_partes_en_todos_los_niveles_y_cada_edificio_tiene_su_tunel() {
        // Las pruebas se ejecutan en la carpeta del proyecto, donde están los mapas.
        for (serie, total) in [("levels/default", 11), ("levels/theHunt", 6)] {
            let args = ["--plantilla", serie, "--laberinto", "1"].map(str::to_owned);
            let niveles = Config::leer("", &args, |mapa| {
                std::fs::read_to_string(mapa).map_err(|e| format!("{mapa}: {e}"))
            });
            let niveles = niveles.unwrap();
            let ficha = std::fs::read_to_string(format!("{serie}/README.md")).unwrap();
            assert_eq!(niveles.len(), total);
            let mut antes = 0;
            for (i, (config, texto)) in niveles.into_iter().enumerate() {
                let (mapa, texto) = (&config.mapa, texto.unwrap());
                let t = Tablero::new(&config, Some(&texto)).unwrap();
                comprobar(mapa, &texto, &t);
                let clases = config.clases.each_ref().map(|c| c.cuantos);
                let cuantos = clases.iter().sum();
                // La ficha de los niveles dice los mismos.
                let [a, b, c, f, g, h, p, q] = clases;
                let fila = format!(
                    "| {} | {a} | {b} | {h} | {p} | {q} | {c} | {f} | {g} | {cuantos} |",
                    i + 1
                );
                assert!(ficha.contains(&fila), "{fila}");
                // Cada nivel tiene más enemigos que el anterior, y caben todos. El 6 de la
                // primera serie tiene menos, pero más duros. Las torres salen en todos.
                assert_eq!([f, g], [10, 6]);
                // Es una cubierta cuatro veces más larga que ancha, se sale de la proa y hay un punto en cada tramo.
                assert_eq!(t.filas, 4 * t.columnas);
                assert_eq!(t.inicio()[1], 3.5);
                let tramos: Vec<_> = (t.puntos.iter())
                    .map(|p| p[1] as usize / t.columnas)
                    .collect();
                assert_eq!(tramos, [0, 1, 2, 3], "{mapa}");
                assert!(
                    cuantos > antes || mapa == "levels/default/mapa6.txt",
                    "{mapa}"
                );
                antes = cuantos;
                let de_fuera = config.torres_fuera + config.cohetes.fuera;
                let total = crate::mundo::Mundo::new(&config, t).total_enemigos;
                assert_eq!(total, cuantos + de_fuera);
            }
        }
    }

    fn comprobar(mapa: &str, texto: &str, t: &Tablero) {
        assert!(!t.aislados(), "{mapa}");
        // De todas partes se puede volver a la salida: nadie se queda encerrado al caer.
        let inicio = t.inicio().map(|c| (c * t.divisiones as f32) as usize);
        let (ancho, largo) = (t.ancho(), t.largo());
        let mut vuelve = vec![false; ancho * largo];
        vuelve[inicio[1] * ancho + inicio[0]] = true;
        let mut pendientes = vec![(inicio[0], inicio[1])];
        while let Some((x, z)) = pendientes.pop() {
            for (c, f) in [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)] {
                if !vuelve[f * ancho + c] && t.cabe(c, f) && t.sube((c, f), (x, z)) {
                    vuelve[f * ancho + c] = true;
                    pendientes.push((c, f));
                }
            }
        }
        let encerrado = (0..vuelve.len()).any(|i| !vuelve[i] && t.cabe(i % ancho, i / ancho));
        assert!(!encerrado, "{mapa}");
        // Cada edificio tiene su túnel, que se recorre volando de una punta a la otra.
        let trozo = |p: &str| {
            let (c, f) = p.split_once(',')?;
            Some((leer_tramo(c, 1)?, leer_tramo(f, 1)?))
        };
        let trozos = || texto.split_whitespace();
        let edificios: Vec<_> = (trozos())
            .filter_map(|p| trozo(p.strip_prefix('b')?))
            .collect();
        let accesos: Vec<_> = (trozos())
            .filter_map(|p| Some((&p[..1], trozo(p.strip_prefix(['<', '>', '^', 'v'])?)?)))
            .collect();
        assert!(
            edificios.len() >= 3 && accesos.len() == edificios.len(),
            "{mapa}"
        );
        for (flecha, (cols, fils)) in accesos {
            let medio = |r: &RangeInclusive<usize>| (r.start() + r.end() + 1) as f32 / 2.0;
            // Justo pasada la boca.
            let desde = match flecha {
                "<" => [*cols.start() as f32 - 0.5, medio(&fils)],
                ">" => [*cols.end() as f32 + 1.5, medio(&fils)],
                "^" => [medio(&cols), *fils.start() as f32 - 0.5],
                _ => [medio(&cols), *fils.end() as f32 + 1.5],
            };
            let salidas = salidas(t, desde);
            assert!(salidas >= 2, "{mapa} {flecha}{cols:?},{fils:?}: {salidas}");
        }
    }

    /// Las bocas de un túnel a las que se llega volando desde un punto de dentro.
    fn salidas(t: &Tablero, desde: [f32; 2]) -> usize {
        // De medio en medio hueco, a media altura del túnel.
        let alto = t.altura_tunel / 2.0;
        let sitio =
            |(a, b): (i32, i32)| [desde[0] + a as f32 / 2.0, alto, desde[1] + b as f32 / 2.0];
        let en = |p: (i32, i32)| {
            let [x, _, z] = sitio(p);
            let d = t.divisiones as f32;
            let dentro = x > 0.0 && z > 0.0 && x < t.columnas as f32 && z < t.filas as f32;
            dentro.then(|| t.cuadro((x * d) as usize, (z * d) as usize))
        };
        let vuela = |p: (i32, i32)| !t.choca_bola(sitio(p), crate::nave::CASCO);
        let lados = |(a, b): (i32, i32)| [(a - 1, b), (a + 1, b), (a, b - 1), (a, b + 1)];
        let dentro = |p| matches!(en(p), Some(Cuadro::Tunel(_)));
        assert!(dentro((0, 0)) && vuela((0, 0)), "{desde:?}");
        let (mut vistos, mut fuera) = (vec![(0, 0)], Vec::new());
        let mut i = 0;
        while i < vistos.len() {
            for otro in lados(vistos[i]) {
                if vuela(otro) && !vistos.contains(&otro) {
                    if dentro(otro) {
                        vistos.push(otro);
                    } else {
                        fuera.push(otro);
                    }
                }
            }
            i += 1;
        }
        // Las bocas, juntando los puntos seguidos.
        let mut bocas = 0;
        while let Some(una) = fuera.pop() {
            bocas += 1;
            let mut juntos = vec![una];
            while let Some((a, b)) = juntos.pop() {
                fuera.retain(|(c, d)| {
                    let cerca = (a - c).abs() <= 1 && (b - d).abs() <= 1;
                    if cerca {
                        juntos.push((*c, *d));
                    }
                    !cerca
                });
            }
        }
        bocas
    }

    #[test]
    fn el_azar_no_encierra_a_nadie() {
        for _ in 0..20 {
            let config = Config {
                columnas: 12,
                filas: 12,
                bloqueados: 50,
                obstaculos: 10,
                con_obstaculos: true,
                edificios: 0,
                ..Config::default().con_mapa()
            };
            let t = Tablero::new(&config, None).unwrap();
            assert!(!t.aislados());
            assert_eq!(
                t.cuadros.iter().filter(|c| **c == Cuadro::Muro).count(),
                50 * 25
            );
            assert_eq!(
                t.cuadros
                    .iter()
                    .filter(|c| **c == Cuadro::Obstaculo)
                    .count(),
                50
            );
        }
    }

    #[test]
    fn los_edificios_al_azar_tienen_un_tunel_y_no_encierran_a_nadie() {
        for (lado, edificios) in [(20, 4), (20, 12), (40, 40), (3, 4), (6, 1)] {
            for divisiones in [1, 3, 5] {
                let config = Config {
                    columnas: lado,
                    filas: lado,
                    divisiones,
                    bloqueados: lado,
                    edificios,
                    ..Config::default().con_mapa()
                };
                let t = Tablero::new(&config, None).unwrap();
                assert!(!t.aislados(), "{lado} {divisiones}");
                let hay = |cuadro| t.cuadros.contains(&cuadro);
                assert_eq!(hay(Cuadro::Bloque) || hay(Cuadro::Tunel(true)), lado >= 20);
                assert_eq!(hay(Cuadro::Tunel(true)), lado >= 20);
                // La nave cabe por todos: cada hueco con túnel lo es entero, y al lado hay otro.
                for i in 0..lado * lado {
                    let sitio = [i % lado, i / lado].map(|n| n as f32 + 0.5);
                    let [c, f] = [i % lado, i / lado].map(|n| n * divisiones + divisiones / 2);
                    if t.cuadro(c, f) == Cuadro::Tunel(true) {
                        let centro = [sitio[0], 1.5, sitio[1]];
                        assert!(!t.choca_bola(centro, crate::nave::CASCO), "{sitio:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn un_tunel_siempre_tiene_techo() {
        let config = Config {
            altura_muros: 0.8,
            altura_tuneles: 6.0,
            ..Config::default().con_mapa()
        };
        let t = Tablero::new(&config, Some("")).unwrap();
        let [tunel, techo] = t.con_techo(t.altura_muro);
        assert!(tunel < techo);
    }

    #[test]
    fn el_casco_que_asoma_por_la_cubierta_para_los_disparos_y_cierra_el_paso_sin_encerrar_nada() {
        let mut asoman = 0;
        for capital in crate::capitales::CAPITALES {
            for [columnas, filas] in [[20, 80], [30, 120], [60, 240]] {
                let mut config = Config {
                    columnas,
                    filas,
                    ..Config::default()
                };
                config.poner_capital(capital);
                let mut t = Tablero::new(&config, Some("")).unwrap();
                t.rodear(&config);
                let chapa = t.fuera.as_ref().unwrap().chapa.clone();
                let (ancho, llega) = (t.ancho(), t.alcanzables());
                let suyos =
                    (0..t.cuadros.len()).filter(|i| matches!(t.cuadros[*i], Cuadro::Casco(_)));
                for i in suyos {
                    asoman += 1;
                    let [x, z] = t.centro_de(i % ancho, i / ancho);
                    let alto = chapa.asoma([x, z]);
                    // Desde arriba se da en él, y no en la cubierta; y a ras, tampoco se pasa.
                    let da = t.alcanza([x, 9.0, z], [0.0, -1.0, 0.0], 20.0).unwrap();
                    assert!(
                        (9.0 - da - alto).abs() < 0.05,
                        "{capital:?} {x} {z} {da} {alto}"
                    );
                    let rasa = (1..20)
                        .map(|n| 0.1 * n as f32)
                        .find(|y| chapa.dentro([x, *y, z]));
                    let punto = [x, rasa.unwrap(), z];
                    assert!(t.choca(punto), "{capital:?} {punto:?}");
                    assert!(!t.cabe_en([x, z]) && !llega[i], "{capital:?} {x} {z}");
                    assert!((t.debajo([x, 9.0, z]) - alto).abs() < 0.05);
                }
                // Lo que sale de los hangares tiene el paso libre, y la nave también.
                assert_eq!(t.tope(t.inicio(), CUERPO), 0.0);
                for hangar in &t.hangares {
                    let mut suyos = t.en_rectangulo(hangar.con_su_salida());
                    assert!(suyos.all(|i| !matches!(t.cuadros[i], Cuadro::Casco(_))));
                }
            }
        }
        assert!(asoman > 1000, "{asoman}");
    }

    #[test]
    fn encuentra_el_camino_rodeando_los_muros() {
        let t = con("4,2-7").unwrap();
        let (a, b) = ([1.5, 5.5], [7.5, 5.5]);
        assert!(!t.recto(a, b) && t.recto(a, [1.5, 0.5]));
        let camino = t.camino(a, b, |_| true);
        assert!(camino.iter().any(|[x, z]| *x > 3.0 && *x < 4.0 && *z < 1.0));
        assert!(camino.iter().all(|p| t.cabe_en(*p)));
        assert_eq!(camino.last(), Some(&b));
        assert!(t.camino(a, b, |[x, _]| x < 5.0).is_empty());
        assert!(con("4,1-7").unwrap().camino(a, b, |_| true).is_empty());
    }

    #[test]
    fn avisa_de_zonas_cerradas() {
        assert!(con("2,1-7").unwrap().aislados());
        // Por un paso de dos cuadros no cabe; por uno de tres, sí.
        assert!(con("2,1-6 2,7.1-7.3").unwrap().aislados());
        assert!(!con("2,1-6 2,7.1-7.2").unwrap().aislados());
    }
}
