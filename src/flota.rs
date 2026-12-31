//! Las demás naves del juego de niveles, a lo lejos alrededor de la que se ataca: enteras las que quedan, y
//! medio destruidas las que ya han caído. Solo son decorado: ni se tocan ni se llega a ellas.

use crate::casco::{self, Casco, Plano};
use crate::config::Config;
use crate::escena::rgb;
use crate::mates::*;
use crate::objetivos;
use crate::tablero::Tablero;
use std::f32::consts::TAU;

/// Lo que mide un hueco. Así, la nave de un nivel mide unos 1800 metros, y la del jugador, unos 6.
pub const METROS: f32 = 5.0;
/// Las que se ven como mucho. Si hay más niveles, los más cercanos al que se juega.
const CABEN: usize = 16;
/// Lo que se ve en el fondo: desde tan cerca y hasta tan lejos.
pub const FONDO: [f32; 2] = [40.0, 4000.0];

const FUEGO: V3 = [1.0, 0.45, 0.12];
const VENTANA: V3 = [1.0, 0.86, 0.55];

/// Una cara plana y convexa. `propia` es si da luz ella misma.
#[derive(Clone)]
pub struct Cara {
    pub puntas: Vec<V3>,
    pub color: V3,
    pub propia: bool,
}

/// Un fuego, un motor o una luz: un resplandor. `tiembla` es si es de un fuego.
pub struct Luz {
    pub sitio: V3,
    pub radio: f32,
    pub color: V3,
    pub tiembla: bool,
}

/// Lo que gira de una turbina: su centro y hacia dónde caen sus lados y su frente, tan largos como su radio.
#[derive(Clone)]
pub struct Rotor {
    pub centro: V3,
    ejes: [V3; 3],
    /// Si es de una nave destruida: ni gira ni da luz.
    pub roto: bool,
}

impl Rotor {
    /// Los de una nave, en su sitio.
    pub fn de(plano: &Plano) -> Vec<Self> {
        let suyos = plano.turbinas().into_iter().map(|(centro, radio)| Self {
            centro,
            ejes: [[radio, 0.0, 0.0], [0.0, radio, 0.0], [0.0, 0.0, radio]],
            roto: false,
        });
        suyos.collect()
    }

    pub fn mover(&mut self, postura: &Postura) {
        self.centro = postura.poner(self.centro);
        self.ejes = self.ejes.map(|e| postura.giro.girar(e));
    }

    /// Los ejes, con el giro que lleva.
    pub fn girado(&self, angulo: f32) -> [V3; 3] {
        let ([x, y, z], (s, c)) = (self.ejes, angulo.sin_cos());
        [suma(por(x, c), por(y, s)), suma(por(y, c), por(x, -s)), z]
    }

    /// Si se le ve algo desde un sitio: solo desde delante.
    pub fn se_ve(&self, ojo: V3) -> bool {
        escalar(self.ejes[2], resta(ojo, self.centro)) < 0.0
    }
}

#[derive(Default)]
pub struct Flota {
    pub caras: Vec<Cara>,
    pub filos: Vec<([V3; 2], V3)>,
    pub luces: Vec<Luz>,
    pub rotores: Vec<Rotor>,
}

/// Un trozo de una nave: gira alrededor de un punto y se aparta.
#[derive(Clone, Copy)]
pub struct Postura {
    giro: Giro,
    pub eje: V3,
    aparta: V3,
}

impl Postura {
    /// Cuando todavía no ha llegado a su sitio, de 0 a 1.
    pub fn parte(&self, parte: f32) -> Self {
        Self {
            giro: self.giro.parte(parte),
            eje: self.eje,
            aparta: por(self.aparta, parte),
        }
    }

    /// Las esquinas de lo que ocupa así una nave vista desde arriba.
    fn planta(&self, planta: &[[f32; 2]]) -> Vec<[f32; 2]> {
        let poner = |[x, z]: &[f32; 2]| {
            let [x, _, z] = self.poner([*x, 0.0, *z]);
            [x, z]
        };
        planta.iter().map(poner).collect()
    }

    pub fn poner(&self, p: V3) -> V3 {
        suma(
            suma(self.eje, self.giro.girar(resta(p, self.eje))),
            self.aparta,
        )
    }
}

/// Un número de 0 a 1 para cada nave y cada cosa. El mismo siempre: una nave rota no cambia de un nivel a otro.
pub fn azar(nave: usize, cosa: usize) -> f32 {
    let n = nave as f32 * 12.9898 + cosa as f32 * 78.233 + 3.1;
    (n.sin() * 43758.547).rem_euclid(1.0)
}

/// Una nave partida: la proa, la popa y los restos que flotan alrededor, cada uno sin mover de su sitio y con
/// la postura en la que acaba.
pub struct Rota {
    pub piezas: [(Flota, Postura); 3],
}

impl Rota {
    /// La de un nivel, rota como se verá desde los siguientes.
    pub fn new(niveles: &[(Config, Tablero)], nivel: usize) -> Self {
        let (config, tablero) = &niveles[nivel];
        maqueta(config, tablero).partir(nivel, Plano::new(config, tablero))
    }
}

/// El camino hasta la siguiente nave por destruir.
pub struct Camino {
    /// Hacia dónde queda.
    pub rumbo: f32,
    /// El centro de su cubierta.
    pub centro: V3,
    /// A cuánto se deja atrás el casco de esta, y a cuánto se llega al de la otra.
    pub sale: f32,
    pub llega: f32,
}

impl Camino {
    /// El que hay desde un sitio del nivel. Después del último no hay más naves.
    pub fn new(niveles: &[(Config, Tablero)], nivel: usize, desde: V3) -> Option<Self> {
        let (nave, parte) = *puestos(nivel, niveles.len()).first()?;
        if nave < nivel {
            return None;
        }
        let postura = colocar(niveles, nivel, nave, parte);
        let suyo = plano(&niveles[nave]);
        let (w, l) = (suyo.ancho, suyo.largo);
        let centro = postura.poner([w / 2.0, 0.0, l / 2.0]);
        let hasta = resta(centro, desde);
        let lejos = hasta[0].hypot(hasta[2]);
        // Se busca a pasitos: basta con saberlo más o menos.
        let en = |i: usize| {
            let p = suma(desde, por(hasta, i as f32 / 1000.0));
            [p[0], p[2]]
        };
        let (esta, otra) = (
            plano(&niveles[nivel]).planta(),
            postura.planta(&suyo.planta()),
        );
        let a = |i: Option<usize>| lejos * i.unwrap_or(0) as f32 / 1000.0;
        Some(Self {
            rumbo: hasta[0].atan2(-hasta[2]),
            centro,
            sale: a((0..1000).rev().find(|i| dentro(&esta, en(*i)))),
            llega: a((0..1000).find(|i| dentro(&otra, en(*i))).or(Some(1000))),
        })
    }
}

/// Cómo es la nave de un nivel.
fn plano((config, tablero): &(Config, Tablero)) -> Plano {
    Plano::new(config, tablero)
}

/// Si un punto cae dentro de una planta.
fn dentro(planta: &[[f32; 2]], [x, z]: [f32; 2]) -> bool {
    (0..planta.len()).all(|i| {
        let ([ax, az], [bx, bz]) = (planta[i], planta[(i + 1) % planta.len()]);
        (bx - ax) * (z - az) - (bz - az) * (x - ax) >= 0.0
    })
}

/// Dónde está otra nave de la serie, vista desde un nivel.
fn colocar(niveles: &[(Config, Tablero)], nivel: usize, nave: usize, parte: f32) -> Postura {
    let (config, tablero) = &niveles[nivel];
    let [ancho, largo] = medidas(tablero);
    let esta = plano(&niveles[nivel]).planta();
    let [w, l] = medidas(&niveles[nave].1);
    let otra = plano(&niveles[nave]).planta();
    // Van todas hacia el mismo lado, más o menos.
    let vira = (azar(nave, 1) - 0.5) * 0.9;
    let giro = Giro::new([0.0, 1.0, 0.0], vira);
    let (s, c) = (tablero.rumbo() + parte * TAU).sin_cos();
    let sube = 30.0 + 110.0 * ((nave * 5 % 8) as f32 / 7.0);
    let en = |lejos: f32| Postura {
        giro,
        eje: [w / 2.0, 0.0, l / 2.0],
        aparta: [
            (ancho - w) / 2.0 + s * lejos,
            sube,
            (largo - l) / 2.0 - c * lejos,
        ],
    };
    // De casco a casco hay lo que dice la configuración.
    let hueco = config.distancia_flota / METROS;
    let queda = |lejos: f32| separacion(&esta, &en(lejos).planta(&otra));
    // Se busca por mitades, entre los centros juntos y muy lejos.
    let tope = hueco + (ancho + w).hypot(largo + l) * 2.0;
    let (mut cerca, mut lejos) = (hueco, tope);
    for _ in 0..24 {
        let medio = (cerca + lejos) / 2.0;
        if queda(medio) < hueco {
            cerca = medio;
        } else {
            lejos = medio;
        }
    }
    en(lejos)
}

/// Lo de una cara o una línea que queda a un lado de un plano.
fn recortar(puntas: &[V3], normal: V3, desde: f32) -> Vec<V3> {
    let mut quedan = Vec::with_capacity(puntas.len() + 1);
    for (i, a) in puntas.iter().enumerate() {
        let b = &puntas[(i + 1) % puntas.len()];
        let [da, db] = [a, b].map(|p| escalar(normal, *p) - desde);
        if da >= 0.0 {
            quedan.push(*a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            quedan.push(suma(*a, por(resta(*b, *a), da / (da - db))));
        }
    }
    quedan
}

/// Lo que separa a dos figuras convexas que no se tocan.
fn separacion(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
    let de = |a: &[[f32; 2]], b: &[[f32; 2]]| {
        let mut menor = f32::INFINITY;
        for [px, pz] in a {
            for i in 0..b.len() {
                let ([ax, az], [bx, bz]) = (b[i], b[(i + 1) % b.len()]);
                let (ux, uz) = (bx - ax, bz - az);
                let parte = ((px - ax) * ux + (pz - az) * uz) / (ux * ux + uz * uz);
                let parte = parte.clamp(0.0, 1.0);
                menor = menor.min((px - ax - ux * parte).hypot(pz - az - uz * parte));
            }
        }
        menor
    };
    de(a, b).min(de(b, a))
}

/// Las naves que se ven desde un nivel: cuál es cada una y su puesto alrededor, de 0 a 1. La siguiente queda
/// a un lado del frente, y la que se acaba de destruir, al otro.
fn puestos(nivel: usize, cuantas: usize) -> Vec<(usize, f32)> {
    let ven = cuantas.saturating_sub(1).min(CABEN);
    (1..=ven)
        .map(|k| {
            // Las que no caben son las que quedan más lejos, por delante y por detrás.
            let paso = if k <= ven.div_ceil(2) {
                k
            } else {
                cuantas - 1 - (ven - k)
            };
            // Con una sola quedaría justo detrás.
            let parte = if ven == 1 {
                1.0 / 6.0
            } else {
                k as f32 / (ven + 1) as f32
            };
            ((nivel + paso) % cuantas, parte)
        })
        .collect()
}

impl Flota {
    /// Las que hay alrededor de un nivel. Las de los anteriores ya están destruidas.
    pub fn new(niveles: &[(Config, Tablero)], nivel: usize) -> Self {
        let mut flota = Self::default();
        if !niveles[nivel].0.flota {
            return flota;
        }
        for (nave, parte) in puestos(nivel, niveles.len()) {
            let (suyo, tablero) = &niveles[nave];
            let postura = colocar(niveles, nivel, nave, parte);
            flota.poner(nave, suyo, tablero, nave < nivel, &postura);
        }
        flota
    }

    fn poner(
        &mut self,
        nave: usize,
        config: &Config,
        tablero: &Tablero,
        rota: bool,
        postura: &Postura,
    ) {
        let mut maqueta = maqueta(config, tablero);
        if rota {
            maqueta = maqueta.romper(nave, Plano::new(config, tablero));
        }
        maqueta.mover(postura);
        self.caras.append(&mut maqueta.caras);
        self.filos.append(&mut maqueta.filos);
        self.luces.append(&mut maqueta.luces);
        self.rotores.append(&mut maqueta.rotores);
    }

    fn mover(&mut self, postura: &Postura) {
        for p in self.caras.iter_mut().flat_map(|c| &mut c.puntas) {
            *p = postura.poner(*p);
        }
        for p in self.filos.iter_mut().flat_map(|(f, _)| f) {
            *p = postura.poner(*p);
        }
        for luz in &mut self.luces {
            luz.sitio = postura.poner(luz.sitio);
        }
        for rotor in &mut self.rotores {
            rotor.mover(postura);
        }
    }

    /// Lo que queda a un lado de un plano.
    fn lado(&self, normal: V3, desde: f32) -> Self {
        let caras = self.caras.iter().filter_map(|c| {
            let puntas = recortar(&c.puntas, normal, desde);
            (puntas.len() >= 3).then_some(Cara { puntas, ..*c })
        });
        let filos = self.filos.iter().filter_map(|(filo, color)| {
            let quedan = recortar(filo, normal, desde);
            let a = *quedan.first()?;
            let lejos = |p: &&V3| largo(resta(**p, a));
            let b = *(quedan.iter()).max_by(|p, q| lejos(p).total_cmp(&lejos(q)))?;
            (largo(resta(b, a)) > 0.1).then_some(([a, b], *color))
        });
        let esta = |r: &&Rotor| escalar(normal, r.centro) >= desde;
        Self {
            caras: caras.collect(),
            filos: filos.collect(),
            luces: Vec::new(),
            rotores: self.rotores.iter().filter(esta).cloned().collect(),
        }
    }

    fn juntar(&mut self, mut otra: Self) {
        self.caras.append(&mut otra.caras);
        self.filos.append(&mut otra.filos);
        self.luces.append(&mut otra.luces);
        self.rotores.append(&mut otra.rotores);
    }

    /// Medio destruida: partida en dos y con los trozos ya separados.
    fn romper(self, nave: usize, plano: Plano) -> Self {
        let mut rota = Self::default();
        for (mut pieza, postura) in self.partir(nave, plano).piezas {
            pieza.mover(&postura);
            rota.juntar(pieza);
        }
        rota
    }

    /// La parte en dos por un sitio irregular, con el puente caído, los motores apagados, fuegos y restos.
    fn partir(mut self, nave: usize, plano: Plano) -> Rota {
        const TIRAS: usize = 7;
        let azar = |cosa: usize| azar(nave, cosa);
        let entre = |cosa: usize, a: f32, b: f32| a + (b - a) * azar(cosa);
        let Plano { ancho, largo, .. } = plano;
        let k = plano.escala();
        // Todo quemado y sin luz.
        for (i, cara) in self.caras.iter_mut().enumerate() {
            cara.color = if cara.propia {
                [0.04; 3]
            } else {
                por(cara.color, 0.35 + 0.3 * azar(1000 + i))
            };
            cara.propia = false;
        }
        for (_, color) in &mut self.filos {
            *color = por(*color, 0.5);
        }
        for rotor in &mut self.rotores {
            rotor.roto = true;
        }

        let corte = entre(2, 0.3, 0.62) * largo;
        let centro = [ancho / 2.0, -10.0 * k, corte];
        let gira = |cosa: usize, cabeceo: f32, vira: f32, alabeo: f32| {
            let signo = |c: usize| if azar(c) < 0.5 { -1.0 } else { 1.0 };
            Giro::new([1.0, 0.0, 0.0], cabeceo * entre(cosa, 0.6, 1.0))
                .luego(Giro::new([0.0, 1.0, 0.0], vira * signo(cosa + 1)))
                .luego(Giro::new([0.0, 0.0, 1.0], alabeo * signo(cosa + 2)))
        };
        // La proa se hunde y se aleja; la popa solo se inclina.
        let proa = Postura {
            giro: gira(3, -0.24, 0.16, 0.26),
            eje: centro,
            aparta: [0.0, -14.0 * k, -entre(6, 10.0, 26.0) * k],
        };
        let popa = Postura {
            giro: gira(7, 0.09, 0.05, 0.13),
            eje: centro,
            aparta: [0.0; 3],
        };
        let [mut delante, mut detras] = [Self::default(), Self::default()];
        let manga = plano.manga(corte);
        let [x0, x1] = [-manga, manga].map(|x| ancho / 2.0 + x);
        for i in 0..TIRAS {
            let paso = (x1 - x0) / TIRAS as f32;
            let desde = x0 + i as f32 * paso;
            // Las de fuera llegan hasta donde haga falta.
            let mut tira = self.lado([1.0, 0.0, 0.0], if i == 0 { -1e4 } else { desde });
            if i + 1 < TIRAS {
                tira = tira.lado([-1.0, 0.0, 0.0], -(desde + paso));
            }
            let z = corte + entre(20 + i, -16.0, 16.0) * k;
            let falta = entre(30 + i, 3.0, 20.0) * k;
            delante.juntar(tira.lado([0.0, 0.0, -1.0], falta - z));
            detras.juntar(tira.lado([0.0, 0.0, 1.0], z + falta));
            for (j, (trozo, z)) in [(&mut delante, z - falta), (&mut detras, z + falta)]
                .into_iter()
                .enumerate()
            {
                let cosa = 40 + 4 * i + 2 * j;
                let x = plano.arrimar(desde + paso / 2.0, corte);
                trozo.luces.push(Luz {
                    sitio: [x, -entre(cosa, 1.0, 18.0) * k, z],
                    radio: entre(cosa + 1, 9.0, 24.0) * k,
                    color: FUEGO,
                    tiembla: true,
                });
            }
        }
        // Lo de arriba del puente se ha caído a un lado.
        let (alto, atras) = (12.0 * k, largo + 4.0 * k);
        let popa_entera = detras.lado([0.0, 0.0, 1.0], atras);
        // Lo de los lados no es del puente.
        let borde = 32.0 * k;
        let torre = popa_entera
            .lado([1.0, 0.0, 0.0], ancho / 2.0 - borde)
            .lado([-1.0, 0.0, 0.0], -ancho / 2.0 - borde);
        let mut caido = torre.lado([0.0, 1.0, 0.0], alto);
        let luces = std::mem::take(&mut detras.luces);
        let mut resto = detras.lado([0.0, 0.0, -1.0], -atras);
        resto.juntar(torre.lado([0.0, -1.0, 0.0], -alto));
        resto.juntar(popa_entera.lado([-1.0, 0.0, 0.0], borde - ancho / 2.0));
        resto.juntar(popa_entera.lado([1.0, 0.0, 0.0], ancho / 2.0 + borde));
        resto.luces = luces;
        let lado = if azar(9) < 0.5 { -1.0 } else { 1.0 };
        caido.mover(&Postura {
            giro: Giro::new([0.0, 0.0, 1.0], -0.5 * lado)
                .luego(Giro::new([1.0, 0.0, 0.0], entre(10, -0.35, 0.15))),
            eje: [ancho / 2.0, alto, largo + 14.0 * k],
            aparta: [9.0 * lado * k, -k, 0.0],
        });
        resto.juntar(caido);
        // Fuegos por la cubierta y donde estaba el puente.
        for i in 0..5 {
            let donde = [
                entre(80 + i, 0.1, 0.9) * ancho,
                2.0,
                entre(90 + i, 0.05, 1.05) * largo,
            ];
            let trozo = if donde[2] < corte {
                &mut delante
            } else {
                &mut resto
            };
            trozo.luces.push(Luz {
                sitio: donde,
                radio: entre(100 + i, 6.0, 15.0) * k,
                color: FUEGO,
                tiembla: true,
            });
        }
        let mut restos = Self::default();
        // Los restos que flotan alrededor de la rotura.
        for i in 0..45 {
            let n = |cosa: usize| azar(200 + 10 * i + cosa);
            let sitio = [
                ancho / 2.0 + (n(0) - 0.5) * 110.0 * k,
                (n(1) - 0.6) * 70.0 * k,
                corte + (n(2) - 0.6) * 110.0 * k,
            ];
            // Muchos pequeños y pocos grandes.
            let mide = (0.5 + 5.0 * n(3).powi(3)) * k;
            let medios = [mide, mide * (0.25 + 0.5 * n(4)), mide * (0.5 + n(5))];
            let eje = unitario([n(6) - 0.5, n(7) - 0.5, 0.3]);
            let mut trozo = Self::default();
            trozo.caja(
                por(medios, -1.0),
                medios,
                por([0.30, 0.31, 0.34], 0.5 + 0.7 * n(8)),
            );
            trozo.mover(&Postura {
                giro: Giro::new(eje, n(9) * TAU),
                eje: [0.0; 3],
                aparta: sitio,
            });
            restos.juntar(trozo);
        }
        let quietos = Postura {
            giro: Giro::new([0.0, 1.0, 0.0], 0.0),
            eje: centro,
            aparta: [0.0; 3],
        };
        Rota {
            piezas: [(delante, proa), (resto, popa), (restos, quietos)],
        }
    }

    /// Un edificio: una caja sin la base, que no se ve nunca.
    fn edificio(&mut self, min: V3, max: V3, color: V3) {
        let desde = self.caras.len();
        self.caja(min, max, color);
        let base = (desde..self.caras.len())
            .find(|i| self.caras[*i].puntas.iter().all(|p| p[1] == min[1]));
        if let Some(i) = base {
            self.caras.swap_remove(i);
        }
    }

    /// Una caja con las caras hacia fuera.
    fn caja(&mut self, min: V3, max: V3, color: V3) {
        for eje in 0..3 {
            let [u, v] = [(eje + 1) % 3, (eje + 2) % 3];
            for arriba in [false, true] {
                let mut puntas = vec![min; 4];
                for (punta, (a, b)) in (puntas.iter_mut()).zip([
                    (false, false),
                    (true, false),
                    (true, true),
                    (false, true),
                ]) {
                    for (eje, lado) in [(eje, arriba), (u, a), (v, b)] {
                        if lado {
                            punta[eje] = max[eje];
                        }
                    }
                }
                if !arriba {
                    puntas.reverse();
                }
                self.caras.push(Cara {
                    puntas,
                    color,
                    propia: false,
                });
            }
        }
    }
}

fn medidas(tablero: &Tablero) -> [f32; 2] {
    [tablero.columnas, tablero.filas].map(|n| n as f32)
}

/// La nave de un nivel, entera y en su sitio: el casco, el puente con sus luces, y los muros y los edificios
/// que tiene de verdad en la cubierta.
fn maqueta(config: &Config, tablero: &Tablero) -> Flota {
    let mut nave = Flota::default();
    let [ancho, largo] = medidas(tablero);
    let (color, fuego) = (rgb(config.color_casco), config.fuego());
    let plano = Plano::new(config, tablero);
    let mut casco = Casco::de(config, tablero);
    for hangar in &tablero.hangares {
        casco.hangar(hangar, rgb(config.color_hangares), false);
    }
    for (puntas, tono) in casco.caras {
        let (color, propia) = tono.pintar(color, fuego);
        nave.caras.push(Cara {
            puntas,
            color,
            propia,
        });
    }
    (nave.filos).extend(casco.filos.into_iter().map(|filo| (filo, color)));
    nave.caras.push(Cara {
        puntas: vec![
            [0.0; 3],
            [0.0, 0.0, largo],
            [ancho, 0.0, largo],
            [ancho, 0.0, 0.0],
        ],
        color: config.color_de_la_cubierta(),
        propia: false,
    });
    for (min, max, cuadro) in tablero.cajas() {
        // Lo más bajo no se vería.
        if max[1] >= 1.0 {
            nave.edificio(min, max, rgb(config.color_de(cuadro)));
        }
    }
    if config.objetivos {
        for [x, z] in &tablero.puntos {
            let medio = 0.7 * objetivos::RADIO;
            let alto = objetivos::ALTO;
            let color = por(rgb(config.color_objetivos), 0.8);
            nave.edificio(
                [x - medio, 0.0, z - medio],
                [x + medio, alto, z + medio],
                color,
            );
        }
    }
    for [min, max] in casco::ventanas(ancho, largo) {
        nave.caras.push(Cara {
            puntas: vec![
                min,
                [min[0], max[1], min[2]],
                [max[0], max[1], min[2]],
                [max[0], min[1], min[2]],
            ],
            color: VENTANA,
            propia: true,
        });
    }
    nave.rotores.extend(Rotor::de(&plano));
    for (sitio, radio, color) in plano.motores() {
        nave.luces.push(Luz {
            sitio,
            radio: 2.2 * radio,
            color,
            tiembla: false,
        });
    }
    nave
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capitales::CAPITALES;

    fn niveles(cuantos: usize) -> Vec<(Config, Tablero)> {
        let de = |i: usize| Config {
            columnas: 20,
            filas: 80,
            capital: CAPITALES[i % 5],
            ..Config::default()
        };
        let nivel = |i: usize| {
            let mapa = format!("b{}-{},30-34 4-12,50", 2 + i, 6 + i);
            (de(i), Tablero::new(&de(i), Some(&mapa)).unwrap())
        };
        (0..cuantos).map(nivel).collect()
    }

    #[test]
    fn estan_todas_las_demas_y_ninguna_dos_veces() {
        for cuantas in 1..40 {
            for nivel in 0..cuantas {
                let puestos = puestos(nivel, cuantas);
                assert_eq!(puestos.len(), (cuantas - 1).min(CABEN));
                let mut naves: Vec<_> = puestos.iter().map(|p| p.0).collect();
                naves.sort();
                naves.dedup();
                assert_eq!(naves.len(), puestos.len());
                assert!(!naves.contains(&nivel) && naves.iter().all(|n| *n < cuantas));
                // La siguiente y la anterior siempre se ven, a los dos lados del frente.
                if cuantas > 2 {
                    assert_eq!(puestos[0].0, (nivel + 1) % cuantas);
                    assert_eq!(puestos.last().unwrap().0, (nivel + cuantas - 1) % cuantas);
                }
            }
        }
    }

    #[test]
    fn hay_2000_metros_de_casco_a_casco_y_solo_arden_las_destruidas() {
        let niveles = niveles(6);
        for nivel in 0..6 {
            let flota = Flota::new(&niveles, nivel);
            // Los motores de las que quedan, y los fuegos de las que no.
            let fuegos = flota.luces.iter().filter(|l| l.tiembla).count();
            let motores = flota.luces.len() - fuegos;
            let enteras = niveles[nivel + 1..]
                .iter()
                .map(|(c, _)| c.capital.motores().len());
            assert_eq!((fuegos, motores), (nivel * 19, enteras.sum()));
            // La Daga, que sale dos veces, tiene una turbina, y el Tridente, dos.
            let turbinas = |rango: std::ops::Range<usize>| -> usize {
                (niveles[rango]
                    .iter()
                    .map(|(c, _)| c.capital.turbinas().len()))
                .sum()
            };
            assert_eq!(turbinas(0..6), 4);
            let rotas = flota.rotores.iter().filter(|r| r.roto).count();
            assert_eq!(rotas, turbinas(0..nivel));
            assert_eq!(flota.rotores.len() - rotas, turbinas(nivel + 1..6));
            let planta = plano(&niveles[nivel]).planta();
            let lejos = |[x, _, z]: &V3| separacion(&planta, &[[*x, *z], [*x, *z + 0.01]]) * METROS;
            let puntas = || flota.caras.iter().flat_map(|c| &c.puntas);
            assert!(puntas().all(|p| p.iter().all(|n| n.is_finite())));
            let cerca = puntas().map(lejos).fold(f32::INFINITY, f32::min);
            // Los trozos de las rotas se separan algo.
            assert!((1700.0..2150.0).contains(&cerca), "{nivel}: {cerca}");
            // Y todas caben en lo que se ve del fondo.
            assert!(puntas().all(|p| lejos(p) / METROS < FONDO[1] - 1000.0));
        }
        let mut sin = niveles.clone();
        sin[0].0.flota = false;
        assert!(Flota::new(&sin, 0).caras.is_empty());
        assert!(Flota::new(&niveles[..1], 0).caras.is_empty());
    }

    #[test]
    fn una_nave_rota_es_siempre_la_misma_y_esta_partida() {
        let niveles = niveles(2);
        let (config, tablero) = &niveles[0];
        let rota = || maqueta(config, tablero).romper(3, plano(&niveles[0]));
        let (una, otra) = (rota(), rota());
        assert_eq!(una.caras.len(), otra.caras.len());
        assert!((una.caras.iter().zip(&otra.caras)).all(|(a, b)| a.puntas == b.puntas));
        assert!(una.caras.iter().all(|c| !c.propia && c.puntas.len() >= 3));
        assert!(una.caras.len() > maqueta(config, tablero).caras.len());
    }

    #[test]
    fn recortar_deja_solo_un_lado() {
        let cuadro = [[0.0; 3], [2.0, 0.0, 0.0], [2.0, 0.0, 2.0], [0.0, 0.0, 2.0]];
        let medio = recortar(&cuadro, [1.0, 0.0, 0.0], 1.5);
        assert!(medio.len() == 4 && medio.iter().all(|p| p[0] >= 1.5));
        assert_eq!(recortar(&cuadro, [1.0, 0.0, 0.0], -1.0), cuadro);
        assert!(recortar(&cuadro, [1.0, 0.0, 0.0], 3.0).is_empty());
    }
}
