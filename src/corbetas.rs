//! Las corbetas: dos naves de escolta, una a cada lado de la nave capital. No se mueven de allí hasta que caen bastantes
//! puntos estratégicos de la cubierta; entonces suben por encima de la nave y van a por el jugador, con cuatro cañones
//! en el morro y dos lanzaderas de cohetes.

mod astillero;
pub mod modelos;

use crate::caza::piezas::Pieza;
use crate::config::Config;
use crate::enemigos::{Jugador, se_ven};
use crate::freno::Freno;
use crate::mates::*;
use crate::nave::{TAMANO, direccion};
use crate::tablero::Tablero;
use modelos::{MODELOS, Modelo};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Los cohetes que caben en cada lanzadera.
pub const TUBOS: usize = 6;
/// Lo que está su panza por encima de la cubierta al escoltar, y lo más cerca que pasa de lo que tiene debajo al atacar.
const SOBRE_LA_CUBIERTA: f32 = 3.0;
const SALVA: f32 = 2.0;
/// Cada cuántos segundos mira lo que tiene debajo.
const MIRAR_ABAJO: f32 = 0.1;
/// Los radianes por segundo que giran, lo más que levantan y bajan el morro, y lo que se ladean al virar.
const VIRAR: f32 = 0.9;
const MORRO: [f32; 2] = [-1.0, 0.6];
const LADEO: f32 = 0.3;
/// Lo que se separan del frente del jugador, cada una hacia su lado, y lo cerca que se dejan llegar una a otra.
const ABIERTAS: f32 = 0.6;
/// Lo que puede desviarse el morro de adonde dispara.
const PUNTERIA: f32 = 24.0;
/// Los segundos en los que coge y pierde velocidad.
const INERCIA: f32 = 1.4;

/// Todo lo que se puede cambiar de ellas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ajustes {
    pub hay: bool,
    /// El tanto por ciento de los puntos de la cubierta que hay que destruir para que se activen, y si lo hace también
    /// un ataque.
    pub activar: f32,
    pub despiertan: bool,
    /// La de cada lado; sin ninguna, al azar.
    pub modelos: [Option<Modelo>; 2],
    /// La altura a la que cazan, en tanto por ciento de la mayor a la que se puede volar, y las veces que son mayores
    /// que las naves del jugador.
    pub altura: f32,
    pub tamano: f32,
    pub velocidad: f32,
    /// Los huecos que hay de ellas al borde de la nave capital cuando escoltan y, cuando atacan, a los que se ponen por
    /// delante del jugador y por encima de él, sin pasar de su altura.
    pub separacion: f32,
    pub distancia: f32,
    pub encima: f32,
    pub alcance: f32,
    /// Si solo atacan de frente a frente, como los demás.
    pub cara_a_cara: bool,
    pub vida: usize,
    pub blindaje: f32,
    pub escudo: usize,
    pub explosion: f32,
    pub trozos: usize,
    /// El daño de los cuatro cañones juntos, lo que quitan a un escudo, las veces que disparan por segundo y lo que
    /// corren sus disparos.
    pub dano: usize,
    pub rompe: usize,
    pub cadencia: f32,
    pub rapidez: f32,
    /// Lo que se adelantan a lo que va a hacer el jugador, en tanto por ciento.
    pub correccion: f32,
    /// Los cohetes de cada salva, el daño de cada uno y lo que quita a un escudo, los segundos entre dos y los que tarda
    /// una lanzadera en recargarse, y lo que corren.
    pub cohetes: usize,
    pub dano_cohetes: usize,
    pub rompe_cohetes: usize,
    pub ritmo: f32,
    pub recarga: f32,
    pub rapidez_cohetes: f32,
    /// El del casco, el de las franjas, el de los disparos y el de los motores.
    pub color: u32,
    pub color_adorno: u32,
    pub color_disparos: u32,
    pub color_motores: u32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            hay: true,
            activar: 60.0,
            despiertan: true,
            modelos: [None; 2],
            altura: 90.0,
            tamano: 16.0,
            velocidad: 9.0,
            separacion: 2.0,
            distancia: 32.0,
            encima: 10.0,
            alcance: 90.0,
            cara_a_cara: false,
            vida: 100,
            blindaje: 50.0,
            escudo: 50,
            explosion: 14.0,
            trozos: 50,
            dano: 3,
            rompe: 3,
            cadencia: 0.6,
            rapidez: 24.0,
            correccion: 80.0,
            cohetes: 4,
            dano_cohetes: 1,
            rompe_cohetes: 1,
            ritmo: 0.25,
            recarga: 5.0,
            rapidez_cohetes: 15.0,
            color: 0xF4F6F8,
            color_adorno: 0xF0A030,
            color_disparos: 0xFF8A1E,
            color_motores: 0xFF9A3C,
        }
    }
}

/// Lo que ocupa un modelo, para saber qué lo toca: visto desde arriba, por celdas, de dónde a dónde llega en cada una.
struct Bulto {
    celdas: Vec<Option<[f32; 2]>>,
}

const CELDA: f32 = 0.05;
const ANCHO: usize = 32;
const LARGO: usize = 48;

impl Bulto {
    fn de(piezas: &[Pieza]) -> Self {
        let mut celdas: Vec<Option<[f32; 2]>> = vec![None; ANCHO * LARGO];
        // Lo fino apenas sobresale, y no se cuenta.
        for ([a, b, c], ..) in piezas
            .iter()
            .filter(|p| !p.fina)
            .flat_map(|p| &p.triangulos)
        {
            let (ab, ac) = (resta(*b, *a), resta(*c, *a));
            let n = (largo(ab).max(largo(ac)).max(largo(resta(*c, *b))) / (CELDA * 0.4)).ceil();
            let n = n as usize + 1;
            for i in 0..=n {
                for j in 0..=n - i {
                    let [u, v] = [i, j].map(|k| k as f32 / n as f32);
                    let p = suma(*a, suma(por(ab, u), por(ac, v)));
                    let Some(celda) = Self::celda(p) else {
                        continue;
                    };
                    let [min, max] = celdas[celda].get_or_insert([p[1]; 2]);
                    (*min, *max) = (min.min(p[1]), max.max(p[1]));
                }
            }
        }
        Self { celdas }
    }

    fn celda([x, _, z]: V3) -> Option<usize> {
        let (i, j) = (
            x / CELDA + ANCHO as f32 / 2.0,
            z / CELDA + LARGO as f32 / 2.0,
        );
        let dentro = (0.0..ANCHO as f32).contains(&i) && (0.0..LARGO as f32).contains(&j);
        dentro.then(|| i as usize + ANCHO * j as usize)
    }

    /// Lo que mide de medio a lo ancho.
    fn medio(&self) -> f32 {
        let llenas = (0..ANCHO * LARGO).filter(|n| self.celdas[*n].is_some());
        let lejos = llenas.map(|n| (n % ANCHO) as f32 + 1.0 - ANCHO as f32 / 2.0);
        lejos.fold(0.0, f32::max) * CELDA
    }

    /// El punto más cercano a otro, de los que hay a menos de cierta distancia.
    fn mas_cerca(&self, p: V3, radio: f32) -> Option<V3> {
        let rango = |n: f32, total: usize| {
            let en = |n: f32| (n / CELDA + total as f32 / 2.0).clamp(0.0, total as f32) as usize;
            en(n - radio)..(en(n + radio) + 1).min(total)
        };
        let mut mejor: Option<(f32, V3)> = None;
        for j in rango(p[2], LARGO) {
            for i in rango(p[0], ANCHO) {
                let Some([abajo, arriba]) = self.celdas[i + ANCHO * j] else {
                    continue;
                };
                let en = |i: usize, total: usize, n: f32| {
                    let desde = (i as f32 - total as f32 / 2.0) * CELDA;
                    n.clamp(desde, desde + CELDA)
                };
                let q = [
                    en(i, ANCHO, p[0]),
                    p[1].clamp(abajo, arriba),
                    en(j, LARGO, p[2]),
                ];
                let lejos = largo(resta(q, p));
                if lejos <= radio && mejor.is_none_or(|m| lejos < m.0) {
                    mejor = Some((lejos, q));
                }
            }
        }
        mejor.map(|m| m.1)
    }
}

fn bulto(modelo: Modelo) -> &'static Bulto {
    static BULTOS: [OnceLock<Bulto>; 8] = [const { OnceLock::new() }; 8];
    BULTOS[modelo as usize].get_or_init(|| Bulto::de(modelo.piezas()))
}

/// Una de las dos.
pub struct Corbeta {
    pub modelo: Modelo,
    pub centro: V3,
    /// El suyo: -1 a la izquierda de la nave capital y 1 a la derecha.
    lado: f32,
    escala: f32,
    rumbo: f32,
    alza: f32,
    alabeo: f32,
    velocidad: V3,
    /// Lo que lleva dado la vuelta cuando no ve al jugador.
    ronda: f32,
    pub vida: usize,
    mella: f32,
    pub escudo: usize,
    /// Segundos desde el último impacto.
    pub tocado: f32,
    pub activa: bool,
    pub freno: Freno,
    espera: f32,
    /// De cada lanzadera, los cohetes que le quedan y los segundos que le faltan para recargarse.
    cargas: [(usize, f32); 2],
    turno: usize,
    siguiente: f32,
    /// La menor altura a la que puede estar, y los segundos que faltan para volver a mirarla.
    salva: (f32, f32),
}

/// Lo que dispara en un instante.
#[derive(Default)]
pub struct Tiros {
    pub canones: bool,
    /// La boca de la que sale un cohete.
    pub cohete: Option<V3>,
}

fn hacia(desde: f32, hasta: f32, tope: f32) -> f32 {
    desde + (hasta - desde).clamp(-tope, tope)
}

/// Lo que hay que girar para ir de un rumbo a otro, por el lado más corto.
fn vuelta(desde: f32, hasta: f32) -> f32 {
    (hasta - desde + PI).rem_euclid(TAU) - PI
}

/// Las dos de una nave capital, si se puede volar por fuera de ella.
pub fn escoltas(ajustes: &Ajustes, tablero: &Tablero, azar: &mut Azar) -> Vec<Corbeta> {
    let Some(fuera) = tablero.fuera.as_ref().filter(|_| ajustes.hay) else {
        return Vec::new();
    };
    let mut modelos = MODELOS;
    azar.barajar(&mut modelos);
    let escala = TAMANO * ajustes.tamano;
    // Hacia la mitad de la cubierta: se ven desde ella.
    let z = tablero.filas as f32 * 0.5;
    let y = SOBRE_LA_CUBIERTA + 0.35 * escala;
    let alturas = [y - 0.5 * escala, y + 0.5 * escala];
    let costados = (fuera.chapa).costados([z - 1.2 * escala, z + 1.2 * escala], alturas);
    let [[izquierda, derecha], _, _] = fuera.limites();
    (0..2)
        .map(|i| {
            let lado = [-1.0, 1.0][i];
            let modelo = ajustes.modelos[i].unwrap_or(modelos[i]);
            let x = costados[i] + lado * (ajustes.separacion + bulto(modelo).medio() * escala);
            Corbeta {
                modelo,
                centro: [x.clamp(izquierda + escala, derecha - escala), y, z],
                lado,
                escala,
                rumbo: 0.0,
                alza: 0.0,
                alabeo: 0.0,
                velocidad: [0.0; 3],
                ronda: 0.0,
                vida: ajustes.vida,
                mella: 0.0,
                escudo: ajustes.escudo,
                tocado: f32::INFINITY,
                activa: false,
                freno: Freno::default(),
                espera: 1.0,
                cargas: [(ajustes.cohetes, 0.0); 2],
                turno: 0,
                siguiente: 0.0,
                salva: (0.0, 0.0),
            }
        })
        .collect()
}

/// La mayor altura a la que cazan.
pub fn altura(ajustes: &Ajustes, tablero: &Tablero) -> f32 {
    let techo = (tablero.fuera.as_ref()).map_or(tablero.techo, |f| f.limites()[1][1]);
    techo * ajustes.altura / 100.0
}

impl Corbeta {
    pub fn giro(&self) -> Giro {
        Giro::new([0.0, 0.0, 1.0], self.alabeo)
            .luego(Giro::new([1.0, 0.0, 0.0], self.alza))
            .luego(Giro::new([0.0, 1.0, 0.0], -self.rumbo))
    }

    pub fn escala(&self) -> f32 {
        self.escala
    }

    pub fn frente(&self) -> V3 {
        direccion(self.rumbo, self.alza)
    }

    /// Dónde está un punto de sus piezas.
    pub fn en(&self, punto: V3) -> V3 {
        suma(self.centro, por(self.giro().girar(punto), self.escala))
    }

    /// El punto de su casco más cercano a uno, si está a menos de cierta distancia.
    pub fn mas_cerca(&self, punto: V3, radio: f32) -> Option<V3> {
        let hasta = resta(punto, self.centro);
        if largo(hasta) > radio + 1.6 * self.escala {
            return None;
        }
        let suyo = por(self.giro().al_reves().girar(hasta), 1.0 / self.escala);
        let q = bulto(self.modelo).mas_cerca(suyo, radio / self.escala)?;
        Some(self.en(q))
    }

    pub fn toca(&self, punto: V3, margen: f32) -> bool {
        self.mas_cerca(punto, margen).is_some()
    }

    /// Lo que mide de medio hacia cada lado, más o menos.
    pub fn medios(&self) -> V3 {
        por([0.33, 0.3, 1.0], self.escala)
    }

    /// Las bocas de sus cañones.
    pub fn bocas(&self) -> [V3; 4] {
        self.modelo.canones().map(|p| self.en(p))
    }

    /// Si conserva una de sus placas: se van perdiendo con la vida.
    pub fn conserva(&self, placa: usize, entera: usize) -> bool {
        // La mitad sigue ahí hasta el final, y saltan repartidas.
        let orden = (placa * 7 + 3) % crate::disenos::PLACAS;
        let perdidas = 0.5 * (1.0 - self.vida as f32 / entera.max(1) as f32);
        orden as f32 >= perdidas * crate::disenos::PLACAS as f32
    }

    /// Lo que empujan sus motores, de 0 a 1.
    pub fn empuje(&self, ajustes: &Ajustes) -> f32 {
        (largo(self.velocidad) / ajustes.velocidad.max(0.1)).min(1.0)
    }

    /// El blindaje para una parte del daño. Devuelve si sigue entera.
    pub fn encajar(&mut self, dano: usize, blindaje: f32) -> bool {
        self.tocado = 0.0;
        self.mella += dano as f32 * (1.0 - blindaje / 100.0);
        let quita = (self.mella + 1e-3).floor();
        self.mella = (self.mella - quita).max(0.0);
        self.vida = self.vida.saturating_sub(quita as usize);
        self.vida > 0
    }

    /// Vuela y decide si dispara. `reloj` es para el balanceo de cuando espera.
    pub fn avanzar(
        &mut self,
        segundos: f32,
        reloj: f32,
        config: &Config,
        tablero: &Tablero,
        jugador: Option<Jugador>,
    ) -> Tiros {
        let a = &config.corbetas;
        self.tocado += segundos;
        if !self.activa {
            // Quieta a su lado: solo se mece un poco.
            self.alabeo = 0.025 * (reloj * 0.6 + self.lado).sin();
            return Tiros::default();
        }
        for (carga, falta) in self.cargas.iter_mut().filter(|c| c.1 > 0.0) {
            *falta -= segundos;
            if *falta <= 0.0 {
                *carga = a.cohetes;
            }
        }
        self.espera = (self.espera - segundos).max(0.0);
        self.siguiente = (self.siguiente - segundos).max(0.0);
        self.volar(segundos, a, tablero, jugador);
        jugador.map_or_else(Tiros::default, |j| self.disparar(a, tablero, j))
    }

    fn volar(&mut self, segundos: f32, a: &Ajustes, tablero: &Tablero, jugador: Option<Jugador>) {
        let techo = altura(a, tablero);
        let mut meta = match jugador {
            // Delante de él, cada una hacia su lado: así las ve venir.
            Some(j) => {
                let [x, _, z] = j.frente;
                let rumbo = x.atan2(-z) + ABIERTAS * self.lado;
                self.ronda = rumbo;
                suma(j.centro, por(direccion(rumbo, 0.0), a.distancia))
            }
            // Sin nadie a quien buscar, da vueltas por encima de la nave.
            None => {
                self.ronda += 0.12 * segundos;
                let medio = [tablero.columnas, tablero.filas].map(|n| n as f32 / 2.0);
                let [x, _, z] = direccion(self.ronda, 0.0);
                [
                    medio[0] + x * a.distancia,
                    techo,
                    medio[1] + z * a.distancia,
                ]
            }
        };
        if let Some(f) = &tablero.fuera {
            // Siempre por encima de la nave.
            for i in [0, 2] {
                meta[i] = meta[i].clamp(f.chapa.min[i], f.chapa.max[i]);
            }
        }
        let mut falta = resta(meta, self.centro);
        // Por encima del jugador, pero sin rozar lo que tiene debajo ni lo que se va a encontrar.
        self.salva.1 -= segundos;
        if self.salva.1 <= 0.0 {
            self.salva = (self.salva(tablero, [falta[0], 0.0, falta[2]]), MIRAR_ABAJO);
        }
        let salva = self.salva.0;
        let encima = jugador.map_or(techo, |j| j.centro[1] + a.encima);
        falta[1] = encima.max(salva).min(techo) - self.centro[1];
        if self.centro[1] < salva - 1.0 {
            (falta[0], falta[2]) = (0.0, 0.0);
        }
        // Frena al llegar.
        let lejos = largo(falta);
        let quiere = por(unitario(falta), a.velocidad * (lejos / 5.0).min(1.0));
        let quiere = if lejos < 0.01 { [0.0; 3] } else { quiere };
        let parte = (segundos / INERCIA).min(1.0);
        self.velocidad = suma(self.velocidad, por(resta(quiere, self.velocidad), parte));
        self.centro = suma(self.centro, por(self.velocidad, segundos));

        let mira = match jugador {
            Some(j) => resta(j.centro, self.centro),
            None if lejos > 1.0 => falta,
            None => return,
        };
        let llano = mira[0].hypot(mira[2]);
        let vira = if llano > 0.5 {
            vuelta(self.rumbo, mira[0].atan2(-mira[2]))
        } else {
            0.0
        };
        let tope = VIRAR * segundos;
        self.rumbo += vira.clamp(-tope, tope);
        let alza = mira[1].atan2(llano).clamp(MORRO[0], MORRO[1]);
        self.alza = hacia(self.alza, if jugador.is_some() { alza } else { 0.0 }, tope);
        let ladeo = -(vira * 1.5).clamp(-1.0, 1.0) * LADEO;
        self.alabeo = hacia(self.alabeo, ladeo, 0.5 * segundos);
    }

    /// La menor altura a la que puede estar yendo hacia un lado.
    fn salva(&self, tablero: &Tablero, hacia: V3) -> f32 {
        let radio = 1.1 * self.escala;
        let rumbo = if largo(hacia) > 1.0 {
            unitario(hacia)
        } else {
            [0.0; 3]
        };
        let mut alto = 0.0f32;
        for paso in 0..3 {
            let [x, _, z] = suma(self.centro, por(rumbo, radio * paso as f32));
            // Dentro del tablero, lo más cerca que se puede preguntar.
            let suyo = [(x, tablero.columnas), (z, tablero.filas)].map(|(n, total)| {
                let borde = (radio + 0.01).min(total as f32 / 2.0);
                n.clamp(borde, total as f32 - borde)
            });
            let tope = tablero.tope(suyo, radio);
            if (suyo[0] - x).hypot(suyo[1] - z) < 2.0 * radio && tope.is_finite() {
                alto = alto.max(tope);
            }
            let Some(f) = &tablero.fuera else { continue };
            for (i, j) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                let sitio = [x + i * radio, f.chapa.max[1] + 1.0, z + j * radio];
                alto = alto.max(f.chapa.suelo(sitio));
            }
        }
        // Con el morro hacia abajo es cuando más baja.
        alto + SALVA + 0.95 * self.escala
    }

    fn disparar(&mut self, a: &Ajustes, tablero: &Tablero, j: Jugador) -> Tiros {
        let mut tiros = Tiros::default();
        let mira = resta(j.centro, self.centro);
        let me_mira = !a.cara_a_cara || dentro_del_cono(j.frente, por(mira, -1.0), j.frentes[0]);
        let puede = me_mira
            && largo(mira) < a.alcance
            && dentro_del_cono(self.frente(), mira, PUNTERIA)
            && se_ven(tablero, self.centro, j.centro);
        if !puede {
            return tiros;
        }
        if self.espera == 0.0 {
            self.espera = 1.0 / a.cadencia;
            tiros.canones = true;
        }
        if self.siguiente > 0.0 || a.cohetes == 0 {
            return tiros;
        }
        if self.cargas[self.turno].1 > 0.0 {
            self.turno = 1 - self.turno;
        }
        let (carga, falta) = &mut self.cargas[self.turno];
        if *falta > 0.0 {
            return tiros;
        }
        // Cada uno por su tubo.
        let tubo = (*carga - 1) % TUBOS;
        *carga -= 1;
        self.siguiente = a.ritmo;
        if *carga == 0 {
            *falta = a.recarga;
        }
        let [x, y, z] = self.modelo.lanzaderas()[self.turno];
        let sale = [
            x - 0.04 + 0.04 * (tubo % 3) as f32,
            y - 0.019 + 0.038 * (tubo / 3) as f32,
            z - 0.05,
        ];
        tiros.cohete = Some(self.en(sale));
        tiros
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disenos::PLACAS;

    #[test]
    fn los_ocho_modelos_son_simetricos_y_tienen_veinte_placas() {
        for modelo in MODELOS {
            let piezas = modelo.piezas();
            for placa in 0..PLACAS {
                assert!(piezas.iter().any(|p| p.placa == placa), "{modelo:?}");
            }
            let bulto = bulto(modelo);
            // En el borde de una celda, el redondeo puede dejar fuera un lado.
            let distintas = (0..ANCHO / 2 * LARGO).filter(|n| {
                let (i, j) = (n % (ANCHO / 2), n / (ANCHO / 2));
                let [a, b] = [i, ANCHO - 1 - i].map(|i| bulto.celdas[i + ANCHO * j].is_some());
                a != b
            });
            assert!(distintas.count() < 12, "{modelo:?}");
            // Las bocas quedan justo delante de algo, y nada se sale de la cuenta.
            for boca in modelo.canones().into_iter().chain(modelo.lanzaderas()) {
                assert!(bulto.mas_cerca(boca, 0.12).is_some(), "{modelo:?} {boca:?}");
            }
            let todos = piezas.iter().flat_map(|p| &p.triangulos).flat_map(|t| t.0);
            for p in todos {
                assert!(p[0].abs() < 0.8 && p[1].abs() < 0.6 && p[2].abs() < 1.2);
            }
        }
    }

    #[test]
    fn mira_hacia_donde_va_su_frente() {
        let azar = &mut Azar::new();
        let config = Config::default();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        for mut c in escoltas(&config.corbetas, &tablero, azar) {
            for (rumbo, alza) in [(0.0, 0.0), (1.2, -0.7), (-2.5, 0.4)] {
                (c.rumbo, c.alza) = (rumbo, alza);
                let frente = c.giro().girar([0.0, 0.0, -1.0]);
                assert!(largo(resta(frente, c.frente())) < 1e-3);
                assert!(c.toca(c.centro, 0.0) && !c.toca(suma(c.centro, [0.0, 4.0, 0.0]), 0.5));
            }
        }
    }
}
