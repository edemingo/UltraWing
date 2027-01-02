//! Cómo se ve el daño de las naves, los mechas, las torres y las corbetas: no pierden ninguna pieza, pero les saltan chispas
//! donde les han dado y echan algo de humo. Cuanto más daño llevan, en más sitios.

use std::sync::OnceLock;

use crate::caza;
use crate::corbetas::{self, Corbeta};
use crate::enemigos::Enemigo;
use crate::gravedad::ARRIBA;
use crate::mates::*;
use crate::mecha::{self, Hechura, pilotables};
use crate::nave;
use crate::torre::{Torre, piezas as de_torre, piezas_de_cohetes};
use crate::{aerodeslizador, mundo::Mundo};

/// Lo que se elige para todos.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Danos {
    pub color_chispas: u32,
    pub color_humo: u32,
    /// Cuántas chispas y cuánto humo, en tanto por ciento de lo más que puede haber.
    pub chispas: f32,
    pub humo: f32,
}

impl Default for Danos {
    fn default() -> Self {
        Self {
            color_chispas: 0xFF7A1A,
            color_humo: 0xA8ADB3,
            chispas: 100.0,
            humo: 100.0,
        }
    }
}

/// La postura de un hueso, como la quiere la tarjeta gráfica.
pub type Postura = [f32; 16];

/// Un punto de la superficie de un modelo: el hueso al que va pegado, dónde lo ve él y hacia dónde mira.
struct Punto {
    hueso: usize,
    sitio: V3,
    normal: V3,
}

/// Los puntos de un modelo en los que puede llevar un daño.
pub struct Superficie {
    puntos: Vec<Punto>,
    /// En cuántos sitios se le nota, como mucho.
    caben: usize,
    /// Lo grande que es cada uno, en veces lo que mide desde su centro.
    talla: f32,
}

/// Los puntos que se guardan de cada modelo: bastan para que uno quede cerca de cualquier impacto.
const PUNTOS: usize = 260;
/// La distancia que procuran guardar dos daños, en veces lo que mide.
const SEPARADOS: f32 = 0.24;

/// Una superficie, con sus triángulos: su hueso y sus esquinas.
fn superficie(triangulos: &[(usize, [V3; 3])], caben: usize, talla: f32) -> Superficie {
    let cara = |[a, b, c]: [V3; 3]| vectorial(resta(b, a), resta(c, a));
    let mut hasta = 0.0;
    let reparto: Vec<f32> = (triangulos.iter())
        .map(|(_, t)| {
            hasta += largo(cara(*t));
            hasta
        })
        .collect();
    let mut azar = Azar::de(7);
    let mut puntos = Vec::new();
    for _ in 0..4 * PUNTOS {
        if puntos.len() == PUNTOS {
            break;
        }
        let toca = azar.parte() * hasta;
        let cual = reparto.partition_point(|r| *r < toca);
        let (hueso, t) = triangulos[cual.min(triangulos.len() - 1)];
        let (mut u, mut v) = (azar.parte(), azar.parte());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let [a, b, c] = t;
        let sitio = suma(a, suma(por(resta(b, a), u), por(resta(c, a), v)));
        let normal = unitario(cara(t));
        // Lo que queda por dentro, con otra pieza delante, no se ve.
        let tapado = (triangulos.iter())
            .any(|(h, otro)| *h == hueso && corta(sitio, normal, *otro).is_some_and(|d| d > 1e-3));
        if largo(normal) > 0.5 && !tapado {
            puntos.push(Punto {
                hueso,
                sitio,
                normal,
            });
        }
    }
    Superficie {
        puntos,
        caben,
        talla,
    }
}

/// A qué distancia corta a un triángulo una línea que sale de un punto.
fn corta(desde: V3, hacia: V3, [a, b, c]: [V3; 3]) -> Option<f32> {
    let (u, v) = (resta(b, a), resta(c, a));
    let h = vectorial(hacia, v);
    let d = escalar(u, h);
    if d.abs() < 1e-9 {
        return None;
    }
    let s = resta(desde, a);
    let x = escalar(s, h) / d;
    let q = vectorial(s, u);
    let y = escalar(hacia, q) / d;
    (x >= 0.0 && y >= 0.0 && x + y <= 1.0).then(|| escalar(v, q) / d)
}

/// Los modelos que pueden llevar daños, todos seguidos: los mechas de los enemigos y los del jugador, los cazas, los
/// aerodeslizadores, las naves del jugador, las corbetas y las dos torres.
#[derive(Clone, Copy, Debug)]
enum Modelo {
    Mecha(usize),
    Pilotable(usize),
    Caza(caza::Modelo),
    Aerodeslizador(aerodeslizador::Modelo),
    Nave(nave::Modelo),
    Corbeta(corbetas::modelos::Modelo),
    Torre(bool),
    Super,
}

const MECHAS: usize = Hechura::PIEZAS.len();
const PILOTABLES: usize = 4;
const CAZAS: usize = caza::MODELOS.len();
const LIGEROS: usize = aerodeslizador::MODELOS.len();
const NAVES: usize = nave::MODELOS.len();
const CORBETAS: usize = corbetas::modelos::MODELOS.len();
const TODOS: usize = MECHAS + PILOTABLES + CAZAS + LIGEROS + NAVES + CORBETAS + 3;

impl Modelo {
    fn orden(self) -> usize {
        let antes = [MECHAS, PILOTABLES, CAZAS, LIGEROS, NAVES, CORBETAS];
        let (cual, familia) = match self {
            Self::Mecha(i) => (i, 0),
            Self::Pilotable(i) => (i, 1),
            Self::Caza(m) => (m as usize, 2),
            Self::Aerodeslizador(m) => (m as usize, 3),
            Self::Nave(m) => (m as usize, 4),
            Self::Corbeta(m) => (m as usize, 5),
            Self::Torre(cohetes) => (cohetes as usize, 6),
            Self::Super => (2, 6),
        };
        antes[..familia].iter().sum::<usize>() + cual
    }

    fn superficie(self) -> &'static Superficie {
        static LAS_DE_TODOS: [OnceLock<Superficie>; TODOS] = [const { OnceLock::new() }; TODOS];
        LAS_DE_TODOS[self.orden()].get_or_init(|| self.medir())
    }

    fn medir(self) -> Superficie {
        let de_mecha = |piezas: &[mecha::piezas::Pieza]| {
            let suyos = piezas.iter().filter(|p| !p.fina);
            let suyos = suyos.flat_map(|p| p.triangulos.iter().map(|t| (p.hueso, t.0)));
            superficie(&suyos.collect::<Vec<_>>(), 9, 1.0)
        };
        let de_nave = |piezas: &[caza::piezas::Pieza], caben, talla| {
            let suyos = piezas.iter().filter(|p| !p.fina);
            let suyos = suyos.flat_map(|p| p.triangulos.iter().map(|t| (0, t.0)));
            superficie(&suyos.collect::<Vec<_>>(), caben, talla)
        };
        match self {
            Self::Mecha(i) => de_mecha(Hechura::PIEZAS[i]()),
            Self::Pilotable(i) => de_mecha(pilotables::piezas(i)),
            Self::Caza(m) => de_nave(m.piezas(), 9, 1.0),
            Self::Aerodeslizador(m) => de_nave(m.piezas(), 9, 1.0),
            Self::Nave(m) => de_nave(m.piezas(), 9, 1.0),
            Self::Corbeta(m) => de_nave(&m.casco(), 16, 0.6),
            Self::Super => de_nave(corbetas::nuestra::piezas(), 24, 0.3),
            Self::Torre(cohetes) => {
                let (piezas, caben, talla) = match cohetes {
                    true => (piezas_de_cohetes::piezas(), 9, 1.0),
                    false => (de_torre::piezas(), 14, 0.6),
                };
                let suyos = (piezas.iter()).filter(|p| !p.fina && p.cohete.is_none());
                let suyos = suyos.flat_map(|p| p.triangulos.iter().map(|t| (p.hueso, t.0)));
                superficie(&suyos.collect::<Vec<_>>(), caben, talla)
            }
        }
    }
}

/// Mide todos los modelos en segundo plano, para que el primer impacto no pare el juego.
pub fn preparar() {
    std::thread::spawn(|| todos().map(Modelo::superficie).count());
}

fn todos() -> impl Iterator<Item = Modelo> {
    (0..MECHAS)
        .map(Modelo::Mecha)
        .chain((0..PILOTABLES).map(Modelo::Pilotable))
        .chain(caza::MODELOS.map(Modelo::Caza))
        .chain(aerodeslizador::MODELOS.map(Modelo::Aerodeslizador))
        .chain(nave::MODELOS.map(Modelo::Nave))
        .chain(corbetas::modelos::MODELOS.map(Modelo::Corbeta))
        .chain([false, true].map(Modelo::Torre))
        .chain([Modelo::Super])
}

/// La postura de algo que está en un sitio, girado y con un tamaño.
pub fn postura(giro: Giro, tamano: f32, centro: V3) -> Postura {
    let ejes = [[1.0, 0.0, 0.0], ARRIBA, [0.0, 0.0, 1.0]];
    de_ejes(ejes.map(|eje| por(giro.girar(eje), tamano)), centro)
}

fn de_ejes(ejes: [V3; 3], centro: V3) -> Postura {
    let mut postura = [0.0; 16];
    for (i, eje) in ejes.into_iter().enumerate() {
        postura[4 * i..4 * i + 3].copy_from_slice(&eje);
    }
    postura[12..15].copy_from_slice(&centro);
    postura[15] = 1.0;
    postura
}

fn hacia(m: &Postura, v: V3) -> V3 {
    std::array::from_fn(|i| m[i] * v[0] + m[4 + i] * v[1] + m[8 + i] * v[2])
}

fn en(m: &Postura, p: V3) -> V3 {
    suma(hacia(m, p), [m[12], m[13], m[14]])
}

/// Los huesos de una torre: la base, la cabina, que gira, y los cañones o la caja, que además suben y bajan.
pub fn huesos_de_la_torre(torre: &Torre, e: &Enemigo) -> [Postura; de_torre::HUESOS] {
    let de_pie = [[1.0, 0.0, 0.0], ARRIBA, [0.0, 0.0, 1.0]];
    // Todos se miden desde el eje.
    let eje = e.cuerpo.cabeza();
    [de_pie, torre.ejes_de_la_cabina(), torre.ejes()].map(|ejes| {
        let ejes = ejes.map(|eje| e.cuerpo.marco.map_or(eje, |m| m.hacia(eje)));
        de_ejes(ejes, eje)
    })
}

/// Lo que hace falta para poner los daños de algo: su modelo y las posturas de sus huesos.
pub struct Cuadro {
    modelo: Modelo,
    huesos: Vec<Postura>,
}

impl Cuadro {
    pub fn de_enemigo(e: &Enemigo) -> Option<Self> {
        if let Some(torre) = &e.cuerpo.torre {
            return Some(Self {
                modelo: Modelo::Torre(torre.lanzadera.is_some()),
                huesos: huesos_de_la_torre(torre, e).to_vec(),
            });
        }
        if let Some(mecha) = &e.cuerpo.mecha {
            let huesos = mecha.huesos().iter();
            let huesos = huesos.map(|h| e.cuerpo.marco.map_or(*h, |m| mecha::en(&m, h)));
            return Some(Self {
                modelo: Modelo::Mecha(mecha.talle.hechura as usize),
                huesos: huesos
                    .map(|h| mecha::matriz(&h, mecha.talle.tamano))
                    .collect(),
            });
        }
        let centro = e.cuerpo.centro();
        let (modelo, suya) = match (&e.caza, &e.aerodeslizador) {
            (Some(c), _) => (
                Modelo::Caza(c.modelo),
                postura(c.giro(), caza::TAMANO, centro),
            ),
            (_, Some(a)) => (
                Modelo::Aerodeslizador(a.modelo),
                postura(a.giro(), aerodeslizador::TAMANO, centro),
            ),
            _ => return None,
        };
        Some(Self {
            modelo,
            huesos: vec![suya],
        })
    }

    pub fn de_corbeta(c: &Corbeta) -> Self {
        Self {
            modelo: Modelo::Corbeta(c.modelo),
            huesos: vec![postura(c.giro(), c.escala(), c.centro)],
        }
    }

    pub fn del_jugador(mundo: &Mundo) -> Self {
        if let Some(s) = &mundo.super_corbeta {
            return Self {
                modelo: Modelo::Super,
                huesos: vec![postura(s.giro(), s.escala(), s.centro)],
            };
        }
        let modelo = mundo.modelo();
        if let (Some(andante), Some(cual)) = (&mundo.andante, modelo.mecha()) {
            let (giro, pies) = (mundo.giro_del_mecha(), mundo.pies());
            let huesos = andante.cuerpo.huesos().iter();
            return Self {
                modelo: Modelo::Pilotable(cual),
                huesos: huesos
                    .map(|h| mecha::matriz(&mecha::girado(h, giro, pies), pilotables::TAMANO))
                    .collect(),
            };
        }
        Self {
            modelo: Modelo::Nave(modelo),
            huesos: vec![postura(mundo.nave.giro(), nave::TAMANO, mundo.centro())],
        }
    }

    fn punto(&self, cual: usize) -> [V3; 2] {
        let p = &self.modelo.superficie().puntos[cual];
        let hueso = &self.huesos[p.hueso];
        [en(hueso, p.sitio), unitario(hacia(hueso, p.normal))]
    }
}

/// Un daño que se ve: dónde, hacia dónde mira la chapa y su número al azar. Solo algunos echan humo.
#[derive(Clone, Copy, Debug)]
pub struct Herida {
    pub sitio: V3,
    pub normal: V3,
    pub semilla: u32,
    pub humea: bool,
}

/// Los daños que lleva puestos algo.
#[derive(Clone, Default, Debug)]
pub struct Heridas {
    /// Qué puntos de su superficie, por orden.
    puestas: Vec<usize>,
    /// Dónde le han dado por última vez.
    impacto: Option<V3>,
    /// Lo que mide desde su centro. Se mide con el primero.
    mide: f32,
    /// Las que le caben, también desde entonces.
    caben: usize,
    antes: Option<V3>,
    /// Lo que corre: el humo se queda atrás.
    pub velocidad: V3,
}

impl Heridas {
    /// Le han dado en un punto.
    pub fn en(&mut self, punto: V3) {
        self.impacto = Some(punto);
    }

    pub fn hay(&self) -> bool {
        !self.puestas.is_empty()
    }

    /// Pone las que faltan para el daño que lleva, de 0 a 1, cerca del último impacto, o quita las que sobran. `mas` son las
    /// que lleva además. `cuadro` solo hace falta si cambia algo.
    pub fn poner(&mut self, dano: f32, mas: usize, cuadro: impl FnOnce() -> Option<Cuadro>) {
        if dano <= 0.0 && mas == 0 {
            self.puestas.clear();
            return;
        }
        let tocan = |caben: usize| ((dano * caben as f32).ceil() as usize).min(caben) + mas;
        if self.caben > 0 && self.puestas.len() == tocan(self.caben) {
            return;
        }
        let Some(cuadro) = cuadro() else { return };
        let superficie = cuadro.modelo.superficie();
        self.caben = superficie.caben;
        let tocan = tocan(self.caben);
        self.puestas.truncate(tocan);
        if self.puestas.len() >= tocan {
            return;
        }
        let sitios: Vec<V3> = (0..superficie.puntos.len())
            .map(|i| cuadro.punto(i)[0])
            .collect();
        if self.mide == 0.0 {
            let [abajo, arriba] = limites(&sitios);
            self.mide = 0.5 * largo(resta(arriba, abajo));
        }
        while self.puestas.len() < tocan {
            let impacto = self.impacto.unwrap_or(sitios[0]);
            let libre = |hueco: f32| {
                (0..sitios.len())
                    .filter(|i| {
                        let cerca = |p: &usize| largo(resta(sitios[*p], sitios[*i])) <= hueco;
                        !self.puestas.iter().any(cerca)
                    })
                    .min_by(|a, b| {
                        let lejos = |i: usize| largo(resta(sitios[i], impacto));
                        lejos(*a).total_cmp(&lejos(*b))
                    })
            };
            let hueco = SEPARADOS * self.mide;
            match libre(hueco).or_else(|| libre(0.3 * hueco)) {
                Some(i) => self.puestas.push(i),
                None => return,
            }
        }
    }

    /// Lo que corre, según dónde estaba.
    pub fn mover(&mut self, centro: V3, segundos: f32) {
        if segundos <= 0.0 {
            return;
        }
        if let Some(antes) = self.antes.replace(centro) {
            let va = por(resta(centro, antes), 1.0 / segundos);
            // De golpe solo cambia al aparecer en otro sitio.
            let parte = (segundos * 8.0).min(1.0);
            if largo(va) < 60.0 {
                self.velocidad = suma(self.velocidad, por(resta(va, self.velocidad), parte));
            }
        }
    }

    /// Cómo de grandes se ven, y las que lleva, donde están ahora.
    pub fn puestas(&self, cuadro: &Cuadro) -> (f32, Vec<Herida>) {
        let superficie = cuadro.modelo.superficie();
        let total = superficie.puntos.len();
        let altos = (0..total).step_by(8).map(|i| cuadro.punto(i)[0][1]);
        let [abajo, arriba] = altos.fold([f32::MAX, f32::MIN], |[a, b], y| [a.min(y), b.max(y)]);
        // Solo humean unas pocas de las de arriba: así sube sin tapar lo demás.
        let desde = 0.5 * (abajo + arriba) + 0.06 * (arriba - abajo);
        let parte = self.puestas.len() as f32 / superficie.caben as f32;
        let muchas = if superficie.caben > 9 { 5.0 } else { 2.4 };
        let mut humean = (muchas * parte).round().max(1.0) as usize;
        let heridas = self.puestas.iter().map(|i| {
            let [sitio, normal] = cuadro.punto(*i);
            let humea = humean > 0 && sitio[1] > desde;
            humean -= humea as usize;
            Herida {
                sitio,
                normal,
                semilla: 1 + *i as u32,
                humea,
            }
        });
        let heridas = heridas.collect();
        (self.mide * superficie.talla, heridas)
    }
}

fn limites(sitios: &[V3]) -> [V3; 2] {
    let junta = |f: fn(f32, f32) -> f32, desde: f32| {
        [0, 1, 2].map(|i| sitios.iter().map(|s| s[i]).fold(desde, f))
    };
    [junta(f32::min, f32::MAX), junta(f32::max, f32::MIN)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quieto(modelo: Modelo) -> Cuadro {
        Cuadro {
            modelo,
            huesos: vec![postura(Giro::NINGUNO, 1.0, [0.0; 3]); 20],
        }
    }

    #[test]
    fn todos_los_modelos_tienen_donde_llevar_danos() {
        assert_eq!(todos().count(), TODOS);
        for (i, modelo) in todos().enumerate() {
            assert_eq!(modelo.orden(), i);
            let s = modelo.superficie();
            assert!(s.puntos.len() > PUNTOS / 2, "{modelo:?} {}", s.puntos.len());
            assert!(
                s.puntos
                    .iter()
                    .all(|p| (largo(p.normal) - 1.0).abs() < 1e-3)
            );
        }
    }

    #[test]
    fn se_ponen_donde_dan_y_van_a_mas_con_el_dano() {
        for modelo in todos() {
            let mut h = Heridas::default();
            h.poner(0.0, 0, || Some(quieto(modelo)));
            assert!(!h.hay());
            let blanco = quieto(modelo).punto(20)[0];
            h.en(blanco);
            h.poner(0.01, 0, || Some(quieto(modelo)));
            let (mide, una) = h.puestas(&quieto(modelo));
            assert!(una.len() == 1 && mide > 0.0);
            assert!(largo(resta(una[0].sitio, blanco)) < 1e-4, "{modelo:?}");
            let mut hay = 1;
            for dano in [0.3, 0.6, 1.0] {
                h.poner(dano, 0, || Some(quieto(modelo)));
                let (_, ahora) = h.puestas(&quieto(modelo));
                assert!(ahora.len() > hay, "{modelo:?} {dano}");
                // Las de antes siguen donde estaban.
                assert_eq!(ahora[0].sitio, una[0].sitio);
                assert!(ahora.iter().filter(|h| h.humea).count() <= 5);
                hay = ahora.len();
            }
            assert_eq!(hay, modelo.superficie().caben);
            // Al curarse se van.
            h.poner(0.01, 0, || Some(quieto(modelo)));
            assert_eq!(h.puestas.len(), 1);
            h.poner(0.0, 0, || None);
            assert!(!h.hay());
        }
    }

    #[test]
    fn saben_lo_que_corre_quien_las_lleva() {
        let mut h = Heridas::default();
        for i in 0..120 {
            h.mover([0.0, 1.0, i as f32 * 0.1], 1.0 / 60.0);
        }
        assert!((h.velocidad[2] - 6.0).abs() < 0.1, "{:?}", h.velocidad);
    }
}
