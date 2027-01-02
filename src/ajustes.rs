//! Lo que se puede cambiar en la pantalla SETUP, y cómo se escribe en un fichero de configuración.

use crate::armas::{ARMAS, Arma, Auxiliar, Pieza};
use crate::capitales::CAPITALES;
use crate::config::Config;
use crate::enemigos::{TIPOS, Tipo};
use crate::fichas::CLAVES;
use crate::nave::TODOS;
use crate::{aerodeslizador, caza};

/// Un parámetro del fichero, como se enseña.
pub struct Ajuste {
    /// El del fichero.
    pub nombre: &'static str,
    pub titulo: &'static str,
    pub unidad: &'static str,
    pub control: Control,
    pub ayuda: &'static str,
}

pub enum Control {
    Barra(Barra),
    Interruptor,
    Color,
    /// La serie de niveles que se juega.
    Niveles,
    /// Uno de unos cuantos nombres: el del fichero y el que se enseña.
    Lista(&'static [(&'static str, &'static str)]),
    /// Uno de los de la carpeta de los idiomas.
    Idioma,
    /// Los huecos de una nave, que se rellenan con los iconos de las armas.
    Armas,
    Auxiliares,
    /// Los nombres de los modelos.
    Modelo(fn() -> Vec<&'static str>),
}

/// El arma de la que habla un parámetro de una nave del jugador o de un enemigo: "dano-canon-claw", del cañón.
pub fn arma_de(nombre: &str) -> Option<Pieza> {
    if ["freno-helicopteros", "tiempo-freno"].contains(&nombre) {
        return Some(Pieza::Auxiliar(Auxiliar::Ralentizador));
    }
    let de_nave = TODOS.iter().find_map(|m| nombre.strip_suffix(m.clave()));
    let de_caza = || (caza::MODELOS.iter()).find_map(|m| nombre.strip_suffix(m.clave()));
    let de_enemigo =
        || (TIPOS.iter()).find_map(|t| nombre.strip_suffix(t.nombre())?.strip_suffix('-'));
    Some(match de_nave.or_else(de_caza).or_else(de_enemigo)? {
        "dano" | "cadencia" | "disparos" | "recarga-lenta" => Pieza::Principal(Arma::Normal),
        "bombas" | "dano-bombas" | "cadencia-bombas" | "alcance-bombas" => {
            Pieza::Principal(Arma::Bombas)
        }
        "ralentizadores" | "cadencia-ralentizador" | "freno-enemigos" | "tiempo-freno-enemigos" => {
            Pieza::Auxiliar(Auxiliar::Ralentizador)
        }
        que => match que.split_once('-')?.1 {
            "rompescudos" => Pieza::Auxiliar(Auxiliar::Rompescudos),
            clave => Pieza::Principal(ARMAS[1 + CLAVES.iter().position(|c| *c == clave)?]),
        },
    })
}

/// La pestaña de la página de una nave en la que va un parámetro: sus armas, su defensa, o su vuelo y sus colores.
pub fn pestana_de_nave(nombre: &str) -> usize {
    let empieza = |que: &&str| nombre.starts_with(que);
    let defensa = [
        "vida",
        "blindaje-",
        "escudo-",
        "regeneracion-",
        "proteccion-",
        "dano-choque-",
        "chispas-choque-",
        "empuje-",
        "espera-curacion-",
        "ritmo-curacion-",
    ];
    let armas = [
        "armas-",
        "auxiliares-",
        "recarga-lenta-armas-",
        "dano-entero-",
    ];
    if nombre.starts_with("color-") {
        2
    } else if defensa.iter().any(empieza) {
        1
    } else if armas.iter().any(empieza) || arma_de(nombre).is_some() {
        0
    } else {
        2
    }
}

/// La de la página de una corbeta: lo que aguanta con sus colores, sus armas o sus torretas.
pub fn pestana_de_corbeta(nombre: &str) -> usize {
    let empieza = |que: &&str| nombre.starts_with(que);
    let suyos = [
        "vida-",
        "blindaje-",
        "escudo-",
        "tamano-",
        "velocidad-",
        "explosion-",
        "trozos-",
        "color-",
    ];
    let armas = ["escudo-cohetes", "velocidad-cohetes", "velocidad-disparos"];
    if nombre.contains("torretas-") || nombre.starts_with("cupulas-") {
        2
    } else if armas.iter().any(empieza) || !suyos.iter().any(empieza) {
        1
    } else {
        0
    }
}

/// Si en la página de un enemigo va con su escudo y sus armas, y no con lo que hace.
pub fn de_combate(nombre: &str) -> bool {
    let empieza = |que: &&str| nombre.starts_with(que);
    let suyos = [
        "escudo-",
        "dureza-",
        "fuerza-",
        "espera-",
        "arma-rafaga-",
        "rafaga-",
        "ritmo-rafaga-",
        "atacantes",
        // De los cazas, y de los cañones y las cajas de las torres.
        "vida-",
        "blindaje-",
        "regeneracion-",
        // De las torres de cohetes, que no tienen otras armas.
        "cohetes-salva",
        "ritmo-cohetes",
        "velocidad-cohetes",
        "correccion-cohetes",
        "derribo-cohetes",
    ];
    suyos.iter().any(empieza) || arma_de(nombre).is_some()
}

/// Un número. Los límites son los del fichero.
#[derive(Clone, Copy)]
pub struct Barra {
    min: f32,
    max: f32,
    /// Lo que cambia cada vez, tal como se ve.
    paso: f32,
    /// Lo que se ve por cada unidad del fichero.
    escala: f32,
    /// Si se enseña lo que le falta para 100: en el fichero va la lentitud, y se ve la rapidez.
    al_reves: bool,
}

/// Lo que se enseña de un parámetro de una nave capital que se deja como diga el nivel: el más bajo de la barra.
pub fn segun_el_nivel(nombre: &str, valor: f32) -> bool {
    let suyo = CAPITALES.iter().any(|c| nombre.ends_with(c.clave()));
    suyo && valor
        == if nombre.starts_with("vida-") {
            0.0
        } else {
            -1.0
        }
}

impl Barra {
    /// Lo menor y lo mayor que se ve.
    pub fn extremos(&self) -> [f32; 2] {
        let [a, b] = [self.min, self.max].map(|n| self.visto(n));
        [a.min(b), a.max(b)]
    }

    pub fn visto(&self, valor: f32) -> f32 {
        redondo(if self.al_reves {
            100.0 - valor
        } else {
            valor * self.escala
        })
    }

    /// El valor del fichero para lo que se ve, ajustado a los pasos y a los límites.
    pub fn valor(&self, visto: f32) -> f32 {
        let visto = (visto / self.paso).round() * self.paso;
        let valor = if self.al_reves {
            100.0 - visto
        } else {
            visto / self.escala
        };
        redondo(valor).clamp(self.min, self.max)
    }

    /// Lo que se ve al dar un paso hacia un lado.
    pub fn siguiente(&self, visto: f32, pasos: f32) -> f32 {
        self.valor(visto + pasos * self.paso)
    }

    /// Donde cae en la barra, de 0 a 1. Si hay muchos valores, los pequeños ocupan más.
    pub fn parte(&self, visto: f32) -> f32 {
        let [a, b] = self.extremos();
        ((visto - a) / (b - a))
            .clamp(0.0, 1.0)
            .powf(1.0 / self.curva())
    }

    pub fn en(&self, parte: f32) -> f32 {
        let [a, b] = self.extremos();
        self.valor(a + (b - a) * parte.clamp(0.0, 1.0).powf(self.curva()))
    }

    fn curva(&self) -> f32 {
        let [a, b] = self.extremos();
        match (b - a) / self.paso {
            0.0..=150.0 => 1.0,
            150.0..=2000.0 => 2.0,
            _ => 3.0,
        }
    }
}

/// Sin los decimales que sobran.
fn redondo(n: f32) -> f32 {
    ((n as f64 * 1000.0).round() / 1000.0) as f32
}

pub struct Pagina {
    pub nombre: &'static str,
    pub ajustes: &'static [Ajuste],
    /// El modelo que se ve al lado, aunque no se elija en ella.
    pub foto: Option<&'static str>,
}

pub struct Seccion {
    pub nombre: &'static str,
    pub paginas: &'static [Pagina],
}

type Textos = (&'static str, &'static str, &'static str, &'static str);

const fn barra(textos: Textos, [min, max]: [f32; 2], paso: f32) -> Ajuste {
    let barra = Barra {
        min,
        max,
        paso,
        escala: 1.0,
        al_reves: false,
    };
    con(textos, Control::Barra(barra))
}

/// Un tanto por ciento que en el fichero está al revés.
const fn rapidez(textos: Textos, max: f32) -> Ajuste {
    let barra = Barra {
        min: 0.0,
        max,
        paso: 1.0,
        escala: 1.0,
        al_reves: true,
    };
    con(textos, Control::Barra(barra))
}

const fn con((nombre, titulo, unidad, ayuda): Textos, control: Control) -> Ajuste {
    Ajuste {
        nombre,
        titulo,
        unidad,
        control,
        ayuda,
    }
}

const fn color(nombre: &'static str, titulo: &'static str) -> Ajuste {
    let ayuda = "enemigos.pulsa-un-color";
    con((nombre, titulo, "", ayuda), Control::Color)
}

const ALERTA: Ajuste = barra(
    (
        "alerta-enemigos",
        "enemigos.tiempo-de-alerta",
        "enemigos.segundos-todos",
        "enemigos.cuanto-siguen-a-cubierto-despues",
    ),
    [0.0, 120.0],
    1.0,
);
const ATACANTES: Ajuste = barra(
    (
        "atacantes",
        "enemigos.disparan-a-la-vez",
        "enemigos.mechas-y-cazas",
        "enemigos.cuantos-mechas-y-cazas-juntos",
    ),
    [0.0, 300.0],
    1.0,
);

const FRENTE_NAVE: Ajuste = barra(
    (
        "frente-nave",
        "enemigos.tu-frente",
        "enemigos.grados",
        "enemigos.los-enemigos-solo-te-disparan",
    ),
    [20.0, 360.0],
    5.0,
);
const FRENTE_ENEMIGOS: Ajuste = barra(
    (
        "frente-enemigos",
        "enemigos.su-frente",
        "enemigos.grados",
        "enemigos.los-enemigos-solo-te-disparan-si",
    ),
    [20.0, 360.0],
    5.0,
);

const SEPARACION: Ajuste = barra(
    (
        "separacion-enemigos",
        "enemigos.separacion",
        "enemigos.largos-de-nave",
        "enemigos.el-hueco-que-dejan",
    ),
    [0.0, 6.0],
    0.5,
);

const MULTIPLICADOR: &str = "enemigos.multiplica";
const CUANTOS: &str = "enemigos.los";
const DUREZA: &str = "enemigos.lo-que-resiste-cada-placa";
const RAPIDEZ: &str = "enemigos.lo-que-corren-comparado";
const VISION: &str = "enemigos.desde-lo-lejos";
const ESPERA: &str = "enemigos.lo-que-cada-uno-necesita";

const NAVE_CAPITAL: Ajuste = con(
    (
        "nave-capital",
        "capitales.naves-de-los-niveles",
        "",
        "capitales.una-de-cada-cada-nivel",
    ),
    Control::Lista(&[
        ("Variadas", "capitales.una"),
        ("Daga", "capitales.siempre-la-daga"),
        ("Martillo", "capitales.siempre-el-martillo"),
        ("Tridente", "capitales.siempre-el-tridente"),
        ("Manta", "capitales.siempre-la-manta"),
        ("Lanza", "capitales.siempre-la-lanza"),
        ("Aleatoria", "setup.al-azar"),
    ]),
);

/// Los modelos de una corbeta.
const CORBETAS: Control = Control::Lista(&[
    ("Azar", "setup.al-azar"),
    ("Anvil", "Anvil"),
    ("Cyclops", "Cyclops"),
    ("Moray", "Moray"),
    ("Sentinel", "Sentinel"),
    ("Mastiff", "Mastiff"),
    ("Javelin", "Javelin"),
    ("Barracuda", "Barracuda"),
    ("Nautilus", "Nautilus"),
]);

const DEFENSA: &str = "capitales.los-que-defienden-esta-nave";
const VIDA_PUNTOS: &str = "capitales.el-dano-que-aguanta";
const VIDA_LUCES: &str = "capitales.el-dano-que-aguanta-cada";

const ESPERA_DE_TANQUE: &str = "enemigos.los-segundos-que-pasan";
const RAFAGA: &str = "enemigos.el-arma-que-dispara";
const TIROS_DE_RAFAGA: &str = "enemigos.los-disparos-de-cada-rafaga";
const RITMO_DE_RAFAGA: &str = "enemigos.los-segundos-entre-dos-disparos";

/// La página de una nave capital: su nombre, y como acaban los de sus parámetros.
macro_rules! capital {
    ($nombre:literal, $clave:literal) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("capital-", $clave)),
            ajustes: &[
                NAVE_CAPITAL,
                barra(
                    (
                        concat!("helicopteros-", $clave),
                        "setup.aerodeslizadores",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("tanques-", $clave), "setup.mechas", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("ligeros-", $clave),
                        "setup.mechas-ligeros",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("bipedos-", $clave),
                        "setup.tanques-bipedos",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("acorazados-", $clave),
                        "setup.bipedos-pesados",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("cazas-", $clave), "setup.cazas", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("ortoedros-", $clave),
                        "capitales.torres",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 10.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("lanzacohetes-", $clave),
                        "capitales.torres-de-cohetes",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 10.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("vida-puntos-", $clave),
                        "capitales.dureza-de-los-puntos",
                        "",
                        VIDA_PUNTOS,
                    ),
                    [0.0, 500.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("vida-luces-", $clave),
                        "capitales.dureza-del-puente",
                        "capitales.cada-luz",
                        VIDA_LUCES,
                    ),
                    [0.0, 500.0],
                    1.0,
                ),
            ],
        }
    };
}

const NAVE: Ajuste = con(
    (
        "nave",
        "enemigos.nave-ya-elegida",
        "",
        "enemigos.la-que-sale-elegida",
    ),
    Control::Lista(&[
        ("Arrow", "Arrow"),
        ("Claw", "Claw"),
        ("Gunner", "Gunner"),
        ("Harpoon", "Harpoon"),
        ("Falcon", "Falcon"),
        ("Kross", "Kross"),
        ("FlatWing", "FlatWing"),
    ]),
);

const DANO_ARMA: &str = "enemigos.el-dano-de-cada-proyectil";
const MAXIMO: &str = "enemigos.los-disparos-de-una-barra";

/// El escudo y las armas de un enemigo, por como se llama en el fichero. Lo del ralentizador es de todos.
macro_rules! combate {
    ($clave:literal, [$($otros:expr),*], [$($ajuste:expr),* $(,)?]) => {
        combate!($clave, ESCUDO_ENEMIGO, [$($otros),*], [$($ajuste),*], [])
    };
    ($clave:literal, $escudo:expr, [$($otros:expr),*], [$($ajuste:expr),* $(,)?], [$($final:expr),* $(,)?]) => {
        &[
            $($ajuste,)*
            barra(
                (
                    concat!("escudo-", $clave),
                    "hangar.escudo",
                    "enemigos.puntos",
                    $escudo,
                ),
                [0.0, 200.0],
                1.0,
            ),
            $($otros,)*
            con(
                (
                    concat!("arma-", $clave),
                    "armeria.arma-principal",
                    "",
                    "enemigos.la-que-hace-dano",
                ),
                Control::Armas,
            ),
            con(
                (
                    concat!("auxiliares-", $clave),
                    "armeria.auxiliares",
                    "",
                    "armeria.cada-disparo",
                ),
                Control::Auxiliares,
            ),
            barra(
                (
                    concat!("dano-rompescudos-", $clave),
                    "enemigos.dano-al-escudo",
                    "enemigos.puntos-por-impacto",
                    "enemigos.lo-que-quita-cada-impacto",
                ),
                [1.0, 50.0],
                1.0,
            ),
            barra(
                (concat!("dano-", $clave), "hangar.dano", "enemigos.por-disparo", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-rapida-", $clave), "hangar.dano", "enemigos.por-disparo", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-tridente-", $clave), "hangar.dano", "enemigos.por-proyectil", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-canon-", $clave), "hangar.dano", "enemigos.por-disparo", DANO_ENEMIGO),
                [0.0, 50.0],
                1.0,
            ),
            barra(
                (
                    "freno-helicopteros",
                    "enemigos.freno-por-disparo",
                    "enemigos.todos",
                    "enemigos.sus-disparos-te-frenan-varios",
                ),
                [0.0, 100.0],
                1.0,
            ),
            barra(
                (
                    "tiempo-freno",
                    "enemigos.tiempo-de-freno",
                    "enemigos.segundos-todos",
                    "enemigos.lo-que-dura-cada-freno",
                ),
                [0.1, 60.0],
                0.5,
            ),
            $($final,)*
        ]
    };
}

const ESCUDO_ENEMIGO: &str = "enemigos.mientras-esta-en-pie";

/// La página de un caza: su nombre, y como acaban los de sus parámetros.
macro_rules! caza {
    ($nombre:literal, $clave:literal) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("caza-", $clave)),
            ajustes: combate!(
                $clave,
                "enemigos.mientras-aguanta-no-pierde-vida",
                [barra(
                    (
                        concat!("regeneracion-", $clave),
                        "enemigos.regeneracion",
                        "enemigos.puntos-por-segundo",
                        "enemigos.lo-rapido-que-vuelve-solo",
                    ),
                    [0.0, 50.0],
                    0.1,
                )],
                [
                    barra(
                        (
                            "multiplicador-cazas",
                            "enemigos.multiplicador",
                            "enemigos.todos-los-cazas",
                            MULTIPLICADOR,
                        ),
                        [0.0, 300.0],
                        10.0,
                    ),
                    barra(
                        (
                            "cazas",
                            "enemigos.cuantos",
                            "enemigos.todos-los-cazas-all-fighters",
                            CUANTOS
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("proporcion-", $clave),
                            "enemigos.proporcion",
                            "enemigos.de-cada-tipo-de-caza",
                            "enemigos.los-tres-salen-mezclados",
                        ),
                        [0.0, 10.0],
                        1.0,
                    ),
                    rapidez(
                        (
                            concat!("lentitud-", $clave),
                            "hangar.velocidad",
                            "enemigos.de-la-base",
                            RAPIDEZ
                        ),
                        90.0,
                    ),
                    rapidez(
                        (
                            concat!("lentitud-persecucion-", $clave),
                            "enemigos.velocidad-al-perseguir",
                            "enemigos.de-la-base",
                            "enemigos.lo-rapido-que-va",
                        ),
                        90.0,
                    ),
                    barra(
                        (
                            concat!("vision-", $clave),
                            "enemigos.vista",
                            "enemigos.huecos",
                            VISION
                        ),
                        [1.0, 50.0],
                        1.0,
                    ),
                    ALERTA,
                    SEPARACION,
                    color(concat!("color-", $clave), "enemigos.color-del-casco"),
                    color(
                        concat!("color-disparos-", $clave),
                        "enemigos.color-de-los-disparos"
                    ),
                    barra(
                        (
                            concat!("vida-", $clave),
                            "hangar.vida",
                            "enemigos.puntos",
                            "enemigos.el-dano-que-aguanta-antes",
                        ),
                        [1.0, 600.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("blindaje-", $clave),
                            "hangar.blindaje",
                            "enemigos.de-cada-golpe",
                            "enemigos.la-parte-del-dano",
                        ),
                        [0.0, 90.0],
                        5.0,
                    ),
                ],
                [
                    barra(
                        (
                            concat!("espera-", $clave),
                            "enemigos.tiempo-entre-disparos",
                            "enemigos.segundos",
                            "enemigos.lo-que-tarda-entre-dos",
                        ),
                        [0.2, 60.0],
                        0.1,
                    ),
                    ATACANTES,
                ]
            ),
        }
    };
}

/// La página de una corbeta: su nombre, y como acaban los de sus parámetros.
macro_rules! corbeta {
    ($nombre:literal, $clave:literal) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("corbeta-", $clave)),
            ajustes: &[
                barra(
                    (
                        concat!("vida-", $clave),
                        "hangar.vida",
                        "enemigos.puntos",
                        "corbetas.el-dano-que-aguantan",
                    ),
                    [1.0, 1000.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("blindaje-", $clave),
                        "hangar.blindaje",
                        "corbetas.del-dano",
                        "corbetas.la-parte-de-cada-impacto",
                    ),
                    [0.0, 90.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("escudo-", $clave),
                        "hangar.escudo",
                        "enemigos.puntos",
                        "corbetas.solo-lo-gasta-tu-rompescudos",
                    ),
                    [0.0, 1000.0],
                    10.0,
                ),
                barra(
                    (
                        concat!("tamano-", $clave),
                        "corbetas.tamano",
                        "corbetas.veces-tu-nave",
                        "corbetas.cuantas-veces-son-mas-grandes",
                    ),
                    [2.0, 20.0],
                    0.5,
                ),
                barra(
                    (
                        concat!("velocidad-", $clave),
                        "corbetas.velocidad-de-vuelo",
                        "corbetas.huecos-s",
                        "corbetas.lo-rapido-que-vuelan",
                    ),
                    [1.0, 20.0],
                    0.5,
                ),
                barra(
                    (
                        concat!("explosion-", $clave),
                        "corbetas.explosion-de-una-corbeta",
                        "corbetas.veces-un-mecha",
                        "corbetas.cuantas-veces-es-mayor",
                    ),
                    [1.0, 30.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("trozos-", $clave),
                        "corbetas.trozos-de-una-corbeta",
                        "corbetas.trozos",
                        "corbetas.los-que-saltan-al-explotar",
                    ),
                    [0.0, 200.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("alcance-", $clave),
                        "corbetas.alcance-de-ataque",
                        "enemigos.huecos",
                        "corbetas.desde-cuantos-huecos-empiezan",
                    ),
                    [20.0, 200.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("correccion-", $clave),
                        "corbetas.punteria-adelantada",
                        "%",
                        "corbetas.con-cuanto",
                    ),
                    [0.0, 100.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("canones-", $clave),
                        "corbetas.canones-del-morro",
                        "corbetas.canones",
                        "corbetas.cuantos-de-los-cuatro-canones",
                    ),
                    [0.0, 4.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-", $clave),
                        "corbetas.dano-de-los-canones",
                        "enemigos.puntos",
                        "corbetas.lo-que-hacen-juntos",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-rompescudos-", $clave),
                        "corbetas.canones-contra-escudos",
                        "enemigos.puntos",
                        "corbetas.lo-que-quitan-entre",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-", $clave),
                        "corbetas.cadencia-de-los-canones",
                        "corbetas.disparos-s",
                        "corbetas.andanadas-de-los-cuatro-canones",
                    ),
                    [0.1, 10.0],
                    0.1,
                ),
                barra(
                    (
                        concat!("velocidad-disparos-", $clave),
                        "corbetas.velocidad-de-los-disparos",
                        "corbetas.huecos-s",
                        "corbetas.lo-rapido-que-van",
                    ),
                    [5.0, 60.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("lanzaderas-", $clave),
                        "corbetas.lanzaderas-de-cohetes",
                        "corbetas.lanzaderas",
                        "corbetas.cuantas-de-las-dos-lanzaderas",
                    ),
                    [0.0, 2.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cohetes-", $clave),
                        "corbetas.cohetes-por-lanzadera",
                        "corbetas.cohetes",
                        "corbetas.los-que-lanza-seguidos",
                    ),
                    [0.0, 6.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-cohetes-", $clave),
                        "corbetas.dano-de-los-cohetes",
                        "enemigos.puntos",
                        "corbetas.lo-que-hace-cada-cohete",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("escudo-cohetes-", $clave),
                        "corbetas.cohetes-contra-escudos",
                        "enemigos.puntos",
                        "corbetas.lo-que-quita-cada-cohete",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("ritmo-cohetes-", $clave),
                        "corbetas.tiempo-entre-cohetes",
                        "enemigos.segundos",
                        "corbetas.el-que-pasa-entre-dos",
                    ),
                    [0.05, 2.0],
                    0.05,
                ),
                barra(
                    (
                        concat!("recarga-cohetes-", $clave),
                        "corbetas.recarga-de-la-lanzadera",
                        "enemigos.segundos",
                        "corbetas.lo-que-tarda-en-llenarse",
                    ),
                    [0.5, 60.0],
                    0.5,
                ),
                barra(
                    (
                        concat!("velocidad-cohetes-", $clave),
                        "corbetas.velocidad-de-los-cohetes",
                        "corbetas.huecos-s",
                        "corbetas.lo-rapido-que-van-sus",
                    ),
                    [2.0, 40.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("torretas-", $clave),
                        "corbetas.torretas-de-los-costados",
                        "corbetas.torretas",
                        "corbetas.cuantas-de-las-cuatro-torretas",
                    ),
                    [0.0, 4.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cupulas-", $clave),
                        "corbetas.cupulas",
                        "corbetas.torretas",
                        "corbetas.las-torretas-de-tres-canones",
                    ),
                    [0.0, 2.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-torretas-", $clave),
                        "corbetas.dano-de-las-torretas",
                        "",
                        "corbetas.lo-que-hacen-juntos-todos",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("escudo-torretas-", $clave),
                        "corbetas.torretas-contra-escudos",
                        "",
                        "corbetas.lo-que-quitan-juntos",
                    ),
                    [0.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-torretas-", $clave),
                        "corbetas.cadencia-de-las-torretas",
                        "corbetas.disparos-s",
                        "corbetas.andanadas-de-cada-torreta",
                    ),
                    [0.1, 10.0],
                    0.1,
                ),
                barra(
                    (
                        concat!("giro-torretas-", $clave),
                        "corbetas.giro-de-las-torretas",
                        "corbetas.grados-s",
                        "corbetas.lo-rapido-que-giran",
                    ),
                    [10.0, 360.0],
                    10.0,
                ),
                color(concat!("color-", $clave), "enemigos.color-del-casco"),
                color(
                    concat!("color-adorno-", $clave),
                    "corbetas.color-de-las-franjas",
                ),
                color(
                    concat!("color-disparos-", $clave),
                    "corbetas.color-de-los-disparos",
                ),
                color(
                    concat!("color-motores-", $clave),
                    "corbetas.color-de-los-motores",
                ),
            ],
        }
    };
}

const DANO_ENEMIGO: &str = "enemigos.la-vida-que-quita";

/// La página de una nave del jugador: su nombre, y como acaban los de sus parámetros.
/// La página de una nave o de un mecha. Cambia lo que dicen unos pocos, y los mechas tienen alguno más.
macro_rules! jugador {
    ($nombre:literal, $clave:literal, $velocidad:expr, $chispas:expr, $dura:expr, $corre:expr, $recarga:expr, $estela:expr, $color:expr, [$($mas:expr),*]) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("nave-", $clave)),
            ajustes: &[
                barra(
                    (
                        concat!("velocidad-", $clave),
                        "hangar.velocidad",
                        "naves.huecos-por-segundo",
                        $velocidad,
                    ),
                    [1.0, 15.0],
                    0.25,
                ),
                barra(
                    (
                        concat!("vida-", $clave),
                        "hangar.vida",
                        "enemigos.puntos",
                        "enemigos.el-dano-que-aguanta-antes",
                    ),
                    [1.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("blindaje-", $clave),
                        "hangar.blindaje",
                        "enemigos.de-cada-golpe",
                        "naves.la-parte-del-dano",
                    ),
                    [0.0, 90.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("escudo-", $clave),
                        "hangar.escudo",
                        "enemigos.puntos",
                        "naves.mientras-esta-en-pie",
                    ),
                    [0.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("regeneracion-", $clave),
                        "enemigos.regeneracion",
                        "enemigos.puntos-por-segundo",
                        "naves.lo-deprisa-que-vuelve-solo",
                    ),
                    [0.0, 50.0],
                    0.1,
                ),
                con(
                    (
                        concat!("armas-", $clave),
                        "armeria.armas-principales",
                        "",
                        "armeria.haz-clic-en-ella",
                    ),
                    Control::Armas,
                ),
                con(
                    (
                        concat!("auxiliares-", $clave),
                        "armeria.auxiliares",
                        "",
                        "naves.se-elige",
                    ),
                    Control::Auxiliares,
                ),
                barra(
                    (
                        concat!("dano-rompescudos-", $clave),
                        "enemigos.dano-al-escudo",
                        "enemigos.puntos-por-impacto",
                        "naves.lo-que-quita-cada-impacto",
                    ),
                    [1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-rompescudos-", $clave),
                        "naves.cadencia",
                        "naves.por-segundo",
                        "naves.lo-rapido-que-puedes-dispararlos",
                    ),
                    [0.2, 20.0],
                    0.2,
                ),
                barra(
                    (
                        concat!("maximo-rompescudos-", $clave),
                        "naves.capacidad",
                        "naves.disparos",
                        MAXIMO,
                    ),
                    [1.0, 99.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-", $clave),
                        "hangar.dano",
                        "enemigos.por-disparo",
                        "naves.el-dano-de-cada-disparo",
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-", $clave),
                        "naves.cadencia",
                        "naves.por-segundo",
                        "naves.con-el-arma-normal-mientras",
                    ),
                    [0.5, 20.0],
                    0.5,
                ),
                barra(
                    (
                        concat!("dano-rapida-", $clave),
                        "hangar.dano",
                        "enemigos.por-disparo",
                        DANO_ARMA,
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-rapida-", $clave),
                        "naves.capacidad",
                        "naves.disparos",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-tridente-", $clave),
                        "hangar.dano",
                        "naves.cada-uno-de-los-tres",
                        DANO_ARMA,
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-tridente-", $clave),
                        "naves.capacidad",
                        "naves.disparos",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-canon-", $clave),
                        "hangar.dano",
                        "enemigos.por-disparo",
                        DANO_ARMA,
                    ),
                    [1.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-canon-", $clave),
                        "naves.capacidad",
                        "naves.disparos",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("bombas-", $clave),
                        "naves.capacidad",
                        "naves.bombas",
                        "naves.las-que-lleva-vuelven-solas",
                    ),
                    [1.0, 99.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-bombas-", $clave),
                        "hangar.dano",
                        "naves.cada-bomba",
                        "naves.el-que-recibe-cada-enemigo",
                    ),
                    [1.0, 100.0],
                    1.0,
                ),
                rapidez(
                        (
                            concat!("recarga-lenta-armas-", $clave),
                            "naves.recarga-las-demas",
                            "naves.de-la-cadencia",
                            "naves.lo-rapido-que-se-vuelven",
                        ),
                        99.0,
                    ),
                con(
                        (
                            concat!("dano-entero-", $clave),
                            "naves.dano-entero-por-canon",
                            "",
                            "naves.todos-los-canones",
                        ),
                        Control::Interruptor,
                    ),
                barra(
                        (
                            concat!("disparos-", $clave),
                            "naves.capacidad",
                            "naves.disparos",
                            "enemigos.los-disparos-de-una-barra",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                rapidez(
                        (
                            concat!("recarga-lenta-", $clave),
                            "naves.recarga",
                            "naves.de-la-cadencia",
                            "naves.lo-rapido-que-se-vuelve",
                        ),
                        95.0,
                    ),
                barra(
                        (
                            concat!("cadencia-rapida-", $clave),
                            "naves.cadencia",
                            "naves.por-segundo",
                            "naves.lo-rapido-que-dispara",
                        ),
                        [0.5, 20.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("cadencia-tridente-", $clave),
                            "naves.cadencia",
                            "naves.por-segundo",
                            "naves.lo-rapido-que-dispara",
                        ),
                        [0.5, 20.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("cadencia-canon-", $clave),
                            "naves.cadencia",
                            "naves.por-segundo",
                            "naves.lo-rapido-que-dispara",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("cadencia-bombas-", $clave),
                            "naves.cadencia-drop-rate",
                            "naves.por-segundo",
                            "naves.lo-rapido-que-puedes-soltarlas",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("alcance-bombas-", $clave),
                            "naves.alcance",
                            "naves.anchos-de-mecha",
                            "naves.hasta-donde-llega-la-explosion",
                        ),
                        [0.5, 10.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("ralentizadores-", $clave),
                            "naves.capacidad",
                            "naves.disparos",
                            "naves.disparos-que-no-hacen-dano",
                        ),
                        [1.0, 99.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("cadencia-ralentizador-", $clave),
                            "naves.cadencia",
                            "naves.por-segundo",
                            "naves.lo-rapido-que-puedes-dispararlos",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("freno-enemigos-", $clave),
                            "enemigos.freno-por-disparo",
                            "%",
                            "naves.lo-que-se-frena",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("tiempo-freno-enemigos-", $clave),
                            "enemigos.tiempo-de-freno",
                            "enemigos.segundos",
                            "enemigos.lo-que-dura-cada-freno",
                        ),
                        [0.1, 60.0],
                        0.5,
                    ),
                barra(
                        (concat!("vidas-", $clave), "naves.vidas", "", "naves.las-vidas-de-cada-nivel"),
                        [1.0, 99.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("proteccion-", $clave),
                            "naves.proteccion-inicial",
                            "enemigos.segundos",
                            "naves.al-aparecer-nadie-te-ve",
                        ),
                        [0.0, 30.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("dano-choque-", $clave),
                            "naves.dano-por-choque",
                            "enemigos.puntos",
                            "naves.lo-que-te-cuesta-darte",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("chispas-choque-", $clave),
                            "naves.chispas",
                            "%",
                            $chispas,
                        ),
                        [0.0, 300.0],
                        10.0,
                    ),
                barra(
                        (
                            concat!("empuje-", $clave),
                            "naves.empuje-al-chocar",
                            "",
                            "naves.la-fuerza",
                        ),
                        [0.0, 5.0],
                        0.1,
                    ),
                barra(
                        (
                            concat!("espera-curacion-", $clave),
                            "naves.espera-para-curarse",
                            "enemigos.segundos",
                            "naves.sin-recibir-dano-antes",
                        ),
                        [0.0, 600.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("ritmo-curacion-", $clave),
                            "naves.tiempo-por-punto",
                            "enemigos.segundos",
                            "naves.lo-que-tarda-en-volver",
                        ),
                        [0.1, 600.0],
                        0.1,
                    ),
                barra(
                        (
                            concat!("turbo-", $clave),
                            "naves.duracion-del-turbo",
                            "enemigos.segundos",
                            $dura,
                        ),
                        [0.0, 30.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("velocidad-turbo-", $clave),
                            "naves.velocidad-con-turbo",
                            $corre.0,
                            $corre.1,
                        ),
                        [100.0, 300.0],
                        10.0,
                    ),
                barra(
                        (
                            concat!("recarga-turbo-", $clave),
                            "naves.recarga-del-turbo",
                            "naves.segundos-por-segundo",
                            $recarga,
                        ),
                        [0.0, 20.0],
                        0.1,
                    ),
                $($mas,)*
                barra(
                        (
                            concat!("estela-", $clave),
                            "naves.estela",
                            "enemigos.segundos",
                            $estela,
                        ),
                        [0.0, 3.0],
                        0.05,
                    ),
                color(concat!("color-", $clave), $color),
                color(concat!("color-aristas-", $clave), "naves.color-de-las-aristas"),
                barra(
                    (
                        concat!("ancho-aristas-", $clave),
                        "naves.ancho-de-aristas",
                        "",
                        "naves.lo-gruesas",
                    ),
                    [0.0, 12.0],
                    0.25,
                ),
                barra(
                    (
                        concat!("brillo-aristas-", $clave),
                        "naves.luz-de-las-aristas",
                        "%",
                        "naves.lo-que-brillan-las-lineas",
                    ),
                    [0.0, 200.0],
                    5.0,
                ),
                color(concat!("color-disparos-", $clave), "enemigos.color-de-los-disparos"),
                color(concat!("color-turbo-", $clave), "naves.color-de-la-barra"),
                color(concat!("color-rompescudos-", $clave), "naves.color-del-rompescudos"),
                color(concat!("color-ralentizador-", $clave), "naves.color-del-ralentizador"),
            ],
        }
    };
}

macro_rules! nave {
    ($nombre:literal, $clave:literal) => {
        jugador!(
            $nombre,
            $clave,
            "naves.sin-acelerar-ni-frenar",
            "naves.cuantas-chispas-saltan",
            "naves.lo-que-dura-el-turbo",
            ("naves.de-la-maxima", "naves.con-200-la-nave-corre"),
            "naves.lo-que-tarda-en-volver-cada",
            "naves.lo-que-tarda-en-apagarse",
            "naves.color-de-la-nave",
            []
        )
    };
}

macro_rules! mecha {
    ($nombre:literal, $clave:literal) => {
        jugador!(
            $nombre,
            $clave,
            "naves.lo-que-corre-andando",
            "naves.las-chispas-que-saltan",
            "naves.lo-que-empujan-los-repulsores",
            ("naves.de-lo-que-anda", "naves.lo-deprisa-que-se-desliza"),
            "naves.lo-que-tarda-en-volver-cada-segundo",
            "naves.lo-que-dura-la-estela",
            "naves.color-del-mecha",
            [barra(
                (
                    concat!("salto-", $clave),
                    "naves.alto-del-salto",
                    "enemigos.huecos",
                    "naves.hasta-donde-lo-suben",
                ),
                [1.0, 20.0],
                0.5,
            )]
        )
    };
}

pub const SECCIONES: &[Seccion] = &[
    Seccion {
        nombre: "paginas.general",
        paginas: &[
            Pagina {
                nombre: "paginas.tablero",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "plantilla",
                            "general.niveles",
                            "",
                            "general.los-niveles-que-se-juegan",
                        ),
                        Control::Niveles,
                    ),
                    barra(
                        (
                            "horizontales",
                            "general.ancho",
                            "enemigos.huecos",
                            "general.huecos-de-la-cubierta",
                        ),
                        [3.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "verticales",
                            "general.largo",
                            "enemigos.huecos",
                            "general.huecos-de-la-cubierta-de",
                        ),
                        [3.0, 400.0],
                        1.0,
                    ),
                    barra(
                        (
                            "edificios",
                            "general.edificios",
                            "general.laberinto-al-azar",
                            "general.edificios-de-un-laberinto",
                        ),
                        [0.0, 40.0],
                        1.0,
                    ),
                    barra(
                        (
                            "bloqueados",
                            "general.muros",
                            "general.laberinto-al-azar",
                            "general.huecos-con-muro",
                        ),
                        [0.0, 9999.0],
                        1.0,
                    ),
                    Ajuste {
                        nombre: "altura-bloques",
                        titulo: "general.altura-de-edificios",
                        unidad: "enemigos.huecos",
                        control: Control::Barra(Barra {
                            min: 1.5,
                            max: 20.0,
                            paso: 0.4,
                            escala: 0.8,
                            al_reves: false,
                        }),
                        ayuda: "general.lo-altos",
                    },
                    barra(
                        (
                            "altura-muros",
                            "general.altura-de-muros",
                            "enemigos.huecos",
                            "general.lo-altos-que",
                        ),
                        [0.8, 12.0],
                        0.2,
                    ),
                    barra(
                        (
                            "altura-tuneles",
                            "general.altura-de-tuneles",
                            "enemigos.huecos",
                            "general.lo-altos-que-son",
                        ),
                        [1.5, 6.0],
                        0.1,
                    ),
                    con(
                        (
                            "con-obstaculos",
                            "general.obstaculos-bajos",
                            "",
                            "general.pone-las-vallas-bajas",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "obstaculos",
                            "general.obstaculos",
                            "general.laberinto-al-azar",
                            "general.vallas-bajas-de-un-laberinto",
                        ),
                        [0.0, 9999.0],
                        1.0,
                    ),
                    barra(
                        (
                            "altura-obstaculos",
                            "general.altura-de-obstaculos",
                            "enemigos.huecos",
                            "general.lo-altos-que-son-los",
                        ),
                        [0.05, 0.4],
                        0.05,
                    ),
                    barra(
                        (
                            "dianas",
                            "general.dianas-de-practica",
                            "",
                            "general.dianas-repartidas-por-el-tablero",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.partida",
                foto: None,
                ajustes: &[
                    NAVE,
                    con(
                        (
                            "armas-avanzadas",
                            "general.armas-avanzado",
                            "",
                            "general.apagado-el-boton-izquierdo-dispara",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "objetivos",
                            "general.atacar-la-nave",
                            "",
                            "general.se-gana-al-destruir",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "vida-puntos",
                            "general.vida-de-los-puntos",
                            "enemigos.puntos",
                            "general.el-dano-que-aguanta",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vida-luces",
                            "general.vida-de-las-luces",
                            "enemigos.puntos",
                            "general.el-dano-que-aguanta-cada",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "explosion-puntos",
                            "general.explosion-de-puntos",
                            "corbetas.veces-un-mecha",
                            "general.cuanto-mayor-es-la-explosion",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "rotura-puntos",
                            "general.rotura",
                            "general.del-punto",
                            "general.que-parte-del-punto-estrategico",
                        ),
                        [0.0, 90.0],
                        5.0,
                    ),
                    barra(
                        (
                            "trozos-puntos",
                            "general.trozos",
                            "corbetas.trozos",
                            "general.los-trozos-del-punto-estrategico",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    FRENTE_NAVE,
                    FRENTE_ENEMIGOS,
                    barra(
                        (
                            "velocidad-enemigos",
                            "general.velocidad-base-enemiga",
                            "naves.huecos-por-segundo",
                            "general.la-de-cada-enemigo",
                        ),
                        [1.0, 15.0],
                        0.25,
                    ),
                    barra(
                        (
                            "radar",
                            "general.alcance-del-radar",
                            "enemigos.huecos",
                            "general.los-enemigos",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ayudas",
                            "general.ayudas",
                            "general.por-nivel",
                            "general.las-dianas-con-salud",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ayudas-a-la-vez",
                            "general.ayudas-a-la-vez",
                            "",
                            "general.cuantas-puede-haber-esperando",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "espera-ayudas",
                            "general.tiempo-entre-ayudas",
                            "enemigos.segundos",
                            "general.mas-o-menos",
                        ),
                        [1.0, 600.0],
                        1.0,
                    ),
                    barra(
                        (
                            "caras-salud",
                            "general.ayuda-de-salud",
                            "enemigos.puntos",
                            "general.la-vida-que-devuelve",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.controles",
                foto: None,
                ajustes: &[
                    barra(
                        (
                            "sensibilidad",
                            "general.velocidad-del-raton",
                            "",
                            "general.lo-rapido-que-se-mueve",
                        ),
                        [0.1, 10.0],
                        0.1,
                    ),
                    barra(
                        (
                            "volumen",
                            "general.volumen",
                            "%",
                            "general.con-0-no-hay-sonido",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "apertura",
                            "general.angulo-de-la-camara",
                            "enemigos.grados",
                            "general.lo-abierta-que-empieza",
                        ),
                        [55.0, 100.0],
                        1.0,
                    ),
                    con(
                        (
                            "pantalla-completa",
                            "general.pantalla-completa",
                            "",
                            "general.el-juego-ocupa-toda",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "ancho",
                            "general.ancho-de-la-ventana",
                            "general.pixeles",
                            "general.el-tamano-de-la-ventana",
                        ),
                        [480.0, 7680.0],
                        10.0,
                    ),
                    barra(
                        (
                            "alto",
                            "general.alto-de-la-ventana",
                            "general.pixeles",
                            "general.el-tamano-de-la-ventana",
                        ),
                        [360.0, 4320.0],
                        10.0,
                    ),
                    barra(
                        (
                            "cuadritos",
                            "general.detalle-de-la-luz",
                            "",
                            "general.cuanto-mas-alto-mas-suave",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "tamano-circulos",
                            "general.tamano-del-radar",
                            "%",
                            "general.lo-que-miden-los-dos",
                        ),
                        [50.0, 150.0],
                        5.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.colores",
                foto: None,
                ajustes: &[
                    color("color-menus", "general.menus"),
                    color("color-vida", "general.barra-de-la-vida"),
                    color("color-escudo", "general.barra-del-escudo"),
                    color("color-suelo", "general.suelo"),
                    color("color-cielo", "general.cielo"),
                    color("color-muros", "general.muros"),
                    color("color-bloques", "general.edificios"),
                    color("color-aristas", "general.aristas-de-muros-y-edificios"),
                    barra(
                        (
                            "intensidad-aristas",
                            "general.intensidad-de-aristas",
                            "%",
                            "general.lo-fuerte",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "ancho-aristas",
                            "naves.ancho-de-aristas",
                            "general.de-un-hueco",
                            "general.lo-anchas",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "largo-disparos",
                            "general.largo-de-los-disparos",
                            "enemigos.huecos",
                            "general.lo-largos-que-se-ven",
                        ),
                        [0.3, 6.0],
                        0.1,
                    ),
                    barra(
                        (
                            "ancho-disparos",
                            "general.ancho-de-los-disparos",
                            "general.de-un-hueco",
                            "general.lo-anchos-que-se-ven",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    color("color-objetivos", "general.puntos-estrategicos-y-puente"),
                    color("color-obstaculos", "general.obstaculos-bajos"),
                    color("color-dianas", "general.dianas"),
                ],
            },
            Pagina {
                nombre: "paginas.espacio",
                foto: None,
                ajustes: &[
                    color("color-motores", "general.tus-motores"),
                    color("color-motores-enemigos", "general.motores-enemigos"),
                    color("color-motores-rojos", "general.motores-de-los-rojos"),
                    color("color-casco", "general.nave-bajo-la-cubierta"),
                    barra(
                        (
                            "giro-turbinas",
                            "general.giro-de-la-turbina",
                            "general.vueltas-por-minuto",
                            "general.lo-rapido-que-giran",
                        ),
                        [0.0, 120.0],
                        1.0,
                    ),
                    color("color-turbinas", "general.fuego-de-la-turbina"),
                    barra(
                        (
                            "fuego-turbinas",
                            "general.intensidad-del-fuego",
                            "%",
                            "general.lo-que-brilla-el-fuego",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "ventanas",
                            "general.ventanas",
                            "",
                            "general.las-de-los-edificios",
                        ),
                        Control::Lista(&[
                            ("Mezcladas", "general.mezcladas"),
                            ("Continua", "general.linea"),
                            ("Ventanal", "general.ventanal"),
                            ("Corte", "general.linea-con-corte"),
                        ]),
                    ),
                    barra(
                        (
                            "grosor-ventanas",
                            "general.grosor-de-la-linea",
                            "%",
                            "general.lo-gruesa",
                        ),
                        [25.0, 200.0],
                        5.0,
                    ),
                    color("color-ventanas", "general.ventanas-de-abajo"),
                    color("color-ventanas-altas", "general.ventanas-de-arriba"),
                    barra(
                        (
                            "estrellas",
                            "general.estrellas",
                            "",
                            "general.cuantas-hay-en-el-cielo",
                        ),
                        [0.0, 5000.0],
                        100.0,
                    ),
                    con(
                        (
                            "flota",
                            "general.flota-lejana",
                            "",
                            "general.las-naves-de-los-demas",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "distancia-flota",
                            "general.distancia-de-la-flota",
                            "general.metros",
                            "general.de-tu-objetivo",
                        ),
                        [500.0, 10000.0],
                        100.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.final",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "secuencia",
                            "general.escena-final",
                            "",
                            "general.al-superar-un-nivel",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "escena-final",
                            "general.cual-de-ellas",
                            "",
                            "general.al-azar-distinta",
                        ),
                        Control::Lista(&[
                            ("Aleatoria", "setup.al-azar"),
                            ("Adelanto", "general.adelanto"),
                            ("Cruce", "general.cruce"),
                            ("Picado", "general.picado"),
                            ("Quilla", "general.quilla"),
                        ]),
                    ),
                    con(
                        (
                            "escena-final-mechas",
                            "general.escena-final-de-los-mechas",
                            "",
                            "general.despegue-se-vuelve-a-ver",
                        ),
                        Control::Lista(&[
                            ("Aleatoria", "setup.al-azar"),
                            ("Despegue", "general.despegue"),
                            ("Onda", "general.onda"),
                            ("Barrena", "general.barrena"),
                            ("Borda", "general.borda"),
                        ]),
                    ),
                ],
            },
            Pagina {
                // En los dos idiomas, para encontrarla sin entender el que está puesto.
                nombre: "paginas.idioma-language",
                foto: None,
                ajustes: &[con(
                    ("idioma", "general.idioma", "", "general.el-idioma-de-todo"),
                    Control::Idioma,
                )],
            },
            Pagina {
                nombre: "paginas.alrededor-de-la-nave",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "vuelo-libre",
                            "general.volar-alrededor",
                            "",
                            "general.encendido-se-puede-salir",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "margen-vuelo",
                            "general.espacio-alrededor",
                            "enemigos.huecos",
                            "general.lo-que-se-puede-alejar",
                        ),
                        [10.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "gravedad-casco",
                            "general.el-casco-siempre-abajo",
                            "",
                            "general.encendido-por-fuera",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "giro-gravedad",
                            "general.giro-en-los-bordes",
                            "corbetas.grados-s",
                            "general.lo-rapido-que-se-gira",
                        ),
                        [30.0, 360.0],
                        10.0,
                    ),
                    barra(
                        (
                            "puntos-fuera",
                            "general.puntos-en-el-casco",
                            "",
                            "general.puntos-estrategicos",
                        ),
                        [0.0, 4.0],
                        1.0,
                    ),
                    barra(
                        (
                            "torres-fuera",
                            "general.torres-en-el-casco",
                            "",
                            "general.torres-de-pie-sobre",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "cazas-fuera",
                            "general.cazas-por-fuera",
                            "general.de-los-cazas",
                            "general.cuantos-de-los-cazas",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "helicopteros-fuera",
                            "general.aerodeslizadores-por-fuera",
                            "general.de-los-aerodeslizadores",
                            "general.cuantos-de-los-aerodeslizadores",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "tanques-fuera",
                            "general.mechas-por-el-casco",
                            "general.de-los-mechas",
                            "general.cuantos-de-los-mechas",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "ligeros-fuera",
                            "general.mechas-ligeros-por-el-casco",
                            "general.de-los-mechas-ligeros",
                            "general.cuantos-de-los-mechas-ligeros",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "bipedos-fuera",
                            "general.tanques-bipedos-por-el-casco",
                            "general.de-los-tanques-bipedos",
                            "general.cuantos-de-los-tanques-bipedos",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "acorazados-fuera",
                            "general.bipedos-pesados-por-el-casco",
                            "general.de-los-bipedos-pesados",
                            "general.cuantos-de-los-bipedos-pesados",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    con(
                        (
                            "laberinto",
                            "general.laberinto-en-la-cubierta",
                            "",
                            "general.encendido-la-cubierta-lleva",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "construcciones",
                            "general.construcciones-en-la-cubierta",
                            "",
                            "general.grupos-pequenos-de-la-misma",
                        ),
                        [0.0, 24.0],
                        1.0,
                    ),
                    barra(
                        (
                            "construcciones-casco",
                            "general.construcciones-en-el-casco",
                            "",
                            "general.grupos-pequenos-de-la-misma-chapa",
                        ),
                        [0.0, 60.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.efectos-de-dano",
                foto: None,
                ajustes: &[
                    color("color-chispas", "naves.chispas"),
                    color("color-humo", "general.humo"),
                    barra(
                        (
                            "cantidad-chispas",
                            "general.cantidad-de-chispas",
                            "%",
                            "general.cuantas-chispas-saltan",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "cantidad-humo",
                            "general.cantidad-de-humo",
                            "%",
                            "general.cuanto-humo-echan",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                ],
            },
        ],
    },
    Seccion {
        nombre: "paginas.trucos",
        paginas: &[Pagina {
            nombre: "paginas.trucos-cheats",
            foto: None,
            ajustes: &[
                con(
                    (
                        "godMode",
                        "trucos.modo-dios",
                        "",
                        "trucos.nada-te-quita-placas",
                    ),
                    Control::Interruptor,
                ),
                con(
                    (
                        "noReload",
                        "trucos.sin-recarga",
                        "",
                        "trucos.disparar-no-gasta-la-barra",
                    ),
                    Control::Interruptor,
                ),
            ],
        }],
    },
    Seccion {
        nombre: "hangar.naves",
        paginas: &[
            nave!("Arrow", "arrow"),
            nave!("Claw", "claw"),
            nave!("Gunner", "gunner"),
            nave!("Harpoon", "harpoon"),
            nave!("Falcon", "falcon"),
            nave!("Kross", "kross"),
            nave!("FlatWing", "flatwing"),
        ],
    },
    Seccion {
        nombre: "hangar.mechas",
        paginas: &[
            mecha!("Bullhorn", "bullhorn"),
            mecha!("Bruiser", "bruiser"),
            mecha!("Rampart", "rampart"),
            mecha!("Warden", "warden"),
        ],
    },
    Seccion {
        nombre: "super.super-corbetas",
        paginas: &[
            Pagina {
                nombre: "super.la-nave",
                foto: Some("super"),
                ajustes: &[
                    con(
                        (
                            "super-corbeta",
                            "super.jugar-con-ella",
                            "",
                            "super.en-lugar-de-una-nave",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "tamano-super",
                            "corbetas.tamano",
                            "corbetas.veces-tu-nave",
                            "super.cuantas-veces-es-mayor",
                        ),
                        [20.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "velocidad-super",
                            "hangar.velocidad",
                            "corbetas.huecos-s",
                            "super.lo-rapido-que-da-la-vuelta",
                        ),
                        [1.0, 20.0],
                        0.5,
                    ),
                    barra(
                        (
                            "distancia-super",
                            "super.distancia-a-la-nave",
                            "enemigos.huecos",
                            "super.los-huecos-que-deja",
                        ),
                        [15.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "altura-super",
                            "super.altura-de-la-orbita",
                            "enemigos.huecos",
                            "super.lo-que-sube",
                        ),
                        [10.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vida-super",
                            "hangar.vida",
                            "enemigos.puntos",
                            "super.el-dano-que-aguanta",
                        ),
                        [1.0, 5000.0],
                        1.0,
                    ),
                    barra(
                        (
                            "escudo-super",
                            "hangar.escudo",
                            "enemigos.puntos",
                            "super.su-escudo",
                        ),
                        [0.0, 5000.0],
                        10.0,
                    ),
                    barra(
                        (
                            "regeneracion-super",
                            "super.regeneracion",
                            "enemigos.puntos-por-segundo",
                            "super.lo-que-recupera",
                        ),
                        [0.0, 50.0],
                        0.5,
                    ),
                    barra(
                        (
                            "vision-super",
                            "super.desde-donde-te-ven",
                            "enemigos.huecos",
                            "super.a-que-distancia-te-ven",
                        ),
                        [20.0, 300.0],
                        5.0,
                    ),
                ],
            },
            Pagina {
                nombre: "super.torretas",
                foto: Some("super"),
                ajustes: &[
                    barra(
                        (
                            "vida-torretas-super",
                            "hangar.vida",
                            "enemigos.puntos",
                            "super.la-vida-de-cada-torreta",
                        ),
                        [1.0, 5000.0],
                        1.0,
                    ),
                    barra(
                        (
                            "escudo-torretas-super",
                            "hangar.escudo",
                            "enemigos.puntos",
                            "super.el-escudo-de-cada-torreta",
                        ),
                        [0.0, 5000.0],
                        10.0,
                    ),
                    barra(
                        (
                            "espera-torretas-super",
                            "super.tiempo-entre-disparos",
                            "enemigos.segundos",
                            "super.lo-que-pasa-entre-dos",
                        ),
                        [0.1, 10.0],
                        0.1,
                    ),
                    barra(
                        (
                            "dano-torretas-super",
                            "hangar.dano",
                            "enemigos.puntos",
                            "super.lo-que-hacen-los-dos",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "rompescudos-torretas-super",
                            "super.dano-a-los-escudos",
                            "enemigos.puntos",
                            "super.lo-que-quitan-a-un-escudo",
                        ),
                        [0.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "velocidad-disparos-super",
                            "super.velocidad-de-los-disparos",
                            "corbetas.huecos-s",
                            "super.lo-rapido-que-van",
                        ),
                        [18.0, 150.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "paginas.colores",
                foto: Some("super"),
                ajustes: &[
                    color("color-super", "super.color-del-casco"),
                    color("color-luces-super", "super.color-de-las-luces"),
                    color("color-motores-super", "super.color-de-los-motores"),
                    color("color-disparos-super", "super.color-de-los-disparos"),
                    color("color-rompescudos-super", "super.color-contra-escudos"),
                ],
            },
        ],
    },
    Seccion {
        nombre: "setup.enemigos",
        paginas: &[
            Pagina {
                nombre: "setup.aerodeslizadores",
                foto: Some("modelo-helicopteros"),
                ajustes: combate!(
                    "helicopteros",
                    [
                        barra(
                            ("dureza-helicopteros", "enemigos.dureza", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "espera-helicopteros",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA,
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        barra(
                            (
                                "atacantes-helicopteros",
                                "enemigos.disparan-a-la-vez",
                                "enemigos.aerodeslizadores",
                                "enemigos.cuantos-aerodeslizadores",
                            ),
                            [0.0, 300.0],
                            1.0,
                        )
                    ],
                    [
                        barra(
                            (
                                "multiplicador-helicopteros",
                                "enemigos.multiplicador",
                                "%",
                                MULTIPLICADOR,
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(
                            ("helicopteros", "enemigos.cuantos", "", CUANTOS),
                            [0.0, 50.0],
                            1.0
                        ),
                        rapidez(
                            (
                                "lentitud-helicopteros",
                                "hangar.velocidad",
                                "enemigos.de-la-base",
                                RAPIDEZ
                            ),
                            90.0,
                        ),
                        rapidez(
                            (
                                "lentitud-huida",
                                "enemigos.velocidad-de-huida",
                                "enemigos.de-la-base",
                                "enemigos.lo-rapido-que-huyen",
                            ),
                            90.0,
                        ),
                        barra(
                            (
                                "vision-helicopteros",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-helicopteros", "enemigos.color"),
                        con(
                            (
                                "modelo-helicopteros",
                                "enemigos.modelo",
                                "",
                                "enemigos.los-dos-se-comportan-igual"
                            ),
                            Control::Modelo(aerodeslizadores),
                        ),
                        color("color-cobra", "enemigos.casco-de-la-cobra"),
                        color("color-libelula", "enemigos.casco-de-la-libelula"),
                    ]
                ),
            },
            Pagina {
                nombre: "setup.mechas",
                foto: Some("tanques"),
                ajustes: combate!(
                    "tanques",
                    [
                        barra(
                            ("dureza-tanques", "enemigos.dureza", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "espera-tanques",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        ATACANTES
                    ],
                    [
                        barra(
                            (
                                "multiplicador-tanques",
                                "enemigos.multiplicador",
                                "%",
                                MULTIPLICADOR
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(
                            ("tanques", "enemigos.cuantos", "", CUANTOS),
                            [0.0, 50.0],
                            1.0
                        ),
                        rapidez(
                            (
                                "lentitud-tanques",
                                "hangar.velocidad",
                                "enemigos.de-la-base",
                                RAPIDEZ
                            ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-tanques",
                                "enemigos.zona-de-patrulla",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-patrulla-cada-mecha",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-tanques",
                                "enemigos.tiempo-entre-maniobras",
                                "enemigos.segundos",
                                "enemigos.cada-cuanto-trepa",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-tanques",
                                "enemigos.velocidad-al-trepar",
                                "naves.huecos-por-segundo",
                                "enemigos.lo-rapido-que-trepa",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-tanques",
                                "enemigos.largo-del-salto",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-llegan-sus-saltos",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-tanques",
                                "naves.alto-del-salto",
                                "enemigos.huecos",
                                "enemigos.cuanto-mas-arriba-de-donde",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            (
                                "vision-tanques",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-tanques", "enemigos.color"),
                    ]
                ),
            },
            Pagina {
                nombre: "setup.mechas-ligeros",
                foto: Some("ligeros"),
                ajustes: combate!(
                    "ligeros",
                    [
                        barra(
                            ("dureza-ligeros", "enemigos.dureza", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-ligeros",
                                "enemigos.fuerza-del-dano",
                                "%",
                                "enemigos.cuanto-del-dano",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            (
                                "espera-ligeros",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA
                            ),
                            [0.2, 60.0],
                            0.2,
                        )
                    ],
                    [
                        barra(
                            (
                                "multiplicador-ligeros",
                                "enemigos.multiplicador",
                                "%",
                                MULTIPLICADOR
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(
                            ("ligeros", "enemigos.cuantos", "", CUANTOS),
                            [0.0, 50.0],
                            1.0
                        ),
                        rapidez(
                            (
                                "lentitud-ligeros",
                                "hangar.velocidad",
                                "enemigos.de-la-base",
                                RAPIDEZ
                            ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-ligeros",
                                "enemigos.zona-de-patrulla",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-patrulla-cada-mecha",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-ligeros",
                                "enemigos.tiempo-entre-maniobras",
                                "enemigos.segundos",
                                "enemigos.cada-cuanto-trepa",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-ligeros",
                                "enemigos.velocidad-al-trepar",
                                "naves.huecos-por-segundo",
                                "enemigos.lo-rapido-que-trepa",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-ligeros",
                                "enemigos.largo-del-salto",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-llegan-sus-saltos",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-ligeros",
                                "naves.alto-del-salto",
                                "enemigos.huecos",
                                "enemigos.cuanto-mas-arriba-de-donde",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            (
                                "vision-ligeros",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-ligeros", "enemigos.color"),
                    ]
                ),
            },
            Pagina {
                nombre: "setup.tanques-bipedos",
                foto: Some("bipedos"),
                ajustes: combate!(
                    "bipedos",
                    [
                        barra(
                            ("dureza-bipedos", "enemigos.dureza", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-bipedos",
                                "enemigos.fuerza-del-dano",
                                "%",
                                "enemigos.cuanto-del-dano-de",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            (
                                "espera-bipedos",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA_DE_TANQUE
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        con(
                            ("arma-rafaga-bipedos", "armeria.rafaga", "", RAFAGA),
                            Control::Armas,
                        ),
                        barra(
                            (
                                "rafaga-bipedos",
                                "enemigos.disparos-por-rafaga",
                                "",
                                TIROS_DE_RAFAGA
                            ),
                            [1.0, 12.0],
                            1.0,
                        ),
                        barra(
                            (
                                "ritmo-rafaga-bipedos",
                                "enemigos.entre-dos-de-ellos",
                                "enemigos.segundos",
                                RITMO_DE_RAFAGA
                            ),
                            [0.05, 2.0],
                            0.05,
                        )
                    ],
                    [
                        barra(
                            (
                                "multiplicador-bipedos",
                                "enemigos.multiplicador",
                                "%",
                                MULTIPLICADOR
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(
                            ("bipedos", "enemigos.cuantos", "", CUANTOS),
                            [0.0, 50.0],
                            1.0
                        ),
                        rapidez(
                            (
                                "lentitud-bipedos",
                                "hangar.velocidad",
                                "enemigos.de-la-base",
                                RAPIDEZ
                            ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-bipedos",
                                "enemigos.zona-de-patrulla",
                                "enemigos.huecos",
                                "enemigos.cada-tanque-patrulla-hasta",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-bipedos",
                                "enemigos.tiempo-entre-maniobras",
                                "enemigos.segundos",
                                "enemigos.cada-cuanto-trepa",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-bipedos",
                                "enemigos.velocidad-al-trepar",
                                "naves.huecos-por-segundo",
                                "enemigos.lo-rapido-que-trepa",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-bipedos",
                                "enemigos.largo-del-salto",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-llegan-sus-saltos",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-bipedos",
                                "naves.alto-del-salto",
                                "enemigos.huecos",
                                "enemigos.cuanto-mas-arriba-de-donde",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            (
                                "vision-bipedos",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-bipedos", "enemigos.color"),
                    ]
                ),
            },
            Pagina {
                nombre: "setup.bipedos-pesados",
                foto: Some("acorazados"),
                ajustes: combate!(
                    "acorazados",
                    [
                        barra(
                            ("dureza-acorazados", "enemigos.dureza", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-acorazados",
                                "enemigos.fuerza-del-dano",
                                "%",
                                "enemigos.cuanto-del-dano-de",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            (
                                "espera-acorazados",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA_DE_TANQUE
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        con(
                            ("arma-rafaga-acorazados", "armeria.rafaga", "", RAFAGA),
                            Control::Armas,
                        ),
                        barra(
                            (
                                "rafaga-acorazados",
                                "enemigos.disparos-por-rafaga",
                                "",
                                TIROS_DE_RAFAGA
                            ),
                            [1.0, 12.0],
                            1.0,
                        ),
                        barra(
                            (
                                "ritmo-rafaga-acorazados",
                                "enemigos.entre-dos-de-ellos",
                                "enemigos.segundos",
                                RITMO_DE_RAFAGA
                            ),
                            [0.05, 2.0],
                            0.05,
                        )
                    ],
                    [
                        barra(
                            (
                                "multiplicador-acorazados",
                                "enemigos.multiplicador",
                                "%",
                                MULTIPLICADOR
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(
                            ("acorazados", "enemigos.cuantos", "", CUANTOS),
                            [0.0, 50.0],
                            1.0
                        ),
                        rapidez(
                            (
                                "lentitud-acorazados",
                                "hangar.velocidad",
                                "enemigos.de-la-base",
                                RAPIDEZ
                            ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-acorazados",
                                "enemigos.zona-de-patrulla",
                                "enemigos.huecos",
                                "enemigos.cada-tanque-patrulla-hasta",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-acorazados",
                                "enemigos.tiempo-entre-maniobras",
                                "enemigos.segundos",
                                "enemigos.cada-cuanto-trepa",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-acorazados",
                                "enemigos.velocidad-al-trepar",
                                "naves.huecos-por-segundo",
                                "enemigos.lo-rapido-que-trepa",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-acorazados",
                                "enemigos.largo-del-salto",
                                "enemigos.huecos",
                                "enemigos.hasta-donde-llegan-sus-saltos",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-acorazados",
                                "naves.alto-del-salto",
                                "enemigos.huecos",
                                "enemigos.cuanto-mas-arriba-de-donde",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            (
                                "vision-acorazados",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-acorazados", "enemigos.color"),
                    ]
                ),
            },
            caza!("Dagger", "dagger"),
            caza!("Red Scorpion", "red-scorpion"),
            caza!("Aguijon", "aguijon"),
            Pagina {
                nombre: "capitales.torres",
                foto: Some("ortoedros"),
                ajustes: combate!(
                    "ortoedros",
                    [
                        barra(
                            (
                                "dureza-ortoedros",
                                "enemigos.dureza",
                                "enemigos.impactos-por-placa",
                                "enemigos.los-impactos-que-cuesta-romper",
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "vida-canones",
                                "enemigos.vida-del-canon",
                                "enemigos.puntos",
                                "enemigos.el-dano-que-aguanta",
                            ),
                            [1.0, 500.0],
                            1.0,
                        ),
                        barra(
                            (
                                "espera-ortoedros",
                                "enemigos.tiempo-entre-disparos",
                                "enemigos.segundos",
                                ESPERA
                            ),
                            [0.2, 60.0],
                            0.2,
                        )
                    ],
                    [
                        barra(
                            (
                                "ortoedros",
                                "enemigos.cuantos",
                                "enemigos.en-cada-nivel",
                                "enemigos.estan-quietas-repartidas",
                            ),
                            [0.0, 10.0],
                            1.0,
                        ),
                        barra(
                            (
                                "explosion-torres",
                                "enemigos.explosion-de-la-torre",
                                "corbetas.veces-un-mecha",
                                "enemigos.cuanto-mayor-es-la-explosion",
                            ),
                            [1.0, 30.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trozos-torres",
                                "enemigos.trozos-de-la-torre",
                                "corbetas.trozos",
                                "enemigos.los-trozos-que-salen-volando",
                            ),
                            [0.0, 200.0],
                            5.0,
                        ),
                        barra(
                            (
                                "explosion-canones",
                                "enemigos.explosion-del-canon",
                                "corbetas.veces-un-mecha",
                                "enemigos.cuanto-mayor-es-la-explosion-del",
                            ),
                            [1.0, 30.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trozos-canones",
                                "enemigos.trozos-del-canon",
                                "corbetas.trozos",
                                "enemigos.los-trozos-que-salen-volando-al",
                            ),
                            [0.0, 200.0],
                            2.0,
                        ),
                        barra(
                            (
                                "vision-ortoedros",
                                "enemigos.vista",
                                "enemigos.huecos",
                                VISION
                            ),
                            [1.0, 100.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alcance-ortoedros",
                                "enemigos.alcance",
                                "enemigos.huecos",
                                "enemigos.desde-lo-lejos-que",
                            ),
                            [1.0, 100.0],
                            1.0,
                        ),
                        barra(
                            (
                                "atras-ortoedros",
                                "enemigos.al-dejarlas-atras",
                                "enemigos.segundos",
                                "enemigos.lo-que-aun-te-pueden",
                            ),
                            [0.0, 5.0],
                            0.1,
                        ),
                        color("color-ortoedros", "enemigos.color"),
                    ]
                ),
            },
            Pagina {
                nombre: "capitales.torres-de-cohetes",
                foto: Some("lanzacohetes"),
                ajustes: &[
                    barra(
                        (
                            "dureza-lanzacohetes",
                            "enemigos.dureza",
                            "enemigos.impactos-por-placa",
                            "enemigos.los-impactos-que-cuesta-romper",
                        ),
                        [1.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vida-caja",
                            "enemigos.vida-de-la-lanzadera",
                            "enemigos.puntos",
                            "enemigos.el-dano-que-aguanta-la",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "escudo-lanzacohetes",
                            "hangar.escudo",
                            "enemigos.puntos",
                            "enemigos.mientras-esta-en-pie",
                        ),
                        [0.0, 200.0],
                        1.0,
                    ),
                    barra(
                        (
                            "cohetes-salva",
                            "enemigos.cohetes-por-salva",
                            "enemigos.cada-mitad",
                            "enemigos.los-que-lanza-seguidos",
                        ),
                        [1.0, 10.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ritmo-cohetes",
                            "corbetas.tiempo-entre-cohetes",
                            "enemigos.segundos",
                            "enemigos.el-tiempo-entre-dos-cohetes",
                        ),
                        [0.05, 2.0],
                        0.01,
                    ),
                    barra(
                        (
                            "espera-lanzacohetes",
                            "enemigos.tiempo-de-recarga",
                            "enemigos.segundos",
                            "enemigos.lo-que-tarda-cada-mitad",
                        ),
                        [0.2, 60.0],
                        0.2,
                    ),
                    barra(
                        (
                            "velocidad-cohetes",
                            "corbetas.velocidad-de-los-cohetes",
                            "naves.huecos-por-segundo",
                            "enemigos.van-rectos",
                        ),
                        [3.0, 30.0],
                        0.5,
                    ),
                    barra(
                        (
                            "correccion-cohetes",
                            "enemigos.correccion-de-tiro",
                            "%",
                            "enemigos.lo-bien-que-apuntan-adonde",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "derribo-cohetes",
                            "enemigos.derribar-los-cohetes",
                            "enemigos.huecos",
                            "enemigos.a-cuanto-de-un-cohete",
                        ),
                        [0.0, 1.0],
                        0.05,
                    ),
                    barra(
                        (
                            "dano-lanzacohetes",
                            "hangar.dano",
                            "enemigos.por-cohete",
                            "enemigos.la-vida-que-cada-cohete",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "dano-rompescudos-lanzacohetes",
                            "enemigos.dano-al-escudo",
                            "enemigos.por-cohete",
                            "enemigos.lo-que-cada-cohete",
                        ),
                        [1.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "lanzacohetes",
                            "enemigos.cuantos",
                            "enemigos.en-cada-nivel",
                            "enemigos.estan-quietas-a-los-dos",
                        ),
                        [0.0, 10.0],
                        1.0,
                    ),
                    barra(
                        (
                            "lanzacohetes-fuera",
                            "enemigos.cuantas-en-el-casco",
                            "",
                            "enemigos.torres-de-cohetes",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vision-lanzacohetes",
                            "enemigos.vista",
                            "enemigos.huecos",
                            VISION,
                        ),
                        [1.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "alcance-lanzacohetes",
                            "enemigos.alcance",
                            "enemigos.huecos",
                            "enemigos.desde-lo-lejos-que",
                        ),
                        [1.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "atras-lanzacohetes",
                            "enemigos.al-dejarlas-atras",
                            "enemigos.segundos",
                            "enemigos.lo-que-aun-te-pueden",
                        ),
                        [0.0, 5.0],
                        0.1,
                    ),
                    barra(
                        (
                            "explosion-lanzacohetes",
                            "enemigos.explosion-de-la-torre",
                            "corbetas.veces-un-mecha",
                            "enemigos.cuanto-mayor-es-la-explosion-de",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-lanzacohetes",
                            "enemigos.trozos-de-la-torre",
                            "corbetas.trozos",
                            "enemigos.los-trozos-que-salen-volando-al-explotar",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    barra(
                        (
                            "explosion-caja",
                            "enemigos.explosion-de-la-lanzadera",
                            "corbetas.veces-un-mecha",
                            "enemigos.cuanto-mayor-es-la-explosion-de-su",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-caja",
                            "enemigos.trozos-de-la-lanzadera",
                            "corbetas.trozos",
                            "enemigos.los-trozos-que-salen-volando-al-romperse",
                        ),
                        [0.0, 200.0],
                        2.0,
                    ),
                    color("color-lanzacohetes", "enemigos.color"),
                ],
            },
            Pagina {
                nombre: "paginas.hangares",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "hangares",
                            "enemigos.hangares-en-la-cubierta",
                            "",
                            "enemigos.dos-en-cada-cubierta",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "reponer-cada",
                            "enemigos.tiempo-por-enemigo",
                            "enemigos.segundos",
                            "enemigos.cada-tantos-segundos-vuelve-uno",
                        ),
                        [0.5, 120.0],
                        0.5,
                    ),
                    barra(
                        (
                            "reponer-desde",
                            "enemigos.reponer-por-debajo",
                            "enemigos.de-los-enemigos",
                            "enemigos.empiezan-cuando-en-la-cubierta",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "escudo-hangares",
                            "hangar.escudo",
                            "enemigos.puntos",
                            "corbetas.solo-lo-gasta-tu-rompescudos",
                        ),
                        [0.0, 1000.0],
                        10.0,
                    ),
                    barra(
                        (
                            "vida-hangares",
                            "hangar.vida",
                            "enemigos.puntos",
                            "enemigos.el-dano-que-aguantan",
                        ),
                        [1.0, 1000.0],
                        1.0,
                    ),
                    barra(
                        (
                            "explosion-hangares",
                            "enemigos.explosion-del-hangar",
                            "corbetas.veces-un-mecha",
                            "enemigos.las-veces-que-la-explosion",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-hangares",
                            "enemigos.trozos-del-hangar",
                            "corbetas.trozos",
                            "enemigos.los-trozos-que-saltan",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    color("color-hangares", "enemigos.color-de-la-puerta"),
                ],
            },
        ],
    },
    Seccion {
        nombre: "setup.corbetas-enemigas",
        paginas: &[
            Pagina {
                nombre: "paginas.todas-las-corbetas",
                foto: Some("corbetas"),
                ajustes: &[
                    con(
                        (
                            "corbetas",
                            "corbetas.corbetas-de-escolta",
                            "",
                            "corbetas.dos-naves-de-escolta",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "activar-corbetas",
                            "corbetas.atacan-despues",
                            "corbetas.de-los-puntos",
                            "corbetas.no-se-mueven-hasta",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "despiertan-corbetas",
                            "corbetas.despiertan-si-las-atacas",
                            "",
                            "corbetas.la-corbeta-que-ataques-antes",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "modelo-corbeta-izquierda",
                            "corbetas.corbeta-izquierda",
                            "",
                            "corbetas.cual-de-los-ocho-modelos",
                        ),
                        CORBETAS,
                    ),
                    con(
                        (
                            "modelo-corbeta-derecha",
                            "corbetas.corbeta-derecha",
                            "",
                            "corbetas.cual-de-los-ocho-modelos-escolta",
                        ),
                        CORBETAS,
                    ),
                    barra(
                        (
                            "altura-corbetas",
                            "corbetas.altura-de-caza",
                            "corbetas.del-techo",
                            "corbetas.lo-mas-alto-que-suben",
                        ),
                        [20.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "encima-corbetas",
                            "corbetas.altura-sobre-ti",
                            "enemigos.huecos",
                            "corbetas.a-cuantos-huecos-por-encima",
                        ),
                        [2.0, 80.0],
                        1.0,
                    ),
                    barra(
                        (
                            "distancia-corbetas",
                            "corbetas.distancia-a-ti",
                            "enemigos.huecos",
                            "corbetas.a-cuantos-huecos-por-delante",
                        ),
                        [5.0, 80.0],
                        1.0,
                    ),
                    barra(
                        (
                            "separacion-corbetas",
                            "corbetas.distancia-de-escolta",
                            "enemigos.huecos",
                            "corbetas.a-cuantos-huecos-del-borde",
                        ),
                        [1.0, 60.0],
                        1.0,
                    ),
                    con(
                        (
                            "cara-a-cara-corbetas",
                            "corbetas.solo-cara-a-cara",
                            "",
                            "corbetas.solo-disparan-si-las-tienes",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "tiempo-frente-corbetas",
                            "corbetas.tiempo-de-frente",
                            "enemigos.segundos",
                            "corbetas.lo-que-atacan",
                        ),
                        [0.0, 60.0],
                        1.0,
                    ),
                    barra(
                        (
                            "tiempo-costado-corbetas",
                            "corbetas.tiempo-de-perfil",
                            "enemigos.segundos",
                            "corbetas.lo-que-pasan-por-delante",
                        ),
                        [0.0, 60.0],
                        1.0,
                    ),
                ],
            },
            corbeta!("Anvil", "anvil"),
            corbeta!("Cyclops", "cyclops"),
            corbeta!("Moray", "moray"),
            corbeta!("Sentinel", "sentinel"),
            corbeta!("Mastiff", "mastiff"),
            corbeta!("Javelin", "javelin"),
            corbeta!("Barracuda", "barracuda"),
            corbeta!("Nautilus", "nautilus"),
        ],
    },
    Seccion {
        nombre: "setup.naves-capitales",
        paginas: &[
            capital!("Daga", "daga"),
            capital!("Martillo", "martillo"),
            capital!("Tridente", "tridente"),
            capital!("Manta", "manta"),
            capital!("Lanza", "lanza"),
        ],
    },
    Seccion {
        nombre: "portada.niveles",
        // Sin ajustes: lo suyo está en los mapas, y se enseña de otra forma.
        paginas: &[Pagina {
            nombre: "general.niveles",
            foto: None,
            ajustes: &[],
        }],
    },
];

fn aerodeslizadores() -> Vec<&'static str> {
    aerodeslizador::MODELOS.map(|m| m.nombre()).to_vec()
}

/// Todos los ajustes. Los que salen en varias páginas, varias veces.
pub fn todos() -> impl Iterator<Item = &'static Ajuste> {
    let paginas = SECCIONES.iter().flat_map(|s| s.paginas);
    paginas.flat_map(|p| p.ajustes)
}

/// Los disparos normales que aguanta el enemigo cuya dureza, vida o blindaje dice un parámetro.
pub fn aguante(nombre: &str, config: &Config) -> Option<usize> {
    if let Some(tipo) = nombre.strip_prefix("dureza-") {
        let tipo = TIPOS.into_iter().find(|t| t.nombre() == tipo)?;
        return Some(tipo.aguanta(caza::Modelo::Dagger, config));
    }
    let suya = ["vida", "blindaje"]
        .iter()
        .find_map(|p| nombre.strip_prefix(p))?;
    let modelo = caza::MODELOS.into_iter().find(|m| m.clave() == suya)?;
    Some(Tipo::Caza.aguanta(modelo, config))
}

/// La configuración que dice un fichero.
pub fn leer(texto: &str) -> Result<Config, String> {
    let mut config = Config::default();
    config.aplicar_fichero(texto)?;
    Ok(config)
}

/// Lo que hay en la configuración de un parámetro, como se escribe en el fichero.
pub fn valor(config: &Config, nombre: &str) -> String {
    match nombre {
        "plantilla" => {
            let mapas = config.mapas.iter().map(|m| match m.as_str() {
                "" => "ninguna",
                m => m,
            });
            mapas.collect::<Vec<_>>().join(",")
        }
        _ => config.valor(nombre).unwrap_or_default(),
    }
}

/// Los parámetros que no valen lo mismo en dos configuraciones, y lo que valen en la segunda.
pub fn cambios(antes: &Config, ahora: &Config) -> Vec<(&'static str, String)> {
    let mut cambios = Vec::new();
    for ajuste in todos() {
        let nuevo = valor(ahora, ajuste.nombre);
        if nuevo != valor(antes, ajuste.nombre) && !cambios.iter().any(|(n, _)| *n == ajuste.nombre)
        {
            cambios.push((ajuste.nombre, nuevo));
        }
    }
    cambios
}

/// El texto de un fichero con unos cambios. Lo demás, con sus comentarios, se queda como está.
pub fn escribir(texto: &str, cambios: &[(&'static str, String)]) -> Result<String, String> {
    if cambios.is_empty() {
        return Ok(texto.to_owned());
    }
    let mut lineas: Vec<String> = texto.lines().map(str::to_owned).collect();
    for (nombre, valor) in cambios {
        for linea in &mut lineas {
            let es = |n: &str| n.trim().eq_ignore_ascii_case(nombre);
            if (linea.split_once('=')).is_some_and(|(n, _)| es(n)) {
                *linea = format!("{nombre} = {valor}");
            }
        }
    }
    // Lo que no estaba, o lo que otra línea de más abajo cambia, va al final.
    let escrita = leer(&lineas.join("\n"))?;
    let faltan = (cambios.iter()).filter(|(nombre, v)| valor(&escrita, nombre) != *v);
    lineas.extend(faltan.map(|(nombre, v)| format!("{nombre} = {v}")));
    Ok(lineas.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    const DE_SERIE: &str = include_str!("../ultrawing.conf");

    #[test]
    fn todo_lo_que_se_puede_elegir_en_una_lista_lo_entiende_la_configuracion() {
        for ajuste in todos() {
            let Control::Lista(nombres) = &ajuste.control else {
                continue;
            };
            for (escrito, _) in *nombres {
                let mut config = Config::default();
                assert_eq!(config.aplicar(ajuste.nombre, escrito), Ok(()));
                assert_eq!(valor(&config, ajuste.nombre), *escrito, "{}", ajuste.nombre);
            }
        }
    }

    #[test]
    fn las_filas_de_cada_pagina_no_llegan_a_los_botones() {
        // Las que caben. Las páginas con huecos para armas tienen su propia prueba.
        for pagina in SECCIONES.iter().flat_map(|s| s.paginas) {
            let con_huecos = (pagina.ajustes.iter()).any(|a| {
                (a.nombre.starts_with("arma") && a.nombre != "armas-avanzadas")
                    || a.nombre == "cohetes-salva"
            });
            let filas = match pagina.foto {
                // Por pestañas.
                Some(foto) if foto.starts_with("corbeta-") => {
                    let en = |cual| {
                        let suyos = (pagina.ajustes.iter())
                            .filter(|a| pestana_de_corbeta(a.nombre) == cual);
                        suyos.count() + 2
                    };
                    (0..3).map(en).max().unwrap()
                }
                _ => pagina.ajustes.len(),
            };
            assert!(con_huecos || filas <= 16, "{}: {filas}", pagina.nombre);
        }
    }

    #[test]
    fn las_barras_tienen_los_limites_del_fichero() {
        for ajuste in todos() {
            let mut config = Config::default();
            let Control::Barra(barra) = ajuste.control else {
                let ahora = valor(&config, ajuste.nombre);
                config.aplicar(ajuste.nombre, &ahora).unwrap();
                continue;
            };
            let nombre = ajuste.nombre;
            for n in [barra.min, barra.max] {
                config.aplicar(nombre, &n.to_string()).unwrap();
                assert_eq!(valor(&config, nombre), n.to_string());
                assert_eq!(barra.valor(barra.visto(n)), n, "{nombre}");
            }
            // De las Torres el fichero admite más, pero solo caben diez.
            let mayor = if ["ortoedros", "lanzacohetes"].contains(&nombre) {
                50.0
            } else {
                barra.max
            };
            for n in [barra.min - 0.01, mayor + 1.0] {
                assert!(config.aplicar(nombre, &n.to_string()).is_err(), "{nombre}");
            }
            // Vale cualquier sitio de la barra, y se vuelve a él.
            for i in 0..=200 {
                let n = barra.en(i as f32 / 200.0);
                config.aplicar(nombre, &n.to_string()).unwrap();
                let otra = barra.en(barra.parte(barra.visto(n)));
                assert!((otra - n).abs() <= 1e-3, "{nombre}: {n} {otra}");
            }
            // Paso a paso se llega de un extremo al otro.
            let [desde, hasta] = barra.extremos();
            let mut visto = desde;
            for _ in 0..100_000 {
                let nuevo = barra.visto(barra.siguiente(visto, 1.0));
                if nuevo <= visto {
                    break;
                }
                visto = nuevo;
            }
            assert_eq!(visto, hasta, "{nombre}");
        }
    }

    #[test]
    fn al_escribir_se_queda_todo_lo_demas() {
        let antes = leer(DE_SERIE).unwrap();
        assert_eq!(escribir(DE_SERIE, &[]).unwrap(), DE_SERIE);
        let mut ahora = antes.clone();
        for (nombre, v) in [
            ("tanques", "13"),
            ("color-claw", "morado"),
            ("vision-dagger", "9"),
        ] {
            ahora.aplicar(nombre, v).unwrap();
        }
        let cambios = cambios(&antes, &ahora);
        assert_eq!(cambios.len(), 3);
        let texto = escribir(DE_SERIE, &cambios).unwrap();
        assert_eq!(format!("{:?}", leer(&texto).unwrap()), format!("{ahora:?}"));
        let distintas = DE_SERIE.lines().zip(texto.lines()).filter(|(a, b)| a != b);
        assert_eq!(distintas.count(), 3);
        assert_eq!(texto.lines().count(), DE_SERIE.lines().count());
    }

    #[test]
    fn lo_que_no_estaba_o_se_dice_dos_veces_va_al_final() {
        // El segundo cambia lo que dice el primero.
        let fichero = "# hola\nvision-tanques = 3\nvision-enemigos = 10\nGODMODE = 1";
        let antes = leer(fichero).unwrap();
        let mut ahora = antes.clone();
        for (nombre, v) in [("vision-tanques", "20"), ("vidas", "7"), ("godMode", "0")] {
            ahora.aplicar(nombre, v).unwrap();
        }
        let texto = escribir(fichero, &cambios(&antes, &ahora)).unwrap();
        assert_eq!(format!("{:?}", leer(&texto).unwrap()), format!("{ahora:?}"));
        assert!(texto.starts_with("# hola\n") && texto.contains("\ngodMode = 0\n"));
        // De vacío también, y un fichero con un error no se toca.
        assert_eq!(
            escribir("", &[("vidas", "4".into())]).unwrap(),
            "vidas = 4\n"
        );
        assert!(escribir("nada = 1", &[("vidas", "4".into())]).is_err());
    }
}
