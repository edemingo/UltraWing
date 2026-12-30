//! Los mechas que andan por los costados y la panza de la nave: pegados al casco, en un trozo casi llano del que no
//! salen. Todo lo suyo va con los ejes de ese trozo, como si fuera el suelo.

use super::*;
use crate::chapa::Chapa;
use crate::mecha::{CENTRO, Mecha};

/// Lo que se alejan de donde empiezan.
const RONDA: f32 = 11.0;
/// Lo que puede subir o bajar el casco entre dos sitios que se miran, y en todo el trozo.
const CUESTA: f32 = 0.35;
const DESNIVEL: f32 = 2.0;
/// Cada cuánto se mira el camino, y desde qué altura sobre los pies.
const TRECHO: f32 = 0.5;
const ENCIMA: f32 = 1.2;
/// Lo que ocupan los pies y el cuerpo.
const PISADA: f32 = 0.5;
const BULTO: f32 = 0.6;
/// Los sitios al azar en los que piensa cada vez que elige adónde ir.
const PRUEBAS: usize = 6;
/// Las veces que se busca un trozo en el que quepa uno.
const BUSCAR: usize = 60;
/// Lo que se separa de donde ya hay alguien.
const APARTE: f32 = 9.0;

/// La altura del casco en un sitio de un trozo, si se puede pisar ahí viniendo de otra.
fn pisa(tablero: &Tablero, marco: &Marco, [x, z]: [f32; 2], pies: f32) -> Option<f32> {
    let chapa = &tablero.fuera.as_ref()?.chapa;
    let abajo = por(marco.e[1], -1.0);
    let alto = |x: f32, z: f32| {
        let hasta = chapa.alcanza(marco.en([x, pies + ENCIMA, z]), abajo, 2.0 * ENCIMA)?;
        let alto = pies + ENCIMA - hasta;
        ((alto - pies).abs() < CUESTA).then_some(alto)
    };
    let medio = alto(x, z)?;
    let firme = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
        .iter()
        .all(|[a, b]| alto(x + a * PISADA, z + b * PISADA).is_some());
    let cabe = || !tablero.choca_bola(marco.en([x, medio + CENTRO, z]), BULTO);
    (firme && medio.abs() < DESNIVEL && cabe()).then_some(medio)
}

/// Si se puede ir andando en línea recta de un sitio a otro.
fn se_llega(tablero: &Tablero, marco: &Marco, [a, b]: [[f32; 2]; 2], mut pies: f32) -> bool {
    let pasos = (separacion(a, b) / TRECHO).ceil().max(1.0);
    (1..=pasos as usize).all(|i| {
        let parte = i as f32 / pasos;
        let sitio = [0, 1].map(|e| a[e] + (b[e] - a[e]) * parte);
        let ahora = pisa(tablero, marco, sitio, pies);
        pies = ahora.unwrap_or(pies);
        ahora.is_some()
    })
}

/// Un trozo al azar del casco por el que puede andar un mecha, lejos de donde ya hay alguien. Se mira desde abajo, desde
/// los costados y desde arriba por turnos.
pub fn buscar_trozo(tablero: &Tablero, turno: usize, hay: &[V3], azar: &mut Azar) -> Option<Marco> {
    let chapa: &Chapa = &tablero.fuera.as_ref()?.chapa;
    let (min, max) = (chapa.min, chapa.max);
    (0..BUSCAR).find_map(|i| {
        let en = |eje: usize, parte: f32| min[eje] + (max[eje] - min[eje]) * parte;
        let (z, a) = (en(2, azar.parte()), azar.parte());
        let bajo = min[1] * a;
        // Dos de cada cinco por la panza, y uno por cada costado y por arriba.
        let (desde, rumbo) = match (turno + i / 12) % 5 {
            0 | 2 => ([en(0, a), min[1] - 5.0, z], [0.0, 1.0, 0.0]),
            1 => ([min[0] - 5.0, bajo, z], [1.0, 0.0, 0.0]),
            3 => ([max[0] + 5.0, bajo, z], [-1.0, 0.0, 0.0]),
            _ => ([en(0, a), max[1] + 5.0, z], [0.0, -1.0, 0.0]),
        };
        let (o, mira) = chapa.mira(desde, rumbo, 1e3)?;
        // La cubierta es para los demás, y el puente no se pisa.
        let [ancho, largo] = [tablero.columnas, tablero.filas].map(|n| n as f32);
        let encima = o[1] > -1.0
            && o[0] > -5.0
            && o[0] < ancho + 5.0
            && o[2] > -5.0
            && o[2] < largo + 0.5 * ancho;
        let v = resta([0.0, 0.0, 1.0], por(mira, mira[2]));
        let boca = chapa.plano.junto_a_una_boca(o);
        if encima
            || boca
            || largo_de(v) < 0.6
            || hay.iter().any(|p| largo_de(resta(*p, o)) < APARTE)
        {
            return None;
        }
        let v = unitario(v);
        let marco = Marco {
            o,
            e: [vectorial(mira, v), mira, v],
        };
        pisa(tablero, &marco, [0.0; 2], 0.0)?;
        // Que tenga por dónde andar.
        let lados = [[4.0, 0.0], [-4.0, 0.0], [0.0, 4.0], [0.0, -4.0]];
        let salidas = lados
            .iter()
            .filter(|l| se_llega(tablero, &marco, [[0.0; 2], **l], 0.0));
        (salidas.count() >= 3).then_some(marco)
    })
}

fn largo_de(v: V3) -> f32 {
    largo(v)
}

impl Enemigo {
    /// Un mecha en un trozo del casco.
    pub fn en_el_casco(tipo: Tipo, marco: Marco, config: &Config) -> Self {
        let [x, _, z] = marco.o;
        let mut suyo = Self::new(tipo, [0.0; 2], config);
        (suyo.zona, suyo.acrobacias) = (None, None);
        // Cada uno, mirando hacia un lado.
        let mut mecha = Mecha::new(tipo.talle(), x * 1.7 + z * 2.3);
        mecha.animar(0.0, [0.0; 2], 0.0);
        let cuerpo = &mut suyo.cuerpo;
        cuerpo.solido.orientar(mecha.giro());
        (cuerpo.mecha, cuerpo.marco) = (Some(mecha), Some(marco));
        suyo
    }

    /// Un instante andando: si ve al jugador se le acerca sin salir de su trozo, y si no, va de un sitio a otro.
    pub(super) fn andar_por_el_casco(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let Some(marco) = self.cuerpo.marco else {
            return;
        };
        let (sitio, pies) = (self.cuerpo.sitio, self.cuerpo.pies);
        self.recalcular -= segundos;
        self.se_mueve = false;
        let mut sigue = false;
        if let Some(destino) = self.ruta.first().copied() {
            let falta = separacion(destino, sitio);
            let hacia = [0, 1].map(|i| destino[i] - sitio[i]);
            let anda = (self.al_doblar(hacia) * self.rapidez() * segundos).min(falta);
            let nuevo = [0, 1].map(|i| sitio[i] + (destino[i] - sitio[i]) / falta.max(1e-4) * anda);
            let [antes, ahora] = [sitio, nuevo].map(|[x, z]| marco.en([x, pies + CENTRO, z]));
            let choca = otros.iter().any(|o| {
                let d = largo(resta(ahora, o.centro));
                d < o.margen.max(1.3) && d < largo(resta(antes, o.centro))
            });
            if let (true, false, Some(alto)) =
                (falta > 0.1, choca, pisa(tablero, &marco, nuevo, pies))
            {
                (self.cuerpo.sitio, self.cuerpo.pies) = (nuevo, alto);
                (self.se_mueve, sigue) = (true, true);
            }
        }
        if !sigue {
            self.ruta.clear();
            if self.recalcular <= 0.0 {
                self.recalcular = ESPERAR;
                self.ruta
                    .extend(self.adonde(tablero, &marco, jugador, azar));
            }
        }
        let paso = [0, 1].map(|i| self.cuerpo.sitio[i] - sitio[i]);
        self.cuerpo.girar_al_andar(paso, segundos);
    }

    fn adonde(
        &self,
        tablero: &Tablero,
        marco: &Marco,
        jugador: Option<Jugador>,
        azar: &mut Azar,
    ) -> Option<[f32; 2]> {
        let (sitio, pies) = (self.cuerpo.sitio, self.cuerpo.pies);
        let visto = jugador.filter(|_| self.ve).map(|j| {
            let [x, _, z] = marco.desde(j.centro);
            [x, z]
        });
        let mut mejor: Option<(f32, [f32; 2])> = None;
        for _ in 0..PRUEBAS {
            let (s, c) = (azar.parte() * std::f32::consts::TAU).sin_cos();
            let lejos = RONDA * azar.parte().sqrt();
            let a = [lejos * c, lejos * s];
            if separacion(a, sitio) < 1.0 || !se_llega(tablero, marco, [sitio, a], pies) {
                continue;
            }
            // Ni debajo del que ve ni lejos de él.
            let gusta = visto.map_or(0.0, |v| -(separacion(a, v) - 5.0).abs());
            if mejor.is_none_or(|(antes, _)| gusta > antes) {
                mejor = Some((gusta, a));
            }
            if visto.is_none() {
                break;
            }
        }
        mejor.map(|(_, a)| a)
    }
}
