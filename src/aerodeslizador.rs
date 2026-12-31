//! Los aerodeslizadores: vuelan hasta lo más alto, se paran en el aire y giran
//! sobre sí mismos para apuntar.

use crate::caza::{alrededor, despejar, piezas};
use crate::cuerpo::{Obstaculos, sin_acercarse};
use crate::enemigos::se_ven;
use crate::gravedad::Base;
use crate::mates::*;
use crate::nave::direccion;
use crate::solido::Forma;
use crate::tablero::{CUERPO, Tablero};
use std::f32::consts::{PI, TAU};

pub mod cobra;
mod lamina;
pub mod libelula;

/// Lo grande que se ve y el radio en el que le dan los disparos.
pub const TAMANO: f32 = 0.75;
pub const BLANCO: f32 = 0.5;
/// Las que puede perder: delante, la cola y los dos lados.
#[cfg(test)]
const PLACAS: usize = 4;
/// Lo que ocupa al volar: lo mismo que quien va por el suelo, porque van por los mismos caminos.
const CASCO: f32 = CUERPO;
/// La altura a la que aparece, se esconde y pasa por los túneles: a ella llega a todas partes por las
/// que se puede ir por el suelo.
pub const BAJO: f32 = 1.0;
/// Desde qué altura patrulla y desde cuál sigue a la nave, hasta el techo del tablero, y cada cuánto
/// cambia la primera.
const PATRULLA: f32 = 1.8;
const SIGUE: f32 = 1.2;
const CAMBIA: f32 = 6.0;
/// Lo que sube y baja al flotar en el sitio.
const VAIVEN: f32 = 0.08;
/// Lo que sube o baja por segundo, y lo rápido que coge la velocidad.
const SUBE: f32 = 2.5;
const ACELERA: f32 = 6.0;
/// Radianes por segundo que gira, y lo que se puede desviar para disparar.
const GIRO: f32 = 3.0;
const PUNTERIA: f32 = 0.2;
/// Segundos que se agacha al encontrar un techo delante.
const AGACHARSE: f32 = 0.7;
/// Lo más que se avanza de una vez sin mirar si hay algo.
const PASO: f32 = 0.08;
/// Lo cerca de otro cuerpo a lo que se separa, y a qué velocidad.
const JUNTO: f32 = 1.0;
const SEPARARSE: f32 = 3.0;

/// Los que van por fuera de la cubierta: lo cerca que se quedan de la nave, los segundos que dedican a llegar a un
/// sitio y a cuánto dan por alcanzado, cada cuánto piensan el camino y los sitios que prueban para esconderse.
const A_TIRO: f32 = 6.0;
const TRAMO: f32 = 9.0;
const LLEGA: f32 = 1.5;
const PENSAR: f32 = 0.25;
const ESCONDITES: usize = 16;

/// Los modelos que se pueden elegir. Solo cambia cómo se ven y de dónde sale el disparo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modelo {
    Cobra,
    Libelula,
}

pub const MODELOS: [Modelo; 2] = [Modelo::Cobra, Modelo::Libelula];

impl Modelo {
    /// Como se escribe en la configuración.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Cobra => "Cobra",
            Self::Libelula => "Libelula",
        }
    }

    /// Todas sus piezas.
    pub fn piezas(self) -> &'static [piezas::Pieza] {
        match self {
            Self::Cobra => cobra::piezas(),
            Self::Libelula => libelula::piezas(),
        }
    }

    /// Sus colores, con el de su casco.
    pub fn tonos(self, color: V3, brillo: f32) -> [f32; 4 * piezas::TONOS] {
        match self {
            Self::Cobra => cobra::tonos(color, brillo),
            Self::Libelula => libelula::tonos(color, brillo),
        }
    }

    /// De dónde salen sus llamas.
    pub fn toberas(self) -> [V3; 2] {
        match self {
            Self::Cobra => cobra::toberas(),
            Self::Libelula => libelula::toberas(),
        }
    }

    /// La boca del cañón de la derecha.
    fn boca(self) -> V3 {
        match self {
            Self::Cobra => cobra::boca(),
            Self::Libelula => libelula::boca(),
        }
    }
}

/// Lo que cuenta para los impactos: dónde está cada placa y hacia dónde mira.
pub fn forma(modelo: Modelo) -> Forma {
    match modelo {
        Modelo::Cobra => cobra::forma(),
        Modelo::Libelula => libelula::forma(),
    }
}

pub struct Aerodeslizador {
    pub modelo: Modelo,
    /// Si le toca disparar al cañón de la izquierda.
    izquierda: bool,
    /// Hacia dónde tiene lo alto.
    pub base: Base,
    /// Hacia dónde mira, lo que baja el morro y lo que se ladea.
    rumbo: f32,
    alza: f32,
    alabeo: f32,
    velocidad: [f32; 2],
    /// La altura a la que patrulla, y los segundos que le quedan a ella.
    alto: f32,
    cambia: f32,
    agachado: f32,
    /// Por dónde va su vaivén.
    fase: f32,
    /// Si va por fuera: adónde, los segundos que le quedan para llegar, hacia dónde tira para no chocar y los que
    /// faltan para volver a pensarlo; y lo que sube o baja.
    meta: V3,
    queda: f32,
    hacia: V3,
    pensar: f32,
    sube: f32,
}

/// Lo que quiere hacer en un instante uno que va por fuera de la cubierta.
pub struct PorFuera {
    /// Alrededor de qué ronda.
    pub punto: V3,
    /// A quién ataca, y de dónde le han disparado si huye.
    pub mira: Option<V3>,
    pub esconderse: Option<V3>,
    pub rapidez: f32,
}

/// Lo que quiere hacer en un instante.
pub struct Plan {
    pub destino: Option<[f32; 2]>,
    /// Si después sigue hacia otro sitio, y no tiene que frenar.
    pub de_paso: bool,
    pub rapidez: f32,
    /// A quién mira, si no es hacia donde va.
    pub mira: Option<V3>,
    pub esconderse: bool,
}

fn recortar(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

impl Aerodeslizador {
    pub fn new(modelo: Modelo, fase: f32) -> Self {
        Self {
            modelo,
            izquierda: false,
            base: Base::RECTA,
            rumbo: recortar(fase),
            alza: 0.0,
            alabeo: 0.0,
            velocidad: [0.0; 2],
            alto: BAJO,
            cambia: 0.0,
            agachado: 0.0,
            fase: fase.rem_euclid(TAU),
            meta: [0.0; 3],
            queda: 0.0,
            hacia: [0.0; 3],
            pensar: 0.0,
            sube: 0.0,
        }
    }

    /// Hacia dónde mira, sin contar lo que sube o baja.
    pub fn frente(&self) -> V3 {
        self.base.hacia(direccion(self.rumbo, 0.0))
    }

    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
            .luego(self.base.giro())
    }

    /// Lleva un punto del modelo a donde está, desde su centro.
    pub fn llevar(&self, punto: V3) -> V3 {
        self.giro().girar(por(punto, TAMANO))
    }

    /// La boca del cañón al que le toca, desde su centro.
    pub fn boca(&self) -> V3 {
        let [x, y, z] = self.modelo.boca();
        self.llevar([if self.izquierda { -x } else { x }, y, z])
    }

    /// Dispara con uno y luego con el otro.
    pub fn cambiar_de_canon(&mut self) {
        self.izquierda = !self.izquierda;
    }

    /// Si está bajando para pasar por debajo de un techo.
    pub fn se_agacha(&self) -> bool {
        self.agachado > 0.0
    }

    /// Si tiene un punto delante, a cualquier altura.
    pub fn apunta(&self, desde: V3, blanco: V3) -> bool {
        let [x, _, z] = self.base.traer(resta(blanco, desde));
        recortar(x.atan2(-z) - self.rumbo).abs() < PUNTERIA
    }

    /// Vuela un instante desde un sitio. Devuelve dónde queda.
    pub fn volar(
        &mut self,
        segundos: f32,
        desde: V3,
        plan: &Plan,
        tablero: &Tablero,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> V3 {
        let [x, y, z] = desde;
        let acerca = |rapidez: f32| 1.0 - (-rapidez * segundos).exp();
        self.fase = (self.fase + 2.0 * segundos) % TAU;
        self.agachado = (self.agachado - segundos).max(0.0);
        self.cambia -= segundos;
        let tope = tablero.techo - CASCO - VAIVEN;
        if self.cambia <= 0.0 {
            self.cambia = CAMBIA;
            self.alto = PATRULLA + (tope - PATRULLA) * azar.parte();
        }
        let alto = if self.agachado > 0.0 || plan.esconderse {
            BAJO
        } else if let Some(mira) = plan.mira {
            mira[1].clamp(SIGUE, tope)
        } else {
            self.alto
        };

        let mut quiere = [0.0; 2];
        if let Some(destino) = plan.destino {
            let falta = [destino[0] - x, destino[1] - z];
            let lejos = falta[0].hypot(falta[1]).max(1e-4);
            let tope = if plan.de_paso {
                f32::MAX
            } else {
                lejos * ACELERA
            };
            quiere = falta.map(|f| f / lejos * plan.rapidez.min(tope));
        }
        for (va, quiere) in self.velocidad.iter_mut().zip(quiere) {
            *va += (quiere - *va) * acerca(ACELERA);
        }
        let quieto = plan.destino.is_none() && self.velocidad[0].hypot(self.velocidad[1]) < 0.03;
        if quieto {
            self.velocidad = [0.0; 2];
        }
        let sube = (alto + VAIVEN * self.fase.sin() - y) * 3.0;
        let mut lleva = [
            self.velocidad[0],
            sube.clamp(-SUBE, SUBE),
            self.velocidad[1],
        ];
        for o in otros {
            let hasta = resta(desde, [o.sitio[0], o.pies + 0.3, o.sitio[1]]);
            if largo(hasta) < JUNTO || o.echa(desde).is_some() {
                lleva = suma(lleva, por(unitario(hasta), SEPARARSE));
            }
        }
        let queda = self.avanzar(desde, por(lleva, segundos), &|p| cabe(tablero, p));
        let mut sitio = sin_acercarse(desde, queda, otros);
        if !cabe(tablero, sitio) {
            sitio = desde;
        }

        self.encarar(segundos, sitio, plan.mira);
        sitio
    }

    /// Lo mismo por fuera de la cubierta, donde puede ir en todas direcciones: ronda alrededor de un punto del casco, se
    /// acerca a quien ataca y se pone detrás de algo si le disparan.
    pub fn volar_por_fuera(
        &mut self,
        segundos: f32,
        desde: V3,
        plan: &PorFuera,
        tablero: &Tablero,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> V3 {
        self.fase = (self.fase + 2.0 * segundos) % TAU;
        (self.queda, self.pensar) = (self.queda - segundos, self.pensar - segundos);
        (self.base).volando(tablero, desde, segundos, PENSAR);
        if let Some((hacia, _)) = tablero.sale(desde, CASCO) {
            // El casco lo echa hacia fuera.
            return suma(desde, por(hacia, SUBE * segundos));
        }
        let llega = largo(resta(self.meta, desde)) < LLEGA;
        let mut quieto = false;
        let destino = if let Some(mira) = plan.mira {
            self.queda = 0.0;
            quieto = largo(resta(mira, desde)) < A_TIRO;
            mira
        } else {
            if let Some(peligro) = plan.esconderse {
                quieto = llega && !se_ven(tablero, desde, peligro);
                if !quieto && (self.queda <= 0.0 || llega) {
                    self.queda = TRAMO / 2.0;
                    self.pensar = 0.0;
                    // Si no hay ninguno a cubierto, el que lo deja más lejos.
                    let mut mejor = f32::MIN;
                    for _ in 0..ESCONDITES {
                        let sitio = alrededor(tablero, plan.punto, azar);
                        let tapado = !se_ven(tablero, sitio, peligro);
                        let vale = largo(resta(sitio, peligro)) + if tapado { 1e3 } else { 0.0 };
                        if vale > mejor {
                            (mejor, self.meta) = (vale, sitio);
                        }
                        if tapado {
                            break;
                        }
                    }
                }
            } else if self.queda <= 0.0 || llega {
                (self.queda, self.pensar) = (TRAMO, 0.0);
                self.meta = alrededor(tablero, plan.punto, azar);
            }
            self.meta
        };
        if self.pensar <= 0.0 {
            self.pensar = PENSAR;
            let paso = (tablero.fuera.as_ref()).map_or(destino, |f| f.chapa.rodeo(desde, destino));
            self.hacia = despejar(tablero, otros, &self.base, desde, paso);
        }
        let quiere = if quieto { 0.0 } else { plan.rapidez };
        let acerca = 1.0 - (-ACELERA * segundos).exp();
        let flota = por(self.base.arriba(), 0.3 * VAIVEN * self.fase.cos());
        let [x, y, z] = suma(por(self.hacia, quiere), flota);
        for (va, quiere) in self.velocidad.iter_mut().zip([x, z]) {
            *va += (quiere - *va) * acerca;
        }
        self.sube += (y - self.sube) * acerca;
        let mut lleva = [self.velocidad[0], self.sube, self.velocidad[1]];
        for o in otros {
            let hasta = resta(desde, o.centro);
            if largo(hasta) < JUNTO || o.echa(desde).is_some() {
                lleva = suma(lleva, por(unitario(hasta), SEPARARSE));
            }
        }
        let libre = |p: V3| !tablero.choca_bola(p, CASCO);
        let queda = self.avanzar(desde, por(lleva, segundos), &libre);
        let mut sitio = sin_acercarse(desde, queda, otros);
        if !libre(sitio) {
            sitio = desde;
        }
        self.encarar(segundos, sitio, plan.mira);
        sitio
    }

    /// Mira a su blanco, o hacia donde va; y se inclina hacia donde se mueve.
    fn encarar(&mut self, segundos: f32, sitio: V3, mira: Option<V3>) {
        let acerca = |rapidez: f32| 1.0 - (-rapidez * segundos).exp();
        // Lo que sube o baja, como lo ve él.
        let [vx, vz] = self.velocidad;
        let sube = if self.base.arriba()[1] < 1.0 {
            self.sube
        } else {
            0.0
        };
        let [vx, _, vz] = self.base.traer([vx, sube, vz]);
        let rumbo = if let Some(mira) = mira {
            let hacia = self.base.traer(resta(mira, sitio));
            Some(hacia[0].atan2(-hacia[2]))
        } else {
            (vx.hypot(vz) > 0.3).then(|| vx.atan2(-vz))
        };
        if let Some(rumbo) = rumbo {
            let tope = GIRO * segundos;
            let falta = recortar(rumbo - self.rumbo);
            self.rumbo = recortar(self.rumbo + falta.clamp(-tope, tope));
        }
        let [fx, _, fz] = direccion(self.rumbo, 0.0);
        let (delante, lado) = (vx * fx + vz * fz, vz * fx - vx * fz);
        let morro = (-0.1 * delante).clamp(-0.4, 0.25);
        self.alza += (morro - self.alza) * acerca(ACELERA);
        self.alabeo += ((-0.12 * lado).clamp(-0.5, 0.5) - self.alabeo) * acerca(ACELERA);
    }

    /// Avanza lo que le dejen, cada eje por su lado. Si lo para un techo, se agacha.
    fn avanzar(&mut self, desde: V3, paso: V3, cabe: &dyn Fn(V3) -> bool) -> V3 {
        let veces = (largo(paso) / PASO).ceil().max(1.0);
        let mut sitio = desde;
        for _ in 0..veces as usize {
            for eje in 0..3 {
                let mut nuevo = sitio;
                nuevo[eje] += paso[eje] / veces;
                if cabe(nuevo) {
                    sitio = nuevo;
                } else if eje != 1 && cabe([nuevo[0], BAJO, nuevo[2]]) {
                    self.agachado = AGACHARSE;
                }
            }
        }
        sitio
    }
}

/// Si puede estar en un sitio. Aunque se pueda volar por fuera de la cubierta, los aerodeslizadores no salen de ella.
fn cabe(tablero: &Tablero, sitio: V3) -> bool {
    tablero.en_la_cubierta(sitio, CASCO) && !tablero.choca_bola(sitio, CASCO)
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

    fn vuela(h: &mut Aerodeslizador, sitio: V3, plan: &Plan, t: &Tablero, segundos: f32) -> V3 {
        let mut azar = Azar::new();
        (0..(segundos / DT) as usize).fold(sitio, |sitio, _| {
            let nuevo = h.volar(DT, sitio, plan, t, &[], &mut azar);
            assert!(!t.choca_bola(nuevo, CASCO - 1e-3), "{nuevo:?}");
            nuevo
        })
    }

    #[test]
    fn se_queda_quieto_en_el_aire_y_gira_hasta_apuntar() {
        let t = tablero("");
        let blanco = [9.5, 4.0, 5.5];
        let mut h = Aerodeslizador::new(Modelo::Cobra, 4.0);
        let plan = Plan {
            destino: None,
            de_paso: false,
            rapidez: 2.0,
            mira: Some(blanco),
            esconderse: false,
        };
        assert!(!h.apunta([5.5, BAJO, 5.5], blanco));
        let [x, y, z] = vuela(&mut h, [5.5, BAJO, 5.5], &plan, &t, 3.0);
        assert_eq!([x, z], [5.5, 5.5]);
        assert!((y - 4.0).abs() < 0.2, "{y}");
        assert!(h.apunta([x, y, z], blanco));
    }

    #[test]
    fn sube_hasta_el_techo_del_juego() {
        let t = tablero("");
        let mut h = Aerodeslizador::new(Modelo::Cobra, 0.0);
        let mut plan = Plan {
            destino: None,
            de_paso: false,
            rapidez: 2.0,
            mira: Some([5.5, t.techo, 9.5]),
            esconderse: false,
        };
        let sitio = vuela(&mut h, [5.5, BAJO, 5.5], &plan, &t, 10.0);
        assert!(sitio[1] > t.techo - CASCO - 0.3, "{sitio:?}");
        // Y al patrullar pasa por todas las alturas.
        plan.mira = None;
        let (mut sitio, mut alturas) = (sitio, [f32::MAX, 0.0]);
        for _ in 0..1200 {
            sitio = vuela(&mut h, sitio, &plan, &t, 0.5);
            alturas = [alturas[0].min(sitio[1]), alturas[1].max(sitio[1])];
        }
        assert!(alturas[0] < 4.0 && alturas[1] > 13.0, "{alturas:?}");
    }

    #[test]
    fn se_agacha_para_pasar_por_un_tunel() {
        let t = tablero("b3-9,4-7\nv5-7,2-3");
        let mut h = Aerodeslizador::new(Modelo::Libelula, 0.0);
        let plan = |z: f32| Plan {
            destino: Some([5.5, z]),
            de_paso: false,
            rapidez: 2.3,
            mira: Some([5.5, 5.0, z]),
            esconderse: false,
        };
        let sitio = vuela(&mut h, [5.5, BAJO, 1.5], &plan(1.5), &t, 3.0);
        assert!(sitio[1] > 4.5, "{sitio:?}");
        let sitio = vuela(&mut h, sitio, &plan(9.5), &t, 8.0);
        assert!(sitio[2] > 9.3, "{sitio:?}");
        // También si viene de lo alto, aunque tarde más en bajar.
        let arriba = |z: f32| Plan {
            mira: Some([5.5, 10.0, z]),
            ..plan(z)
        };
        let sitio = vuela(&mut h, [5.5, BAJO, 1.5], &arriba(1.5), &t, 6.0);
        assert!(sitio[1] > 9.5, "{sitio:?}");
        let sitio = vuela(&mut h, sitio, &arriba(9.5), &t, 14.0);
        assert!(sitio[2] > 9.3, "{sitio:?}");
    }

    #[test]
    fn los_modelos_tienen_cuatro_placas_que_miran_hacia_fuera() {
        use crate::solido::Solido;
        for modelo in MODELOS {
            assert_eq!(Solido::new(forma(modelo), 1.0).total(), PLACAS);
        }
    }

    #[test]
    fn dispara_por_turnos_con_sus_dos_canones() {
        for modelo in MODELOS {
            let mut a = Aerodeslizador::new(modelo, 0.0);
            let [x, y, z] = a.boca();
            assert!(x > 0.1 && z < -0.4, "{modelo:?} {x} {z}");
            a.cambiar_de_canon();
            assert!(largo(resta(a.boca(), [-x, y, z])) < 1e-4);
            a.cambiar_de_canon();
            assert!(largo(resta(a.boca(), [x, y, z])) < 1e-4);
        }
    }
}
