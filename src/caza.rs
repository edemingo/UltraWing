//! Los cazas: vuelan como la nave, y los lleva un piloto que persigue, esquiva y dispara.

use crate::cuerpo::{Estorbo, Obstaculos, sin_acercarse};
use crate::enemigos::rondar;
use crate::gravedad::Base;
use crate::mates::*;
use crate::mundo::Ordenes;
use crate::nave::{CASCO, Nave, direccion, huso, pareja};
use crate::solido::Parte;
use crate::tablero::Tablero;
use std::f32::consts::{PI, TAU};

/// Lo grande que se ve y el radio en el que le dan los disparos, en huecos.
pub const TAMANO: f32 = 0.72;
pub const BLANCO: f32 = 0.55;
/// Alturas a las que puede aparecer, por orden, y entre las que patrulla.
const SALIDAS: [f32; 8] = [3.0, 2.0, 4.0, 1.2, 0.6, 6.0, 8.5, 12.0];
const PATRULLA: [f32; 2] = [1.5, 11.0];
/// Segundos que va como mucho hacia un sitio de su patrulla, y lo cerca que se da por llegado.
const TRAMO: f32 = 8.0;
/// Lo cerca y lo lejos que patrullan de un objetivo de fuera.
const RONDA: [f32; 2] = [6.0, 20.0];
const LLEGA: f32 = 1.5;
/// Lo cerca de su presa a lo que se aparta para no chocar, y los segundos que se aleja.
const APARTARSE: f32 = 2.6;
const ALEJARSE: f32 = 1.6;
/// Lo que corrige el rumbo de una vez: gira más despacio que la nave, y así se le puede esquivar.
const VIRA: f32 = 0.34;
/// A partir de lo que le falte por girar, frena.
const CERRADA: f32 = 1.2;
/// Cada cuánto mira si tiene algo delante, y hasta dónde.
const PENSAR: f32 = 0.1;
const ALCANCE: f32 = 3.5;
/// Lo que se puede desviar el morro para disparar.
const PUNTERIA: f32 = 0.2;
/// Lo cerca de otro cuerpo a lo que se separa, y a qué velocidad.
const JUNTO: f32 = 0.95;
const SEPARARSE: f32 = 3.0;
/// Hacia dónde prueba a ir, por orden, si tiene algo delante: lo que gira y lo que sube.
const DESVIOS: [[f32; 2]; 20] = [
    [0.0, 0.0],
    [0.35, 0.0],
    [-0.35, 0.0],
    [0.0, 0.35],
    [0.0, -0.35],
    [0.7, 0.0],
    [-0.7, 0.0],
    [0.0, 0.7],
    [0.0, -0.7],
    [0.7, 0.5],
    [-0.7, 0.5],
    [1.2, 0.0],
    [-1.2, 0.0],
    [0.0, 1.2],
    [1.2, 0.6],
    [-1.2, 0.6],
    [1.9, 0.0],
    [-1.9, 0.0],
    [PI, 0.0],
    [PI, 0.6],
];

/// Los modelos de caza que se pueden elegir. Solo cambia cómo se ven.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Daga,
    Tenaza,
    Aguijon,
}

pub const MODELOS: [Modelo; 3] = [Modelo::Daga, Modelo::Tenaza, Modelo::Aguijon];

impl Modelo {
    /// Como se escribe en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Daga => "Daga",
            Self::Tenaza => "Tenaza",
            Self::Aguijon => "Aguijon",
        }
    }
}

pub struct Caza {
    nave: Nave,
    /// Adónde va si no persigue a nadie, y los segundos que le quedan para llegar.
    meta: V3,
    queda: f32,
    /// Segundos que le quedan de alejarse.
    huida: f32,
    /// Hacia dónde quiere ir, y segundos para volver a pensarlo.
    hacia: V3,
    pensar: f32,
}

fn recortar(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

/// El ángulo en horizontal y sobre el horizonte de una dirección.
pub fn angulos([x, y, z]: V3) -> [f32; 2] {
    [x.atan2(-z), y.atan2(x.hypot(z))]
}

/// Lo que se puede avanzar en una dirección sin darse con nada ni acercarse de más a nadie, hasta un tope.
fn libre(tablero: &Tablero, otros: &[&Estorbo], desde: V3, hacia: V3, tope: f32) -> f32 {
    let mut lejos = 0.0;
    while lejos < tope {
        let siguiente = (lejos + 0.3).min(tope);
        let sitio = suma(desde, por(hacia, siguiente));
        let cerca = |o: &&Estorbo| {
            let queda = largo(resta(sitio, o.centro));
            queda < o.margen && queda < largo(resta(desde, o.centro))
        };
        if otros.iter().any(cerca) || tablero.choca_bola(sitio, CASCO) {
            return lejos;
        }
        lejos = siguiente;
    }
    tope
}

/// Hacia dónde ir para acercarse a un sitio sin darse con nada por el camino, según lo que se tenga por arriba.
pub fn despejar(tablero: &Tablero, otros: &Obstaculos, base: &Base, desde: V3, destino: V3) -> V3 {
    let alcanza =
        |o: &&Estorbo| o.margen > 0.0 && largo(resta(desde, o.centro)) < o.margen + ALCANCE;
    let otros: Vec<_> = otros.iter().filter(alcanza).collect();
    let falta = resta(destino, desde);
    let tope = largo(falta).min(ALCANCE);
    let [rumbo, alza] = angulos(base.traer(falta));
    let (mut mejor, mut mas) = (unitario(falta), -1.0);
    for [gira, sube] in DESVIOS {
        let hacia = base.hacia(direccion(rumbo + gira, (alza + sube).clamp(-1.3, 1.3)));
        let queda = libre(tablero, &otros, desde, hacia, tope);
        if queda >= tope {
            return hacia;
        }
        if queda > mas {
            (mejor, mas) = (hacia, queda);
        }
    }
    mejor
}

/// Un sitio al azar cerca de un objetivo de fuera, en el que cabe.
pub fn alrededor(tablero: &Tablero, punto: V3, azar: &mut Azar) -> V3 {
    let sitios = (0..12).map(|_| {
        let lejos = RONDA[0] + (RONDA[1] - RONDA[0]) * azar.parte();
        suma(punto, por(unitario(azar.flecha()), lejos))
    });
    let cabe = |p: &V3| !tablero.choca_bola(*p, 2.0 * CASCO);
    sitios.into_iter().find(cabe).unwrap_or(punto)
}

impl Caza {
    pub fn new(rumbo: f32, velocidad: f32) -> Self {
        let mut nave = Nave::new(velocidad);
        nave.rumbo = recortar(rumbo);
        nave.cada = PENSAR;
        Self {
            hacia: direccion(nave.rumbo, 0.0),
            nave,
            meta: [0.0; 3],
            queda: 0.0,
            huida: 0.0,
            pensar: 0.0,
        }
    }

    pub fn giro(&self) -> Giro {
        self.nave.giro()
    }

    /// Hacia dónde mira.
    pub fn frente(&self) -> V3 {
        self.nave.frente()
    }

    /// Hacia dónde tiene lo alto.
    pub fn base(&mut self) -> &mut Base {
        &mut self.nave.base
    }

    /// Si tiene un punto delante del morro. Cuando se aleja no ataca.
    pub fn apunta(&self, desde: V3, blanco: V3) -> bool {
        self.huida == 0.0 && escalar(self.frente(), unitario(resta(blanco, desde))) > PUNTERIA.cos()
    }

    /// Vuela un instante desde un sitio, hacia su presa si la tiene; si no, da vueltas por lo que guarda.
    /// Devuelve dónde queda.
    #[allow(clippy::too_many_arguments)]
    pub fn volar(
        &mut self,
        segundos: f32,
        desde: V3,
        presa: Option<V3>,
        guardia: Option<([f32; 2], f32)>,
        fuera: Option<V3>,
        velocidad: f32,
        tablero: &Tablero,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> V3 {
        let [x, y, z] = desde;
        if tablero.choca_bola(desde, CASCO) && !tablero.a_bordo(desde) {
            // El casco lo echa hacia fuera, y desde el límite vuelve hacia la nave.
            let vuelve = |hacia: V3| suma(desde, por(hacia, 4.0 * segundos));
            let medio = [tablero.columnas as f32 / 2.0, y, tablero.filas as f32 / 2.0];
            return match tablero.sale(desde, CASCO) {
                Some((hacia, _)) => vuelve(hacia),
                None => vuelve(unitario(resta(medio, desde))),
            };
        }
        if tablero.choca_bola(desde, CASCO) {
            // Acaba de aparecer, y no cabe a esa altura.
            let cabe = |y: &f32| !tablero.choca_bola([x, *y, z], CASCO);
            return [x, SALIDAS.into_iter().find(cabe).unwrap_or(y), z];
        }
        self.huida = (self.huida - segundos).max(0.0);
        self.queda -= segundos;
        self.pensar -= segundos;
        // Antes, si tiene que guardar más distancia con ella.
        let suyo = |p: V3| otros.iter().find(|o| largo(resta(o.centro, p)) < 1e-3);
        let cerca = presa.is_some_and(|p| {
            let aparta = suyo(p).map_or(0.0, |o| o.margen + 1.0).max(APARTARSE);
            largo(resta(p, desde)) < aparta
        });
        if cerca && self.huida == 0.0 {
            // Pasa de largo por un lado y vuelve a empezar.
            let lado = if azar.menor(2) == 0 { 0.9 } else { -0.9 };
            let hacia = direccion(self.nave.rumbo + lado, 0.1 + 0.5 * azar.parte());
            let hacia = self.nave.base.hacia(hacia);
            self.meta = suma(desde, por(hacia, 20.0));
            (self.huida, self.queda, self.pensar) = (ALEJARSE, ALEJARSE, 0.0);
        }
        let destino = match presa {
            Some(presa) if self.huida == 0.0 => presa,
            _ => {
                if self.queda <= 0.0 || largo(resta(self.meta, desde)) < LLEGA {
                    let [ancho, fondo] = [tablero.columnas, tablero.filas].map(|n| n as f32);
                    let [abajo, arriba] = PATRULLA;
                    let alto = abajo + (arriba - abajo) * azar.parte();
                    let [a, b] = match guardia {
                        Some(zona) => rondar(zona, [ancho, fondo], azar),
                        None => [azar.parte() * ancho, azar.parte() * fondo],
                    };
                    self.meta = match fuera {
                        Some(punto) => alrededor(tablero, punto, azar),
                        None => [a, alto, b],
                    };
                    (self.queda, self.pensar) = (TRAMO, 0.0);
                }
                self.meta
            }
        };
        if self.pensar <= 0.0 {
            self.pensar = PENSAR;
            // Con la nave en medio, primero la rodea.
            let paso = (tablero.fuera.as_ref()).map_or(destino, |f| f.chapa.rodeo(desde, destino));
            self.hacia = despejar(tablero, otros, &self.nave.base, desde, paso);
        }
        for o in otros {
            let hasta = resta(desde, [o.sitio[0], o.pies + 0.3, o.sitio[1]]);
            if largo(hasta) < JUNTO || o.echa(desde).is_some() {
                self.nave.apartar(por(unitario(hasta), SEPARARSE));
            }
        }
        let [rumbo, alza] = angulos(self.nave.base.traer(self.hacia));
        let falta = recortar(rumbo - self.nave.rumbo);
        let ordenes = Ordenes {
            mover: [0.0, if falta.abs() > CERRADA { -1.0 } else { 0.0 }],
            frente: self.nave.rumbo + falta.clamp(-VIRA, VIRA),
            alza: self.nave.alza + (alza - self.nave.alza).clamp(-VIRA, VIRA),
            ..Default::default()
        };
        let (queda, _) = (self.nave).volar(segundos, desde, &ordenes, velocidad, tablero);
        let queda = sin_acercarse(desde, queda, otros);
        match tablero.choca_bola(queda, CASCO) {
            true => desde,
            false => queda,
        }
    }
}

/// Las piezas de un caza, de unos dos de largo y mirando hacia -z. Todos tienen doce placas.
pub fn piezas(modelo: Modelo) -> Vec<Parte> {
    let mut partes = Vec::new();
    match modelo {
        // Estrecho, con las alas hacia delante y dos aletas hacia abajo.
        Modelo::Daga => {
            partes.push(huso(
                &[
                    [0.0, -0.02, -1.0],
                    [0.16, 0.0, 0.1],
                    [0.0, 0.0, 0.7],
                    [-0.16, 0.0, 0.1],
                ],
                [[0.0, 0.2, 0.15], [0.0, -0.13, 0.1]],
                [false, false],
            ));
            pareja(
                &mut partes,
                &[
                    [0.08, 0.0, 0.0],
                    [0.95, 0.12, -0.5],
                    [0.72, 0.09, -0.12],
                    [0.08, 0.0, 0.55],
                ],
                [[0.3, 0.09, 0.12], [0.3, -0.02, 0.12]],
                [true, true],
            );
            pareja(
                &mut partes,
                &[[0.06, 0.05, 0.35], [0.34, -0.3, 0.8], [0.06, 0.03, 0.68]],
                [[0.17, -0.07, 0.6], [0.12, -0.1, 0.6]],
                [true, true],
            );
            juntar(&mut partes[1..]);
        }
        // Dos pinzas curvas que apuntan a su presa.
        Modelo::Tenaza => {
            partes.push(huso(
                &[
                    [0.0, 0.0, -0.42],
                    [0.24, 0.0, -0.05],
                    [0.18, 0.0, 0.45],
                    [-0.18, 0.0, 0.45],
                    [-0.24, 0.0, -0.05],
                ],
                [[0.0, 0.24, 0.08], [0.0, -0.18, 0.1]],
                [false, true],
            ));
            pareja(
                &mut partes,
                &[
                    [0.14, 0.0, 0.1],
                    [0.66, 0.0, -0.05],
                    [0.84, 0.0, 0.25],
                    [0.5, 0.0, 0.5],
                    [0.14, 0.0, 0.42],
                ],
                [[0.48, 0.1, 0.22], [0.48, -0.08, 0.22]],
                [true, true],
            );
            juntar(&mut partes[1..]);
            pareja(
                &mut partes,
                &[
                    [0.6, 0.0, 0.15],
                    [0.84, 0.0, 0.25],
                    [0.86, 0.0, -0.35],
                    [0.42, 0.0, -0.98],
                    [0.64, 0.0, -0.3],
                ],
                [[0.74, 0.09, -0.15], [0.74, -0.08, -0.15]],
                [true, true],
            );
        }
        // Una punta con tres aletas.
        Modelo::Aguijon => {
            let mut punta = huso(
                &[
                    [0.2, 0.0, 0.0],
                    [0.1, 0.17, 0.0],
                    [-0.1, 0.17, 0.0],
                    [-0.2, 0.0, 0.0],
                    [-0.1, -0.17, 0.0],
                    [0.1, -0.17, 0.0],
                ],
                [[0.0, 0.0, -1.0], [0.0, 0.0, 0.5]],
                [false, false],
            );
            punta.1 = punta.1.chunks(2).map(|dos| dos.concat()).collect();
            partes.push(punta);
            for i in 0..3 {
                let giro = Giro::new([0.0, 0.0, 1.0], i as f32 * TAU / 3.0);
                let aleta = [
                    [0.0, 0.12, -0.25],
                    [0.0, 0.82, 0.5],
                    [0.0, 0.7, 0.78],
                    [0.0, 0.12, 0.4],
                ];
                partes.push(huso(
                    &aleta.map(|v| giro.girar(v)),
                    [[0.06, 0.32, 0.25], [-0.06, 0.32, 0.25]].map(|v| giro.girar(v)),
                    [true, true],
                ));
            }
        }
    }
    partes
}

/// Deja cada pieza en una sola placa.
fn juntar(partes: &mut [Parte]) {
    for (_, placas) in partes {
        *placas = vec![placas.concat()];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    const DT: f32 = 1.0 / 60.0;

    fn tablero(mapa: &str) -> Tablero {
        // Sin los puntos estratégicos, que estorbarían.
        Tablero::new(&Config::default().sin_enemigos(), Some(mapa)).unwrap()
    }

    #[test]
    fn los_tres_modelos_tienen_doce_placas_y_miden_lo_mismo() {
        for modelo in MODELOS {
            let partes = piezas(modelo);
            let placas: usize = partes.iter().map(|p| p.1.len()).sum();
            assert_eq!(placas, 12, "{modelo:?}");
            let lejos = (partes.iter().flat_map(|p| &p.0)).map(|v| largo(*v));
            let lejos = lejos.fold(0.0, f32::max);
            assert!((0.95..1.15).contains(&lejos), "{modelo:?} {lejos}");
        }
    }

    #[test]
    fn patrulla_volando_por_todas_partes_sin_atravesar_nada() {
        let t = tablero("b4-6,4-6\n2,1-8\n8,3-10");
        let mut azar = Azar::new();
        let (mut caza, mut sitio) = (Caza::new(0.0, 5.0), [0.5, 0.0, 0.5]);
        let (mut vistos, mut golpes) = (std::collections::HashSet::new(), 0);
        let mut altos = (f32::MAX, 0f32);
        for i in 0..28800 {
            sitio = caza.volar(DT, sitio, None, None, None, 2.4, &t, &[], &mut azar);
            assert!(!t.choca_bola(sitio, CASCO - 1e-3), "{sitio:?}");
            vistos.insert([sitio[0] as i32, sitio[2] as i32]);
            if i > 60 {
                altos = (altos.0.min(sitio[1]), altos.1.max(sitio[1]));
                golpes += (largo(caza.nave.velocidad) < 0.5) as usize;
            }
        }
        assert!(vistos.len() > 40, "{}", vistos.len());
        assert!(altos.0 < 4.0 && altos.1 > 7.0, "{altos:?}");
        assert!(golpes < 2880, "parado {golpes} de 28800");
    }

    #[test]
    fn persigue_apunta_y_se_aparta_antes_de_chocar() {
        let t = tablero("");
        let (mut azar, presa) = (Azar::new(), [5.5, 2.0, 5.5]);
        let (mut caza, mut sitio) = (Caza::new(0.0, 5.0), [5.5, 6.0, 10.0]);
        let (mut pasadas, mut apuntaba, mut cerca) = (0, false, f32::MAX);
        for _ in 0..3600 {
            sitio = caza.volar(DT, sitio, Some(presa), None, None, 4.5, &t, &[], &mut azar);
            let apunta = caza.apunta(sitio, presa);
            pasadas += (apunta && !apuntaba) as usize;
            apuntaba = apunta;
            cerca = cerca.min(largo(resta(sitio, presa)));
        }
        assert!(pasadas >= 5, "{pasadas}");
        assert!(cerca < APARTARSE, "{cerca}");
    }
}
