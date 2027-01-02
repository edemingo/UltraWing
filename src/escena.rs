//! Cámara y dibujo en 3D con OpenGL.

use crate::aerodeslizador;
use crate::armas::{Arma, COLOR_BOMBAS, Premio};
use crate::atencion::{Atencion, Senal};
use crate::casco::{self, Casco, Plano};
use crate::caza::TAMANO as TAMANO_DEL_CAZA;
use crate::caza::piezas::{Pieza as PiezaDeCaza, Triangulo as TrianguloDeCaza};
use crate::caza::{self, dagger};
use crate::cohetes;
use crate::config::Config;
use crate::corbetas;
use crate::cuerpo::Cuerpo;
use crate::danos::{self, Cuadro, Danos, Herida, Heridas, postura};
use crate::enemigos::{Enemigo, se_ven};
use crate::fichas::Ficha;
use crate::flota::{self, Flota, Postura, Rota, Rotor};
use crate::gravedad::{ARRIBA, Base};
use crate::hangares::{Brillo, Hangar};
use crate::huella::Ventana;
use crate::mates::*;
use crate::mecha::{
    self, Hechura, Mecha,
    piezas::{Pieza as PiezaDeMecha, Tono as DelMecha},
    pilotables,
};
use crate::mundo::{self, ALTURA_DIANA, Disparo, Explosion, Mira, Mundo, RADIO, RADIO_DIANA};
use crate::nave::{ENDEREZA, MECHAS, MODELOS, TAMANO, ladeo_de};
use crate::objetivos::{self, Meta};
use crate::tablero::Tablero;
use crate::torre::Torre;
use crate::torre::piezas::{self as de_torre, Pieza as PiezaDeTorre, Tono as DeLaTorre};
use crate::torre::piezas_de_cohetes;
use crate::viaje::Viaje;
use eframe::egui::{self, Pos2, Rect, vec2};
use eframe::egui_glow::{CallbackFn, ShaderVersion};
use eframe::glow::{self, HasContext};
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

/// Grados que se ven en vertical, como poco y como mucho. Con menos, la mira se saldría de la
/// ventana; con más, los bordes se deforman demasiado.
pub const APERTURA_MIN: f32 = 55.0;
pub const APERTURA_MAX: f32 = 100.0;
/// Lo que acerca la mira de una torreta.
const APERTURA_DE_MIRA: f32 = 15.0;
/// Grados que cambia con cada paso de la rueda, y rapidez con la que llega a ellos.
const PASO_RUEDA: f32 = 5.0;
const ABRIR: f32 = 12.0;
/// Radianes que mira la cámara por debajo de la mira, y huecos a los que sigue a la nave.
const INCLINACION: f32 = 0.12;
const DISTANCIA: f32 = 3.6;
/// Lo más que se acerca para que un muro no lo tape.
const CERCA: f32 = 1.2;
/// Altura sobre el centro de la nave del punto al que mira.
const ENCIMA: f32 = 0.55;
/// Rapidez con la que la cámara se pone detrás de la mira, y lo más que se separa de ella.
const ALCANZAR: f32 = 7.0;
const SEPARACION: f32 = 0.35;
/// Radianes sobre el horizonte hasta los que baja y sube la mira.
const ALZA_MAX: f32 = 1.25;
/// Con las bombas, lo más que se inclina de más la cámara, y lo abajo que deja el sitio en el que se
/// verán estallar, de 0, en el centro de la ventana, a 1, en el borde.
const INCLINAR: f32 = 0.8;
const ABAJO: f32 = 0.61;
/// Lo que baja entonces el encuadre, en huecos: la nave sube en la ventana, y el visor se separa de ella.
const BAJADA: f32 = 0.6;
/// Huecos hasta los que se busca lo que hay en la mira, y hasta los que se ve: de punta a punta de la nave
/// más larga.
const APUNTA: f32 = 200.0;
/// Lo mismo, desde la Super Corbeta, que va por fuera.
const APUNTA_DE_LEJOS: f32 = 450.0;
const LEJOS: [f32; 2] = [0.03, 800.0];

/// La mira y la cámara que la sigue por detrás de la nave.
pub struct Camara {
    /// Hacia dónde tiene lo alto: lo mismo que la nave. Los ángulos se cuentan desde ella.
    pub base: Base,
    /// Lo que queda de ladeada al empezar la escena final.
    ladeo: f32,
    /// Hacia dónde apunta la mira, en horizontal: es el frente de la nave.
    pub frente: f32,
    /// Ángulo de la mira sobre el horizonte.
    pub alza: f32,
    /// Hacia dónde mira la cámara, que llega un poco después.
    giro: f32,
    distancia: f32,
    ojo: V3,
    /// Grados que se ven en vertical, y los que se han pedido con la rueda.
    apertura: f32,
    pedida: f32,
    /// Radianes que se inclina de más para ver estallar las bombas.
    de_mas: f32,
    /// Lo que baja el encuadre con las bombas, para que la nave quede más arriba.
    bajada: f32,
}

impl Camara {
    pub fn new(apertura: f32) -> Self {
        Self {
            base: Base::RECTA,
            ladeo: 0.0,
            apertura,
            pedida: apertura,
            de_mas: 0.0,
            bajada: 0.0,
            frente: 0.0,
            alza: 0.0,
            giro: 0.0,
            distancia: DISTANCIA,
            ojo: [0.0; 3],
        }
    }

    /// Se pone detrás de una nave que mira hacia un lado.
    pub fn mirar(&mut self, rumbo: f32) {
        (self.frente, self.giro, self.alza) = (rumbo, rumbo, 0.0);
    }

    /// Mueve la mira con el ratón, en píxeles.
    pub fn apuntar(&mut self, raton: egui::Vec2, sensibilidad: f32) {
        let giro = raton * 0.0022 * sensibilidad;
        self.frente += giro.x;
        self.alza = (self.alza - giro.y).clamp(-ALZA_MAX, ALZA_MAX);
    }

    /// Abre o cierra lo que se ve, en pasos de la rueda: hacia arriba se cierra.
    pub fn abrir(&mut self, pasos: f32) {
        self.pedida = (self.pedida - pasos * PASO_RUEDA).clamp(APERTURA_MIN, APERTURA_MAX);
    }

    /// Lo mismo, para un artillero: su mira acerca mucho más.
    pub fn abrir_la_mira(&mut self, pasos: f32) {
        self.pedida = (self.pedida - pasos * PASO_RUEDA).clamp(APERTURA_DE_MIRA, APERTURA_MAX);
    }

    /// Lo que se ve, en veces lo que se ve de serie: cuanto más cerca, más despacio gira.
    pub fn cerca(&self) -> f32 {
        (self.apertura / 75.0).min(1.0)
    }

    /// Se pone en los ojos del artillero: mira justo a donde apuntan sus cañones.
    pub fn en_primera(&mut self, ojo: V3, [frente, alza]: [f32; 2], segundos: f32) {
        self.apertura = self.pedida + (self.apertura - self.pedida) * (-ABRIR * segundos).exp();
        (self.frente, self.giro, self.alza) = (frente, frente, alza);
        (self.base, self.ojo, self.ladeo) = (Base::RECTA, ojo, 0.0);
        (self.de_mas, self.bajada) = (-INCLINACION, 0.0);
    }

    /// Grados que se ven en vertical, sin contar lo que falte por abrir o cerrar.
    pub fn apertura_pedida(&self) -> f32 {
        self.pedida
    }

    /// Tangente de medio ángulo de visión en vertical.
    fn tangente(&self) -> f32 {
        (self.apertura.to_radians() / 2.0).tan()
    }

    /// Se inclina lo justo para que se vea un sitio, o deja de hacerlo. Va antes de `seguir`.
    pub fn asomarse(&mut self, a: Option<V3>, segundos: f32) {
        let falta = a.map_or(0.0, |a| {
            let [x, y, z] = self.base.traer(resta(a, self.ojo));
            let baja = (-y).atan2(x.hypot(z));
            baja - (ABAJO * self.tangente()).atan() - (INCLINACION - self.alza)
        });
        let falta = falta.clamp(0.0, INCLINAR);
        let queda = (-ALCANZAR * segundos).exp();
        self.de_mas = falta + (self.de_mas - falta) * queda;
        let bajada = if a.is_some() { BAJADA } else { 0.0 };
        self.bajada = bajada + (self.bajada - bajada) * queda;
    }

    /// Hacia dónde mira, sin contar lo que se inclina.
    pub fn frente_llano(&self) -> V3 {
        let [x, z] = mundo::hacia(self.giro);
        self.base.hacia([x, 0.0, z])
    }

    /// Su derecha, para saber por qué lado se oye algo.
    pub fn derecha(&self) -> V3 {
        let [x, z] = mundo::hacia(self.frente);
        self.base.hacia([-z, 0.0, x])
    }

    /// Vuelve a contar sus ángulos desde la cubierta, sin dejar de mirar a donde mira.
    pub fn enderezar(&mut self) {
        let [derecha, _, adelante] = self.ejes();
        let [x, y, z] = adelante;
        self.giro = x.atan2(-z);
        self.alza = y.clamp(-1.0, 1.0).asin() + INCLINACION;
        self.ladeo = ladeo_de(self.giro, adelante, derecha);
        (self.base, self.de_mas) = (Base::RECTA, 0.0);
    }

    /// Dónde está y un punto al que mira.
    pub fn vista(&self) -> (V3, V3) {
        (self.ojo, suma(self.ojo, por(self.ejes()[2], 12.0)))
    }

    /// La pone como diga otro, sin seguir a la nave.
    pub fn enfocar(&mut self, (ojo, blanco): (V3, V3), apertura: f32, segundos: f32) {
        let [x, y, z] = unitario(resta(blanco, ojo));
        (self.ojo, self.de_mas, self.bajada) = (ojo, 0.0, 0.0);
        self.ladeo *= (-ENDEREZA * segundos).exp();
        self.giro = x.atan2(-z);
        self.alza = y.clamp(-1.0, 1.0).asin() + INCLINACION;
        self.apertura = apertura + (self.apertura - apertura) * (-3.0 * segundos).exp();
    }

    /// Se coloca detrás de la nave sin meterse en los muros.
    pub fn seguir(&mut self, centro: V3, tablero: &Tablero, segundos: f32) {
        self.apertura = self.pedida + (self.apertura - self.pedida) * (-ABRIR * segundos).exp();
        let falta = self.frente - self.giro;
        let queda = (falta * (-ALCANZAR * segundos).exp()).clamp(-SEPARACION, SEPARACION);
        self.giro = self.frente - queda;
        let objetivo = suma(centro, por(self.base.arriba(), ENCIMA - self.bajada));
        let atras = por(self.direccion(-self.inclinacion()), -1.0);
        // Nunca se mete en un muro. Si uno tapa a la nave, se acerca hasta que se vea, pero
        // sin saltos.
        let cabe = mundo::despejado(tablero, objetivo, atras, DISTANCIA);
        let se_ve = |d: f32| {
            let hasta = resta(suma(objetivo, por(atras, d)), centro);
            mundo::despejado(tablero, centro, unitario(hasta), largo(hasta)) >= largo(hasta)
        };
        let mut buena = cabe;
        while buena > CERCA && !se_ve(buena) {
            buena -= 0.1;
        }
        let queda = (self.distancia - buena) * (-ALCANZAR * segundos).exp();
        self.distancia = (buena + queda).min(cabe);
        self.ojo = suma(objetivo, por(atras, self.distancia));
    }

    /// Radianes que mira hacia abajo la cámara, que acompaña a la mira.
    fn inclinacion(&self) -> f32 {
        INCLINACION - self.alza + self.de_mas
    }

    /// Hacia donde mira la cámara, con otro ángulo sobre el horizonte.
    fn direccion(&self, alza: f32) -> V3 {
        let ([x, z], (s, c)) = (mundo::hacia(self.giro), alza.sin_cos());
        self.base.hacia([x * c, s, z * c])
    }

    /// Derecha, arriba y adelante.
    fn ejes(&self) -> [V3; 3] {
        let [x, z] = mundo::hacia(self.giro);
        let adelante = self.direccion(-self.inclinacion());
        let derecha = self.base.hacia([-z, 0.0, x]);
        let arriba = vectorial(derecha, adelante);
        if self.ladeo == 0.0 {
            return [derecha, arriba, adelante];
        }
        let (s, c) = self.ladeo.sin_cos();
        let derecha = suma(por(derecha, c), por(arriba, s));
        [derecha, vectorial(derecha, adelante), adelante]
    }

    /// Dirección de la mira.
    fn rayo(&self) -> V3 {
        let ([x, z], (s, c)) = (mundo::hacia(self.frente), self.alza.sin_cos());
        self.base.hacia([x * c, s, z * c])
    }

    /// La línea de la mira, hasta lo que se ve en ella.
    pub fn mira_en(&self, mundo: &Mundo) -> Mira {
        let (ojo, rayo) = (self.ojo, self.rayo());
        // Lo que hay entre la cámara y la nave no cuenta: dispararía hacia atrás.
        let desde = escalar(resta(mundo.centro(), ojo), rayo) + 0.6;
        let alcance = match mundo.super_corbeta {
            Some(_) => APUNTA_DE_LEJOS,
            None => APUNTA,
        };
        let hasta = mundo.en_linea(ojo, rayo, [desde, alcance]);
        Mira {
            ojo,
            rayo,
            hasta: hasta.unwrap_or(f32::INFINITY),
        }
    }

    /// Punto de la ventana donde se ve un punto de la escena que está delante.
    pub fn proyectar(&self, zona: Rect, punto: V3) -> Pos2 {
        let v = resta(punto, self.ojo);
        let [x, y, z] = self.ejes().map(|eje| escalar(eje, v));
        let escala = zona.height() / 2.0 / self.tangente() / z;
        zona.center() + vec2(x, -y) * escala
    }

    /// Si un punto está por delante de la cámara.
    pub fn delante(&self, punto: V3) -> bool {
        escalar(self.ejes()[2], resta(punto, self.ojo)) > 0.1
    }

    /// Si una bola queda dentro de lo que se ve, la tape algo o no.
    fn cabe(&self, aspecto: f32, centro: V3, radio: f32) -> bool {
        let ejes = self.ejes();
        let v = resta(centro, self.ojo);
        let [x, y, z] = ejes.map(|eje| escalar(eje, v));
        let arriba = self.tangente();
        let cabe = |lado: f32, tangente: f32| {
            lado.abs() <= z.max(0.0) * tangente + radio * tangente.hypot(1.0)
        };
        z >= -radio && cabe(y, arriba) && cabe(x, arriba * aspecto)
    }

    /// Si puede verse algo de una bola: no queda detrás ni a un lado de la imagen, ni la tapa un muro.
    fn puede_ver(&self, aspecto: f32, tablero: &Tablero, centro: V3, radio: f32) -> bool {
        if !self.cabe(aspecto, centro, radio) {
            return false;
        }
        let [derecha, encima, _] = self.ejes();
        // El centro y los bordes: basta con que asome uno.
        let bordes = [derecha, encima].map(|eje| [por(eje, radio), por(eje, -radio)]);
        [[0.0; 3]]
            .iter()
            .chain(bordes.as_flattened())
            .any(|borde| se_ven(tablero, self.ojo, suma(centro, *borde)))
    }

    pub fn mira(&self, zona: Rect) -> Pos2 {
        self.proyectar(zona, suma(self.ojo, self.rayo()))
    }

    /// Matriz por columnas, como la espera OpenGL.
    /// `[cerca, lejos]` es lo que se ve: con la vista muy abierta, las esquinas llegan casi a los muros de al
    /// lado.
    fn matriz(&self, aspecto: f32, [cerca, lejos]: [f32; 2]) -> [f32; 16] {
        let [derecha, arriba, adelante] = self.ejes();
        let a = (lejos + cerca) / (lejos - cerca);
        let b = -2.0 * lejos * cerca / (lejos - cerca);
        let filas = [
            (por(derecha, 1.0 / self.tangente() / aspecto), 0.0),
            (por(arriba, 1.0 / self.tangente()), 0.0),
            (por(adelante, a), b),
            (adelante, 0.0),
        ];
        let mut m = [0.0; 16];
        for (f, (eje, extra)) in filas.into_iter().enumerate() {
            for c in 0..3 {
                m[c * 4 + f] = eje[c];
            }
            m[12 + f] = extra - escalar(eje, self.ojo);
        }
        m
    }
}

/// Vértices: posición (3), normal (3), color y opacidad (4), y un extra (3) que depende
/// del modo del shader.
#[derive(Default)]
struct Malla(Vec<f32>);

const PARTES: [i32; 4] = [3, 3, 4, 3];
const POR_VERTICE: usize = 13;

/// Qué tipo de superficie es, en el extra de la malla sólida.
const LISA: V3 = [0.0; 3];
const SUELO: V3 = [1.0, 0.0, 0.0];
const PROPIA: V3 = [0.0, 1.0, 0.0];
/// Del color que se le da, sin que cambie con ninguna luz.
const EXACTA: V3 = [0.0, 0.0, 1.0];
/// Lo que se pone como distancia a un lado que no es una arista: más de lo que mide ninguna nave.
const SIN_ARISTA: f32 = 9.0;
/// Lo lejos que está cada esquina de los tres lados: los bordes se marcan.
const ESQUINAS: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// El cañón de las torres, siempre rojo para que se vea a quién apunta.
const COLOR_CANON: V3 = [0.95, 0.35, 0.25];
/// Lo que mide como mucho un enemigo desde su centro, sin contar las torres.
const ABULTA: f32 = 1.75;
/// Lo mismo, de una torre.
const ABULTA_TORRE: f32 = 5.3;
/// Huecos hasta los que se dibujan los detalles de un mecha.
const DETALLE: f32 = 9.0;
/// Lo mismo, para una corbeta.
const DETALLE_DE_CORBETA: f32 = 70.0;
/// La burbuja de un caza Dagger.
const CRISTAL_AHUMADO: V3 = [0.78, 0.66, 0.57];

/// Lo que se aclara la panza de la nave capital, y cada cuántos huecos del dibujo tiene una junta.
const PANZA: f32 = 1.6;
const JUNTAS: f32 = 8.0;

/// La línea del borde del tablero.
const BORDE_DE_LUZ: V3 = [0.47, 0.78, 1.0];
/// Los rayos que echan las bombas al estallar.
const COLOR_RAYOS: V3 = [0.35, 0.75, 1.0];

pub fn rgb(color: u32) -> V3 {
    let [_, r, g, b] = color.to_be_bytes().map(|c| c as f32 / 255.0);
    [r, g, b]
}

impl Malla {
    fn vertice(&mut self, sitio: V3, normal: V3, [r, g, b]: V3, opacidad: f32, extra: V3) {
        self.0.extend(sitio);
        self.0.extend(normal);
        self.0.extend([r, g, b, opacidad]);
        self.0.extend(extra);
    }

    fn triangulo(&mut self, cara: [V3; 3], color: V3, opacidad: f32, extra: [V3; 3]) {
        let normal = unitario(vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0])));
        for (sitio, extra) in cara.into_iter().zip(extra) {
            self.vertice(sitio, normal, color, opacidad, extra);
        }
    }

    /// Los de una pieza, con sus normales si es redonda. En los bordes, lo lejos que están o, con `medidas`, a cuánto.
    fn de_una_pieza(&mut self, triangulos: &[TrianguloDeCaza], datos: V3, medidas: bool) {
        for (esquinas, lisos, normales) in triangulos {
            let mut bordes = ESQUINAS;
            if medidas {
                let [a, b, c] = *esquinas;
                let doble = largo(vectorial(resta(b, a), resta(c, a)));
                for (i, borde) in bordes.iter_mut().enumerate() {
                    let enfrente = resta(esquinas[(i + 2) % 3], esquinas[(i + 1) % 3]);
                    borde[i] = doble / largo(enfrente).max(1e-6);
                }
            }
            let lejos = if medidas { SIN_ARISTA } else { 1.0 };
            for i in (0..3).filter(|i| lisos[*i]) {
                bordes.iter_mut().for_each(|b| b[i] = lejos);
            }
            let Some(normales) = normales else {
                self.triangulo(*esquinas, datos, 0.0, bordes);
                continue;
            };
            for i in 0..3 {
                self.vertice(esquinas[i], normales[i], datos, 0.0, bordes[i]);
            }
        }
    }

    fn cara(&mut self, esquina: V3, u: V3, v: V3, color: V3, extra: V3) {
        let [a, b, c, d] = [
            esquina,
            suma(esquina, u),
            suma(esquina, suma(u, v)),
            suma(esquina, v),
        ];
        for cara in [[a, b, c], [a, c, d]] {
            self.triangulo(cara, color, 1.0, [extra; 3]);
        }
    }

    /// El techo de un túnel: se ve desde abajo.
    fn techo(&mut self, min: V3, max: V3, color: V3) {
        let [dx, _, dz] = resta(max, min);
        self.cara(min, [dx, 0.0, 0.0], [0.0, 0.0, dz], color, LISA);
    }

    /// Los cuatro lados de una caja y, si se pide, la tapa.
    fn caja(&mut self, min: V3, max: V3, color: V3, tapa: Option<V3>) {
        let [dx, dy, dz] = resta(max, min);
        let (x, y, z) = ([dx, 0.0, 0.0], [0.0, dy, 0.0], [0.0, 0.0, dz]);
        self.cara(min, z, y, color, LISA);
        self.cara(suma(min, suma(x, z)), por(z, -1.0), y, color, LISA);
        self.cara(suma(min, x), por(x, -1.0), y, color, LISA);
        self.cara(suma(min, z), x, y, color, LISA);
        if let Some(extra) = tapa {
            self.cara(suma(min, suma(y, z)), x, por(z, -1.0), color, extra);
        }
    }

    /// Una línea entre dos puntos, que el shader pone de cara a la cámara: la mitad de su ancho va en el
    /// extra.
    fn cinta(&mut self, [a, b]: [V3; 2], color: V3, opacidad: f32, medio: f32) {
        // En trozos cortos: así cada uno mira bien a la cámara.
        let trozos = largo(resta(b, a)).ceil().max(1.0) as usize;
        self.cinta_en(trozos, [a, b], color, opacidad, medio);
    }

    fn cinta_en(&mut self, trozos: usize, [a, b]: [V3; 2], color: V3, opacidad: f32, medio: f32) {
        let hasta = resta(b, a);
        let rumbo = unitario(hasta);
        for i in 0..trozos {
            let en = |i: usize| suma(a, por(hasta, i as f32 / trozos as f32));
            let punta = |i: usize| (i == trozos) as i32 as f32 - (i == 0) as i32 as f32;
            for (i, signo) in [
                (i, -1.0),
                (i, 1.0),
                (i + 1, 1.0),
                (i, -1.0),
                (i + 1, 1.0),
                (i + 1, -1.0),
            ] {
                self.vertice(en(i), rumbo, color, opacidad, [signo, punta(i), medio]);
            }
        }
    }

    /// Mancha de luz alargada entre dos puntos.
    fn estela(&mut self, camara: &Camara, a: V3, b: V3, medio: f32, color: V3, fuerza: f32) {
        let [_, _, adelante] = camara.ejes();
        let lado = vectorial(resta(b, a), adelante);
        let lado = por(lado, medio / largo(lado).max(1e-6));
        let esquinas = [
            (a, -1.0, [-1.0, -1.0]),
            (a, 1.0, [1.0, -1.0]),
            (b, 1.0, [1.0, 1.0]),
            (b, -1.0, [-1.0, 1.0]),
        ];
        for i in [0, 1, 2, 0, 2, 3] {
            let (punto, signo, [x, y]) = esquinas[i];
            let sitio = suma(punto, por(lado, signo));
            self.vertice(sitio, adelante, color, fuerza, [x, y, 0.1]);
        }
    }

    /// Un hilo de luz por unos puntos, que se estrecha y se apaga según lo que le queda a cada uno.
    fn hilo(
        &mut self,
        camara: &Camara,
        puntos: impl Iterator<Item = (V3, f32)>,
        medio: f32,
        color: V3,
    ) {
        let [_, _, adelante] = camara.ejes();
        let puntos: Vec<_> = puntos.collect();
        let n = puntos.len();
        let borde = |i: usize| {
            let (sitio, queda) = puntos[i];
            let sigue = resta(puntos[(i + 1).min(n - 1)].0, puntos[i.saturating_sub(1)].0);
            let hacia = resta(sitio, camara.ojo);
            let lado = vectorial(sigue, hacia);
            let ancho = medio * (0.35 + 0.65 * queda);
            // Al lado de la cámara no se ve: taparía.
            let lejos = ((largo(hacia) - 0.6) / 1.2).clamp(0.0, 1.0);
            let lado = por(lado, ancho / largo(lado).max(1e-6));
            (sitio, lado, 0.9 * queda * queda.sqrt() * lejos)
        };
        for i in 1..n {
            let ((a, da, fa), (b, db, fb)) = (borde(i - 1), borde(i));
            let esquinas = [
                (suma(a, da), fa, 1.0),
                (resta(a, da), fa, -1.0),
                (resta(b, db), fb, -1.0),
                (suma(b, db), fb, 1.0),
            ];
            for j in [0, 1, 2, 0, 2, 3] {
                let (sitio, fuerza, x) = esquinas[j];
                self.vertice(sitio, adelante, color, fuerza, [x, 0.0, 0.1]);
            }
        }
    }

    /// Mancha de luz redonda que siempre mira a la cámara, y se apaga si la tiene encima.
    fn halo(&mut self, camara: &Camara, centro: V3, radio: f32, color: V3, fuerza: f32) {
        self.mancha(camara, centro, radio, color, [fuerza, radio * 1.8]);
    }

    /// Como un halo, pero dice a qué distancia empieza a apagarse.
    fn mancha(
        &mut self,
        camara: &Camara,
        centro: V3,
        radio: f32,
        color: V3,
        [fuerza, cerca]: [f32; 2],
    ) {
        let [derecha, arriba, adelante] = camara.ejes();
        let esquinas = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        for i in [0, 1, 2, 0, 2, 3] {
            let [x, y]: [f32; 2] = esquinas[i];
            let sitio = suma(
                centro,
                suma(por(derecha, x * radio), por(arriba, y * radio)),
            );
            self.vertice(sitio, adelante, color, fuerza, [x, y, cerca]);
        }
    }
}

/// Todo lo que no se mueve: el suelo, su borde, los muros y los obstáculos.
fn malla_tablero(config: &Config, tablero: &Tablero) -> Malla {
    let mut malla = Malla::default();
    let (ancho, largo) = (tablero.columnas as f32, tablero.filas as f32);
    let suelo = config.color_de_la_cubierta();
    malla.caja([0.0, -0.3, 0.0], [ancho, 0.0, largo], suelo, Some(SUELO));

    for (min, max, cuadro) in tablero.cajas() {
        let color = rgb(config.color_de(cuadro));
        malla.caja(min, max, color, Some(LISA));
        if min[1] > 0.0 {
            malla.techo(min, [max[0], min[1], max[2]], color);
        }
    }
    malla
}

/// Las aristas de los muros y de los edificios: cintas que el shader pone de cara a la cámara. La normal es
/// hacia dónde van y, en el extra, a qué lado y a qué punta está cada vértice y la mitad del ancho.
fn malla_aristas(config: &Config, tablero: &Tablero) -> Malla {
    let (mut malla, color) = (Malla::default(), rgb(config.color_aristas));
    let (intensidad, medio) = (
        config.intensidad_aristas / 100.0,
        config.ancho_aristas / 200.0,
    );
    if intensidad == 0.0 {
        return malla;
    }
    for [a, b] in tablero.aristas() {
        malla.cinta([a, b], color, intensidad, medio);
    }
    malla
}

/// La nave que lleva el tablero.
fn poner_casco(malla: &mut Malla, config: &Config, tablero: &Tablero) {
    poner_caras(malla, config, &Casco::de(config, tablero));
}

/// Los hangares, enteros y destruidos: cada uno, con sus filos.
fn mallas_de_los_hangares(config: &Config, tablero: &Tablero) -> Vec<[[Malla; 2]; 2]> {
    let puerta = rgb(config.color_hangares);
    let hangares = tablero.hangares.iter();
    let de_uno = |hangar: &Hangar| {
        [false, true].map(|roto| {
            let mut casco = Casco::default();
            match roto {
                false => casco.hangar(hangar, puerta, true),
                true => casco.ruina(hangar),
            }
            let (mut solido, mut filos) = (Malla::default(), Malla::default());
            poner_caras(&mut solido, config, &casco);
            for filo in casco.filos {
                filos.cinta_en(3, filo, rgb(config.color_casco), 1.0, 0.04);
            }
            [solido, filos]
        })
    };
    hangares.map(de_uno).collect()
}

fn poner_caras(malla: &mut Malla, config: &Config, casco: &Casco) {
    let color = rgb(config.color_casco);
    for (cara, tono) in &casco.caras {
        let (color, propia) = tono.pintar(color, config.fuego());
        let extra = if propia { PROPIA } else { LISA };
        // La luz viene de arriba: si se puede volar por debajo, la panza tiene que verse.
        let mira = unitario(vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0])));
        let clara = if config.vuelo_libre && !propia {
            1.0 + PANZA * (-mira[1]).max(0.0)
        } else {
            1.0
        };
        let color = color.map(|c| (c * clara).min(1.0));
        for i in 1..cara.len() - 1 {
            malla.triangulo([cara[0], cara[i], cara[i + 1]], color, 1.0, [extra; 3]);
        }
    }
}

/// Las juntas de la chapa, a lo ancho de los costados y la panza: sin ellas, volando cerca no se nota lo que se
/// corre ni lo lejos que está. Desde la cubierta no se ven.
fn poner_juntas(malla: &mut Malla, config: &Config, tablero: &Tablero) {
    let plano = Plano::new(config, tablero);
    let cada = JUNTAS * plano.escala();
    let color = por(rgb(config.color_casco), 0.6);
    for t in Casco::new(plano).macizo {
        let mira = unitario(vectorial(resta(t[1], t[0]), resta(t[2], t[0])));
        if mira[1] > 0.3 {
            continue;
        }
        let z = t.map(|p| p[2]);
        let [de, a] = [
            z.into_iter().fold(f32::MAX, f32::min),
            z.into_iter().fold(f32::MIN, f32::max),
        ];
        for i in (de / cada).ceil() as i32..=(a / cada).floor() as i32 {
            let corte = i as f32 * cada;
            // Por dónde cruza cada lado.
            let puntas: Vec<V3> = (0..3)
                .filter_map(|i| {
                    let (p, q) = (t[i], t[(i + 1) % 3]);
                    let parte = (corte - p[2]) / (q[2] - p[2]);
                    ((p[2] < corte) != (q[2] < corte)).then(|| suma(p, por(resta(q, p), parte)))
                })
                .map(|p| suma(p, por(mira, 0.03)))
                .collect();
            if let [p, q] = puntas[..]
                && largo(resta(q, p)) > 0.5
            {
                malla.cinta_en(1, [p, q], color, 1.0, 0.045);
            }
        }
    }
}

/// Los filos del casco, y una línea de luz en el borde del tablero: hasta ahí se puede volar.
fn poner_filos(malla: &mut Malla, config: &Config, tablero: &Tablero) {
    let largo_de = largo;
    let (ancho, largo) = (tablero.columnas as f32, tablero.filas as f32);
    for filo in Casco::de(config, tablero).filos {
        // No se ven de cerca: valen trozos más largos que los de los muros.
        let trozos = (largo_de(resta(filo[1], filo[0])) / 5.0).ceil().max(1.0) as usize;
        malla.cinta_en(trozos, filo, rgb(config.color_casco), 1.0, 0.06);
    }
    // Si se puede salir, no hay borde que marcar.
    if config.vuelo_libre {
        poner_juntas(malla, config, tablero);
        return;
    }
    let esquinas = [[0.0, 0.0], [ancho, 0.0], [ancho, largo], [0.0, largo]];
    for i in 0..4 {
        let [a, b] = [esquinas[i], esquinas[(i + 1) % 4]].map(|[x, z]| [x, 0.0, z]);
        malla.cinta([a, b], BORDE_DE_LUZ, 1.0, 0.05);
    }
}

/// Las estrellas, repartidas por igual en una esfera alrededor de la cámara. Las mismas siempre.
fn malla_estrellas(cuantas: usize) -> Malla {
    const LADOS: [[f32; 2]; 6] = [
        [-1.0, -1.0],
        [1.0, -1.0],
        [1.0, 1.0],
        [-1.0, -1.0],
        [1.0, 1.0],
        [-1.0, 1.0],
    ];
    let mut malla = Malla::default();
    for i in 0..cuantas {
        // Un número entre 0 y 1 distinto para cada estrella y cada cosa.
        let azar = |n: f32| ((i as f32 * 12.9898 + n * 78.233).sin() * 43758.547).rem_euclid(1.0);
        let (alto, (s, c)) = (azar(1.0) * 2.0 - 1.0, (azar(2.0) * TAU).sin_cos());
        let llano = (1.0 - alto * alto).sqrt();
        let hacia = [llano * c, alto, llano * s];
        let [u, v] = alrededor(hacia);
        // Pocas grandes y muchas pequeñas.
        let brilla = azar(3.0).powi(3);
        let radio = 0.0008 + 0.0014 * brilla;
        let color = [0.85 + 0.15 * azar(4.0), 0.92, 0.85 + 0.15 * azar(5.0)];
        for [x, y] in LADOS {
            let sitio = suma(hacia, suma(por(u, x * radio), por(v, y * radio)));
            malla.vertice(sitio, hacia, color, 0.35 + 0.65 * brilla, LISA);
        }
    }
    malla
}

/// Las naves lejanas y sus filos. Se hacen una vez en cada nivel.
fn mallas_de_la_flota(flota: &Flota) -> [Malla; 2] {
    let (mut solido, mut filos) = (Malla::default(), Malla::default());
    for cara in &flota.caras {
        let extra = if cara.propia { PROPIA } else { LISA };
        let p = &cara.puntas;
        for i in 1..p.len() - 1 {
            let trozo = [p[0], p[i], p[i + 1]];
            solido.triangulo(trozo, cara.color, 1.0, [extra; 3]);
        }
    }
    for (filo, color) in &flota.filos {
        // De lejos basta con un trozo.
        filos.cinta_en(1, *filo, *color, 0.7, 0.06);
    }
    [solido, filos]
}

/// De vueltas por minuto a radianes por segundo.
fn por_segundo(vueltas: f32) -> f32 {
    vueltas * TAU / 60.0
}

/// Las palas de una turbina con el giro que llevan, y sus filos. De las rotas no sale luz.
fn poner_palas(
    [solido, filos]: &mut [Malla; 2],
    palas: &Casco,
    rotor: &Rotor,
    angulo: f32,
    [casco, fuego]: [V3; 2],
) {
    let ejes = rotor.girado(angulo);
    let en = |p: V3| (0..3).fold(rotor.centro, |s, i| suma(s, por(ejes[i], p[i])));
    let apagado = if rotor.roto { 0.45 } else { 1.0 };
    for (cara, tono) in &palas.caras {
        let (color, extra) = match tono.pintar(por(casco, apagado), fuego) {
            (_, true) if rotor.roto => ([0.04; 3], LISA),
            (color, true) => (color, PROPIA),
            (color, false) => (color, LISA),
        };
        let t = [cara[0], cara[1], cara[2]].map(en);
        solido.triangulo(t, color, 1.0, [extra; 3]);
    }
    for filo in &palas.filos {
        filos.cinta_en(1, filo.map(en), por(casco, 1.1 * apagado), 0.9, 0.06);
    }
}

/// La combustión de una turbina: el fuego que se ve entre las palas y lo que alumbra por delante. Son tres cuadros
/// de luz que tiemblan, sin ninguna luz de verdad: apenas cuestan.
fn poner_combustion(malla: &mut Malla, rotor: &Rotor, reloj: f32, fuego: V3) {
    let [x, y, z] = rotor.girado(0.0);
    // Cada nave, a su aire.
    let fase = rotor.centro[0] * 0.7 + rotor.centro[2] * 0.3;
    let late = 0.82 + 0.12 * (reloj * 7.0 + fase).sin() + 0.08 * (reloj * 17.3 + fase * 1.7).sin();
    let claro = [
        fuego[0],
        fuego[1] + 0.45 * fuego[0],
        fuego[2] + 0.08 * fuego[0],
    ];
    for (delante, radio, color, fuerza) in [
        (0.09, 1.2, fuego, 2.6),
        (0.10, 0.85, claro, 1.6),
        (0.45, 1.2, fuego, 0.55),
    ] {
        let centro = suma(rotor.centro, por(z, -delante));
        for [a, b] in [
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ] {
            let sitio = suma(centro, suma(por(x, a * radio), por(y, b * radio)));
            malla.vertice(sitio, z, color, fuerza * late, [a, b, 0.0]);
        }
    }
}

/// Los fuegos de las naves destruidas, que tiemblan, y los motores de las otras.
fn malla_fuegos(luces: &[flota::Luz], camara: &Camara, reloj: f32) -> Malla {
    let mut malla = Malla::default();
    for (i, luz) in luces.iter().enumerate() {
        let fase = i as f32 * 2.4;
        let late = if luz.tiembla {
            0.75 + 0.15 * (reloj * 5.0 + fase).sin() + 0.1 * (reloj * 11.3 + fase * 1.7).sin()
        } else {
            0.8
        };
        malla.halo(camara, luz.sitio, luz.radio, luz.color, 0.8 * late);
        if luz.tiembla {
            let claro = [1.0, 0.85, 0.55];
            malla.halo(camara, luz.sitio, 0.35 * luz.radio, claro, late);
        }
    }
    malla
}

/// Lo que hay que hacerles a los puntos de un trozo de nave para dejarlo en su postura, antes de verlo. El
/// tamaño es alrededor del eje: así se esparcen los restos.
fn matriz_de(vista: &[f32; 16], postura: &Postura, eje: V3, tamano: f32) -> [f32; 16] {
    let en = |p: V3| postura.poner(suma(eje, por(resta(p, eje), tamano)));
    let cero = en([0.0; 3]);
    let columnas = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| resta(en(e), cero));
    std::array::from_fn(|i| {
        let (columna, fila) = (i / 4, i % 4);
        let [x, y, z] = columnas.get(columna).copied().unwrap_or(cero);
        let resto = if columna == 3 { vista[12 + fila] } else { 0.0 };
        vista[fila] * x + vista[4 + fila] * y + vista[8 + fila] * z + resto
    })
}

/// La luz de la escena final: las explosiones, la onda y las chispas.
fn poner_final(malla: &mut Malla, viaje: &Viaje, camara: &Camara) {
    const LADOS: usize = 72;
    for r in viaje.resplandores() {
        let cerca = (r.radio * 1.8).min(12.0);
        malla.mancha(camara, r.sitio, r.radio, r.color, [r.fuerza, cerca]);
    }
    for ([a, b], medio, fuerza) in viaje.chispas() {
        malla.estela(camara, a, b, medio, [1.0, 0.72, 0.35], fuerza);
    }
    if let Some((centro, [radio, grueso, fuerza])) = viaje.onda() {
        let en = |i: usize| {
            let (s, c) = (i as f32 * TAU / LADOS as f32).sin_cos();
            suma(centro, [radio * c, 0.0, radio * s])
        };
        for i in 0..LADOS {
            // Se montan unos sobre otros: las puntas de cada uno se apagan.
            malla.estela(
                camara,
                en(i),
                en(i + 4),
                grueso,
                [0.55, 0.8, 1.0],
                fuerza * 0.4,
            );
        }
    }
}

/// Las piezas de lo que da una ayuda: el centro y los medios lados de cada caja, y si es del
/// color del premio o de metal. Los cañones apuntan hacia -z.
fn piezas(premio: Premio) -> &'static [([f32; 3], [f32; 3], bool)] {
    match premio {
        // Una cruz.
        Premio::Salud => &[
            ([0.0, 0.0, 0.0], [0.11, 0.34, 0.11], true),
            ([-0.225, 0.0, 0.0], [0.115, 0.11, 0.11], true),
            ([0.225, 0.0, 0.0], [0.115, 0.11, 0.11], true),
        ],
        Premio::Arma(Arma::Normal) => &[([0.0, 0.0, 0.0], [0.08, 0.08, 0.35], true)],
        // Tres cañones finos en un cuerpo, con su cargador.
        Premio::Arma(Arma::Rapida) => &[
            ([0.0, 0.0, 0.2], [0.13, 0.11, 0.2], false),
            ([-0.08, 0.04, -0.2], [0.03, 0.03, 0.2], true),
            ([0.08, 0.04, -0.2], [0.03, 0.03, 0.2], true),
            ([0.0, -0.05, -0.2], [0.03, 0.03, 0.2], true),
            ([0.0, -0.21, 0.18], [0.05, 0.1, 0.09], true),
        ],
        // Un mango con tres puntas, de pie.
        Premio::Arma(Arma::Tridente) => &[
            ([0.0, -0.22, 0.0], [0.05, 0.17, 0.05], false),
            ([0.0, 0.0, 0.0], [0.3, 0.05, 0.06], false),
            ([-0.25, 0.2, 0.0], [0.05, 0.15, 0.05], true),
            ([0.0, 0.25, 0.0], [0.05, 0.2, 0.05], true),
            ([0.25, 0.2, 0.0], [0.05, 0.15, 0.05], true),
        ],
        // Un tubo grueso con la boca más ancha.
        Premio::Arma(Arma::Canon) => &[
            ([0.0, 0.0, 0.05], [0.13, 0.13, 0.27], false),
            ([0.0, 0.0, -0.3], [0.2, 0.2, 0.08], true),
            ([0.0, 0.0, 0.36], [0.17, 0.17, 0.04], true),
            ([0.0, -0.21, 0.1], [0.05, 0.08, 0.07], false),
        ],
        // Un cuerpo con la punta más fina, una franja y las aletas de la cola.
        Premio::Arma(Arma::Bombas) => &[
            ([0.0, 0.0, 0.0], [0.09, 0.09, 0.16], false),
            ([0.0, 0.0, -0.2], [0.05, 0.05, 0.05], true),
            ([0.0, 0.0, 0.04], [0.1, 0.1, 0.03], true),
            ([0.0, 0.0, 0.23], [0.13, 0.015, 0.07], true),
            ([0.0, 0.0, 0.23], [0.015, 0.13, 0.07], true),
        ],
    }
}

/// Una ayuda ya abierta, flotando y dando vueltas.
fn poner_premio(malla: &mut Malla, premio: Premio, color: V3, centro: V3, giro: Giro) {
    for (sitio, medios, vivo) in piezas(premio) {
        let color = if *vivo { color } else { [0.42, 0.45, 0.52] };
        let sitio = suma(centro, giro.girar(*sitio));
        let lados = [0, 1, 2].map(|i| por(giro.girar(ESQUINAS[i]), medios[i]));
        poner_caja(malla, sitio, lados, color);
    }
}

/// Una caja dada por su centro y sus medios lados, con un tono en cada par de caras: con luz
/// propia, si no, no se distinguirían.
fn poner_caja(malla: &mut Malla, centro: V3, lados: [V3; 3], color: V3) {
    for i in 0..3 {
        for signo in [1.0, -1.0] {
            let (u, v) = (por(lados[(i + 1) % 3], signo), lados[(i + 2) % 3]);
            let fuera = suma(centro, por(lados[i], signo));
            let esquina = resta(resta(fuera, u), v);
            let tono = [0.72, 1.0, 0.86][i];
            malla.cara(esquina, por(u, 2.0), por(v, 2.0), por(color, tono), PROPIA);
        }
    }
}

fn color_senal(senal: Senal) -> V3 {
    match senal {
        Senal::Descubre => [1.0; 3],
        Senal::Ataca => [1.0, 0.13, 0.10],
        Senal::Busca => [0.16, 0.52, 1.0],
        Senal::Alerta => [1.0, 0.78, 0.05],
    }
}

/// El tamaño de una señal: aparece de golpe, crece un poco de más y vuelve al suyo, y se encoge
/// al irse.
fn aparicion(hace: f32, queda: f32) -> f32 {
    let entra = (hace / 0.12).min(1.0);
    let rebote = 0.35 * (1.0 - ((hace - 0.12) / 0.15).clamp(0.0, 1.0));
    entra * (1.0 + rebote * entra) * (queda / 0.15).min(1.0)
}

/// La derecha, el arriba y el frente de algo que está de pie mirando a la cámara, según su base.
fn de_cara(sitio: V3, ojo: V3, base: &Base) -> [V3; 3] {
    let [x, _, z] = base.traer(resta(ojo, sitio));
    let lejos = x.hypot(z).max(1e-3);
    let frente = [x / lejos, 0.0, z / lejos];
    [vectorial(ARRIBA, frente), ARRIBA, frente].map(|v| base.hacia(v))
}

/// Uno de los rayos de la descarga: una línea quebrada que se afina hacia la punta.
struct Rayo {
    puntos: Vec<V3>,
    /// Lo claro que es cada punto, de 1 a 0, que es el color de la nave.
    claro: Vec<f32>,
}

/// Un número de -1 a 1 que solo depende de la semilla y de cuál se pide.
fn suerte(semilla: u32, cual: u32) -> f32 {
    let semilla = semilla.wrapping_add(cual);
    let mut n = semilla.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    n = (n ^ (n >> 15)).wrapping_mul(0x85EB_CA6B);
    n = (n ^ (n >> 13)).wrapping_mul(0xC2B2_AE35);
    n ^= n >> 16;
    (n >> 8) as f32 / (1 << 23) as f32 - 1.0
}

/// Los rayos que echa la nave cuando va más despacio: unos salen del centro hacia fuera y
/// otros le recorren el cuerpo. En cada chispazo son distintos, y ninguno baja del suelo.
fn descarga(centro: V3, reloj: f32) -> Vec<Rayo> {
    // Por debajo de la nave capital no hay suelo.
    let suelo = if centro[1] > 0.0 { 0.01 } else { f32::MIN };
    const CHISPAZOS: f32 = 16.0;
    const RECTOS: u32 = 8;
    const ARCOS: u32 = 5;
    const TRAMOS: u32 = 8;
    let sobre_el_suelo = |[x, y, z]: V3| [x, y.max(suelo), z];
    let paso = (reloj * CHISPAZOS) as u32;
    let mut rayos = Vec::new();
    for i in 0..RECTOS {
        let semilla = paso.wrapping_mul(977).wrapping_add(i * 131);
        // Repartidos por toda la esfera, con algo de azar.
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / RECTOS as f32 + 0.12 * suerte(semilla, 0);
        let y = y.clamp(-1.0, 1.0);
        let (s, c) = (i as f32 * 2.4 + paso as f32 * 1.7 + 0.4 * suerte(semilla, 1)).sin_cos();
        let plano = (1.0 - y * y).sqrt();
        let rumbo = [plano * c, y, plano * s];
        let largo = RADIO * 1.5 * (0.88 + 0.2 * suerte(semilla, 2));
        let [u, v] = alrededor(rumbo);
        let puntos = (0..=TRAMOS).map(|k| {
            let parte = k as f32 / TRAMOS as f32;
            let tuerce = RADIO * 0.22 * (parte * 4.0).min(1.0);
            let lado = suma(
                por(u, tuerce * suerte(semilla, 10 + 2 * k)),
                por(v, tuerce * suerte(semilla, 11 + 2 * k)),
            );
            sobre_el_suelo(suma(centro, suma(por(rumbo, largo * parte), lado)))
        });
        rayos.push(Rayo {
            puntos: puntos.collect(),
            // Claro al salir del cuerpo, y en la punta no.
            claro: (0..=TRAMOS)
                .map(|k| ((0.95 - k as f32 / TRAMOS as f32) / 0.4).clamp(0.0, 1.0))
                .collect(),
        });
    }
    for i in 0..ARCOS {
        let semilla = paso.wrapping_mul(613).wrapping_add(i * 97 + 7000);
        let eje = [0, 1, 2].map(|k| suerte(semilla, k));
        let eje = unitario(suma(eje, [0.0, 0.0, 0.01]));
        let [u, v] = alrededor(eje);
        let desde = suerte(semilla, 3) * std::f32::consts::PI;
        let puntos = (0..=TRAMOS + 1).map(|k| {
            let (s, c) = (desde + k as f32 * 0.2).sin_cos();
            let lado = por(eje, 0.15 * suerte(semilla, 70 + k));
            let rumbo = unitario(suma(suma(por(u, c), por(v, s)), lado));
            let radio = RADIO * (1.12 + 0.13 * suerte(semilla, 50 + k));
            sobre_el_suelo(suma(centro, por(rumbo, radio)))
        });
        rayos.push(Rayo {
            puntos: puntos.collect(),
            // Claro en medio, y en las dos puntas no.
            claro: (0..=TRAMOS + 1)
                .map(|k| (2.0 * k as f32 / (TRAMOS + 1) as f32 - 1.0).abs())
                .map(|lejos| (1.2 - lejos * 1.3).clamp(0.0, 1.0))
                .collect(),
        });
    }
    rayos
}

/// Cuánto se ve la descarga: sale de golpe y se apaga al irse.
fn fuerza_descarga((hace, queda): (f32, f32)) -> f32 {
    (hace / 0.05).min(1.0) * (queda / 0.25).min(1.0)
}

/// Un trozo recto de un rayo, ya recortado: cada punta con lo clara que es.
struct Tramo {
    puntas: [(V3, f32); 2],
    /// Lo que le queda de grueso y de luz, de 1 a casi un tercio.
    resto: f32,
}

/// Lo que se ve de la descarga: solo lo que asoma alrededor del cuerpo, que queda limpio.
fn tramos(centro: V3, ojo: V3, reloj: f32) -> Vec<Tramo> {
    let mirada = unitario(resta(centro, ojo));
    let tapado = |punto: V3| {
        let d = resta(punto, centro);
        largo(resta(d, por(mirada, escalar(d, mirada)))) < RADIO * 0.93
    };
    let entre = |a: (V3, f32), b: (V3, f32), parte: f32| {
        let sitio = suma(a.0, por(resta(b.0, a.0), parte));
        (sitio, a.1 + (b.1 - a.1) * parte)
    };
    let mut tramos = Vec::new();
    for rayo in descarga(centro, reloj) {
        let cuantos = rayo.puntos.len() as f32;
        let puntos: Vec<_> = rayo.puntos.into_iter().zip(rayo.claro).collect();
        for (k, par) in puntos.windows(2).enumerate() {
            let puntas = match [tapado(par[0].0), tapado(par[1].0)] {
                [true, true] => continue,
                [false, false] => [par[0], par[1]],
                [dentro, _] => {
                    // Cruza el borde del cuerpo: empieza justo ahí.
                    let (mut a, b) = if dentro {
                        (par[0], par[1])
                    } else {
                        (par[1], par[0])
                    };
                    let mut fuera = b;
                    for _ in 0..8 {
                        let medio = entre(a, fuera, 0.5);
                        if tapado(medio.0) {
                            a = medio;
                        } else {
                            fuera = medio;
                        }
                    }
                    [fuera, b]
                }
            };
            let resto = 1.0 - 0.65 * k as f32 / cuantos;
            tramos.push(Tramo { puntas, resto });
        }
    }
    tramos
}

/// Lo que hay del centro de un tramo a su borde, de cara a la cámara.
fn costado(tramo: &Tramo, camara: &Camara, medio: f32) -> V3 {
    let [(a, _), (b, _)] = tramo.puntas;
    let lado = vectorial(resta(b, a), camara.ejes()[2]);
    por(lado, medio * tramo.resto / largo(lado).max(1e-6))
}

/// Un trozo de rayo de color sólido. `blanco` es lo que se aclara donde es más claro.
fn poner_tramo(
    malla: &mut Malla,
    tramo: &Tramo,
    camara: &Camara,
    medio: f32,
    color: V3,
    blanco: f32,
) {
    let lado = costado(tramo, camara, medio);
    for ((sitio, claro), signo) in esquinas(tramo) {
        let claro = blanco * claro;
        let color = suma(por(color, 1.0 - claro), por([1.0; 3], claro));
        let sitio = suma(sitio, por(lado, signo));
        malla.vertice(sitio, [0.0, 1.0, 0.0], color, 1.0, PROPIA);
    }
}

/// El resplandor de un trozo de rayo.
fn alumbrar_tramo(
    malla: &mut Malla,
    tramo: &Tramo,
    camara: &Camara,
    medio: f32,
    color: V3,
    brillo: f32,
) {
    let (lado, adelante) = (costado(tramo, camara, medio), camara.ejes()[2]);
    for ((sitio, _), signo) in esquinas(tramo) {
        let sitio = suma(sitio, por(lado, signo));
        let brillo = brillo * tramo.resto;
        malla.vertice(sitio, adelante, color, brillo, [signo, 0.0, 0.02]);
    }
}

/// Los dos triángulos de un tramo: la punta de cada vértice y hacia qué lado va.
fn esquinas(tramo: &Tramo) -> [((V3, f32), f32); 6] {
    let [a, b] = tramo.puntas;
    [
        (a, -1.0),
        (a, 1.0),
        (b, 1.0),
        (a, -1.0),
        (b, 1.0),
        (b, -1.0),
    ]
}

/// Alguien que va más despacio por un disparo, rodeado de rayos.
struct Descarga {
    centro: V3,
    /// Lo que mide, en veces la nave.
    escala: f32,
    color: V3,
    lentitud: f32,
    tiempos: (f32, f32),
}

impl Descarga {
    fn tramos(&self, ojo: V3, reloj: f32) -> Vec<Tramo> {
        let mut tramos = tramos(self.centro, ojo, reloj);
        for (sitio, _) in tramos.iter_mut().flat_map(|t| &mut t.puntas) {
            *sitio = suma(self.centro, por(resta(*sitio, self.centro), self.escala));
        }
        tramos
    }
}

/// La nave, si la han frenado, y los enemigos a los que ha frenado ella.
fn descargas(mundo: &Mundo, color: V3) -> Vec<Descarga> {
    let nave = mundo.frenado().map(|tiempos| Descarga {
        centro: mundo.centro(),
        escala: 1.0,
        color,
        lentitud: mundo.lentitud(),
        tiempos,
    });
    let enemigos = mundo.enemigos.iter().filter_map(|e| {
        let (centro, radio) = e.bulto();
        Some(Descarga {
            centro,
            escala: radio / RADIO,
            color: rgb(mundo.color_ralentizador()),
            lentitud: e.freno.lentitud(mundo.frenazo()),
            tiempos: e.freno.tiempos()?,
        })
    });
    nave.into_iter().chain(enemigos).collect()
}

/// Los rayos en sí, de color sólido: solo con luz no se distinguirían sobre un suelo claro.
fn malla_descarga(mundo: &Mundo, camara: &Camara, color: V3) -> Malla {
    let mut malla = Malla::default();
    malla_disparos(&mut malla, mundo, camara);
    malla_rayos_de_bombas(&mut malla, mundo, camara);
    for d in descargas(mundo, color) {
        // Más gruesos cuanto más lo frenan.
        let medio = (0.007 + 0.013 * d.lentitud) * d.escala * fuerza_descarga(d.tiempos);
        for tramo in d.tramos(camara.ojo, mundo.reloj) {
            poner_tramo(&mut malla, &tramo, camara, medio, d.color, 0.45);
        }
    }
    malla
}

/// Los rayos de una bomba: salen de donde estalla hacia los lados y hacia arriba, y llegan hasta donde
/// hace daño.
fn rayos_de_bomba(e: &Explosion) -> Vec<Rayo> {
    const CHISPAZOS: f32 = 18.0;
    const CUANTOS: u32 = 13;
    const TRAMOS: u32 = 9;
    let paso = (e.edad * CHISPAZOS) as u32;
    let sale = (e.edad / 0.1).min(1.0);
    let rayo = |i: u32| {
        let semilla = (paso.wrapping_mul(977))
            .wrapping_add(i * 131)
            .wrapping_add((e.sitio[0] * 91.0) as u32);
        // Unos corren por el suelo y otros suben.
        let (alza, varia) = if i.is_multiple_of(3) {
            (0.9, 0.4)
        } else {
            (0.12, 0.12)
        };
        let (sube, llano) = (alza + varia * suerte(semilla, 0)).sin_cos();
        let (s, c) = (i as f32 * 2.4 + 0.5 * suerte(semilla, 1) + paso as f32).sin_cos();
        let rumbo = [llano * c, sube, llano * s];
        let [u, v] = alrededor(rumbo);
        let largo = e.radio * sale * (0.9 + 0.1 * suerte(semilla, 2));
        let puntos = (0..=TRAMOS).map(|k| {
            let parte = k as f32 / TRAMOS as f32;
            let tuerce = e.radio * 0.11 * (parte * 4.0).min(1.0);
            let lado = suma(
                por(u, tuerce * suerte(semilla, 10 + 2 * k)),
                por(v, tuerce * suerte(semilla, 11 + 2 * k)),
            );
            let [x, y, z] = suma(e.sitio, suma(por(rumbo, largo * parte), lado));
            [x, y.max(e.sitio[1] + 0.02), z]
        });
        Rayo {
            puntos: puntos.collect(),
            claro: (0..=TRAMOS)
                .map(|k| 1.0 - 0.8 * k as f32 / TRAMOS as f32)
                .collect(),
        }
    };
    (0..CUANTOS).map(rayo).collect()
}

/// Lo que se ve de una explosión, que se va apagando.
fn fuerza_de(e: &Explosion) -> f32 {
    let parte = e.parte();
    (1.0 - parte) * (1.0 - parte * parte)
}

/// Los trozos de los rayos de una bomba.
fn tramos_de_bomba(e: &Explosion) -> Vec<Tramo> {
    let mut tramos = Vec::new();
    for rayo in rayos_de_bomba(e) {
        let cuantos = rayo.puntos.len() as f32;
        let gira = |p: V3| suma(e.sitio, e.base.hacia(resta(p, e.sitio)));
        let puntos: Vec<_> = (rayo.puntos.into_iter().map(gira))
            .zip(rayo.claro)
            .collect();
        tramos.extend(puntos.windows(2).enumerate().map(|(k, par)| Tramo {
            puntas: [par[0], par[1]],
            resto: 1.0 - 0.6 * k as f32 / cuantos,
        }));
    }
    tramos
}

/// Las bombas que caen, de punta hacia donde van.
fn malla_bombas(malla: &mut Malla, mundo: &Mundo) {
    let premio = Premio::Arma(Arma::Bombas);
    for b in &mundo.bombas {
        let giro = hacia(b.velocidad);
        let color = rgb(b.rompe.unwrap_or(COLOR_BOMBAS));
        poner_premio(malla, premio, color, b.sitio, giro);
    }
}

/// Los misiles del jugador, de punta hacia donde van: un tubo con la ojiva delante y cuatro aletas detrás.
fn malla_misiles(malla: &mut Malla, mundo: &Mundo) {
    const LADOS: usize = 8;
    const RADIO: f32 = 0.055;
    const CLARO: V3 = [0.82, 0.84, 0.88];
    for d in mundo.disparos.iter().filter(|d| d.misil) {
        let giro = hacia(d.rumbo);
        let en = |v: V3| suma(d.sitio, giro.girar(v));
        let aro = |i: usize, z: f32, radio: f32| {
            let (s, c) = (i as f32 * TAU / LADOS as f32).sin_cos();
            en([radio * c, radio * s, z])
        };
        for i in 0..LADOS {
            let tono = por(CLARO, 0.75 + 0.25 * (i as f32 * TAU / LADOS as f32).sin());
            let [a, b] = [i, i + 1].map(|i| aro(i, -0.2, RADIO));
            let [c, e] = [i, i + 1].map(|i| aro(i, 0.26, RADIO));
            malla.triangulo([a, b, e], tono, 1.0, [LISA; 3]);
            malla.triangulo([a, e, c], tono, 1.0, [LISA; 3]);
            malla.triangulo(
                [a, b, en([0.0, 0.0, -0.4])],
                [0.9, 0.25, 0.15],
                1.0,
                [LISA; 3],
            );
            malla.triangulo([c, e, en([0.0, 0.0, 0.26])], [0.2; 3], 1.0, [LISA; 3]);
        }
        for i in 0..4 {
            let (s, c) = (i as f32 * TAU / 4.0 + TAU / 8.0).sin_cos();
            let [raiz, punta] = [RADIO, 0.17].map(|r| [r * c, r * s]);
            let aleta = [(raiz, 0.05), (punta, 0.28), (raiz, 0.26)];
            let aleta = aleta.map(|([x, y], z)| en([x, y, z]));
            malla.triangulo(aleta, por(CLARO, 0.6), 1.0, [LISA; 3]);
        }
    }
}

/// La cola y la punta de un disparo, y su ancho respecto a los demás.
fn aguja(d: &Disparo, largo: f32) -> ([V3; 2], f32) {
    // La cola no asoma por detrás de donde ha salido.
    let mide = (largo * d.tamano.sqrt()).min(d.recorrido.max(0.05));
    (
        [suma(d.sitio, por(d.rumbo, -mide)), d.sitio],
        d.tamano.powf(0.6),
    )
}

/// Los disparos: agujas finas y largas del color de su arma, sólidas para que no lo cambie lo de detrás.
fn malla_disparos(malla: &mut Malla, mundo: &Mundo, camara: &Camara) {
    // Por dónde se redondean las puntas, y lo ancha que es la aguja allí.
    const PERFIL: [[f32; 2]; 6] = [
        [0.0, 0.3],
        [0.02, 0.8],
        [0.05, 1.0],
        [0.95, 1.0],
        [0.98, 0.8],
        [1.0, 0.3],
    ];
    let [largo_de_uno, ancho_de_uno] = mundo.aspecto_disparos();
    for d in (mundo.disparos.iter()).filter(|d| !d.misil && !d.cohete) {
        let ([cola, punta], ancho) = aguja(d, largo_de_uno);
        let medio = ancho * ancho_de_uno / 2.0;
        let hasta = resta(punta, cola);
        // De canto a la cámara en cada punto: de cerca no se retuerce.
        let orillas = PERFIL.map(|[parte, ancho]| {
            let centro = suma(cola, por(hasta, parte));
            let lado = vectorial(hasta, resta(camara.ojo, centro));
            let lado = por(lado, medio * ancho / largo(lado).max(1e-6));
            [resta(centro, lado), suma(centro, lado)]
        });
        for par in orillas.windows(2) {
            let [[a, b], [c, e]] = [par[0], par[1]];
            for cara in [[a, b, e], [a, e, c]] {
                malla.triangulo(cara, rgb(d.color), 1.0, [EXACTA; 3]);
            }
        }
    }
}

/// Los rayos de las bombas, de color sólido como los de la descarga.
fn malla_rayos_de_bombas(malla: &mut Malla, mundo: &Mundo, camara: &Camara) {
    for e in &mundo.explosiones {
        let medio = 0.034 * fuerza_de(e).sqrt();
        for tramo in tramos_de_bomba(e) {
            let color = e.rompe.map_or(COLOR_RAYOS, rgb);
            poner_tramo(malla, &tramo, camara, medio, color, 0.8);
        }
    }
}

/// La luz de una explosión: la de sus rayos, el fogonazo y la onda, que corre hasta donde llega el daño.
fn alumbrar_explosion(malla: &mut Malla, camara: &Camara, e: &Explosion) {
    const LADOS_ONDA: usize = 48;
    let fuerza = fuerza_de(e);
    let suyo = e.rompe.map(rgb);
    let rayos = suyo.unwrap_or(COLOR_RAYOS);
    for tramo in tramos_de_bomba(e) {
        alumbrar_tramo(malla, &tramo, camara, 0.13, rayos, 0.5 * fuerza);
    }
    let radio = e.radio * (1.0 - (1.0 - (e.edad / 0.35).min(1.0)).powi(3));
    let en = |i: usize| {
        let (s, c) = (i as f32 * TAU / LADOS_ONDA as f32).sin_cos();
        suma(e.sitio, e.base.hacia([radio * c, 0.02, radio * s]))
    };
    for i in 0..LADOS_ONDA {
        malla.estela(
            camara,
            en(i),
            en(i + 1),
            0.09,
            suyo.unwrap_or([1.0, 0.6, 0.2]),
            1.3 * fuerza,
        );
    }
    let centro = suma(e.sitio, por(e.base.arriba(), 0.3));
    malla.halo(
        camara,
        centro,
        e.radio * 1.5,
        suyo.unwrap_or([1.0, 0.5, 0.15]),
        0.8 * fuerza,
    );
    let nucleo = (1.0 - 3.0 * e.parte()).max(0.0);
    malla.halo(camara, centro, e.radio * 0.55, [1.0, 0.95, 0.8], nucleo);
}

/// El resplandor de la descarga.
fn alumbrar_descarga(malla: &mut Malla, camara: &Camara, d: &Descarga, reloj: f32) {
    let fuerza = fuerza_descarga(d.tiempos);
    let radio = RADIO * 2.4 * d.escala;
    malla.halo(camara, d.centro, radio, d.color, 0.45 * fuerza);
    for tramo in d.tramos(camara.ojo, reloj) {
        alumbrar_tramo(
            malla,
            &tramo,
            camara,
            0.05 * d.escala,
            d.color,
            0.35 * fuerza,
        );
    }
}

/// La señal de un enemigo, de pie en un sitio.
fn poner_senal(malla: &mut Malla, atencion: &Atencion, base: V3, arriba: V3, ojo: V3, tamano: f32) {
    let Some((senal, hace, queda)) = atencion.senal() else {
        return;
    };
    let escala = tamano * aparicion(hace, queda);
    if escala <= 0.0 {
        return;
    }
    let mut pie = Base::RECTA;
    pie.poner(arriba);
    let base = suma(base, por(arriba, 0.05 * tamano * (hace * 3.0).sin()));
    let color = color_senal(senal);
    if senal == Senal::Busca {
        // De cara a la cámara: girando no se leerían.
        let [derecha, _, frente] = de_cara(base, ojo, &pie);
        let (cerca, medio) = (por(derecha, 0.19 * escala), por(arriba, 0.31 * escala));
        let ejes = [derecha, arriba, frente].map(|e| por(e, escala));
        // La de abrir es la misma, cabeza abajo.
        let vuelta = [por(ejes[0], -1.0), por(ejes[1], -1.0), ejes[2]];
        poner_interrogacion(malla, suma(resta(base, cerca), medio), vuelta, color);
        poner_interrogacion(malla, suma(suma(base, cerca), medio), ejes, color);
    } else {
        poner_exclamacion(malla, (base, &pie), hace * 3.0, escala, color);
    }
}

/// Una cuña de seis lados y su punto.
fn poner_exclamacion(
    malla: &mut Malla,
    (sitio, base): (V3, &Base),
    giro: f32,
    escala: f32,
    color: V3,
) {
    const LADOS: usize = 6;
    let punto = |alto: f32, radio: f32, i: usize| {
        let angulo = i as f32 * TAU / LADOS as f32 + giro;
        let (s, c) = angulo.sin_cos();
        suma(sitio, por(base.hacia([c * radio, alto, s * radio]), escala))
    };
    // De abajo arriba: altura y radio de cada anillo, del punto y de la cuña.
    for anillos in [
        [(0.0, 0.0), (0.075, 0.085), (0.15, 0.0)],
        [(0.21, 0.045), (0.56, 0.11), (0.63, 0.0)],
    ] {
        for (n, par) in anillos.windows(2).enumerate() {
            let [(y0, r0), (y1, r1)] = [par[0], par[1]];
            for i in 0..LADOS {
                let tono = por(color, [0.78, 0.92][(i + n) % 2]);
                let [a, b] = [punto(y0, r0, i), punto(y0, r0, i + 1)];
                let [c, d] = [punto(y1, r1, i), punto(y1, r1, i + 1)];
                for (cara, vale) in [([a, c, b], r0 > 0.0), ([b, c, d], r1 > 0.0)] {
                    if vale {
                        malla.triangulo(cara, tono, 1.0, [PROPIA; 3]);
                    }
                }
            }
        }
    }
}

/// Un gancho hecho de barras y su punto, alrededor de un centro. Los ejes son su derecha, su
/// arriba y hacia dónde mira.
fn poner_interrogacion(malla: &mut Malla, centro: V3, ejes: [V3; 3], color: V3) {
    const GRUESO: f32 = 0.038;
    const TRAZO: [[f32; 2]; 7] = [
        [-0.13, 0.13],
        [-0.09, 0.24],
        [0.02, 0.28],
        [0.12, 0.21],
        [0.12, 0.10],
        [0.0, 0.0],
        [0.0, -0.12],
    ];
    let en = |[x, y]: [f32; 2]| suma(centro, suma(por(ejes[0], x), por(ejes[1], y)));
    for par in TRAZO.windows(2) {
        let [[x0, y0], [x1, y1]] = [par[0], par[1]];
        let largo = (x1 - x0).hypot(y1 - y0);
        let (dx, dy) = ((x1 - x0) / largo, (y1 - y0) / largo);
        let a_lo_largo = suma(por(ejes[0], dx), por(ejes[1], dy));
        let a_lo_ancho = suma(por(ejes[0], -dy), por(ejes[1], dx));
        // Un poco más larga, para tapar las esquinas.
        let lados = [
            por(a_lo_largo, largo / 2.0 + GRUESO * 0.6),
            por(a_lo_ancho, GRUESO),
            por(ejes[2], GRUESO),
        ];
        let medio = en([(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
        poner_caja(malla, medio, lados, color);
    }
    let lados = ejes.map(|e| por(e, GRUESO * 1.25));
    poner_caja(malla, en([0.0, -0.25]), lados, color);
}

/// Un trozo recto entre dos caras iguales, tapado por las dos puntas.
fn poner_trozo(malla: &mut Malla, a: &[V3], b: &[V3], color: V3, extra: V3) {
    let n = a.len();
    let medio = |cara: &[V3]| por(cara.iter().copied().fold([0.0; 3], suma), 1.0 / n as f32);
    let (medio_a, medio_b) = (medio(a), medio(b));
    let centro = por(suma(medio_a, medio_b), 0.5);
    let mut poner = |mut cara: [V3; 3]| {
        let normal = vectorial(resta(cara[1], cara[0]), resta(cara[2], cara[0]));
        if escalar(normal, resta(cara[0], centro)) < 0.0 {
            cara.swap(1, 2);
        }
        malla.triangulo(cara, color, 1.0, [extra; 3]);
    };
    for i in 0..n {
        let j = (i + 1) % n;
        poner([a[i], a[j], b[j]]);
        poner([a[i], b[j], b[i]]);
        poner([medio_a, a[i], a[j]]);
        poner([medio_b, b[i], b[j]]);
    }
}

/// Un hexágono tumbado.
fn hexagono([x, z]: [f32; 2], alto: f32, radio: f32, giro: f32) -> [V3; 6] {
    std::array::from_fn(|i| {
        let (s, c) = (giro + i as f32 * TAU / 6.0).sin_cos();
        [x + c * radio, alto, z + s * radio]
    })
}

/// El color de un objetivo según lo que le queda: se va poniendo rojo, y al final parpadea.
fn brasa(color: V3, parte: f32, reloj: f32) -> V3 {
    let sano = (parte * 1.3).min(1.0);
    let mezcla = suma(por(color, sano), por([0.9, 0.16, 0.06], 1.0 - sano));
    let late = if parte < 0.4 {
        0.7 + 0.3 * (reloj * 14.0).sin()
    } else {
        1.0
    };
    por(mezcla, late)
}

/// Uno de los objetivos pegados al casco: una base, el núcleo que gira y cuatro garras que lo sujetan.
fn malla_de_fuera(
    malla: &mut Malla,
    centro: V3,
    hacia: V3,
    vivo: bool,
    encendido: (V3, V3),
    reloj: f32,
) {
    const GRIS: V3 = [0.36, 0.39, 0.45];
    const CLARO: V3 = [0.55, 0.6, 0.67];
    const OSCURO: V3 = [0.2, 0.22, 0.27];
    const QUEMADO: V3 = [0.09, 0.08, 0.08];
    let otro = if hacia[1].abs() > 0.7 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unitario(vectorial(hacia, otro));
    let v = vectorial(hacia, u);
    // Los altos se cuentan desde el casco.
    let en = |x: f32, y: f32, alto: f32| {
        let plano = suma(por(u, x), por(v, y));
        suma(suma(centro, plano), por(hacia, alto - objetivos::SOBRESALE))
    };
    let anillo = |alto: f32, radio: f32, giro: f32| -> [V3; 8] {
        std::array::from_fn(|i| {
            let (s, c) = (giro + (i as f32 + 0.5) * TAU / 8.0).sin_cos();
            en(c * radio, s * radio, alto)
        })
    };
    let mut trozo = |altos: [f32; 2], radios: [f32; 2], giro: f32, (color, extra): (V3, V3)| {
        let [a, b] = [0, 1].map(|i| anillo(altos[i], radios[i], giro));
        poner_trozo(malla, &a, &b, color, extra);
    };
    // Se hunde un poco: el casco puede ir en cuesta.
    trozo([-1.2, 0.5], [3.2, 2.7], 0.0, (GRIS, LISA));
    if vivo {
        trozo([0.5, 1.0], [1.5, 1.2], 0.0, (OSCURO, LISA));
        let giro = reloj * 0.8;
        trozo([1.0, 2.8], [0.7, 1.7], giro, encendido);
        trozo([2.8, 4.4], [1.7, 0.6], giro, encendido);
        trozo([4.5, 4.9], [1.0, 0.7], 0.0, (CLARO, LISA));
    } else {
        trozo([0.5, 1.3], [1.6, 0.3], 0.4, (QUEMADO, LISA));
    }
    for i in 0..4 {
        let (s, c) = (i as f32 * TAU / 4.0).sin_cos();
        let mut garra = |de: [f32; 2], a: [f32; 2], medio: f32| {
            let cara = |[lejos, alto]: [f32; 2]| {
                [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, y]| {
                    let (r, t) = (lejos + x * medio, y * medio);
                    en(c * r - s * t, s * r + c * t, alto)
                })
            };
            poner_trozo(malla, &cara(de), &cara(a), GRIS, LISA);
        };
        // Rotas, cada una por un sitio.
        let corte = if vivo { 1.0 } else { [0.5, 0.9, 0.3, 0.7][i] };
        garra([2.3, 0.4], [2.3, 0.4 + 2.6 * corte], 0.24);
        if vivo {
            garra([2.3, 3.0], [1.1, 4.6], 0.2);
        }
    }
}

/// Los condensadores y las luces del puente, también los que ya están rotos.
fn malla_objetivos(malla: &mut Malla, mundo: &Mundo, color: V3) {
    const GRIS: V3 = [0.36, 0.39, 0.45];
    const CLARO: V3 = [0.55, 0.6, 0.67];
    const OSCURO: V3 = [0.2, 0.22, 0.27];
    const QUEMADO: V3 = [0.09, 0.08, 0.08];
    for o in &mundo.objetivos {
        let encendido = if o.vivo() {
            (brasa(color, o.parte(), mundo.reloj), PROPIA)
        } else {
            (QUEMADO, LISA)
        };
        if o.clase == Meta::Luz {
            let [min, max] = [resta(o.centro, o.medios), suma(o.centro, o.medios)];
            let cara = |z: f32| {
                [
                    [min[0], min[1], z],
                    [max[0], min[1], z],
                    [max[0], max[1], z],
                    [min[0], max[1], z],
                ]
            };
            poner_trozo(
                malla,
                &cara(min[2]),
                &cara(max[2]),
                encendido.0,
                encendido.1,
            );
            continue;
        }
        if let Some(hacia) = o.fuera {
            malla_de_fuera(malla, o.centro, hacia, o.vivo(), encendido, mundo.reloj);
            continue;
        }
        let sitio = [o.centro[0], o.centro[2]];
        let [abajo, arriba] = objetivos::NUCLEO;
        // De uno roto, solo lo que queda por debajo de un corte.
        let queda = if o.vivo() {
            objetivos::ALTO
        } else {
            mundo.tablero.altura_tocon
        };
        let mut columna =
            |altos: [f32; 2], radios: [f32; 2], giro: f32, (color, extra): (V3, V3)| {
                if altos[0] >= queda {
                    return;
                }
                let altos = [altos[0], altos[1].min(queda)];
                let [a, b] = [0, 1].map(|i| hexagono(sitio, altos[i], radios[i], giro));
                poner_trozo(malla, &a, &b, color, extra);
            };
        let alto = objetivos::ALTO;
        columna([0.0, 0.9], [2.2, 1.9], 0.0, (GRIS, LISA));
        columna([0.9, abajo], [1.0, 1.0], 0.0, (OSCURO, LISA));
        columna([abajo, abajo + 0.3], [2.0, 2.0], 0.0, (CLARO, LISA));
        if o.vivo() {
            let giro = mundo.reloj * 0.8;
            columna([abajo + 0.5, arriba - 0.5], [1.05, 1.05], giro, encendido);
        } else {
            // Se ha reventado por el medio.
            columna([abajo + 0.3, abajo + 1.2], [0.7, 0.2], 0.4, (QUEMADO, LISA));
            columna(
                [arriba - 1.0, arriba - 0.3],
                [0.2, 0.7],
                0.9,
                (QUEMADO, LISA),
            );
        }
        columna([arriba - 0.3, arriba], [2.0, 2.0], 0.0, (CLARO, LISA));
        columna([arriba, alto], [1.5, 0.5], 0.0, (GRIS, LISA));
        if queda < alto {
            // La punta astillada de la columna, quemada.
            let radio = if queda > 0.9 { 0.95 } else { 1.8 };
            let [a, b] = [(queda, radio), (queda + 0.7, 0.15)]
                .map(|(alto, radio)| hexagono(sitio, alto, radio, 0.3));
            poner_trozo(malla, &a, &b, QUEMADO, LISA);
        }
        // Los tres pilares, con un filo encendido cada uno.
        for i in 0..3 {
            let (s, c) = (0.5 + i as f32 * TAU / 3.0).sin_cos();
            let mut pilar = |lejos: f32, medio: f32, altos: [f32; 2], (color, extra): (V3, V3)| {
                let [x, z] = [sitio[0] + c * lejos, sitio[1] + s * lejos];
                let cara = |y: f32| {
                    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                        .map(|[a, b]| [x + a * medio, y, z + b * medio])
                };
                // Cada uno se parte por un sitio.
                let corte = if queda < alto {
                    queda * [0.7, 1.0, 0.85][i]
                } else {
                    alto
                };
                if altos[0] < corte {
                    let alto = altos[1].min(corte);
                    poner_trozo(malla, &cara(altos[0]), &cara(alto), color, extra);
                }
            };
            pilar(1.7, 0.27, [0.6, arriba + 0.7], (GRIS, LISA));
            pilar(1.42, 0.08, [1.4, arriba], encendido);
        }
    }
    for c in &mundo.cascotes {
        let [a, b] = c.caras();
        poner_trozo(malla, &a, &b, rgb(c.color), LISA);
    }
}

/// El haz que señala cada punto estratégico desde lejos, el resplandor de las luces del puente y el escudo
/// que lo protege.
fn luz_de_objetivos(malla: &mut Malla, mundo: &Mundo, camara: &Camara, color: V3) {
    let protegido = mundo.puente_protegido();
    for o in mundo.objetivos.iter().filter(|o| o.vivo()) {
        let suyo = brasa(color, o.parte(), mundo.reloj);
        if o.clase == Meta::Punto {
            let lejos = largo(resta(o.centro, camara.ojo));
            // De lejos, más ancho: así se ve igual de bien.
            let sube = o.fuera.unwrap_or([0.0, 1.0, 0.0]);
            let cielo = |alto: f32| suma(o.centro, por(sube, alto));
            let blanco = suma(por(suyo, 0.6), [0.4; 3]);
            malla.estela(
                camara,
                cielo(90.0),
                o.centro,
                0.7 + lejos * 0.012,
                suyo,
                1.3,
            );
            malla.estela(
                camara,
                cielo(60.0),
                o.centro,
                0.2 + lejos * 0.004,
                blanco,
                0.9,
            );
            malla.halo(camara, o.centro, 4.0, suyo, 0.3);
            continue;
        }
        let ancho = o.medios[0];
        malla.halo(camara, o.centro, 2.2 * ancho, suyo, 0.45);
        if protegido {
            let fase = mundo.reloj * 2.0 + o.centro[0] * 0.3;
            let delante = suma(o.centro, [0.0, 0.0, -1.5 * ancho]);
            let fuerza = 0.5 + 0.15 * fase.sin();
            malla.halo(camara, delante, 4.5 * ancho, rgb(mundo::ESCUDO), fuerza);
        }
    }
}

/// Las dianas de práctica y las ayudas, cerradas o abiertas, las señales y los objetivos.
fn malla_dianas(mundo: &Mundo, ojo: V3, color: V3, color_objetivos: V3) -> Malla {
    let mut malla = Malla::default();
    for ayuda in mundo.ayudas.iter().filter(|a| a.abierta) {
        let [x, z] = ayuda.sitio;
        let alto = ALTURA_DIANA + 0.06 * (mundo.reloj * 2.0 + x).sin();
        let giro = Giro::new([0.0, 1.0, 0.0], mundo.reloj * 1.6 + x);
        poner_premio(
            &mut malla,
            ayuda.premio,
            rgb(ayuda.color),
            [x, alto, z],
            giro,
        );
    }
    malla_bombas(&mut malla, mundo);
    malla_misiles(&mut malla, mundo);
    malla_objetivos(&mut malla, mundo, color_objetivos);
    for e in &mundo.enemigos {
        let cabeza = e.cuerpo.cabeza();
        // La de las torres, grande, que está lejos.
        let tamano = if e.tipo.vigila() { 3.0 } else { 1.0 };
        let base = suma(cabeza, por(e.cuerpo.arriba(), e.alto_de_la_senal()));
        poner_senal(
            &mut malla,
            &e.atencion,
            base,
            e.cuerpo.arriba(),
            ojo,
            tamano,
        );
    }
    let cerradas = mundo.ayudas.iter().filter(|a| !a.abierta);
    let practica = mundo.dianas.iter().map(|sitio| (sitio, color));
    let todas = practica.chain(cerradas.map(|a| (&a.sitio, por(rgb(a.color), 0.8))));
    for (i, ([x, z], color)) in todas.enumerate() {
        let giro = Giro::new([0.0, 1.0, 0.0], mundo.reloj * 1.2 + i as f32);
        let alto = ALTURA_DIANA + 0.05 * (mundo.reloj * 2.0 + i as f32).sin();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                for c in [-1.0, 1.0] {
                    let mut cara = [[a, 0.0, 0.0], [0.0, b * 1.25, 0.0], [0.0, 0.0, c]];
                    if a * b * c < 0.0 {
                        cara.swap(0, 1);
                    }
                    let cara = cara.map(|v| suma([*x, alto, *z], por(giro.girar(v), RADIO_DIANA)));
                    malla.triangulo(cara, color, 1.0, [PROPIA; 3]);
                }
            }
        }
    }
    malla
}

/// Dos direcciones perpendiculares a otra, la segunda lo más vertical que se pueda.
fn alrededor(rumbo: V3) -> [V3; 2] {
    let u = vectorial([0.0, 1.0, 0.0], rumbo);
    let u = if largo(u) < 1e-3 {
        [1.0, 0.0, 0.0]
    } else {
        unitario(u)
    };
    [u, vectorial(rumbo, u)]
}

/// Un mecha, listo para dibujar: la postura de sus huesos, y los colores de sus piezas.
/// Las piezas están siempre en la tarjeta gráfica: son muchas para llevarlas en cada fotograma.
struct Estampa {
    huesos: Vec<f32>,
    tonos: [f32; 4 * TONOS],
    /// De lejos, sin los detalles, que no se distinguen.
    cerca: bool,
    /// Cuál de las mallas: las de los enemigos, en el orden de `Hechura`, y detrás las de los mechas del jugador.
    cual: usize,
    filo: Filo,
}

const TONOS: usize = mecha::piezas::TONOS;
// Los que caben en el shader.
const _: () = assert!(pilotables::SUS_HUESOS == 20);

impl Estampa {
    fn new(mecha: &Mecha, cuerpo: &Cuerpo, color: V3, brillo: f32, cerca: bool) -> Self {
        let brillo = brillo.min(1.0);
        let hechura = mecha.talle.hechura;
        let tanque = matches!(hechura, Hechura::Bipedo | Hechura::Acorazado);
        let rojiblanco = matches!(hechura, Hechura::Pesado | Hechura::Ligero);
        // Con aristas oscuras se ven más apagados que los otros.
        let color = if tanque { por(color, 1.22) } else { color };
        let mut tonos = [0.0; 4 * TONOS];
        for (suyos, tono) in tonos.chunks_exact_mut(4).zip([
            DelMecha::Blindaje,
            DelMecha::Claro,
            DelMecha::Oscuro,
            DelMecha::Canon,
            DelMecha::Boca,
            DelMecha::Luz,
            DelMecha::Adorno,
            DelMecha::Ojo,
            DelMecha::Oro,
        ]) {
            let ([r, g, b], brillo) = match tono {
                // Los tanques, de chapa lisa, con lo mecánico más oscuro. El pesado lleva franjas naranjas y pilotos verdes.
                DelMecha::Claro if tanque => (suma(por(color, 0.4), [0.5; 3]), brillo),
                DelMecha::Oscuro if hechura == Hechura::Bipedo => {
                    (suma(por(color, 0.5), [0.04; 3]), brillo)
                }
                DelMecha::Oscuro if tanque => (suma(por(color, 0.15), [0.13; 3]), brillo),
                DelMecha::Canon if tanque => ([0.11, 0.12, 0.14], 0.9),
                DelMecha::Boca if tanque && mecha.carga.is_none() => ([0.17, 0.18, 0.2], 0.9),
                DelMecha::Luz if tanque => ([0.42, 0.88, 0.54], 1.4),
                // El grande y el ligero, del suyo, con unas planchas rojas, lo mecánico oscuro y algo dorado por dentro.
                DelMecha::Adorno if rojiblanco => ([0.76, 0.12, 0.16], 0.95),
                DelMecha::Blindaje => (color, brillo),
                DelMecha::Claro => (suma(por(color, 0.7), [0.3; 3]), brillo),
                DelMecha::Oscuro => ([0.27, 0.24, 0.27], 0.9),
                DelMecha::Canon => ([0.1, 0.09, 0.11], 0.9),
                DelMecha::Boca => (mecha.carga)
                    .map_or((suma(por(color, 0.5), [0.05; 3]), brillo), |c| {
                        (rgb(c), 1.3)
                    }),
                DelMecha::Luz => ([1.0, 0.93, 0.68], 1.4),
                DelMecha::Adorno => ([0.94, 0.5, 0.29], 0.95),
                DelMecha::Oro => ([0.78, 0.54, 0.15], 0.95),
                DelMecha::Ojo => ([0.96, 0.17, 0.13], 1.3),
            };
            suyos.copy_from_slice(&[r, g, b, brillo]);
        }
        Self {
            huesos: (mecha.huesos().iter())
                .map(|hueso| cuerpo.marco.map_or(*hueso, |m| mecha::en(&m, hueso)))
                .flat_map(|hueso| mecha::matriz(&hueso, mecha.talle.tamano))
                .collect(),
            tonos,
            cerca,
            cual: hechura as usize,
            filo: if tanque || rojiblanco {
                DE_LOS_TANQUES
            } else {
                DE_LOS_ENEMIGOS
            },
        }
    }
}

/// Un caza o un aerodeslizador, listo para dibujar: cuál es, contando los de los cazas y luego los otros, dónde está
/// y cómo mira, sus colores.
struct EstampaDeNave {
    cual: usize,
    postura: [f32; 16],
    tonos: [f32; 4 * caza::piezas::TONOS],
    cerca: bool,
    filo: Filo,
}

/// Cómo se pintan las aristas de una nave: su color, su ancho, en lo que miden sus piezas, y su luz.
#[derive(Clone, Copy)]
struct Filo {
    color: V3,
    ancho: f32,
    luz: f32,
}

/// Las aristas finas y claras que llevan los enemigos.
const DE_LOS_ENEMIGOS: Filo = Filo {
    color: [0.0; 3],
    ancho: -1.0,
    luz: 0.0,
};

/// Las oscuras de los mechas y los tanques bípedos, como las de un dibujo.
const DE_LOS_TANQUES: Filo = Filo {
    color: [0.14, 0.15, 0.17],
    ancho: 0.0022,
    luz: 0.9,
};

/// Las corbetas que se ven: son grandes, y sus detalles se distinguen de más lejos.
fn estampas_de_corbetas(mundo: &Mundo, config: &corbetas::Ajustes, ojo: V3) -> Vec<EstampaDeNave> {
    let las_de_antes = caza::MODELOS.len() + aerodeslizador::MODELOS.len() + MODELOS.len();
    let filo = Filo {
        color: [0.14, 0.15, 0.17],
        ancho: 0.0016,
        luz: 0.6,
    };
    let sus_torretas = las_de_antes + corbetas::modelos::MODELOS.len();
    let sus_armas = sus_torretas + corbetas::torretas::partes().len();
    let torretas = mundo.corbetas.iter().flat_map(|c| {
        let cerca = largo(resta(c.centro, ojo)) < DETALLE_DE_CORBETA;
        let suyo = config.de(c.modelo);
        let de_torreta = corbetas::torretas::tonos(rgb(suyo.color));
        c.torretas(suyo).flat_map(move |(_, soporte, angulos)| {
            (soporte.clase.partes().iter()).map(move |(parte, mueve)| EstampaDeNave {
                cual: sus_torretas + parte,
                postura: postura(
                    soporte.giro(*mueve, angulos).luego(c.giro()),
                    c.escala(),
                    c.en(soporte.sitio),
                ),
                tonos: de_torreta,
                cerca,
                filo,
            })
        })
    });
    let cascos = mundo.corbetas.iter().flat_map(|c| {
        let suyo = config.de(c.modelo);
        let tonos = (c.modelo).tonos(rgb(suyo.color), rgb(suyo.color_adorno), 1.0);
        let pieza = |cual: usize, sitio: V3| EstampaDeNave {
            cual,
            postura: postura(c.giro(), c.escala(), sitio),
            tonos,
            cerca: largo(resta(c.centro, ojo)) < DETALLE_DE_CORBETA,
            filo,
        };
        // El casco, y las armas que lleve.
        let mut suyas = vec![pieza(las_de_antes + c.modelo as usize, c.centro)];
        suyas.extend(c.bocas(suyo).into_iter().map(|p| pieza(sus_armas, p)));
        let lanzaderas = c.lanzaderas(suyo).enumerate();
        suyas.extend(lanzaderas.map(|(i, p)| pieza(sus_armas + 1 + i, p)));
        suyas
    });
    cascos.chain(torretas).collect()
}

/// Los cohetes que vuelan y se ven.
fn estampas_de_cohetes(mundo: &Mundo, camara: &Camara, aspecto: f32) -> Vec<EstampaDeNave> {
    let cual = caza::MODELOS.len()
        + aerodeslizador::MODELOS.len()
        + MODELOS.len()
        + corbetas::modelos::MODELOS.len()
        + corbetas::torretas::partes().len()
        + corbetas::modelos::armas().len();
    let tonos = cohetes::tonos();
    (mundo.disparos.iter())
        .filter(|d| d.cohete && camara.puede_ver(aspecto, &mundo.tablero, d.sitio, ABULTA))
        .map(|d| EstampaDeNave {
            cual,
            postura: postura(hacia(d.rumbo), 1.0, d.sitio),
            tonos,
            cerca: true,
            filo: Filo {
                color: [0.2, 0.21, 0.24],
                ancho: 0.0012,
                luz: 0.6,
            },
        })
        .collect()
}

/// La Super Corbeta y sus torretas. De la que lleva el artillero, que mira desde dentro, solo los cañones.
fn estampas_de_la_super(mundo: &Mundo) -> Vec<EstampaDeNave> {
    let Some(s) = mundo.super_corbeta.as_ref().filter(|_| mundo.vivo()) else {
        return Vec::new();
    };
    let sus_torretas = caza::MODELOS.len()
        + aerodeslizador::MODELOS.len()
        + MODELOS.len()
        + corbetas::modelos::MODELOS.len();
    // Va la última, detrás de los cohetes.
    let casco =
        sus_torretas + corbetas::torretas::partes().len() + corbetas::modelos::armas().len() + 1;
    let suyo = s.ajustes;
    let [color, luces, motores] = [suyo.color, suyo.color_luces, suyo.color_motores].map(rgb);
    let filo = Filo {
        color: [0.14, 0.15, 0.17],
        ancho: 0.0009,
        luz: 0.6,
    };
    let mut todas = vec![EstampaDeNave {
        cual: casco,
        postura: postura(s.giro(), s.escala(), s.centro),
        tonos: corbetas::nuestra::tonos(color, luces, motores),
        cerca: true,
        filo,
    }];
    let tonos = corbetas::torretas::tonos(color);
    for (i, t) in s.torretas.iter().enumerate() {
        let soporte = s.soporte(i);
        let desde_dentro = i == s.actual && !s.desde_fuera;
        for (parte, mueve) in soporte.clase.partes() {
            let apunta = *mueve == corbetas::torretas::Mueve::Apunta;
            // A la que han destruido le queda el pie.
            if desde_dentro && !apunta || !t.viva() && *mueve != corbetas::torretas::Mueve::Nada {
                continue;
            }
            let giro = soporte.giro(*mueve, t.angulos);
            let atras = if apunta { s.retroceso(i) } else { 0.0 };
            let sitio = suma(soporte.sitio, giro.girar([0.0, 0.0, atras]));
            todas.push(EstampaDeNave {
                cual: sus_torretas
                    + match desde_dentro {
                        true => corbetas::torretas::POR_DENTRO,
                        false => *parte,
                    },
                postura: postura(giro.luego(s.giro()), s.escala(), s.en(sitio)),
                tonos,
                cerca: true,
                filo,
            });
        }
    }
    todas
}

/// El giro de lo que va de punta hacia un rumbo.
fn hacia([x, y, z]: V3) -> Giro {
    Giro::new([1.0, 0.0, 0.0], y.atan2(x.hypot(z)))
        .luego(Giro::new([0.0, 1.0, 0.0], (-x).atan2(-z)))
}

fn filo_de(ficha: &Ficha) -> Filo {
    Filo {
        color: rgb(ficha.color_aristas),
        ancho: ficha.ancho_aristas / 1000.0,
        luz: ficha.brillo_aristas / 100.0,
    }
}

/// La del mecha del jugador, si lleva uno y no espera a volver.
fn estampa_del_mecha(mundo: &Mundo, ficha: &Ficha) -> Option<Estampa> {
    let andante = mundo.andante.as_ref().filter(|_| mundo.vivo())?;
    let cual = mundo.modelo().mecha()?;
    let (giro, pies) = (mundo.giro_del_mecha(), mundo.pies());
    Some(Estampa {
        huesos: (andante.cuerpo.huesos().iter())
            .flat_map(|hueso| mecha::matriz(&mecha::girado(hueso, giro, pies), pilotables::TAMANO))
            .collect(),
        tonos: pilotables::tonos(cual, rgb(ficha.color), mundo.brillo()),
        cerca: true,
        cual: Hechura::PIEZAS.len() + cual,
        filo: filo_de(ficha),
    })
}

/// La de la nave del jugador, si no espera a volver.
fn estampa_del_jugador(mundo: &Mundo, ficha: &Ficha) -> Option<EstampaDeNave> {
    let modelo = mundo.modelo();
    if modelo.mecha().is_some() || mundo.super_corbeta.is_some() {
        return None;
    }
    mundo.vivo().then(|| EstampaDeNave {
        cual: caza::MODELOS.len() + aerodeslizador::MODELOS.len() + modelo as usize,
        postura: postura(mundo.nave.giro(), TAMANO, mundo.centro()),
        tonos: modelo.tonos(rgb(ficha.color), mundo.brillo()),
        cerca: true,
        filo: filo_de(ficha),
    })
}

/// Los cazas y los aerodeslizadores que se ven. Son macizos; la burbuja del Dagger va aparte, con lo que es de cristal.
fn estampas_de_naves(mundo: &Mundo, camara: &Camara, aspecto: f32) -> Vec<EstampaDeNave> {
    (mundo.enemigos.iter())
        .filter(|e| e.caza.is_some() || e.aerodeslizador.is_some())
        .filter(|e| camara.puede_ver(aspecto, &mundo.tablero, e.cuerpo.centro(), ABULTA))
        .filter_map(|e| {
            let (color, brillo) = (rgb(mundo.pintura(e)), e.brillo());
            let (cual, giro, tamano, tonos) = match (&e.caza, &e.aerodeslizador) {
                (Some(c), _) => {
                    let m = c.modelo;
                    (
                        m as usize,
                        c.giro(),
                        TAMANO_DEL_CAZA,
                        m.tonos(color, brillo),
                    )
                }
                (_, Some(a)) => {
                    let (cual, tonos) = (a.modelo as usize, a.modelo.tonos(color, brillo));
                    let cual = caza::MODELOS.len() + cual;
                    (cual, a.giro(), aerodeslizador::TAMANO, tonos)
                }
                _ => return None,
            };
            let centro = e.cuerpo.centro();
            Some(EstampaDeNave {
                cual,
                postura: postura(giro, tamano, centro),
                tonos,
                cerca: largo(resta(centro, camara.ojo)) < 2.0 * DETALLE,
                filo: DE_LOS_ENEMIGOS,
            })
        })
        .collect()
}

/// Las piezas de un caza o de un aerodeslizador, igual que las de un mecha: en el color van su hueso, que es siempre el mismo, su tono y
/// su placa. Con medidas, los bordes son lo que hay de verdad hasta cada arista, para darles un ancho.
fn malla_de_la_nave(piezas: &[PiezaDeCaza], medidas: bool) -> (Malla, i32) {
    let mut malla = Malla::default();
    let mut detalles = 0;
    for fina in [false, true] {
        detalles = (malla.0.len() / POR_VERTICE) as i32;
        for pieza in piezas.iter().filter(|p| p.fina == fina) {
            let datos = [0, pieza.tono, pieza.placa].map(|n| n as f32);
            malla.de_una_pieza(&pieza.triangulos, datos, medidas);
        }
    }
    (malla, detalles)
}

/// Las piezas de un mecha, cada una como la ve su hueso; en el color van su hueso, su tono y su placa. Al
/// final, los detalles: también se devuelve dónde empiezan.
fn malla_del_mecha(piezas: &[PiezaDeMecha]) -> (Malla, i32) {
    let mut malla = Malla::default();
    let mut detalles = 0;
    for fina in [false, true] {
        detalles = (malla.0.len() / POR_VERTICE) as i32;
        for pieza in piezas.iter().filter(|p| p.fina == fina) {
            let datos = [pieza.hueso, pieza.tono as usize, pieza.placa].map(|n| n as f32);
            for (esquinas, lisos) in &pieza.triangulos {
                let mut bordes = ESQUINAS;
                for i in (0..3).filter(|i| lisos[*i]) {
                    bordes.iter_mut().for_each(|b| b[i] = 1.0);
                }
                malla.triangulo(*esquinas, datos, 0.0, bordes);
            }
        }
    }
    (malla, detalles)
}

/// Las de una torre, igual: en el color van su hueso, su tono y, si es un cohete en su tubo, cuál, contando desde uno.
fn malla_de_la_torre(piezas: &[PiezaDeTorre]) -> (Malla, i32) {
    let mut malla = Malla::default();
    let mut detalles = 0;
    for fina in [false, true] {
        detalles = (malla.0.len() / POR_VERTICE) as i32;
        for pieza in piezas.iter().filter(|p| p.fina == fina) {
            let cohete = pieza.cohete.map_or(0, |c| c + 1);
            let datos = [pieza.hueso, pieza.tono, cohete].map(|n| n as f32);
            malla.de_una_pieza(&pieza.triangulos, datos, true);
        }
    }
    (malla, detalles)
}

/// Las aristas de las torres.
const DE_LAS_TORRES: Filo = Filo {
    color: [0.14, 0.15, 0.17],
    ancho: 0.006,
    luz: 1.0,
};

/// Una torre, lista para dibujar.
struct EstampaDeTorre {
    huesos: [f32; 16 * de_torre::HUESOS],
    tonos: [f32; 4 * de_torre::TONOS],
    /// De una de cohetes: desde qué tubo le quedan en cada mitad, y los que caben.
    cohetes: Option<[f32; 3]>,
    cerca: bool,
}

impl EstampaDeTorre {
    fn new(torre: &Torre, e: &Enemigo, cerca: bool) -> Self {
        let (color, rota) = (rgb(e.color), e.desarmada());
        let lanzadera = torre.lanzadera.as_ref();
        let tinte = |parte: V3| [0, 1, 2].map(|i| color[i] * parte[i]);
        const ACERO: V3 = [0.4, 0.43, 0.48];
        // Se enciende según se acerca su disparo.
        let carga = if rota {
            0.0
        } else {
            e.brillo().clamp(0.0, 1.0)
        };
        let encendida = [0, 1, 2].map(|i| ACERO[i] + (COLOR_CANON[i] - ACERO[i]) * carga);
        let mut tonos = [0.0; 4 * de_torre::TONOS];
        for (suyos, tono) in tonos.chunks_exact_mut(4).zip([
            DeLaTorre::Cuerpo,
            DeLaTorre::Claro,
            DeLaTorre::Gris,
            DeLaTorre::Diente,
            DeLaTorre::Acero,
            DeLaTorre::Negro,
            DeLaTorre::Naranja,
            DeLaTorre::Carga,
        ]) {
            // Con más de 1,1 brilla solo.
            let ([r, g, b], luz) = match tono {
                DeLaTorre::Cuerpo => (color, 1.0),
                DeLaTorre::Claro => (tinte([0.758, 0.8125, 0.866]), 1.0),
                DeLaTorre::Gris => (tinte([0.579, 0.625, 0.68]), 1.0),
                DeLaTorre::Diente => ([0.2, 0.2, 0.21], 1.0),
                DeLaTorre::Acero => (ACERO, 1.0),
                DeLaTorre::Negro => ([0.07, 0.075, 0.085], 1.0),
                DeLaTorre::Naranja => ([0.9, 0.4, 0.1], 1.0),
                DeLaTorre::Carga => (encendida, 1.0 + 0.5 * carga),
            };
            suyos.copy_from_slice(&[r, g, b, luz]);
        }
        let huesos = danos::huesos_de_la_torre(torre, e);
        Self {
            huesos: std::array::from_fn(|i| huesos[i / 16][i % 16]),
            tonos,
            cohetes: lanzadera
                .map(|l| [l.quedan_desde(0), l.quedan_desde(1), l.salva].map(|n| n as f32)),
            cerca,
        }
    }
}

/// Las torres que se ven. Son macizas, como los mechas.
fn estampas_de_torres(mundo: &Mundo, camara: &Camara, aspecto: f32) -> Vec<EstampaDeTorre> {
    (mundo.enemigos.iter())
        .filter_map(|e| Some((e, e.cuerpo.torre.as_ref()?)))
        .filter(|(e, _)| {
            let medio = suma(e.cuerpo.centro(), por(e.cuerpo.arriba(), 1.0));
            camara.cabe(aspecto, medio, ABULTA_TORRE)
        })
        .map(|(e, torre)| {
            let cerca = largo(resta(e.cuerpo.centro(), camara.ojo)) < 2.0 * DETALLE;
            EstampaDeTorre::new(torre, e, cerca)
        })
        .collect()
}

/// Todo lo que es de cristal. Lo más lejano va primero.
fn malla_cristal(mundo: &Mundo, camara: &Camara, aspecto: f32) -> Malla {
    let mut cosas: Vec<(f32, Malla)> = Vec::new();
    let mut poner = |sitio: V3, dibuja: &dyn Fn(&mut Malla)| {
        let mut malla = Malla::default();
        dibuja(&mut malla);
        cosas.push((largo(resta(sitio, camara.ojo)), malla));
    };
    let ligeros = |e: &&Enemigo| !e.tipo.vigila() && e.cuerpo.mecha.is_none();
    for e in mundo.enemigos.iter().filter(ligeros) {
        let centro = e.cuerpo.centro();
        // Son muchos, y cada uno tiene cientos de caras.
        if !camara.puede_ver(aspecto, &mundo.tablero, centro, ABULTA) {
            continue;
        }
        if let Some(caza) = &e.caza {
            // De ellos solo es de cristal la burbuja del Dagger, y de lejos no se distingue.
            if caza.modelo == caza::Modelo::Dagger && largo(resta(centro, camara.ojo)) < DETALLE {
                let giro = caza.giro();
                poner(centro, &|malla| {
                    for (esquinas, _, normales) in dagger::burbuja() {
                        for (v, n) in esquinas.iter().zip(normales.iter().flatten()) {
                            let sitio = suma(centro, por(giro.girar(*v), TAMANO_DEL_CAZA));
                            malla.vertice(sitio, giro.girar(*n), CRISTAL_AHUMADO, 0.5, [1.0; 3]);
                        }
                    }
                });
            }
        }
    }
    cosas.sort_by(|a, b| b.0.total_cmp(&a.0));
    Malla(cosas.into_iter().flat_map(|(_, malla)| malla.0).collect())
}

/// Los mechas que se ven. Son macizos: con tantas piezas, a través de unas se verían las otras.
fn estampas(mundo: &Mundo, camara: &Camara, aspecto: f32) -> Vec<Estampa> {
    let se_ve = |e: &&Enemigo| camara.puede_ver(aspecto, &mundo.tablero, e.cuerpo.centro(), ABULTA);
    (mundo.enemigos.iter())
        .filter(|e| e.cuerpo.mecha.is_some())
        .filter(se_ve)
        .filter_map(|e| {
            let cerca = largo(resta(e.cuerpo.centro(), camara.ojo)) < DETALLE;
            let mecha = e.cuerpo.mecha.as_ref()?;
            Some(Estampa::new(
                mecha,
                &e.cuerpo,
                rgb(e.color),
                e.brillo(),
                cerca,
            ))
        })
        .collect()
}

/// Las puertas de los hangares que siguen en pie: un campo de energía que late, y que brilla más cuando sale alguien.
fn luz_de_los_hangares(malla: &mut Malla, mundo: &Mundo, camara: &Camara) {
    const LEJOS: f32 = 170.0;
    let (color, [_, _, adelante]) = (rgb(mundo.color_hangares()), camara.ejes());
    for (i, h) in mundo
        .hangares
        .iter()
        .enumerate()
        .filter(|(_, h)| h.en_pie())
    {
        let lejos = h.hangar.lejos(camara.ojo);
        if lejos > LEJOS {
            continue;
        }
        let sale = (mundo.enemigos.iter()).any(|e| e.sale.is_some_and(|s| s.hangar == i));
        let late = 1.0 + 0.08 * (mundo.reloj * 2.6 + 2.0 * i as f32).sin();
        let fuerza = late * if sale { 1.7 } else { 1.0 };
        for brillo in h.hangar.brillos() {
            match brillo {
                // De lejos las líneas solo hacen ruido.
                Brillo::Linea(_, medio, _) if medio < 0.1 && lejos > 45.0 => {}
                Brillo::Linea([a, b], medio, suya) => {
                    malla.estela(camara, a, b, medio, color, suya * fuerza);
                }
                Brillo::Placa(p, uv, suya) => {
                    for i in [0, 1, 2, 0, 2, 3] {
                        let [x, y] = uv[i];
                        malla.vertice(p[i], adelante, color, suya * fuerza, [x, y, 0.1]);
                    }
                }
            }
        }
        // Un impacto en su escudo lo enciende un instante.
        if h.escudo > 0 && h.tocado < 0.35 {
            let [centro, medios] = h.hangar.bulto();
            let fuerza = 0.35 * (1.0 - h.tocado / 0.35);
            malla.halo(camara, centro, 1.3 * medios[2], rgb(mundo::ESCUDO), fuerza);
        }
    }
}

/// Los repulsores de la espalda del mecha: dos discos que se encienden y un chorro corto de luz, sin fuego.
fn luz_de_los_repulsores(malla: &mut Malla, mundo: &Mundo, camara: &Camara) {
    let Some(andante) = &mundo.andante else {
        return;
    };
    let fuerza = andante.cuerpo.chorro;
    if fuerza < 0.02 {
        return;
    }
    const AZUL: V3 = [0.45, 0.78, 1.0];
    const BLANCO: V3 = [0.86, 0.96, 1.0];
    let late = 1.0 + 0.1 * (mundo.reloj * 47.0).sin() + 0.06 * (mundo.reloj * 71.0).sin();
    let fuerza = fuerza * late;
    for [sitio, hacia] in mundo.repulsores() {
        let en = |lejos: f32| suma(sitio, por(hacia, lejos));
        malla.halo(
            camara,
            en(0.05),
            0.2 + 0.1 * fuerza.min(2.0),
            AZUL,
            0.75 * fuerza.min(1.4),
        );
        malla.halo(camara, en(0.03), 0.1, BLANCO, 1.1 * fuerza.min(1.2));
        malla.estela(
            camara,
            en(0.2 + 0.42 * fuerza),
            en(0.0),
            0.075,
            AZUL,
            1.1 * fuerza.min(1.3),
        );
        malla.estela(
            camara,
            en(0.1 + 0.2 * fuerza),
            en(0.0),
            0.04,
            BLANCO,
            1.2 * fuerza.min(1.3),
        );
    }
}

/// Un resplandor que mide más que esto es el de algo grande: un objetivo o una torre.
const GRANDE: f32 = 3.0;

/// Lo que solo es luz: las llamas de los motores, los disparos, los destellos y
/// los trozos que saltan.
fn malla_luz(mundo: &Mundo, camara: &Camara, color: V3, color_objetivos: V3) -> Malla {
    let mut malla = Malla::default();
    luz_de_objetivos(&mut malla, mundo, camara, color_objetivos);
    luz_de_los_hangares(&mut malla, mundo, camara);
    let blanco = [1.0; 3];
    // El corazón de un fuego es más claro.
    let claro = |color: V3| suma(por(color, 0.65), por(blanco, 0.35));
    if mundo.vivo() && mundo.super_corbeta.is_none() {
        // Las llamas de los motores, más largas cuanto más corre.
        let (giro, empuje) = (mundo.nave.giro(), mundo.empuje());
        for ([x, y, z], radio) in mundo.modelo().motores() {
            let en = |atras: f32| {
                let sitio = [*x, *y, z + atras];
                suma(mundo.centro(), giro.girar(por(sitio, TAMANO)))
            };
            let ([halo, brillo], ancho) = ([radio * 1.5, 0.8], radio * 0.62);
            let ([desde, hasta, corre], atras) = ([-0.05, 0.1, 0.6], 0.02);
            let fuego = rgb(mundo.motores());
            malla.halo(camara, en(atras), halo, claro(fuego), brillo);
            let cola = en(hasta + corre * empuje);
            malla.estela(camara, cola, en(desde), ancho, fuego, 1.3);
        }
        luz_de_los_repulsores(&mut malla, mundo, camara);
        for cual in 0..2 {
            malla.hilo(camara, mundo.estela.hilo(cual), 0.05, claro(color));
        }
        if mundo.a_salvo() {
            let late = 0.22 + 0.06 * (mundo.reloj * 9.0).sin();
            malla.halo(camara, mundo.centro(), 1.3, [0.35, 0.7, 1.0], late);
        }
    }
    let (mut senales, mut bocas) = (Vec::new(), Vec::new());
    // Los fuegos de los enemigos, con la fuerza en negativo: si se sumaran al resplandor de su cuerpo, el azul de un
    // caza rojo se vería violeta. Van encima de los cuerpos.
    let mut fuegos = Malla::default();
    for (e, caza) in mundo
        .enemigos
        .iter()
        .filter_map(|e| Some((e, e.caza.as_ref()?)))
    {
        // Las llamas de sus motores.
        let (centro, giro) = (e.cuerpo.centro(), caza.giro());
        if se_ven(&mundo.tablero, camara.ojo, centro) {
            let fuego = rgb(mundo.motores_de(e));
            for [x, y, z] in caza.modelo.toberas() {
                let en = |z: f32| suma(centro, por(giro.girar([x, y, z]), TAMANO_DEL_CAZA));
                fuegos.halo(camara, en(z + 0.03), 0.12, fuego, -1.4);
                fuegos.estela(camara, en(z + 0.75), en(z), 0.075, fuego, -1.8);
            }
        }
    }
    for (e, a) in (mundo.enemigos.iter()).filter_map(|e| Some((e, e.aerodeslizador.as_ref()?))) {
        // Las suyas son más cortas, para que se les vea la cola.
        let centro = e.cuerpo.centro();
        if se_ven(&mundo.tablero, camara.ojo, centro) {
            let fuego = rgb(mundo.motores_de(e));
            for [x, y, z] in a.modelo.toberas() {
                let en = |z: f32| suma(centro, a.llevar([x, y, z]));
                fuegos.halo(camara, en(z + 0.03), 0.09, fuego, -1.4);
                fuegos.estela(camara, en(z + 0.4), en(z), 0.06, fuego, -1.8);
            }
        }
    }
    if let Some(s) = mundo.super_corbeta.as_ref().filter(|_| mundo.vivo()) {
        let fuego = rgb(s.ajustes.color_motores);
        for ([x, y, z], radio) in corbetas::nuestra::TOBERAS {
            let en = |atras: f32| s.en([x, y, z + atras]);
            let radio = radio * s.escala();
            fuegos.halo(camara, en(0.02), 1.5 * radio, fuego, -0.9);
            fuegos.estela(camara, en(0.5), en(-0.02), 0.7 * radio, fuego, -1.5);
        }
    }
    for c in &mundo.corbetas {
        let ajustes = mundo.ajustes_de_corbetas().de(c.modelo);
        let (fuego, empuje) = (rgb(ajustes.color_motores), c.empuje(ajustes));
        for ([x, y, z], radio) in c.modelo.toberas() {
            let en = |atras: f32| c.en([*x, *y, z + atras]);
            let radio = radio * c.escala();
            fuegos.halo(camara, en(0.02), 1.5 * radio, fuego, -0.9);
            fuegos.estela(
                camara,
                en(0.12 + 0.55 * empuje),
                en(-0.02),
                0.7 * radio,
                fuego,
                -1.5,
            );
        }
    }
    for (e, mecha) in (mundo.enemigos.iter()).filter_map(|e| Some((e, e.cuerpo.mecha.as_ref()?))) {
        if !se_ven(&mundo.tablero, camara.ojo, e.cuerpo.centro()) {
            continue;
        }
        if mecha.chorro > 0.03 {
            let fuego = rgb(mundo.motores_de(e));
            for tobera in mecha.toberas() {
                let [sale, hacia] = tobera.map(|p| e.cuerpo.marco.map_or(p, |m| m.en(p)));
                let punta = suma(sale, por(resta(hacia, sale), 1.2 * mecha.chorro));
                fuegos.halo(camara, sale, 0.32, fuego, -1.6 * mecha.chorro);
                fuegos.estela(camara, punta, sale, 0.13, fuego, -2.2 * mecha.chorro);
            }
        }
        if let Some(carga) = mecha.carga {
            // Avisa de lo que va a disparar.
            fuegos.halo(camara, e.cuerpo.boca(), 0.3, rgb(carga), -1.3);
        }
    }
    for d in mundo.disparos.iter().filter(|d| d.cohete) {
        // La de los cazas, a la medida de su tubo.
        let en = |atras: f32| suma(d.sitio, por(d.rumbo, -cohetes::MEDIO - atras));
        fuegos.halo(camara, en(0.02), 0.1, cohetes::LLAMA, -1.3);
        let cola = en(0.65f32.min(d.recorrido));
        fuegos.estela(camara, cola, en(-0.01), 0.055, cohetes::LLAMA, -1.8);
    }
    for e in &mundo.enemigos {
        // El resplandor se vería a través de los muros, y los delataría.
        let armada = e.tipo.vigila() && !e.desarmada();
        if armada && se_ven(&mundo.tablero, camara.ojo, e.cuerpo.boca()) {
            // La boca de una torre se enciende según se acerca su disparo.
            bocas.extend((e.cuerpo.bocas().into_iter().flatten()).map(|b| (b, e.brillo())));
        }
        if se_ven(&mundo.tablero, camara.ojo, e.cuerpo.cabeza()) {
            let arriba = por(e.cuerpo.arriba(), e.alto_de_la_senal());
            let base = suma(e.cuerpo.cabeza(), arriba);
            let luz = suma(base, por(e.cuerpo.arriba(), 0.32));
            senales.extend(e.atencion.senal().map(|s| (luz, s)));
        }
    }
    malla.0.extend(fuegos.0);
    for (boca, brillo) in bocas {
        malla.halo(camara, boca, 0.9, COLOR_CANON, 0.6 * brillo);
    }
    for (sitio, (senal, hace, queda)) in senales {
        // Un fogonazo al salir, y después un resplandor.
        let fuerza = 0.18 + 0.35 * (1.0 - hace).max(0.0);
        malla.halo(
            camara,
            sitio,
            0.55,
            color_senal(senal),
            fuerza * queda.min(1.0),
        );
    }
    for d in descargas(mundo, color) {
        alumbrar_descarga(&mut malla, camara, &d, mundo.reloj);
    }
    for a in &mundo.ayudas {
        let sitio = [a.sitio[0], ALTURA_DIANA, a.sitio[1]];
        if se_ven(&mundo.tablero, camara.ojo, sitio) {
            let late = 0.16 + 0.07 * (mundo.reloj * 4.0).sin();
            malla.halo(camara, sitio, 0.9, rgb(a.color), late);
        }
    }
    for d in &mundo.disparos {
        if d.cohete {
            continue;
        }
        if d.misil {
            // La llama y, detrás, el humo.
            let atras = |lejos: f32| suma(d.sitio, por(d.rumbo, -lejos));
            malla.halo(camara, atras(0.3), 0.2, [1.0, 0.75, 0.4], 1.0);
            malla.estela(
                camara,
                atras(0.95),
                atras(0.26),
                0.075,
                [1.0, 0.55, 0.2],
                1.5,
            );
            for i in 0..7 {
                let resto = 1.0 - i as f32 / 7.0;
                let sitio = atras(0.7 + 0.24 * i as f32);
                malla.halo(
                    camara,
                    sitio,
                    0.13 + 0.03 * i as f32,
                    [0.55, 0.5, 0.48],
                    0.35 * resto,
                );
            }
            continue;
        }
        // Un resplandor flojo alrededor: el color ya lo da la aguja.
        let ([cola, punta], ancho) = aguja(d, mundo.aspecto_disparos()[0]);
        let (color, radio) = (rgb(d.color), 0.1 * ancho);
        malla.estela(camara, cola, punta, radio, color, 0.22);
        malla.halo(camara, punta, 1.3 * radio, color, 0.16);
    }
    for b in &mundo.bombas {
        let color = rgb(b.rompe.unwrap_or(COLOR_BOMBAS));
        malla.halo(camara, b.sitio, 0.4, color, 0.35);
    }
    for e in &mundo.explosiones {
        alumbrar_explosion(&mut malla, camara, e);
    }
    for d in &mundo.destellos {
        let parte = d.parte();
        let radio = d.radio * (0.3 + 0.7 * parte);
        // Va por delante de lo que estalla, que si no lo taparía.
        let sitio = if d.radio > GRANDE {
            let hacia = resta(camara.ojo, d.sitio);
            let delante = (objetivos::RADIO + 0.3).min(0.5 * largo(hacia));
            suma(d.sitio, por(unitario(hacia), delante))
        } else {
            d.sitio
        };
        malla.halo(camara, sitio, radio, rgb(d.color), 1.0 - parte);
        let nucleo = (1.0 - 2.0 * parte).max(0.0);
        malla.halo(camara, sitio, d.radio * 0.4, blanco, nucleo);
    }
    for p in &mundo.particulas {
        let cola = suma(p.sitio, por(p.velocidad, -0.07 * p.tamano.sqrt()));
        let color = suma(por(rgb(p.color), 0.8), por(blanco, 0.2));
        malla.estela(
            camara,
            cola,
            p.sitio,
            0.022 * p.tamano,
            color,
            1.6 * p.resto(),
        );
    }
    malla
}

/// Las chispas y el humo de todos los que llevan algún daño y se ven.
fn malla_danos(mundo: &Mundo, camara: &Camara, aspecto: f32, config: &Danos) -> Malla {
    let mut malla = Malla::default();
    let mut poner = |heridas: &Heridas, cuadro: &Cuadro| {
        let (talla, puestas) = heridas.puestas(cuadro);
        // Primero el humo, que tapa: las chispas van encima.
        for h in puestas.iter().filter(|h| h.humea) {
            poner_humo(
                &mut malla,
                camara,
                h,
                [talla, mundo.reloj],
                heridas.velocidad,
                config,
            );
        }
        for h in &puestas {
            poner_chispas(&mut malla, camara, h, [talla, mundo.reloj], config);
        }
    };
    let con = mundo.enemigos.iter().filter(|e| e.heridas.hay());
    for e in con {
        let medio = suma(e.cuerpo.centro(), por(e.cuerpo.arriba(), 1.0));
        let se_ve = match e.tipo.vigila() {
            true => camara.cabe(aspecto, medio, ABULTA_TORRE),
            false => camara.puede_ver(aspecto, &mundo.tablero, e.cuerpo.centro(), ABULTA),
        };
        if let (true, Some(cuadro)) = (se_ve, Cuadro::de_enemigo(e)) {
            poner(&e.heridas, &cuadro);
        }
    }
    for c in mundo.corbetas.iter().filter(|c| c.heridas.hay()) {
        if camara.cabe(aspecto, c.centro, 1.6 * c.escala()) {
            poner(&c.heridas, &Cuadro::de_corbeta(c));
        }
    }
    if mundo.vivo() && mundo.heridas.hay() {
        poner(&mundo.heridas, &Cuadro::del_jugador(mundo));
    }
    malla
}

/// Cuánto detalle merece algo de cierta talla, según lo lejos que esté: de 0 a 1.
fn detalle(camara: &Camara, sitio: V3, talla: f32) -> f32 {
    (18.0 * talla / largo(resta(sitio, camara.ojo)).max(0.1)).clamp(0.2, 1.0)
}

/// El humo de un daño: unas motas que suben, se abren y se deshacen. Con quien corre, se quedan atrás.
fn poner_humo(
    malla: &mut Malla,
    camara: &Camara,
    h: &Herida,
    [talla, reloj]: [f32; 2],
    velocidad: V3,
    config: &Danos,
) {
    /// Lo que dura una, en segundos.
    const DURA: f32 = 1.7;
    const MOTAS: f32 = 14.0;
    let azar = |cual: u32| suerte(h.semilla.wrapping_mul(7919), cual);
    let cuantas = (MOTAS * config.humo / 100.0 * detalle(camara, h.sitio, talla)).round();
    let deprisa = largo(velocidad);
    let color = rgb(config.color_humo);
    let mut motas: Vec<(f32, V3)> = (0..cuantas as u32)
        .map(|i| {
            let ciclo = reloj / DURA + i as f32 / cuantas + azar(0).abs();
            let (edad, vez) = (ciclo.fract(), ciclo as u32);
            let suya = |cual: u32| suerte(h.semilla + vez * 131, 7 * i + cual);
            let (t, onda) = (edad * DURA, 0.05 * talla * edad);
            let sube = [
                0.1 * talla * t + onda * (4.0 * edad + 6.0 * azar(1)).sin(),
                0.19 * talla * t,
                0.05 * talla * t,
            ];
            let tiembla = [0, 1, 2].map(|i| suya(i) * onda);
            // El aire lo para enseguida, y no se aleja tanto que se vea suelto.
            let atras = (deprisa * t * 0.35).min(2.2 * talla * edad);
            let atras = por(velocidad, -atras / deprisa.max(1e-3));
            let sale = por(h.normal, talla * (0.03 + 0.1 * edad));
            let sitio = suma(suma(h.sitio, sale), suma(suma(sube, tiembla), atras));
            (edad, sitio)
        })
        .collect();
    motas.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (edad, sitio) in motas {
        let radio = 1.5 * talla * (0.035 + 0.095 * edad.sqrt());
        let fuerza = 1.2 * (9.0 * edad).min(1.0) * (1.0 - edad).powf(1.2);
        // Por debajo de -10, el shader lo deshilacha.
        malla.mancha(camara, sitio, radio, color, [-10.0 - fuerza, 0.12 * talla]);
    }
}

/// Las chispas de un daño: brasas pegadas a la chapa y, de vez en cuando, un fogonazo con chispas hacia todos lados.
fn poner_chispas(
    malla: &mut Malla,
    camara: &Camara,
    h: &Herida,
    [talla, reloj]: [f32; 2],
    config: &Danos,
) {
    /// Cada cuánto salta un fogonazo, lo que duran sus chispas y lo que tira de ellas hacia abajo.
    const CADA: f32 = 0.8;
    const DURA: f32 = 0.55;
    const PESO: f32 = 0.7;
    let parte = config.chispas / 100.0 * detalle(camara, h.sitio, talla);
    if parte <= 0.0 {
        return;
    }
    let cuantas = |todas: f32| (todas * parte).ceil() as u32;
    // De lejos no bajan de un par de puntos: si no, dejarían de verse. Pero sin llegar a taparlo.
    let fina = (0.0016 * largo(resta(h.sitio, camara.ojo))).min(0.022 * talla);
    // Del que se elige salen el del corazón, más claro, y el de alrededor, más vivo: así se ve también sobre lo blanco.
    let suyo = rgb(config.color_chispas);
    let claro = suyo.map(|c| c.powf(0.35));
    let vivo = suyo.map(|c| c.powf(1.6));
    let cerca = 0.06 * talla;
    let sitio = suma(h.sitio, por(h.normal, 0.008 * talla));
    let lado = unitario(vectorial(h.normal, [0.31, 0.79, 0.53]));
    let otro = vectorial(h.normal, lado);
    let llano = |a: f32, b: f32| suma(por(lado, a), por(otro, b));
    for i in 0..cuantas(20.0) {
        let suya = |cual: u32| suerte(h.semilla.wrapping_mul(613) + 77, 5 * i + cual);
        let (sin, cos) = (suya(0) * PI).sin_cos();
        let lejos = 0.055 * talla * suya(1).abs();
        let sitio = suma(sitio, llano(cos * lejos, sin * lejos));
        let arde = 0.55 + 0.45 * (reloj * (5.0 + 4.0 * suya(2)) + 9.0 * suya(3)).sin();
        let radio = (talla * (0.0075 + 0.004 * suya(4))).max(fina);
        malla.mancha(camara, sitio, 1.5 * radio, vivo, [-2.2 * arde, cerca]);
        malla.mancha(camara, sitio, radio, claro, [1.1 * arde, cerca]);
    }
    malla.mancha(camara, sitio, 0.09 * talla, vivo, [0.22 * parte, cerca]);
    let ciclo = reloj / CADA + suerte(h.semilla, 3).abs();
    let (t, vez) = (ciclo.fract() * CADA, ciclo as u32);
    let destello = (1.0 - 2.5 * t / DURA).max(0.0);
    if destello > 0.0 {
        let radio = 0.1 * talla * destello;
        malla.mancha(camara, sitio, radio, claro, [1.6 * destello, cerca]);
    }
    for i in 0..cuantas(26.0) {
        let suya = |cual: u32| suerte(h.semilla + vez * 101 + 31, 9 * i + cual);
        let dura = DURA * (0.75 + 0.25 * suya(4));
        if t >= dura {
            continue;
        }
        let sale = suma(
            por(h.normal, 0.75 + 0.25 * suya(2)),
            llano(suya(0), suya(1)),
        );
        let rapida = 0.75 * talla * (0.55 + 0.45 * suya(3));
        let en = |t: f32| {
            let t = t.max(0.0);
            let cae = por(ARRIBA, -0.5 * PESO * talla * t * t);
            suma(sitio, suma(por(sale, rapida * t), cae))
        };
        let (queda, ancho) = (1.0 - 0.7 * t / dura, (0.0065 * talla).max(0.8 * fina));
        malla.estela(
            camara,
            en(t - 0.117),
            en(t),
            1.35 * ancho,
            vivo,
            -3.0 * queda,
        );
        malla.estela(
            camara,
            en(t - 0.09),
            en(t),
            0.75 * ancho,
            claro,
            2.4 * queda,
        );
    }
}

/// Luces que caben en el shader.
const LUCES: usize = 16;

const VERTICES: &str = "
precision highp float;
layout(location = 0) in vec3 a_sitio;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec4 a_color;
layout(location = 3) in vec3 a_extra;
uniform mat4 u_matriz;
uniform highp int u_modo;
uniform vec3 u_ojo;
// Un mecha, una torre o un caza: la postura de sus huesos y los colores con su brillo. De una
// de cohetes, desde que tubo le quedan en cada mitad y los que caben.
uniform mat4 u_huesos[20];
uniform vec4 u_tonos[9];
uniform vec3 u_tubos;
// Lo que hay del centro de una arista a su borde, como poco, por hueco de distancia.
const float ARISTA_LEJOS = 0.0009;
out vec3 v_sitio;
out vec3 v_normal;
out vec4 v_color;
out vec3 v_extra;
void main() {
    v_sitio = a_sitio;
    v_normal = a_normal;
    v_color = a_color;
    v_extra = a_extra;
    gl_Position = u_matriz * vec4(a_sitio, 1.0);
    if (u_modo == 8 || u_modo == 3) {
        mat4 hueso = u_huesos[int(a_color.x + 0.5)];
        v_sitio = (hueso * vec4(a_sitio, 1.0)).xyz;
        v_normal = mat3(hueso) * a_normal;
        v_color = u_tonos[int(a_color.y + 0.5)];
        gl_Position = u_matriz * vec4(v_sitio, 1.0);
        if (u_modo == 3 && a_color.z > 0.5) {
            // Un cohete en su tubo: los que ya han salido no se ven.
            int cual = int(a_color.z - 0.5);
            int mitad = min(cual / 10, 1);
            // El que sobra va con el ultimo de la segunda mitad.
            float tubo = float(min(cual - 10 * mitad, 9)) + 0.5;
            if (tubo < u_tubos[mitad] || tubo > u_tubos[2]) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
        }
        return;
    }
    if (u_modo == 2) {
        // La luz se ve por delante de lo que tiene cerca: si no, el suelo la cortaria.
        vec4 cerca = u_matriz * vec4(a_sitio - a_normal * a_extra.z, 1.0);
        gl_Position.z = cerca.z / cerca.w * gl_Position.w;
    }
    if (u_modo == 5) {
        // Las estrellas van con la camara: nunca se acercan.
        gl_Position = u_matriz * vec4(u_ojo + a_sitio, 1.0);
    }
    if (u_modo == 4) {
        vec3 hasta = u_ojo - a_sitio;
        float lejos = max(length(hasta), 1e-3);
        vec3 lado = cross(a_normal, hasta / lejos);
        lado /= max(length(lado), 1e-3);
        // De lejos no baja de un punto: si no, parpadearia.
        float medio = max(a_extra.z, ARISTA_LEJOS * lejos);
        // Las puntas se alargan para que las esquinas queden cerradas.
        vec3 sitio = a_sitio + (lado * a_extra.x + a_normal * a_extra.y) * medio;
        gl_Position = u_matriz * vec4(sitio, 1.0);
        // Un poco por delante de las paredes que se juntan en ella.
        vec4 cerca = u_matriz * vec4(sitio + hasta / lejos * min(1.5 * medio, 0.5 * lejos), 1.0);
        gl_Position.z = cerca.z / cerca.w * gl_Position.w;
    }
}
";

const FRAGMENTOS: &str = "
precision highp float;
in vec3 v_sitio;
in vec3 v_normal;
in vec4 v_color;
in vec3 v_extra;
uniform highp int u_modo;
// Las aristas de la nave: su color y su ancho, y su luz. Sin ancho, las de los enemigos.
uniform vec4 u_filo;
uniform float u_luz_filo;
uniform vec3 u_ojo;
// Los cuadritos de la luz del suelo por hueco.
uniform float u_cuadritos;
uniform vec4 u_luces[LUCES];
uniform vec3 u_colores[LUCES];
uniform vec4 u_sombra;
// La luz de los enemigos en los cuadros del suelo, y el cuadro en el que empieza la textura.
uniform highp sampler2D u_suya;
uniform ivec2 u_suya_desde;
out vec4 f_color;

// La luz de un cuadrito del suelo, si esta en la textura, que solo tiene un trozo.
vec4 cuadrito(highp sampler2D textura, ivec2 c) {
    ivec2 lados = textureSize(textura, 0);
    if (c.x < 0 || c.y < 0 || c.x >= lados.x || c.y >= lados.y) return vec4(0.0);
    vec4 luz = texelFetch(textura, c, 0);
    return vec4(luz.rgb * luz.a, luz.a);
}

// La luz en un punto del suelo: pasa poco a poco de cada cuadrito a los de al lado, sin escalones.
vec4 resplandor(highp sampler2D textura, ivec2 desde) {
    vec2 p = v_sitio.xz * u_cuadritos - 0.5;
    ivec2 c = ivec2(floor(p)) - desde;
    vec2 parte = fract(p);
    vec4 cerca = mix(cuadrito(textura, c), cuadrito(textura, c + ivec2(1, 0)), parte.x);
    vec4 lejos = mix(cuadrito(textura, c + ivec2(0, 1)), cuadrito(textura, c + ivec2(1, 1)), parte.x);
    vec4 luz = mix(cerca, lejos, parte.y);
    return vec4(luz.rgb / max(luz.a, 1e-4), luz.a);
}

// Un ruido suave, para que el humo salga deshilachado.
float azar(vec3 c) { return fract(sin(dot(c, vec3(127.1, 311.7, 74.7))) * 43758.5); }
float ruido(vec3 p) {
    vec3 c = floor(p);
    vec3 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    vec2 e = vec2(0.0, 1.0);
    vec4 z = mix(
        vec4(azar(c), azar(c + e.yxx), azar(c + e.xyx), azar(c + e.yyx)),
        vec4(azar(c + e.xxy), azar(c + e.yxy), azar(c + e.xyy), azar(c + e.yyy)),
        f.z
    );
    vec2 x = mix(z.xz, z.yw, f.x);
    return mix(x.x, x.y, f.y);
}

void main() {
    if (u_modo == 2) {
        float r = 1.0 - clamp(length(v_extra.xy), 0.0, 1.0);
        // Las luces se suman. Con la fuerza en negativo, tapa lo que tiene detras: guarda su color.
        float tapa = min(max(-v_color.a, 0.0) * r * r, 1.0);
        if (v_color.a < -9.0) {
            // El humo.
            vec3 q = v_sitio * (1.1 / v_extra.z);
            float hebras = 0.5 * ruido(q) + 0.25 * ruido(q * 2.1 + 7.3) + 0.13 * ruido(q * 4.4 + 2.9);
            tapa = min((-v_color.a - 10.0) * r * smoothstep(0.28, 0.68, hebras + 0.25 * r), 0.8);
        }
        f_color = vec4(v_color.rgb * (max(v_color.a, 0.0) * r * r + tapa), tapa);
        return;
    }
    if (u_modo == 6) {
        f_color = vec4(0.0);
        return;
    }
    if (u_modo == 5) {
        f_color = vec4(v_color.rgb * v_color.a, 1.0);
        return;
    }
    if (u_modo == 4) {
        f_color = v_color;
        return;
    }
    if (u_modo == 7) {
        // Las naves lejanas: sin las luces del juego, y algo apagadas para que no distraigan.
        if (v_extra.y > 0.5) {
            f_color = vec4(v_color.rgb, 1.0);
            return;
        }
        if (!gl_FrontFacing) {
            // Por dentro de una rota: hueca, con brasas.
            float brasa = 0.5 + 0.5 * sin(v_sitio.x * 0.31) * sin(v_sitio.y * 0.47) * sin(v_sitio.z * 0.23);
            f_color = vec4(mix(vec3(0.03, 0.025, 0.03), vec3(0.75, 0.24, 0.05), brasa * brasa * 0.7), 1.0);
            return;
        }
        float claro = 0.5 + 0.5 * dot(normalize(v_normal), normalize(vec3(0.35, 1.0, 0.55)));
        f_color = vec4(v_color.rgb * (0.34 + 0.56 * claro), 1.0);
        return;
    }
    vec3 normal = normalize(v_normal);
    vec3 mirada = normalize(u_ojo - v_sitio);
    if (u_modo == 3) {
        // Una torre: maciza, con la luz de arriba.
        float alto = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
        bool encendida = v_color.a > 1.1;
        vec3 color = v_color.rgb * (encendida ? 1.1 : (0.28 + 0.78 * alto) * (0.72 + 0.33 * v_color.a));
        float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
        float punto = fwidth(lado);
        float vista = encendida ? 0.0 : 1.0 - smoothstep(u_filo.a, u_filo.a + punto, lado);
        // Si no llega a un punto de ancho, mas tenue en vez de mas gorda.
        vista *= clamp(1.3 - 0.2 * punto / max(u_filo.a, 1e-5), 0.25, 1.0);
        color = mix(color, u_filo.rgb * (0.55 + 0.45 * alto), 0.85 * vista);
        f_color = vec4(color, 1.0);
        return;
    }
    if (u_modo == 1) {
        // Cristal: la luz de dentro sale por las caras segun la carga que queda.
        float frontal = abs(dot(normal, mirada));
        float borde = 1.0 - frontal;
        float luz = 0.22 + 0.16 * max(normal.y, 0.0);
        float brillo = v_color.a;
        vec3 color = v_color.rgb * (luz + brillo * (0.25 + 0.45 * frontal));
        float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
        float arista = 1.0 - smoothstep(0.0, 0.02 + fwidth(lado), lado);
        vec3 claro = mix(v_color.rgb, vec3(1.0), 0.55);
        color = mix(color, claro * (0.4 + 0.6 * brillo), arista * 0.9);
        if (!gl_FrontFacing) color *= 0.8;
        // Reflejo de la luz de arriba.
        float reflejo = pow(max(dot(reflect(-mirada, normal), normalize(vec3(0.4, 1.0, 0.3))), 0.0), 24.0);
        color += 0.35 * reflejo;
        f_color = vec4(color, clamp(0.40 + 0.30 * borde * borde + 0.5 * arista + 0.3 * reflejo, 0.0, 1.0));
        return;
    }
    if (u_modo == 8) {
        // Un mecha: macizo, con la luz de arriba. Lo que brilla mas de la cuenta es una luz.
        float brillo = v_color.a;
        float alto = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
        float luz = brillo > 1.1 ? 1.1 : (0.28 + 0.78 * alto) * (0.72 + 0.33 * brillo);
        vec3 color = v_color.rgb * luz;
        float lado = min(v_extra.x, min(v_extra.y, v_extra.z));
        float punto = fwidth(lado);
        if (u_filo.a >= 0.0) {
            // La del jugador. Lo que ya es una luz no lleva.
            float vista = u_filo.a <= 0.0 || brillo > 1.1 ? 0.0 : 1.0 - smoothstep(u_filo.a, u_filo.a + punto, lado);
            // Si no llega a un punto de ancho, mas tenue en vez de mas gorda.
            vista *= clamp(1.3 - 0.2 * punto / max(u_filo.a, 1e-5), 0.25, 1.0);
            vec3 suya = u_filo.rgb * (0.55 + 0.45 * alto + max(u_luz_filo - 1.0, 0.0));
            color = mix(color, suya, 0.85 * min(u_luz_filo, 1.0) * vista);
            f_color = vec4(color, 1.0);
            return;
        }
        // De lejos las aristas lo taparian todo.
        float arista = (1.0 - smoothstep(0.0, 0.012 + punto, lado)) * clamp(1.3 - 5.0 * punto, 0.0, 1.0);
        vec3 claro = mix(v_color.rgb, vec3(1.0), 0.45);
        color = mix(color, claro * (0.55 + 0.4 * min(brillo, 1.0)), 0.75 * arista);
        f_color = vec4(color, 1.0);
        return;
    }
    if (v_extra.z > 0.5) {
        f_color = vec4(v_color.rgb, 1.0);
        return;
    }
    vec3 color = v_color.rgb;
    float alto = 0.5 + 0.5 * dot(normal, normalize(vec3(0.35, 1.0, 0.55)));
    float luz = 0.30 + 0.55 * alto;
    if (v_extra.y > 0.5) luz += 0.45;
    if (normal.y > 0.5 && v_sitio.y < u_sombra.y + 0.01) {
        luz *= 1.0 - 0.45 * (1.0 - smoothstep(0.1, u_sombra.w, distance(v_sitio.xz, u_sombra.xz)));
    }
    vec3 total = color * luz;
    for (int i = 0; i < LUCES; i++) {
        if (u_luces[i].w <= 0.0) continue;
        vec3 hasta = u_luces[i].xyz - v_sitio;
        float d2 = dot(hasta, hasta);
        // La de la nave no da en el suelo.
        if (i == 0 && v_extra.x > 0.5) continue;
        float cara = 0.25 + 0.75 * max(dot(normal, hasta) / sqrt(d2 + 1e-4), 0.0);
        if (dot(normal, hasta) <= 0.0) cara = 0.0;
        total += (color * 0.8 + 0.2) * u_colores[i] * u_luces[i].w * cara / (1.0 + 1.4 * d2);
    }
    if (v_extra.x > 0.5) {
        vec4 suya = resplandor(u_suya, u_suya_desde);
        total = mix(total, suya.rgb, 0.60 * smoothstep(0.0, 0.85, suya.a));
    }
    f_color = vec4(total, 1.0);
}
";

struct Buffer {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    vertices: i32,
}

impl Buffer {
    fn new(gl: &glow::Context) -> Result<Self, String> {
        // SAFETY: llamadas de OpenGL con el contexto activo y objetos recién creados.
        unsafe {
            let (vao, vbo) = (gl.create_vertex_array()?, gl.create_buffer()?);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let mut desde = 0;
            for (i, numeros) in PARTES.into_iter().enumerate() {
                gl.enable_vertex_attrib_array(i as u32);
                let paso = POR_VERTICE as i32 * 4;
                gl.vertex_attrib_pointer_f32(i as u32, numeros, glow::FLOAT, false, paso, desde);
                desde += numeros * 4;
            }
            gl.bind_vertex_array(None);
            Ok(Self {
                vao,
                vbo,
                vertices: 0,
            })
        }
    }

    fn cargar(&mut self, gl: &glow::Context, malla: &Malla) {
        let bytes: Vec<u8> = malla.0.iter().flat_map(|n| n.to_ne_bytes()).collect();
        // SAFETY: el contexto está activo y el buffer es suyo.
        unsafe {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::DYNAMIC_DRAW);
        }
        self.vertices = (malla.0.len() / POR_VERTICE) as i32;
    }

    fn dibujar(&self, gl: &glow::Context) {
        self.dibujar_solo(gl, self.vertices);
    }

    /// Solo los primeros vértices.
    fn dibujar_solo(&self, gl: &glow::Context, vertices: i32) {
        // SAFETY: el contexto está activo y el objeto es suyo.
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, vertices);
        }
    }
}

fn compilar(gl: &glow::Context) -> Result<glow::Program, String> {
    let version = ShaderVersion::get(gl);
    if !version.is_new_shader_interface() {
        return Err("la tarjeta gráfica no admite OpenGL 3".into());
    }
    let cabecera = if version.is_embedded() {
        "#version 300 es\n"
    } else {
        "#version 330 core\n"
    };
    // SAFETY: llamadas de OpenGL con el contexto activo; se comprueban los errores.
    unsafe {
        let programa = gl.create_program()?;
        for (tipo, codigo) in [
            (glow::VERTEX_SHADER, VERTICES),
            (glow::FRAGMENT_SHADER, FRAGMENTOS),
        ] {
            let shader = gl.create_shader(tipo)?;
            gl.shader_source(
                shader,
                &format!("{cabecera}#define LUCES {LUCES}\n{codigo}"),
            );
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(programa, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(programa);
        if !gl.get_program_link_status(programa) {
            return Err(gl.get_program_info_log(programa));
        }
        Ok(programa)
    }
}

/// Lo que hay que dibujar en un fotograma.
struct Imagen {
    matriz: [f32; 16],
    /// Si cada hangar sigue en pie.
    hangares: Vec<bool>,
    /// Para las naves lejanas, y sus fuegos y motores.
    matriz_del_fondo: [f32; 16],
    fuegos: Malla,
    /// Las palas de las turbinas y sus filos: las de la nave del nivel y las de las lejanas.
    palas: [[Malla; 2]; 2],
    /// Si la nave del nivel ya no se ve entera, dónde está cada uno de sus trozos.
    trozos: Option<[[f32; 16]; 3]>,
    ojo: V3,
    dianas: Malla,
    descarga: Malla,
    torres: Vec<EstampaDeTorre>,
    mechas: Vec<Estampa>,
    naves: Vec<EstampaDeNave>,
    cristal: Malla,
    luz: Malla,
    luces: [f32; LUCES * 4],
    colores: [f32; LUCES * 3],
    /// Sitio y radio de la sombra.
    sombra: [f32; 4],
    /// La luz de los enemigos en el suelo.
    huella: Ventana,
}

/// Pone en la tarjeta gráfica una textura de uno o de cuatro números por punto.
fn cargar_textura(
    gl: &glow::Context,
    unidad: u32,
    textura: glow::Texture,
    [ancho, largo]: [usize; 2],
    datos: &[u8],
) {
    let (guarda, trae) = if datos.len() == ancho * largo {
        (glow::R8, glow::RED)
    } else {
        assert_eq!(datos.len(), ancho * largo * 4);
        (glow::RGBA8, glow::RGBA)
    };
    // SAFETY: llamadas de OpenGL con el contexto activo; los datos miden ancho x largo.
    unsafe {
        gl.active_texture(unidad);
        gl.bind_texture(glow::TEXTURE_2D, Some(textura));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            guarda as i32,
            ancho as i32,
            largo as i32,
            0,
            trae,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(datos)),
        );
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        for filtro in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, filtro, glow::NEAREST as i32);
        }
        gl.active_texture(glow::TEXTURE0);
    }
}

/// Lo que solo cambia de un nivel a otro: el tablero, con la nave que lo lleva, sus aristas, las estrellas y
/// las naves lejanas.
fn mallas_fijas(config: &Config, tablero: &Tablero, flota: &Flota) -> [Malla; 5] {
    let (mut solido, mut lineas) = (
        malla_tablero(config, tablero),
        malla_aristas(config, tablero),
    );
    poner_casco(&mut solido, config, tablero);
    poner_filos(&mut lineas, config, tablero);
    let [naves, filos] = mallas_de_la_flota(flota);
    let estrellas = malla_estrellas(config.estrellas);
    [solido, lineas, estrellas, naves, filos]
}

fn buffers_de_los_hangares(gl: &glow::Context) -> Result<[[[Buffer; 2]; 2]; 2], String> {
    let dos = || Ok::<_, String>([Buffer::new(gl)?, Buffer::new(gl)?]);
    let cuatro = || Ok::<_, String>([dos()?, dos()?]);
    Ok([cuatro()?, cuatro()?])
}

struct Pintor {
    programa: glow::Program,
    tablero: Buffer,
    /// El tablero de otro nivel, que todavía no está en la tarjeta gráfica.
    nuevo: Option<[Malla; 5]>,
    aristas: Buffer,
    /// Los hangares, enteros y destruidos, y sus filos. Los de otro nivel todavía no están en la tarjeta.
    hangares: [[[Buffer; 2]; 2]; 2],
    hangares_nuevos: Option<Vec<[[Malla; 2]; 2]>>,
    estrellas: Buffer,
    /// Los trozos de la nave que revienta, con sus filos, y los que todavía no están en la tarjeta.
    rota: [[Buffer; 2]; 3],
    rota_nueva: Option<[[Malla; 2]; 3]>,
    /// Las naves lejanas, y sus filos.
    flota: [Buffer; 2],
    huella: glow::Texture,
    /// Las piezas de cada mecha, en el orden de `Hechura`, y el vértice en el que empiezan los detalles.
    mechas: Vec<(Buffer, i32)>,
    /// Las de los cazas, igual, en el orden de sus modelos, y detrás las de los aerodeslizadores.
    naves: Vec<(Buffer, i32)>,
    /// Lo mismo, de las Torres y de las de cohetes.
    torres: [(Buffer, i32); 2],
    movil: Buffer,
    luz: Buffer,
    cielo: V3,
    cuadritos: f32,
}

impl Pintor {
    fn pintar(&mut self, gl: &glow::Context, imagen: &Imagen) {
        if let Some([tablero, aristas, estrellas, naves, filos]) = self.nuevo.take() {
            self.flota[0].cargar(gl, &naves);
            self.flota[1].cargar(gl, &filos);
            self.estrellas.cargar(gl, &estrellas);
            self.tablero.cargar(gl, &tablero);
            self.aristas.cargar(gl, &aristas);
        }
        if let Some(nuevos) = self.hangares_nuevos.take() {
            let nada = [(); 2].map(|_| [(); 2].map(|_| Malla::default()));
            for (i, buffers) in self.hangares.iter_mut().enumerate() {
                let mallas = nuevos.get(i).unwrap_or(&nada);
                for (buffer, malla) in buffers.iter_mut().flatten().zip(mallas.iter().flatten()) {
                    buffer.cargar(gl, malla);
                }
            }
        }
        if let Some(rota) = self.rota_nueva.take() {
            for (buffers, mallas) in self.rota.iter_mut().zip(&rota) {
                for (buffer, malla) in buffers.iter_mut().zip(mallas) {
                    buffer.cargar(gl, malla);
                }
            }
        }
        let ventana = &imagen.huella;
        cargar_textura(
            gl,
            glow::TEXTURE2,
            self.huella,
            ventana.lados,
            &ventana.datos,
        );
        // SAFETY: llamadas de OpenGL con el contexto activo. Al terminar egui repone su
        // estado, salvo la profundidad y las caras ocultas, que se dejan como estaban.
        unsafe {
            let u = |nombre| gl.get_uniform_location(self.programa, nombre);
            let modo = |n| gl.uniform_1_i32(u("u_modo").as_ref(), n);
            gl.use_program(Some(self.programa));
            gl.uniform_matrix_4_f32_slice(u("u_matriz").as_ref(), false, &imagen.matriz);
            gl.uniform_3_f32_slice(u("u_ojo").as_ref(), &imagen.ojo);
            gl.uniform_1_f32(u("u_cuadritos").as_ref(), self.cuadritos);
            gl.uniform_4_f32_slice(u("u_luces").as_ref(), &imagen.luces);
            gl.uniform_3_f32_slice(u("u_colores").as_ref(), &imagen.colores);
            gl.uniform_4_f32_slice(u("u_sombra").as_ref(), &imagen.sombra);
            gl.uniform_1_i32(u("u_suya").as_ref(), 2);
            let [x, z] = ventana.desde.map(|c| c as i32);
            gl.uniform_2_i32(u("u_suya_desde").as_ref(), x, z);
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.huella));
            gl.active_texture(glow::TEXTURE0);

            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
            gl.enable(glow::CULL_FACE);
            gl.front_face(glow::CCW);
            gl.cull_face(glow::BACK);
            let [r, g, b] = self.cielo;
            gl.clear_color(r, g, b, 1.0);
            gl.clear_depth_f32(1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            // Las estrellas, detrás de todo.
            gl.depth_mask(false);
            gl.disable(glow::CULL_FACE);
            modo(5);
            self.estrellas.dibujar(gl);
            gl.depth_mask(true);
            let entera = imagen.trozos.is_none();
            if self.flota[0].vertices > 0 || !entera {
                // Las naves lejanas, con su propia profundidad, que después se borra: todo lo demás va
                // delante.
                let matriz = |m: &[f32; 16]| {
                    gl.uniform_matrix_4_f32_slice(u("u_matriz").as_ref(), false, m);
                };
                let trozos = imagen.trozos.iter().flatten().zip(&self.rota);
                modo(7);
                for (suya, [solido, _]) in trozos.clone() {
                    matriz(suya);
                    solido.dibujar(gl);
                }
                matriz(&imagen.matriz_del_fondo);
                self.flota[0].dibujar(gl);
                let [palas, filos_palas] = &imagen.palas[1];
                // Las palas tienen dos caras: solo la que se ve.
                gl.enable(glow::CULL_FACE);
                self.movil.cargar(gl, palas);
                self.movil.dibujar(gl);
                gl.disable(glow::CULL_FACE);
                gl.depth_mask(false);
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                modo(4);
                self.flota[1].dibujar(gl);
                self.movil.cargar(gl, filos_palas);
                self.movil.dibujar(gl);
                for (suya, [_, filos]) in trozos {
                    matriz(suya);
                    filos.dibujar(gl);
                }
                matriz(&imagen.matriz_del_fondo);
                gl.blend_func(glow::ONE, glow::ONE);
                modo(2);
                self.luz.cargar(gl, &imagen.fuegos);
                self.luz.dibujar(gl);
                gl.disable(glow::BLEND);
                gl.depth_mask(true);
                gl.clear(glow::DEPTH_BUFFER_BIT);
                matriz(&imagen.matriz);
            }
            gl.enable(glow::CULL_FACE);
            if entera {
                // Primero solo la profundidad: así, las luces se calculan una vez en cada punto, y no también
                // para lo que después queda tapado.
                gl.color_mask(false, false, false, false);
                modo(6);
                let hangares = || {
                    let suyos = self.hangares.iter().zip(&imagen.hangares);
                    suyos.map(|(h, en_pie)| &h[!en_pie as usize])
                };
                self.tablero.dibujar(gl);
                hangares().for_each(|h| h[0].dibujar(gl));
                gl.color_mask(true, true, true, true);
                modo(0);
                self.tablero.dibujar(gl);
                hangares().for_each(|h| h[0].dibujar(gl));
                gl.disable(glow::CULL_FACE);
                modo(4);
                gl.enable(glow::BLEND);
                gl.blend_equation(glow::FUNC_ADD);
                gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.aristas.dibujar(gl);
                hangares().for_each(|h| h[1].dibujar(gl));
                let [palas, filos_palas] = &imagen.palas[0];
                self.movil.cargar(gl, filos_palas);
                self.movil.dibujar(gl);
                gl.disable(glow::BLEND);
                gl.enable(glow::CULL_FACE);
                modo(0);
                for malla in [palas, &imagen.dianas] {
                    self.movil.cargar(gl, malla);
                    self.movil.dibujar(gl);
                }
            }

            modo(8);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            let donde = ["u_huesos", "u_tonos", "u_filo", "u_luz_filo"].map(u);
            let filo = |f: Filo| {
                let [r, g, b] = f.color;
                gl.uniform_4_f32(donde[2].as_ref(), r, g, b, f.ancho);
                gl.uniform_1_f32(donde[3].as_ref(), f.luz);
            };
            for m in &imagen.mechas {
                filo(m.filo);
                gl.uniform_matrix_4_f32_slice(donde[0].as_ref(), false, &m.huesos);
                gl.uniform_4_f32_slice(donde[1].as_ref(), &m.tonos);
                let (malla, detalles) = &self.mechas[m.cual];
                let cuantos = if m.cerca { malla.vertices } else { *detalles };
                malla.dibujar_solo(gl, cuantos);
            }
            for d in &imagen.naves {
                gl.uniform_matrix_4_f32_slice(donde[0].as_ref(), false, &d.postura);
                gl.uniform_4_f32_slice(donde[1].as_ref(), &d.tonos);
                filo(d.filo);
                let (malla, detalles) = &self.naves[d.cual];
                malla.dibujar_solo(gl, if d.cerca { malla.vertices } else { *detalles });
            }

            modo(3);
            filo(DE_LAS_TORRES);
            let donde = ["u_huesos", "u_tonos", "u_tubos"].map(u);
            for t in &imagen.torres {
                gl.uniform_matrix_4_f32_slice(donde[0].as_ref(), false, &t.huesos);
                gl.uniform_4_f32_slice(donde[1].as_ref(), &t.tonos);
                if let Some(quedan) = &t.cohetes {
                    gl.uniform_3_f32_slice(donde[2].as_ref(), quedan);
                }
                let (piezas, detalles) = &self.torres[t.cohetes.is_some() as usize];
                piezas.dibujar_solo(gl, if t.cerca { piezas.vertices } else { *detalles });
            }
            gl.disable(glow::CULL_FACE);

            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ZERO,
                glow::ONE,
            );

            // Las caras de detrás del cristal, la luz de dentro y las caras de delante.
            gl.depth_mask(false);
            self.movil.cargar(gl, &imagen.cristal);
            let cristal = |caras| {
                modo(1);
                gl.enable(glow::CULL_FACE);
                gl.cull_face(caras);
                gl.blend_func_separate(
                    glow::SRC_ALPHA,
                    glow::ONE_MINUS_SRC_ALPHA,
                    glow::ZERO,
                    glow::ONE,
                );
                self.movil.dibujar(gl);
            };
            cristal(glow::FRONT);
            modo(2);
            gl.disable(glow::CULL_FACE);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.luz.cargar(gl, &imagen.luz);
            self.luz.dibujar(gl);
            cristal(glow::BACK);
            // Al final, para que ninguna luz le quite el color.
            modo(0);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            self.movil.cargar(gl, &imagen.descarga);
            self.movil.dibujar(gl);
            gl.depth_mask(true);
            gl.disable(glow::DEPTH_TEST);
            gl.bind_vertex_array(None);
        }
    }
}

pub struct Escena {
    pintor: Arc<Mutex<Pintor>>,
    /// La de la nave del jugador, con sus colores.
    ficha: Ficha,
    corbetas: corbetas::Ajustes,
    danos: Danos,
    color_dianas: V3,
    color_objetivos: V3,
    luces_de_la_flota: Vec<flota::Luz>,
    /// Las turbinas de la flota, sus palas, el color del casco y los radianes que giran por segundo.
    rotores: Vec<Rotor>,
    palas: Casco,
    color_casco: V3,
    /// El color de lo que arde en las turbinas.
    fuego: V3,
    turbinas: f32,
    /// Los trozos de la nave que está reventando.
    rota: Option<Rota>,
}

impl Escena {
    /// La de un nivel de los que se juegan seguidos: los demás se ven a lo lejos.
    pub fn new(
        gl: &glow::Context,
        niveles: &[(Config, Tablero)],
        nivel: usize,
    ) -> Result<Self, String> {
        let (config, tablero) = &niveles[nivel];
        let flota = Flota::new(niveles, nivel);
        danos::preparar();
        let mut mechas = Vec::new();
        let suyos = (MECHAS.iter().filter_map(|m| m.mecha())).map(pilotables::piezas);
        for piezas in Hechura::PIEZAS
            .map(|piezas| piezas())
            .into_iter()
            .chain(suyos)
        {
            let (piezas, detalles) = malla_del_mecha(piezas);
            let mut malla = Buffer::new(gl)?;
            malla.cargar(gl, &piezas);
            mechas.push((malla, detalles));
        }
        let mut naves = Vec::new();
        let aerodeslizadores = aerodeslizador::MODELOS.map(|m| m.piezas());
        let enemigas = (caza::MODELOS.map(|m| m.piezas()).into_iter()).chain(aerodeslizadores);
        let suyas = MODELOS.map(|m| (m.piezas(), true)).into_iter();
        let cascos = corbetas::modelos::MODELOS.map(|m| m.casco());
        let armas = corbetas::modelos::armas();
        let suyas = suyas.chain(cascos.iter().map(|p| (&p[..], true)));
        let torretas = corbetas::torretas::partes().iter().map(|p| (&p[..], true));
        let suyas = (suyas.chain(torretas))
            .chain(armas.iter().map(|p| (&p[..], true)))
            .chain([
                (cohetes::piezas(), true),
                (corbetas::nuestra::piezas(), true),
            ]);
        for (piezas, medidas) in enemigas.map(|p| (p, false)).chain(suyas) {
            let (piezas, detalles) = malla_de_la_nave(piezas, medidas);
            let mut malla = Buffer::new(gl)?;
            malla.cargar(gl, &piezas);
            naves.push((malla, detalles));
        }
        let mut torres = [(Buffer::new(gl)?, 0), (Buffer::new(gl)?, 0)];
        let piezas = [de_torre::piezas(), piezas_de_cohetes::piezas()];
        for ((buffer, detalles), piezas) in torres.iter_mut().zip(piezas) {
            let malla;
            (malla, *detalles) = malla_de_la_torre(piezas);
            buffer.cargar(gl, &malla);
        }
        let pintor = Pintor {
            programa: compilar(gl)?,
            tablero: Buffer::new(gl)?,
            nuevo: Some(mallas_fijas(config, tablero, &flota)),
            hangares: buffers_de_los_hangares(gl)?,
            hangares_nuevos: Some(mallas_de_los_hangares(config, tablero)),
            aristas: Buffer::new(gl)?,
            estrellas: Buffer::new(gl)?,
            flota: [Buffer::new(gl)?, Buffer::new(gl)?],
            rota: [
                [Buffer::new(gl)?, Buffer::new(gl)?],
                [Buffer::new(gl)?, Buffer::new(gl)?],
                [Buffer::new(gl)?, Buffer::new(gl)?],
            ],
            rota_nueva: None,
            // SAFETY: el contexto está activo.
            huella: unsafe { gl.create_texture()? },
            mechas,
            naves,
            torres,
            movil: Buffer::new(gl)?,
            luz: Buffer::new(gl)?,
            cielo: rgb(config.color_cielo),
            cuadritos: config.cuadritos as f32,
        };
        Ok(Self {
            pintor: Arc::new(Mutex::new(pintor)),
            ficha: *config.ficha(),
            corbetas: config.corbetas,
            danos: config.danos,
            color_dianas: rgb(config.color_dianas),
            color_objetivos: rgb(config.color_objetivos),
            luces_de_la_flota: flota.luces,
            rotores: flota.rotores,
            palas: casco::palas(),
            color_casco: rgb(config.color_casco),
            fuego: config.fuego(),
            turbinas: por_segundo(config.giro_turbinas),
            rota: None,
        })
    }

    /// Pone el tablero y los colores de otro nivel.
    pub fn cambiar(&mut self, niveles: &[(Config, Tablero)], nivel: usize) {
        let (config, tablero) = &niveles[nivel];
        let flota = Flota::new(niveles, nivel);
        let mut pintor = self.pintor.lock().unwrap_or_else(|e| e.into_inner());
        pintor.nuevo = Some(mallas_fijas(config, tablero, &flota));
        pintor.hangares_nuevos = Some(mallas_de_los_hangares(config, tablero));
        self.luces_de_la_flota = flota.luces;
        self.rotores = flota.rotores;
        self.color_casco = rgb(config.color_casco);
        self.fuego = config.fuego();
        self.turbinas = por_segundo(config.giro_turbinas);
        self.rota = None;
        pintor.cielo = rgb(config.color_cielo);
        pintor.cuadritos = config.cuadritos as f32;
        self.ficha = *config.ficha();
        self.corbetas = config.corbetas;
        self.danos = config.danos;
        self.color_dianas = rgb(config.color_dianas);
        self.color_objetivos = rgb(config.color_objetivos);
    }

    /// Prepara los trozos en los que va a reventar la nave de un nivel.
    pub fn preparar_final(&mut self, niveles: &[(Config, Tablero)], nivel: usize) {
        let rota = Rota::new(niveles, nivel);
        let mut pintor = self.pintor.lock().unwrap_or_else(|e| e.into_inner());
        pintor.rota_nueva = Some((rota.piezas.each_ref()).map(|(p, _)| mallas_de_la_flota(p)));
        self.rota = Some(rota);
    }

    pub fn dibujar(
        &self,
        ui: &egui::Ui,
        zona: Rect,
        mundo: &Mundo,
        camara: &Camara,
        viaje: Option<&Viaje>,
    ) {
        let (mut luces, mut colores) = ([0.0; LUCES * 4], [0.0; LUCES * 3]);
        // La primera es la de la nave: su fuerza es la energía que le queda.
        let propia = if mundo.vivo() {
            0.9 + 0.2 * mundo.brillo()
        } else {
            0.0
        };
        let mut todas = vec![(mundo.centro(), propia, rgb(self.ficha.color))];
        todas.extend((mundo.disparos.iter()).map(|d| (d.sitio, 0.7, rgb(d.color))));
        todas.extend((mundo.destellos.iter()).map(|d| {
            let fuerza = d.radio.min(1.4) * (1.0 - d.parte());
            (d.sitio, fuerza, rgb(d.color))
        }));
        todas.extend((mundo.ayudas.iter()).map(|a| {
            let [x, z] = a.sitio;
            // Pegada al suelo: lo alumbra sin quemar el propio objeto.
            ([x, 0.1, z], 0.25, rgb(a.color))
        }));
        todas.extend((mundo.enemigos.iter()).map(|e| {
            let fuerza = 0.55 * e.brillo();
            (e.cuerpo.centro(), fuerza, rgb(e.color))
        }));
        // Si no caben todas, las que alumbran más cerca.
        let lejos = |sitio: V3| largo(resta(sitio, mundo.centro()));
        todas[1..].sort_by(|a, b| lejos(a.0).total_cmp(&lejos(b.0)));
        for (i, ([x, y, z], fuerza, color)) in todas.into_iter().take(LUCES).enumerate() {
            luces[i * 4..][..4].copy_from_slice(&[x, y, z, fuerza]);
            colores[i * 3..][..3].copy_from_slice(&color);
        }
        let [x, z] = mundo.cuerpo.sitio;
        // Sin nave no hay sombra: bajo el suelo no se ve.
        let suelo = if mundo.vivo() && mundo.super_corbeta.is_none() {
            mundo.tablero.debajo(mundo.centro())
        } else {
            -9.0
        };
        let aspecto = zona.aspect_ratio();
        let fondo = camara.matriz(aspecto, flota::FONDO);
        let mut fuegos = malla_fuegos(&self.luces_de_la_flota, camara, mundo.reloj);
        let mut luz = malla_luz(mundo, camara, rgb(self.ficha.color), self.color_objetivos);
        luz.0
            .extend(malla_danos(mundo, camara, aspecto, &self.danos).0);
        let mut trozos = None;
        // La de debajo gira igual que las otras mientras está entera.
        let mut palas = [(); 2].map(|_| [(); 2].map(|_| Malla::default()));
        let mut arden = [Malla::default(), Malla::default()];
        let gira = self.turbinas * mundo.reloj;
        let mut girar = |cual: usize, rotor: &Rotor, angulo: f32| {
            if rotor.se_ve(camara.ojo) {
                poner_palas(
                    &mut palas[cual],
                    &self.palas,
                    rotor,
                    angulo,
                    [self.color_casco, self.fuego],
                );
                if !rotor.roto {
                    poner_combustion(&mut arden[cual], rotor, mundo.reloj, self.fuego);
                }
            }
        };
        for rotor in &self.rotores {
            girar(1, rotor, if rotor.roto { 0.0 } else { gira });
        }
        if !viaje.is_some_and(Viaje::ha_reventado) {
            for rotor in Rotor::de(&mundo.plano) {
                girar(0, &rotor, gira);
            }
        }
        if let Some(viaje) = viaje {
            poner_final(&mut luz, viaje, camara);
            if let (true, Some(rota)) = (viaje.ha_reventado(), &self.rota) {
                let parte = viaje.separados();
                trozos =
                    Some(rota.piezas.each_ref().map(|(_, p)| {
                        matriz_de(&fondo, &p.parte(parte), p.eje, 0.25 + 0.75 * parte)
                    }));
                // Solo los restos se esparcen: los trozos grandes no cambian de tamaño.
                if let Some(trozos) = &mut trozos {
                    for (matriz, (_, p)) in trozos.iter_mut().zip(&rota.piezas).take(2) {
                        *matriz = matriz_de(&fondo, &p.parte(parte), p.eje, 1.0);
                    }
                }
                for (pieza, postura) in &rota.piezas {
                    let postura = postura.parte(parte);
                    for rotor in &pieza.rotores {
                        // Se va frenando desde que revienta.
                        let mut rotor = rotor.clone();
                        rotor.mover(&postura);
                        let sigue = viaje.inercia();
                        let hasta = mundo.reloj - viaje.tras_reventar() + sigue;
                        girar(1, &rotor, self.turbinas * hasta);
                    }
                    let suyas = pieza.luces.iter().map(|l| flota::Luz {
                        sitio: postura.poner(l.sitio),
                        ..*l
                    });
                    let suyas: Vec<_> = suyas.collect();
                    fuegos.0.extend(malla_fuegos(&suyas, camara, mundo.reloj).0);
                }
            }
        }
        let [esta, lejanas] = arden;
        luz.0.extend(esta.0);
        fuegos.0.extend(lejanas.0);
        let imagen = Imagen {
            huella: mundo.huella_enemigos.ventana(),
            hangares: mundo.hangares.iter().map(|h| h.en_pie()).collect(),
            matriz: camara.matriz(aspecto, LEJOS),
            matriz_del_fondo: fondo,
            fuegos,
            trozos,
            palas,
            ojo: camara.ojo,
            dianas: malla_dianas(mundo, camara.ojo, self.color_dianas, self.color_objetivos),
            descarga: malla_descarga(mundo, camara, rgb(self.ficha.color)),
            torres: estampas_de_torres(mundo, camara, zona.aspect_ratio()),
            mechas: (estampas(mundo, camara, zona.aspect_ratio()).into_iter())
                .chain(estampa_del_mecha(mundo, &self.ficha))
                .collect(),
            naves: (estampas_de_naves(mundo, camara, zona.aspect_ratio()).into_iter())
                .chain(estampas_de_corbetas(mundo, &self.corbetas, camara.ojo))
                .chain(estampas_de_cohetes(mundo, camara, zona.aspect_ratio()))
                .chain(estampa_del_jugador(mundo, &self.ficha))
                .chain(estampas_de_la_super(mundo))
                .collect(),
            cristal: malla_cristal(mundo, camara, zona.aspect_ratio()),
            luz,
            luces,
            colores,
            sombra: [x, suelo, z, RADIO * 1.1],
        };
        let pintor = Arc::clone(&self.pintor);
        ui.painter().add(egui::PaintCallback {
            rect: zona,
            callback: Arc::new(CallbackFn::new(move |_, p| {
                pintor
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .pintar(p.gl(), &imagen);
            })),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armas::PREMIOS;
    use crate::torre;
    use eframe::egui::pos2;

    const ZONA: Rect = Rect {
        min: Pos2::ZERO,
        max: pos2(1280.0, 720.0),
    };

    /// El volumen que encierra una malla: solo es positivo si sus caras miran hacia fuera.
    fn volumen(malla: &Malla) -> f32 {
        let caras = malla.0.chunks_exact(POR_VERTICE * 3);
        let trozo = |c: &[f32]| {
            let [a, b, d] = [0, 1, 2].map(|i| {
                let v = &c[i * POR_VERTICE..];
                [v[0], v[1], v[2]]
            });
            escalar(a, vectorial(b, d)) / 6.0
        };
        caras.map(trozo).sum()
    }

    #[test]
    fn solo_se_dibujan_los_que_puede_ver_la_camara() {
        let config = Config {
            columnas: 21,
            filas: 21,
            ..Config::default().sin_escudos().con_mapa()
        };
        // Un muro de lado a lado en la fila 5. La cámara, en medio, mira hacia él.
        let tablero = Tablero::new(&config, Some("1-21,5")).unwrap();
        let mut camara = Camara::new(75.0);
        camara.seguir([10.5, 2.0, 12.5], &tablero, 0.0);
        let ve = |sitio| camara.puede_ver(16.0 / 9.0, &tablero, sitio, ABULTA);
        assert!(ve([10.5, 2.0, 8.0]));
        // Detrás de la cámara, detrás del muro y muy a un lado, no; asomando por el borde, sí.
        assert!(!ve([10.5, 2.0, 19.0]) && !ve([10.5, 2.0, 2.0]) && !ve([1.5, 2.0, 12.5]));
        let borde = (0..200).map(|i| 10.5 + i as f32 * 0.05).find(|x| {
            let x = camara.proyectar(ZONA, [*x, 2.0, 11.0]).x;
            x > ZONA.right()
        });
        let borde = borde.unwrap();
        assert!(ve([borde + 0.8, 2.0, 11.0]) && !ve([borde + 3.0, 2.0, 11.0]));
    }

    #[test]
    fn una_torre_se_dibuja_donde_esta_y_apunta_adonde_dispara() {
        let config = Config::default();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        let mundo = Mundo::new(&config, tablero);
        let vigilan = mundo.enemigos.iter().filter(|e| e.tipo.vigila());
        let (torres, lanzan): (Vec<_>, Vec<_>) =
            vigilan.partition(|e| e.tipo == crate::enemigos::Tipo::Ortoedro);
        assert!(!torres.is_empty() && !lanzan.is_empty());
        for e in torres.into_iter().chain(lanzan) {
            let torre = e.cuerpo.torre.as_ref().unwrap();
            let t = EstampaDeTorre::new(torre, e, true);
            let en = |hueso: usize, p: V3| {
                let m = &t.huesos[16 * hueso..16 * (hueso + 1)];
                [0, 1, 2].map(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i])
            };
            use de_torre::{BASE, CABINA, CANONES};
            let eje = torre.medidas().eje;
            assert!(largo(resta(en(BASE, [0.0, -eje, 0.0]), e.cuerpo.suelo())) < 1e-3);
            assert!(largo(resta(en(CABINA, [0.0; 3]), e.cuerpo.cabeza())) < 1e-3);
            if let Some(bocas) = e.cuerpo.bocas() {
                for (boca, lado) in bocas.iter().zip([1.0, -1.0]) {
                    let suya = en(CANONES, [lado * torre::LADO, 0.0, torre::CANON]);
                    assert!(largo(resta(suya, *boca)) < 1e-3);
                }
            } else {
                for tubo in 0..torre::cohetes::TUBOS {
                    let [x, y] = torre::cohetes::tubo(tubo);
                    let suya = en(CANONES, [x, y, torre::cohetes::BOCA]);
                    let boca = e.cuerpo.desde_el_eje(torre.boca_de_tubo(tubo));
                    assert!(largo(resta(suya, boca)) < 1e-3);
                }
            }
        }
        for piezas in [de_torre::piezas(), piezas_de_cohetes::piezas()] {
            let (malla, detalles) = malla_de_la_torre(piezas);
            assert!(detalles > 0 && (detalles as usize) < malla.0.len() / POR_VERTICE);
        }
    }

    #[test]
    fn las_senales_miran_hacia_fuera_y_se_van() {
        let mut atencion = Atencion::NINGUNA;
        for (segundos, ve, se_ve) in [
            (0.5, true, true),
            (2.0, true, true),
            (1.0, false, true),
            (3.0, false, true),
            (1.1, false, false),
        ] {
            for _ in 0..(segundos * 60.0) as usize {
                atencion.avanzar(1.0 / 60.0, ve);
            }
            for ojo in [[5.0, 2.0, 0.0], [-3.0, 1.0, 4.0]] {
                let mut malla = Malla::default();
                poner_senal(&mut malla, &atencion, [0.0; 3], ARRIBA, ojo, 1.0);
                assert_eq!(!malla.0.is_empty(), se_ve, "{segundos} {ve}");
                assert!(!se_ve || volumen(&malla) > 1e-3, "{segundos} {ve}");
                assert!(malla.0.iter().all(|n| n.is_finite()));
            }
        }
    }

    #[test]
    fn con_las_bombas_la_camara_se_asoma_y_siempre_se_ve_donde_caen() {
        let config = Config {
            columnas: 60,
            filas: 60,
            ..Config::default().sin_escudos()
        }
        .sin_enemigos();
        let mut m = Mundo::new(&config, Tablero::new(&config, Some("")).unwrap());
        for alto in [0.6, 2.0, 5.0, 9.0, 14.0] {
            m.cuerpo.poner([30.0, alto, 40.0]);
            m.nave.velocidad = [0.0, 0.0, -5.0];
            for apertura in [APERTURA_MIN, 75.0, APERTURA_MAX] {
                let mut c = Camara::new(apertura);
                let ((cae, _), estalla) = (m.donde_caeria(), m.donde_se_vera_estallar());
                for _ in 0..200 {
                    c.asomarse(Some(estalla), 0.02);
                    c.seguir(m.centro(), &m.tablero, 0.02);
                }
                // Por debajo del centro de la nave y por encima de los marcadores.
                assert!(c.delante(cae) && c.delante(estalla));
                let [nave, cae, estalla] =
                    [m.centro(), cae, estalla].map(|p| c.proyectar(ZONA, p).y);
                assert!(nave < cae && cae <= estalla, "{alto} {apertura}");
                // Y separado de ella: no se confunde con la nave.
                let separado = if alto < 2.0 { 35.0 } else { 95.0 };
                assert!(cae - nave > separado, "{alto} {apertura} {}", cae - nave);
                assert!(estalla < ZONA.max.y - 115.0, "{alto} {apertura} {estalla}");
                let inclinada = c.inclinacion();
                for _ in 0..200 {
                    c.asomarse(None, 0.02);
                }
                assert!(c.de_mas < 1e-3 && c.inclinacion() <= inclinada);
            }
        }
    }

    #[test]
    fn los_rayos_de_una_bomba_no_pasan_de_su_alcance() {
        for edad in [0.01, 0.1, 0.4, 0.7] {
            let e = Explosion {
                base: Base::RECTA,
                rompe: None,
                sitio: [5.0, 0.05, 5.0],
                radio: 1.86,
                edad,
            };
            let rayos = rayos_de_bomba(&e);
            let puntos = || rayos.iter().flat_map(|r| &r.puntos);
            assert!(puntos().all(|p| largo(resta(*p, e.sitio)) < 1.25 * e.radio && p[1] > 0.0));
            assert!((0.0..=1.0).contains(&fuerza_de(&e)));
        }
    }

    #[test]
    fn las_aristas_llevan_su_color_su_intensidad_y_su_ancho() {
        let mut config = Config {
            color_aristas: 0x0000FF,
            intensidad_aristas: 40.0,
            ancho_aristas: 10.0,
            ..Config::default().sin_escudos().con_mapa()
        };
        let tablero = Tablero::new(&config, Some("3,3")).unwrap();
        let malla = malla_aristas(&config, &tablero);
        assert!(!malla.0.is_empty());
        for v in malla.0.chunks_exact(POR_VERTICE) {
            assert_eq!(v[6..10], [0.0, 0.0, 1.0, 0.4]);
            assert_eq!(v[POR_VERTICE - 1], 0.05);
        }
        config.intensidad_aristas = 0.0;
        assert!(malla_aristas(&config, &tablero).0.is_empty());
    }

    #[test]
    fn la_descarga_sale_del_centro_chisporrotea_y_se_apaga() {
        let centro = [3.0, RADIO, 5.0];
        for k in 0..200 {
            let rayos = descarga(centro, k as f32 / 16.0 + 0.01);
            let nacen = rayos.iter().filter(|r| r.puntos[0] == centro).count();
            assert_eq!(nacen, 8);
            // Todos llevan los dos tonos.
            for rayo in &rayos {
                assert_eq!(rayo.puntos.len(), rayo.claro.len());
                assert!(rayo.claro.contains(&0.0) && rayo.claro.iter().any(|c| *c > 0.9));
            }
            // Y ninguno pasa por delante del cuerpo.
            let ojo = [3.0, 2.0, 9.0];
            let mirada = unitario(resta(centro, ojo));
            let vistos = tramos(centro, ojo, k as f32 / 16.0 + 0.01);
            assert!(vistos.len() > 10);
            for (sitio, _) in vistos.iter().flat_map(|t| t.puntas) {
                let d = resta(sitio, centro);
                let lejos = largo(resta(d, por(mirada, escalar(d, mirada))));
                assert!(lejos > RADIO * 0.92, "{lejos}");
            }
            for p in rayos.iter().flat_map(|r| &r.puntos) {
                let lejos = largo(resta(*p, centro));
                assert!(p[1] > 0.0 && lejos < RADIO * 2.5, "{p:?}");
            }
        }
        // Cambia en cada chispazo, y no entre uno y otro.
        let punta = |reloj| descarga(centro, reloj)[0].puntos[8];
        assert_eq!(punta(1.01), punta(1.05));
        assert_ne!(punta(1.01), punta(1.07));
        // Con el juego abierto mucho tiempo tampoco se desborda nada.
        descarga(centro, 1e9);
        assert_eq!(fuerza_descarga((1.0, 2.0)), 1.0);
        assert!(fuerza_descarga((3.0, 0.05)) < 0.3 && fuerza_descarga((3.0, 0.0)) == 0.0);
    }

    fn mundo(mapa: &str) -> Mundo {
        let config = Config {
            columnas: 15,
            filas: 15,
            ..Config::default().sin_escudos().sin_proteccion()
        }
        // Quieta: la mira no se mueve mientras el disparo llega.
        .con_ficha(|f| f.velocidad = 0.0)
        .sin_enemigos();
        Mundo::new(&config, Tablero::new(&config, Some(mapa)).unwrap())
    }

    #[test]
    fn la_rueda_abre_y_cierra_sin_perder_la_mira() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        let ancho = |c: &Camara| {
            let lado = suma(m.centro(), [1.0, 0.0, 0.0]);
            (c.proyectar(ZONA, lado) - c.proyectar(ZONA, m.centro())).x
        };
        let quieta = |c: &mut Camara| (0..200).for_each(|_| c.seguir(m.centro(), &m.tablero, 0.02));
        quieta(&mut c);
        let normal = ancho(&c);
        for (pasos, grados) in [(1.0, 70.0), (-2.0, 85.0), (50.0, 55.0), (-50.0, 100.0)] {
            let mut c = Camara::new(75.0);
            c.abrir(pasos);
            assert_eq!(c.apertura_pedida(), grados);
            quieta(&mut c);
            // Cerrada, todo se ve más grande.
            assert_eq!(ancho(&c) > normal, grados < 75.0);
            // La mira se ve se apunte adonde se apunte.
            for i in 0..80 {
                c.apuntar(vec2(37.0, if i < 40 { 60.0 } else { -60.0 }), 1.0);
                c.seguir(m.centro(), &m.tablero, 0.02);
                assert!(ZONA.shrink(18.0).contains(c.mira(ZONA)), "{grados} {i}");
            }
        }
    }

    #[test]
    fn los_disparos_son_agujas_del_color_de_su_arma_y_no_asoman_por_detras() {
        for (extra, mide) in [
            ("", 2.6),
            ("largo-disparos = 1\nancho-disparos = 10\n", 1.0),
        ] {
            let mut config = Config::default();
            config.aplicar_fichero(extra).unwrap();
            let tablero = Tablero::new(&config, Some("")).unwrap();
            let mut mundo = Mundo::new(&config, tablero);
            let mut camara = Camara::new(75.0);
            camara.apuntar(vec2(0.0, -200.0), 1.0);
            (0..200).for_each(|_| camara.seguir(mundo.centro(), &mundo.tablero, 0.02));
            let ordenes = mundo::Ordenes {
                disparar: true,
                mira: camara.mira_en(&mundo),
                ..Default::default()
            };
            mundo.avanzar(1.0 / 60.0, &ordenes);
            // Recién salido, solo lo que ha recorrido; después, entero.
            for _ in 0..2 {
                let d = &mundo.disparos[0];
                let ([cola, punta], _) = aguja(d, mundo.aspecto_disparos()[0]);
                let largo = largo(resta(punta, cola));
                assert!(largo <= d.recorrido.max(0.05) + 1e-3 && largo <= mide + 1e-3);
                let mut malla = Malla::default();
                malla_disparos(&mut malla, &mundo, &camara);
                assert!(malla.0.chunks(13).all(|v| v[6..9] == rgb(d.color)));
                (0..12).for_each(|_| mundo.avanzar(1.0 / 60.0, &mundo::Ordenes::default()));
            }
        }
    }

    #[test]
    fn el_disparo_va_por_la_linea_de_la_mira() {
        for mapa in ["", "2,1-15 1-15,2 14,1-15", "1-15,6"] {
            for alto in [
                900.0, 500.0, 300.0, 100.0, 0.0, -60.0, -150.0, -400.0, -5000.0,
            ] {
                for lado in [0.0, 120.0, -700.0] {
                    let caso = format!("{mapa} {lado} {alto}");
                    let mut m = mundo(mapa);
                    let mut c = Camara::new(75.0);
                    c.apuntar(vec2(lado, alto), 1.0);
                    for _ in 0..200 {
                        c.seguir(m.centro(), &m.tablero, 0.02);
                    }
                    assert!(ZONA.contains(c.mira(ZONA)), "{caso}");
                    assert!(c.ojo[1] > 0.05, "{caso}");
                    let mira = c.mira_en(&m);
                    let blanco = suma(mira.ojo, por(mira.rayo, mira.hasta.min(50.0)));
                    // Bajo el suelo no se apunta; más allá del borde del tablero, sí.
                    let fuera = m.tablero.altura(blanco[0], blanco[2]).is_none();
                    assert!(blanco[1] > -0.1 || fuera, "{caso} {blanco:?}");
                    // El blanco queda delante, no detrás.
                    let ([x, z], v) = (mundo::hacia(c.frente), resta(blanco, m.centro()));
                    assert!(
                        mira.hasta.is_infinite() || v[0] * x + v[2] * z > 0.2,
                        "{caso}"
                    );

                    let mut ordenes = mundo::Ordenes {
                        disparar: true,
                        mira,
                        ..Default::default()
                    };
                    let mut pasos = 0;
                    loop {
                        m.avanzar(1.0 / 60.0, &ordenes);
                        ordenes.disparar = false;
                        pasos += 1;
                        let Some(d) = m.disparos.first() else { break };
                        // A los 0,4 segundos ya van junto a la mira, y ahí se quedan: uno a cada lado.
                        if pasos > 24 {
                            let hasta = resta(d.sitio, mira.ojo);
                            let aparte = resta(hasta, por(mira.rayo, escalar(hasta, mira.rayo)));
                            assert!(largo(aparte) < 0.17, "{caso}: a {aparte:?}");
                        }
                        if let (true, [a, b]) = (pasos > 24, &m.disparos[..]) {
                            let medio = por(suma(a.sitio, b.sitio), 0.5);
                            let lejos = (c.proyectar(ZONA, medio) - c.mira(ZONA)).length();
                            assert!(lejos < 1.0, "{caso}: a {lejos} px");
                        }
                        if pasos > 300 {
                            break;
                        }
                    }
                    if let Some(d) = m.destellos.first() {
                        // Contra un muro casi de canto dan uno a cada lado de lo que se apunta.
                        let otro = m.destellos.get(1).unwrap_or(d);
                        let medio = por(suma(d.sitio, otro.sitio), 0.5);
                        let lejos = |p: V3| largo(resta(p, blanco));
                        assert!(lejos(d.sitio).min(lejos(medio)) < 0.25, "{caso}");
                    } else {
                        assert!(mira.hasta.is_infinite() && pasos > 300, "{caso}");
                    }
                }
            }
        }
    }

    #[test]
    fn el_frente_queda_en_linea_con_la_mira() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        c.apuntar(vec2(2000.0, 0.0), 1.0);
        c.seguir(m.centro(), &m.tablero, 0.02);
        assert!(ZONA.contains(c.mira(ZONA)));
        for _ in 0..200 {
            c.seguir(m.centro(), &m.tablero, 0.02);
        }
        let ([x, z], v) = (mundo::hacia(c.frente), resta(m.centro(), c.ojo));
        assert!((v[0] * z - v[2] * x).abs() < 1e-3);
        assert!((c.mira(ZONA).x - ZONA.center().x).abs() < 0.5);
    }

    #[test]
    fn la_matriz_coincide_con_la_proyeccion() {
        let m = mundo("");
        let mut c = Camara::new(75.0);
        c.apuntar(vec2(300.0, 0.0), 1.0);
        c.seguir(m.centro(), &m.tablero, 0.02);
        let t = c.matriz(ZONA.aspect_ratio(), LEJOS);
        let [x, y, z] = [9.0, 0.7, 5.0];
        let fila = |f: usize| t[f] * x + t[4 + f] * y + t[8 + f] * z + t[12 + f];
        let ventana = ZONA.center() + vec2(fila(0) * 640.0, -fila(1) * 360.0) / fila(3);
        assert!((ventana - c.proyectar(ZONA, [x, y, z])).length() < 0.05);
    }

    #[test]
    fn la_camara_no_se_mete_en_los_muros() {
        let m = mundo("1-15,9.3");
        let mut c = Camara::new(75.0);
        // Más baja que el muro: sale por encima de él.
        let [x, _, z] = m.centro();
        c.seguir([x, 2.0, z], &m.tablero, 0.02);
        assert!(
            m.tablero
                .altura(c.ojo[0], c.ojo[2])
                .is_none_or(|a| a == 0.0 || c.ojo[1] > a)
        );
        assert!(c.ojo[2] < 8.5);
    }

    #[test]
    fn un_muro_no_tapa_al_icosaedro() {
        for mapa in ["1-15,9", "1-15,10", "1-15,11"] {
            let m = mundo(mapa);
            let [x, _, z] = m.centro();
            let centro = [x, 2.0, z];
            let mut c = Camara::new(75.0);
            for _ in 0..200 {
                c.seguir(centro, &m.tablero, 0.02);
            }
            let hasta = resta(c.ojo, centro);
            let libre = mundo::despejado(&m.tablero, centro, unitario(hasta), 9.0);
            assert!(libre >= largo(hasta) - 0.1, "{mapa}");
        }
    }

    #[test]
    fn las_caras_de_las_mallas_miran_hacia_fuera() {
        let mut malla = Malla::default();
        malla.caja([0.0; 3], [1.0; 3], [1.0; 3], Some(LISA));
        poner_caja(
            &mut malla,
            [0.5; 3],
            ESQUINAS.map(|e| por(e, 0.5)),
            [1.0; 3],
        );
        for v in malla.0.chunks_exact(POR_VERTICE) {
            let fuera = resta([v[0], v[1], v[2]], [0.5; 3]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.4);
        }
        let mut m = mundo("");
        m.dianas = vec![[3.5, 3.5]];
        for v in malla_dianas(&m, [0.0; 3], [1.0; 3], [1.0; 3])
            .0
            .chunks_exact(POR_VERTICE)
        {
            let fuera = resta([v[0], v[1], v[2]], [3.5, ALTURA_DIANA, 3.5]);
            assert!(escalar(fuera, [v[3], v[4], v[5]]) > 0.1);
        }
        // La primera caja de cada premio, girada.
        for premio in PREMIOS {
            let (sitio, medios, _) = piezas(premio)[0];
            let giro = Giro::new([0.0, 1.0, 0.0], 0.7);
            let mut malla = Malla::default();
            poner_premio(&mut malla, premio, [1.0; 3], [0.0; 3], giro);
            for v in malla.0.chunks_exact(POR_VERTICE).take(36) {
                let fuera = resta([v[0], v[1], v[2]], giro.girar(sitio));
                let lejos = escalar(fuera, [v[3], v[4], v[5]]);
                assert!(
                    medios.iter().any(|m| (lejos - m).abs() < 1e-4),
                    "{premio:?}"
                );
            }
        }
    }
}
