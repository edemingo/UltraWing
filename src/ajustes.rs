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
    let ayuda = "Click a colour. The file also takes any RRGGBB code.";
    con((nombre, titulo, "", ayuda), Control::Color)
}

const ALERTA: Ajuste = barra(
    (
        "alerta-enemigos",
        "Alert time",
        "seconds, all enemies",
        "How long they stay under cover after being hit by someone they can't see. With 0 they never hide.",
    ),
    [0.0, 120.0],
    1.0,
);
const ATACANTES: Ajuste = barra(
    (
        "atacantes",
        "Shooting at once",
        "mechas and fighters",
        "How many mechas and fighters, together, can shoot at you at the same time. The others wait for their turn.",
    ),
    [0.0, 300.0],
    1.0,
);

const FRENTE_NAVE: Ajuste = barra(
    (
        "frente-nave",
        "Your front",
        "degrees",
        "Enemies only shoot at you when they are inside this angle in front of your ship. At 360 they shoot from anywhere.",
    ),
    [20.0, 360.0],
    5.0,
);
const FRENTE_ENEMIGOS: Ajuste = barra(
    (
        "frente-enemigos",
        "Their front",
        "degrees",
        "Enemies only shoot at you when you are inside this angle in front of them. At 360 it doesn't matter where they face.",
    ),
    [20.0, 360.0],
    5.0,
);

const SEPARACION: Ajuste = barra(
    (
        "separacion-enemigos",
        "Distance",
        "ship lengths",
        "The gap enemies of any kind keep between each other and with you, in lengths of the bigger ship. At 0 they only try not to touch.",
    ),
    [0.0, 6.0],
    0.5,
);

const MULTIPLICADOR: &str = "Multiplies the number of them in every level: at 200 % there are twice as many. The levels keep getting harder.";
const CUANTOS: &str = "How many there are when the level doesn't say. To change the game's levels, use the multiplier.";
const DUREZA: &str =
    "How much each plate resists: at 3, it takes three times as much damage to destroy them.";
const RAPIDEZ: &str = "How fast they move, compared to the enemy base speed of GENERAL › Game.";
const VISION: &str = "How far they can see you.";
const ESPERA: &str = "The time each one needs between two shots.";

const NAVE_CAPITAL: Ajuste = con(
    (
        "nave-capital",
        "Ships in the levels",
        "",
        "One of each: every level has a different ship, in this order: Daga, Martillo, Tridente, Manta and Lanza. Or the same one in all of them. Random: drawn in each game, without repeating any until all five are out.",
    ),
    Control::Lista(&[
        ("Variadas", "One of each"),
        ("Daga", "Always Daga"),
        ("Martillo", "Always Martillo"),
        ("Tridente", "Always Tridente"),
        ("Manta", "Always Manta"),
        ("Lanza", "Always Lanza"),
        ("Aleatoria", "Random"),
    ]),
);

/// Los modelos de una corbeta.
const CORBETAS: Control = Control::Lista(&[
    ("Azar", "Random"),
    ("Anvil", "Anvil"),
    ("Cyclops", "Cyclops"),
    ("Moray", "Moray"),
    ("Sentinel", "Sentinel"),
    ("Mastiff", "Mastiff"),
    ("Javelin", "Javelin"),
    ("Barracuda", "Barracuda"),
    ("Nautilus", "Nautilus"),
]);

const DEFENSA: &str = "How many of them defend this ship, in every level where it appears. At \"Level\", as many as the level says.";
const VIDA_PUNTOS: &str = "The damage each strategic point of this ship can take. At \"Level\", the same as in GENERAL › Game.";
const VIDA_LUCES: &str =
    "The damage each light of its bridge can take. At \"Level\", the same as in GENERAL › Game.";

const ESPERA_DE_TANQUE: &str = "The seconds from one shot of the cannon to the burst, and from the burst to the next shot of the cannon.";
const RAFAGA: &str = "The weapon it fires in bursts, one between every two shots of the main one.";
const TIROS_DE_RAFAGA: &str = "The shots of each burst.";
const RITMO_DE_RAFAGA: &str = "The seconds between two shots of the same burst.";

/// La página de una nave capital: su nombre, y como acaban los de sus parámetros.
macro_rules! capital {
    ($nombre:literal, $clave:literal) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("capital-", $clave)),
            ajustes: &[
                NAVE_CAPITAL,
                barra(
                    (concat!("helicopteros-", $clave), "Hovercraft", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("tanques-", $clave), "Mechas", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("ligeros-", $clave), "Light mechas", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("bipedos-", $clave), "Biped tanks", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("acorazados-", $clave), "Heavy bipeds", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("cazas-", $clave), "Fighters", "", DEFENSA),
                    [-1.0, 50.0],
                    1.0,
                ),
                barra(
                    (concat!("ortoedros-", $clave), "Towers", "", DEFENSA),
                    [-1.0, 10.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("lanzacohetes-", $clave),
                        "Rocket towers",
                        "",
                        DEFENSA,
                    ),
                    [-1.0, 10.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("vida-puntos-", $clave),
                        "Strategic point toughness",
                        "",
                        VIDA_PUNTOS,
                    ),
                    [0.0, 500.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("vida-luces-", $clave),
                        "Bridge toughness",
                        "each light",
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
        "Ship already picked",
        "",
        "The one picked when you press START. There you can choose another one for each game.",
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

const DANO_ARMA: &str = "Damage of each projectile. A triGun shot fires three.";
const MAXIMO: &str = "Shots in a full bar.";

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
                    "Shield",
                    "points",
                    $escudo,
                ),
                [0.0, 200.0],
                1.0,
            ),
            $($otros,)*
            con(
                (
                    concat!("arma-", $clave),
                    "Main weapon",
                    "",
                    "The one that does damage.",
                ),
                Control::Armas,
            ),
            con(
                (
                    concat!("auxiliares-", $clave),
                    "Auxiliaries",
                    "",
                    "Each shot is from a single weapon: having more doesn't make them shoot more.",
                ),
                Control::Auxiliares,
            ),
            barra(
                (
                    concat!("dano-rompescudos-", $clave),
                    "Shield damage",
                    "points per hit",
                    "What each hit takes from your shield. It never takes life.",
                ),
                [1.0, 50.0],
                1.0,
            ),
            barra(
                (concat!("dano-", $clave), "Damage", "per shot", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-rapida-", $clave), "Damage", "per shot", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-tridente-", $clave), "Damage", "per projectile", DANO_ENEMIGO),
                [0.0, 20.0],
                1.0,
            ),
            barra(
                (concat!("dano-canon-", $clave), "Damage", "per shot", DANO_ENEMIGO),
                [0.0, 50.0],
                1.0,
            ),
            barra(
                (
                    "freno-helicopteros",
                    "Slowdown per shot",
                    "%, all enemies",
                    "Their shots slow you down. Several add up, to 70 % at most.",
                ),
                [0.0, 100.0],
                1.0,
            ),
            barra(
                (
                    "tiempo-freno",
                    "Slowdown time",
                    "seconds, all enemies",
                    "How long each slowdown lasts.",
                ),
                [0.1, 60.0],
                0.5,
            ),
            $($final,)*
        ]
    };
}

const ESCUDO_ENEMIGO: &str =
    "While it is up they lose no plates. It doesn't come back. With 0, they have none.";

/// La página de un caza: su nombre, y como acaban los de sus parámetros.
macro_rules! caza {
    ($nombre:literal, $clave:literal) => {
        Pagina {
            nombre: $nombre,
            foto: Some(concat!("caza-", $clave)),
            ajustes: combate!(
                $clave,
                "While it is up it loses no life. With 0, it has none.",
                [barra(
                    (
                        concat!("regeneracion-", $clave),
                        "Regeneration",
                        "points per second",
                        "How fast its shield comes back on its own. With 0, never.",
                    ),
                    [0.0, 50.0],
                    0.1,
                )],
                [
                    barra(
                        (
                            "multiplicador-cazas",
                            "Multiplier",
                            "%, all fighters",
                            MULTIPLICADOR,
                        ),
                        [0.0, 300.0],
                        10.0,
                    ),
                    barra(
                        ("cazas", "How many", "all fighters", CUANTOS),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("proporcion-", $clave),
                            "Share",
                            "of each kind of fighter",
                            "The three kinds come out mixed. With 2 here and 1 in the others, there are twice as many of this one. With 0, none.",
                        ),
                        [0.0, 10.0],
                        1.0,
                    ),
                    rapidez(
                        (concat!("lentitud-", $clave), "Speed", "% of the base", RAPIDEZ),
                        90.0,
                    ),
                    rapidez(
                        (
                            concat!("lentitud-persecucion-", $clave),
                            "Chase speed",
                            "% of the base",
                            "How fast it comes after you once it has seen you.",
                        ),
                        90.0,
                    ),
                    barra(
                        (concat!("vision-", $clave), "Sight", "cells", VISION),
                        [1.0, 50.0],
                        1.0,
                    ),
                    ALERTA,
                    SEPARACION,
                    color(concat!("color-", $clave), "Hull colour"),
                    color(concat!("color-disparos-", $clave), "Shots colour"),
                    barra(
                        (
                            concat!("vida-", $clave),
                            "Life",
                            "points",
                            "The damage it can take before running out of life. The next hit destroys it.",
                        ),
                        [1.0, 600.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("blindaje-", $clave),
                            "Armour",
                            "% of each hit",
                            "The part of the damage of each hit that it stops. At 50, it lasts twice as long.",
                        ),
                        [0.0, 90.0],
                        5.0,
                    ),
                ],
                [
                    barra(
                        (
                            concat!("espera-", $clave),
                            "Time between shots",
                            "seconds",
                            "The time it needs between two shots, whatever the weapon.",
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
                            "Life",
                            "points",
                            "Damage they take once the shield is down.",
                        ),
                        [1.0, 1000.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("blindaje-", $clave),
                            "Armour",
                            "% of the damage",
                            "The share of every hit that their armour stops.",
                        ),
                        [0.0, 90.0],
                        5.0,
                    ),
                    barra(
                        (
                            concat!("escudo-", $clave),
                            "Shield",
                            "points",
                            "Only your shield breaker wears it down. Until it falls, nothing else hurts them.",
                        ),
                        [0.0, 1000.0],
                        10.0,
                    ),
                    barra(
                        (
                            concat!("tamano-", $clave),
                            "Size",
                            "times your ship",
                            "How many times bigger than your ships they are.",
                        ),
                        [2.0, 20.0],
                        0.5,
                    ),
                    barra(
                        (
                            concat!("velocidad-", $clave),
                            "Flight speed",
                            "cells/s",
                            "How fast they fly.",
                        ),
                        [1.0, 20.0],
                        0.5,
                    ),
                    barra(
                        (
                            concat!("explosion-", $clave),
                            "Corvette blast",
                            "times a mecha",
                            "How much bigger the explosion of a corvette is than the one of a mecha.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("trozos-", $clave),
                            "Corvette debris",
                            "pieces",
                            "Pieces that fly off when a corvette explodes. The fewer there are, the bigger they get.",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    barra(
                        (
                            concat!("alcance-", $clave),
                            "Attack range",
                            "cells",
                            "How far away from you they start shooting.",
                        ),
                        [20.0, 200.0],
                        5.0,
                    ),
                    barra(
                        (
                            concat!("correccion-", $clave),
                            "Aim ahead",
                            "%",
                            "How much of what you are about to do they count on. For the rockets too.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            concat!("canones-", $clave),
                            "Nose guns",
                            "guns",
                            "How many of the four guns on the nose it carries. They all fire at once.",
                        ),
                        [0.0, 4.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("dano-", $clave),
                            "Cannon damage",
                            "points",
                            "What the four front cannons do together, if you have no shield left.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("dano-rompescudos-", $clave),
                            "Cannons against shields",
                            "points",
                            "What the four of them take from your shield while it lasts.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("cadencia-", $clave),
                            "Cannon rate",
                            "shots/s",
                            "Volleys of the four cannons in a second.",
                        ),
                        [0.1, 10.0],
                        0.1,
                    ),
                    barra(
                        (
                            concat!("velocidad-disparos-", $clave),
                            "Shot speed",
                            "cells/s",
                            "How fast the shots of their cannons fly.",
                        ),
                        [5.0, 60.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("lanzaderas-", $clave),
                            "Rocket launchers",
                            "launchers",
                            "How many of the two launchers on its back it carries.",
                        ),
                        [0.0, 2.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("cohetes-", $clave),
                            "Rockets per launcher",
                            "rockets",
                            "Rockets each of its two launchers fires in a row. At 0 they carry none.",
                        ),
                        [0.0, 6.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("dano-cohetes-", $clave),
                            "Rocket damage",
                            "points",
                            "What each rocket does, if you have no shield left.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("escudo-cohetes-", $clave),
                            "Rockets against shields",
                            "points",
                            "What each rocket takes from your shield.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("ritmo-cohetes-", $clave),
                            "Time between rockets",
                            "seconds",
                            "The time between two rockets of the same launcher.",
                        ),
                        [0.05, 2.0],
                        0.05,
                    ),
                    barra(
                        (
                            concat!("recarga-cohetes-", $clave),
                            "Launcher reload",
                            "seconds",
                            "The time an empty launcher needs to fill up.",
                        ),
                        [0.5, 60.0],
                        0.5,
                    ),
                    barra(
                        (
                            concat!("velocidad-cohetes-", $clave),
                            "Rocket speed",
                            "cells/s",
                            "How fast their rockets fly.",
                        ),
                        [2.0, 40.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("torretas-", $clave),
                            "Side turrets",
                            "turrets",
                            "How many of the four turrets on its sides it carries, with two guns each. First the front ones.",
                        ),
                        [0.0, 4.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("cupulas-", $clave),
                            "Domes",
                            "turrets",
                            "The turrets with three guns in the middle of the ship: with one, only the upper one.",
                        ),
                        [0.0, 2.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("dano-torretas-", $clave),
                            "Turret damage",
                            "",
                            "What all the guns of one turret do together, if you have no shield left.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("escudo-torretas-", $clave),
                            "Turrets against shields",
                            "",
                            "What they take together from your shield while it lasts.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            concat!("cadencia-torretas-", $clave),
                            "Turret rate",
                            "shots/s",
                            "Volleys of each turret in a second.",
                        ),
                        [0.1, 10.0],
                        0.1,
                    ),
                    barra(
                        (
                            concat!("giro-torretas-", $clave),
                            "Turret turning",
                            "degrees/s",
                            "How fast they turn to follow you.",
                        ),
                        [10.0, 360.0],
                        10.0,
                    ),
                    color(concat!("color-", $clave), "Hull colour"),
                    color(concat!("color-adorno-", $clave), "Stripe colour"),
                    color(concat!("color-disparos-", $clave), "Shot colour"),
                    color(concat!("color-motores-", $clave), "Engine colour"),
            ],
        }
    };
}

const DANO_ENEMIGO: &str = "Life each of their shots takes from your ship, before its armour.";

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
                        "Speed",
                        "cells per second",
                        $velocidad,
                    ),
                    [1.0, 15.0],
                    0.25,
                ),
                barra(
                    (
                        concat!("vida-", $clave),
                        "Life",
                        "points",
                        "The damage it can take before running out of life. The next hit destroys it.",
                    ),
                    [1.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("blindaje-", $clave),
                        "Armour",
                        "% of each hit",
                        "The part of the damage of each hit that it stops. At 50, your ship lasts twice as long.",
                    ),
                    [0.0, 90.0],
                    5.0,
                ),
                barra(
                    (
                        concat!("escudo-", $clave),
                        "Shield",
                        "points",
                        "While it is up you lose no life. With 0, the ship has none.",
                    ),
                    [0.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("regeneracion-", $clave),
                        "Regeneration",
                        "points per second",
                        "How fast the shield comes back on its own. With 0, not until your next life.",
                    ),
                    [0.0, 50.0],
                    0.1,
                ),
                con(
                    (
                        concat!("armas-", $clave),
                        "Main weapons",
                        "",
                        "Click on it or drag it to a slot. Each weapon, only once.",
                    ),
                    Control::Armas,
                ),
                con(
                    (
                        concat!("auxiliares-", $clave),
                        "Auxiliaries",
                        "",
                        "Pick one with E, and fire it with the right button, without putting the main weapon away.",
                    ),
                    Control::Auxiliares,
                ),
                barra(
                    (
                        concat!("dano-rompescudos-", $clave),
                        "Shield damage",
                        "points per hit",
                        "What each hit takes from the shield of an enemy. It never takes life.",
                    ),
                    [1.0, 50.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-rompescudos-", $clave),
                        "Fire rate",
                        "per second",
                        "How fast you can fire them.",
                    ),
                    [0.2, 20.0],
                    0.2,
                ),
                barra(
                    (
                        concat!("maximo-rompescudos-", $clave),
                        "Capacity",
                        "shots",
                        MAXIMO,
                    ),
                    [1.0, 99.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-", $clave),
                        "Damage",
                        "per shot",
                        "Damage of each shot of the normal weapon, the Blaster.",
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("cadencia-", $clave),
                        "Fire rate",
                        "per second",
                        "With the normal weapon, while its bar lasts.",
                    ),
                    [0.5, 20.0],
                    0.5,
                ),
                barra(
                    (
                        concat!("dano-rapida-", $clave),
                        "Damage",
                        "per shot",
                        DANO_ARMA,
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-rapida-", $clave),
                        "Capacity",
                        "shots",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-tridente-", $clave),
                        "Damage",
                        "each of the three",
                        DANO_ARMA,
                    ),
                    [1.0, 20.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-tridente-", $clave),
                        "Capacity",
                        "shots",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-canon-", $clave),
                        "Damage",
                        "per shot",
                        DANO_ARMA,
                    ),
                    [1.0, 200.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("maximo-canon-", $clave),
                        "Capacity",
                        "shots",
                        MAXIMO,
                    ),
                    [1.0, 999.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("bombas-", $clave),
                        "Capacity",
                        "bombs",
                        "How many it carries. They come back on their own.",
                    ),
                    [1.0, 99.0],
                    1.0,
                ),
                barra(
                    (
                        concat!("dano-bombas-", $clave),
                        "Damage",
                        "each bomb",
                        "Taken from every enemy the blast reaches.",
                    ),
                    [1.0, 100.0],
                    1.0,
                ),
                rapidez(
                        (
                            concat!("recarga-lenta-armas-", $clave),
                            "Recharge, the others",
                            "% of the fire rate",
                            "How fast the bars of all the weapons but the Blaster fill up again.",
                        ),
                        99.0,
                    ),
                con(
                        (
                            concat!("dano-entero-", $clave),
                            "Full damage per cannon",
                            "",
                            "Every cannon of the ship fires at once. Off, they share the damage of the shot. On, each projectile does all of it: a ship with four cannons hits four times as hard.",
                        ),
                        Control::Interruptor,
                    ),
                barra(
                        (
                            concat!("disparos-", $clave),
                            "Capacity",
                            "shots",
                            "Shots in a full bar.",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                rapidez(
                        (
                            concat!("recarga-lenta-", $clave),
                            "Recharge",
                            "% of the fire rate",
                            "How fast its bar fills up again.",
                        ),
                        95.0,
                    ),
                barra(
                        (
                            concat!("cadencia-rapida-", $clave),
                            "Fire rate",
                            "per second",
                            "How fast it shoots.",
                        ),
                        [0.5, 20.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("cadencia-tridente-", $clave),
                            "Fire rate",
                            "per second",
                            "How fast it shoots.",
                        ),
                        [0.5, 20.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("cadencia-canon-", $clave),
                            "Fire rate",
                            "per second",
                            "How fast it shoots.",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("cadencia-bombas-", $clave),
                            "Drop rate",
                            "per second",
                            "How fast you can drop them.",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("alcance-bombas-", $clave),
                            "Blast reach",
                            "mecha widths",
                            "How far the blast goes from where the bomb lands.",
                        ),
                        [0.5, 10.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("ralentizadores-", $clave),
                            "Capacity",
                            "shots",
                            "Shots that do no damage, but slow enemies down.",
                        ),
                        [1.0, 99.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("cadencia-ralentizador-", $clave),
                            "Fire rate",
                            "per second",
                            "How fast you can fire them.",
                        ),
                        [0.2, 20.0],
                        0.2,
                    ),
                barra(
                        (
                            concat!("freno-enemigos-", $clave),
                            "Slowdown per shot",
                            "%",
                            "How much slower the enemy moves, turns and shoots. Several add up, to 70 % at most.",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("tiempo-freno-enemigos-", $clave),
                            "Slowdown time",
                            "seconds",
                            "How long each slowdown lasts.",
                        ),
                        [0.1, 60.0],
                        0.5,
                    ),
                barra(
                        (concat!("vidas-", $clave), "Lives", "", "Lives in each level."),
                        [1.0, 99.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("proteccion-", $clave),
                            "Start protection",
                            "seconds",
                            "When you appear, nobody sees you or hurts you for this long.",
                        ),
                        [0.0, 30.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("dano-choque-", $clave),
                            "Crash damage",
                            "points",
                            "What hitting a wall or an enemy costs you, before the armour.",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("chispas-choque-", $clave),
                            "Sparks",
                            "%",
                            $chispas,
                        ),
                        [0.0, 300.0],
                        10.0,
                    ),
                barra(
                        (
                            concat!("empuje-", $clave),
                            "Crash push",
                            "",
                            "How hard hitting an enemy pushes you away.",
                        ),
                        [0.0, 5.0],
                        0.1,
                    ),
                barra(
                        (
                            concat!("espera-curacion-", $clave),
                            "Time to start healing",
                            "seconds",
                            "Without being hurt, before life comes back.",
                        ),
                        [0.0, 600.0],
                        1.0,
                    ),
                barra(
                        (
                            concat!("ritmo-curacion-", $clave),
                            "Time per point",
                            "seconds",
                            "How long each point of life takes to come back.",
                        ),
                        [0.1, 600.0],
                        0.1,
                    ),
                barra(
                        (
                            concat!("turbo-", $clave),
                            "Boost time",
                            "seconds",
                            $dura,
                        ),
                        [0.0, 30.0],
                        0.5,
                    ),
                barra(
                        (
                            concat!("velocidad-turbo-", $clave),
                            "Boost speed",
                            $corre.0,
                            $corre.1,
                        ),
                        [100.0, 300.0],
                        10.0,
                    ),
                barra(
                        (
                            concat!("recarga-turbo-", $clave),
                            "Boost recharge",
                            "seconds per second",
                            $recarga,
                        ),
                        [0.0, 20.0],
                        0.1,
                    ),
                $($mas,)*
                barra(
                        (
                            concat!("estela-", $clave),
                            "Trail",
                            "seconds",
                            $estela,
                        ),
                        [0.0, 3.0],
                        0.05,
                    ),
                color(concat!("color-", $clave), $color),
                color(concat!("color-aristas-", $clave), "Edge colour"),
                barra(
                    (
                        concat!("ancho-aristas-", $clave),
                        "Edge width",
                        "",
                        "How thick the lines along its edges are. At 0 there are none.",
                    ),
                    [0.0, 12.0],
                    0.25,
                ),
                barra(
                    (
                        concat!("brillo-aristas-", $clave),
                        "Edge brightness",
                        "%",
                        "How bright the lines along its edges are. Above 100 they glow.",
                    ),
                    [0.0, 200.0],
                    5.0,
                ),
                color(concat!("color-disparos-", $clave), "Shots colour"),
                color(concat!("color-turbo-", $clave), "Boost bar colour"),
                color(concat!("color-rompescudos-", $clave), "Shield breaker colour"),
                color(concat!("color-ralentizador-", $clave), "Slowdown colour"),
            ],
        }
    };
}

macro_rules! nave {
    ($nombre:literal, $clave:literal) => {
        jugador!(
            $nombre,
            $clave,
            "Without speeding up or slowing down. The speed of the enemies doesn't depend on it.",
            "How many sparks fly off your ship where it touches the hull, the floor or a wall. At 0 there are none.",
            "How long a full boost lasts while you hold the space bar. At 0 there is no boost.",
            (
                "% of the top speed",
                "At 200 the ship flies twice as fast as when it speeds up."
            ),
            "How long each second of boost you use takes to come back.",
            "How long the trail your wings leave in the air lasts. At 0 there is none.",
            "Ship colour",
            []
        )
    };
}

macro_rules! mecha {
    ($nombre:literal, $clave:literal) => {
        jugador!(
            $nombre,
            $clave,
            "How fast it walks. The speed of the enemies doesn't depend on it.",
            "How many sparks fly off its feet when it lands hard. At 0 there are none.",
            "How long the repulsors on its back push while you hold the space bar. At 0 it can't fly.",
            (
                "% of its walking speed",
                "How fast it slides over the surface with its repulsors. At 200, twice as fast as it walks."
            ),
            "How long each second of repulsors you use takes to come back.",
            "How long the trail of its repulsors lasts. At 0 there is none.",
            "Mecha colour",
            [barra(
                (
                    concat!("salto-", $clave),
                    "Jump height",
                    "cells",
                    "How high its repulsors can lift it above the place it takes off from. The low buildings are 7 cells high.",
                ),
                [1.0, 20.0],
                0.5,
            )]
        )
    };
}

pub const SECCIONES: &[Seccion] = &[
    Seccion {
        nombre: "GENERAL",
        paginas: &[
            Pagina {
                nombre: "Board",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "plantilla",
                            "Levels",
                            "",
                            "The levels to play. A random maze is different every time and uses the size, buildings and walls of this page.",
                        ),
                        Control::Niveles,
                    ),
                    barra(
                        (
                            "horizontales",
                            "Width",
                            "cells",
                            "Cells of the deck, from side to side.",
                        ),
                        [3.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "verticales",
                            "Length",
                            "cells",
                            "Cells of the deck, from the bow to the stern. In the game's levels it is four times the width.",
                        ),
                        [3.0, 400.0],
                        1.0,
                    ),
                    barra(
                        (
                            "edificios",
                            "Buildings",
                            "random maze",
                            "Buildings in a random maze, each one with a tunnel. If they don't all fit, there are fewer.",
                        ),
                        [0.0, 40.0],
                        1.0,
                    ),
                    barra(
                        (
                            "bloqueados",
                            "Walls",
                            "random maze",
                            "Cells with a wall in a random maze. They never close off any area.",
                        ),
                        [0.0, 9999.0],
                        1.0,
                    ),
                    Ajuste {
                        nombre: "altura-bloques",
                        titulo: "Building height",
                        unidad: "cells",
                        control: Control::Barra(Barra {
                            min: 1.5,
                            max: 20.0,
                            paso: 0.4,
                            escala: 0.8,
                            al_reves: false,
                        }),
                        ayuda: "How tall the buildings are, in every level.",
                    },
                    barra(
                        (
                            "altura-muros",
                            "Wall height",
                            "cells",
                            "How tall the walls are, in every level.",
                        ),
                        [0.8, 12.0],
                        0.2,
                    ),
                    barra(
                        (
                            "altura-tuneles",
                            "Tunnel height",
                            "cells",
                            "How tall the tunnels are inside. Low tunnels are harder to fly through.",
                        ),
                        [1.5, 6.0],
                        0.1,
                    ),
                    con(
                        (
                            "con-obstaculos",
                            "Low obstacles",
                            "",
                            "Puts the low fences of the levels, and those of the random maze.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "obstaculos",
                            "Obstacles",
                            "random maze",
                            "Low fences in a random maze. They need low obstacles switched on.",
                        ),
                        [0.0, 9999.0],
                        1.0,
                    ),
                    barra(
                        (
                            "altura-obstaculos",
                            "Obstacle height",
                            "cells",
                            "How tall the low obstacles are.",
                        ),
                        [0.05, 0.4],
                        0.05,
                    ),
                    barra(
                        (
                            "dianas",
                            "Practice targets",
                            "",
                            "Targets spread around the board. They only count to win when there are no enemies.",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "Game",
                foto: None,
                ajustes: &[
                    NAVE,
                    con(
                        (
                            "armas-avanzadas",
                            "Advanced weapons",
                            "",
                            "Off, the left button shoots and the right one shoots at shields, with the same weapon. On, the ships also carry auxiliary weapons, which are chosen apart.",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "objetivos",
                            "Attack the ship",
                            "",
                            "Win by destroying the strategic points and the bridge. Switched off, by destroying all the enemies.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "vida-puntos",
                            "Strategic point life",
                            "points",
                            "Damage each strategic point takes. They feed the shield of the bridge.",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vida-luces",
                            "Bridge light life",
                            "points",
                            "Damage each light of the bridge takes, once its shield is down.",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "explosion-puntos",
                            "Strategic point blast",
                            "times a mecha",
                            "How much bigger the explosion of a strategic point is than the one of a mecha.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "rotura-puntos",
                            "Blast damage",
                            "% of the point",
                            "How much of the strategic point is blown up, from the top. At 0 it stays standing.",
                        ),
                        [0.0, 90.0],
                        5.0,
                    ),
                    barra(
                        (
                            "trozos-puntos",
                            "Blast debris",
                            "pieces",
                            "Pieces of the strategic point that fly off when it explodes. The fewer there are, the bigger they get.",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    FRENTE_NAVE,
                    FRENTE_ENEMIGOS,
                    barra(
                        (
                            "velocidad-enemigos",
                            "Enemy base speed",
                            "cells per second",
                            "The speed of each enemy is a percentage of this one: it is the Arrow's, whatever ship you fly.",
                        ),
                        [1.0, 15.0],
                        0.25,
                    ),
                    barra(
                        (
                            "radar",
                            "Radar range",
                            "cells",
                            "Enemies further away are shown on its edge. With 0 there is no radar.",
                        ),
                        [0.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ayudas",
                            "Power-ups",
                            "per level",
                            "Targets with health or a weapon inside that appear in each level.",
                        ),
                        [0.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ayudas-a-la-vez",
                            "Power-ups at once",
                            "",
                            "How many can be waiting at the same time.",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "espera-ayudas",
                            "Time between power-ups",
                            "seconds",
                            "More or less, from one to the next.",
                        ),
                        [1.0, 600.0],
                        1.0,
                    ),
                    barra(
                        (
                            "caras-salud",
                            "Health power-up",
                            "points",
                            "Life that health gives back to your ship.",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "Controls",
                foto: None,
                ajustes: &[
                    barra(
                        (
                            "sensibilidad",
                            "Mouse speed",
                            "",
                            "How fast the sight moves with the mouse.",
                        ),
                        [0.1, 10.0],
                        0.1,
                    ),
                    barra(
                        ("volumen", "Volume", "%", "With 0 there is no sound."),
                        [0.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "apertura",
                            "Camera angle",
                            "degrees",
                            "How wide the view starts. The mouse wheel changes it while you play.",
                        ),
                        [55.0, 100.0],
                        1.0,
                    ),
                    con(
                        (
                            "pantalla-completa",
                            "Full Screen",
                            "",
                            "The game takes up the whole screen. Off, it plays in a maximized window. It changes right away; save it to start like this.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "ancho",
                            "Window width",
                            "pixels",
                            "Size of the game window when it is not maximized or in full screen.",
                        ),
                        [480.0, 7680.0],
                        10.0,
                    ),
                    barra(
                        (
                            "alto",
                            "Window height",
                            "pixels",
                            "Size of the game window when it is not maximized or in full screen.",
                        ),
                        [360.0, 4320.0],
                        10.0,
                    ),
                    barra(
                        (
                            "cuadritos",
                            "Floor light detail",
                            "",
                            "The higher, the smoother the light on the floor. Lower it if the game runs slowly.",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "tamano-circulos",
                            "Radar and status size",
                            "%",
                            "The size of the two circles at the bottom: the radar, and the one with the life, the shield and the weapons.",
                        ),
                        [50.0, 150.0],
                        5.0,
                    ),
                ],
            },
            Pagina {
                nombre: "Colours",
                foto: None,
                ajustes: &[
                    color("color-menus", "Menus"),
                    color("color-vida", "Life bar"),
                    color("color-escudo", "Shield bar"),
                    color("color-suelo", "Floor"),
                    color("color-cielo", "Sky"),
                    color("color-muros", "Walls"),
                    color("color-bloques", "Buildings"),
                    color("color-aristas", "Wall and building edges"),
                    barra(
                        (
                            "intensidad-aristas",
                            "Edge intensity",
                            "%",
                            "How strong the colour of the edges is. At 0 they are not drawn.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "ancho-aristas",
                            "Edge width",
                            "% of a cell",
                            "How wide the edges are. From far away they never get too thin to see.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "largo-disparos",
                            "Shot length",
                            "cells",
                            "How long the shots look, yours and the enemies'. The Cannon ones are longer.",
                        ),
                        [0.3, 6.0],
                        0.1,
                    ),
                    barra(
                        (
                            "ancho-disparos",
                            "Shot width",
                            "% of a cell",
                            "How wide the shots look. It doesn't change what they hit.",
                        ),
                        [1.0, 20.0],
                        1.0,
                    ),
                    color("color-objetivos", "Strategic points and bridge"),
                    color("color-obstaculos", "Low obstacles"),
                    color("color-dianas", "Targets"),
                ],
            },
            Pagina {
                nombre: "Space",
                foto: None,
                ajustes: &[
                    color("color-motores", "Your engines"),
                    color("color-motores-enemigos", "Enemy engines"),
                    color("color-motores-rojos", "Engines of red enemies"),
                    color("color-casco", "Ship under the deck"),
                    barra(
                        (
                            "giro-turbinas",
                            "Ship turbine speed",
                            "turns per minute",
                            "How fast the intakes of the Daga and the Tridente spin. At 0 they stand still.",
                        ),
                        [0.0, 120.0],
                        1.0,
                    ),
                    color("color-turbinas", "Ship turbine fire"),
                    barra(
                        (
                            "fuego-turbinas",
                            "Turbine fire intensity",
                            "%",
                            "How bright the fire inside the turbine is. At 0 it is out.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "ventanas",
                            "Windows",
                            "",
                            "Those of buildings and Towers, and the lights on the sides of command ships. Mixed: some of each. Line: thin, all the way around. Glass: a wide band with a bright edge. Broken line: a long stroke and a short one.",
                        ),
                        Control::Lista(&[
                            ("Mezcladas", "Mixed"),
                            ("Continua", "Line"),
                            ("Ventanal", "Glass"),
                            ("Corte", "Broken line"),
                        ]),
                    ),
                    barra(
                        (
                            "grosor-ventanas",
                            "Window line width",
                            "%",
                            "How thick the light line of the windows is.",
                        ),
                        [25.0, 200.0],
                        5.0,
                    ),
                    color("color-ventanas", "Lower windows"),
                    color("color-ventanas-altas", "Upper windows"),
                    barra(
                        (
                            "estrellas",
                            "Stars",
                            "",
                            "How many there are in the sky. At 0 there are none.",
                        ),
                        [0.0, 5000.0],
                        100.0,
                    ),
                    con(
                        (
                            "flota",
                            "Distant fleet",
                            "",
                            "The ships of the other levels, far away. Those you have beaten are wrecked. Only for show.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "distancia-flota",
                            "Fleet distance",
                            "metres",
                            "From your target to each of them. A cell is 5 metres.",
                        ),
                        [500.0, 10000.0],
                        100.0,
                    ),
                ],
            },
            Pagina {
                nombre: "Ending",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "secuencia",
                            "Ending sequence",
                            "",
                            "Beating a level shows the ship blow up, and you set course for the next one. Off, a countdown.",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "escena-final",
                            "Which ending sequence",
                            "",
                            "Random: a different one from the last. Overtake: the camera looks back. Flyby: camera cuts, like in a film. Dive: seen from above. Keel: seen from below.",
                        ),
                        Control::Lista(&[
                            ("Aleatoria", "Random"),
                            ("Adelanto", "Overtake"),
                            ("Cruce", "Flyby"),
                            ("Picado", "Dive"),
                            ("Quilla", "Keel"),
                        ]),
                    ),
                    con(
                        (
                            "escena-final-mechas",
                            "Ending sequence of the mechas",
                            "",
                            "Liftoff: it turns round to watch the blast. Shock wave: the blast sends it tumbling. Drill: it climbs spinning. Overboard: it dives under the hull.",
                        ),
                        Control::Lista(&[
                            ("Aleatoria", "Random"),
                            ("Despegue", "Liftoff"),
                            ("Onda", "Shock wave"),
                            ("Barrena", "Drill"),
                            ("Borda", "Overboard"),
                        ]),
                    ),
                ],
            },
            Pagina {
                // En los dos idiomas, para encontrarla sin entender el que está puesto.
                nombre: "Language · Idioma",
                foto: None,
                ajustes: &[con(
                    (
                        "idioma",
                        "Language",
                        "",
                        "The language of everything you read in the game. It changes right away; save it to start like this.",
                    ),
                    Control::Lista(&[("Inglés", "English"), ("Español", "Español")]),
                )],
            },
            Pagina {
                nombre: "Around the ship",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "vuelo-libre",
                            "Fly around the ship",
                            "",
                            "On, you can leave the deck and fly around the whole command ship, underneath too. Off, you stay above the deck.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "margen-vuelo",
                            "Space around it",
                            "cells",
                            "How far from the ship you can go, on every side.",
                        ),
                        [10.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "gravedad-casco",
                            "The hull is always down",
                            "",
                            "On, outside the deck down is always the nearest part of the ship, for you and for everybody else. Off, down is always the same.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "giro-gravedad",
                            "Turn around the edges",
                            "degrees/s",
                            "How fast you turn, at most, when you go from one side of the ship to another.",
                        ),
                        [30.0, 360.0],
                        10.0,
                    ),
                    barra(
                        (
                            "puntos-fuera",
                            "Points on the hull",
                            "",
                            "Strategic points on the sides and the belly of the ship, besides the four on the deck. At 0 there are none.",
                        ),
                        [0.0, 4.0],
                        1.0,
                    ),
                    barra(
                        (
                            "torres-fuera",
                            "Towers on the hull",
                            "",
                            "Towers standing on the sides and the belly, besides those of the deck. Where the deck has none, there are none here either.",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "cazas-fuera",
                            "Fighters outside",
                            "% of the fighters",
                            "How many of the fighters of the level fly around the hull instead of over the deck.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "helicopteros-fuera",
                            "Hovercraft outside",
                            "% of the hovercraft",
                            "How many of the hovercraft of the level fly around the hull instead of over the deck.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "tanques-fuera",
                            "Mechas on the hull",
                            "% of the mechas",
                            "How many of the mechas of the level walk on the sides and the belly of the ship.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "ligeros-fuera",
                            "Light mechas on the hull",
                            "% of the light mechas",
                            "How many of the light mechas of the level walk on the sides and the belly of the ship.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "bipedos-fuera",
                            "Biped tanks on the hull",
                            "% of the biped tanks",
                            "How many of the biped tanks of the level walk on the sides and the belly of the ship.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    barra(
                        (
                            "acorazados-fuera",
                            "Heavy bipeds on the hull",
                            "% of the heavy bipeds",
                            "How many of the heavy bipeds of the level walk on the sides and the belly of the ship.",
                        ),
                        [0.0, 100.0],
                        10.0,
                    ),
                    con(
                        (
                            "laberinto",
                            "Maze on the deck",
                            "",
                            "On, the deck has the walls and buildings of the maps. Off, only a few constructions of the ship itself.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "construcciones",
                            "Constructions on the deck",
                            "",
                            "Small groups plated like the ship. They need the maze switched off.",
                        ),
                        [0.0, 24.0],
                        1.0,
                    ),
                    barra(
                        (
                            "construcciones-casco",
                            "Constructions on the hull",
                            "",
                            "Small groups plated like the ship, all over the sides and the belly.",
                        ),
                        [0.0, 60.0],
                        1.0,
                    ),
                ],
            },
            Pagina {
                nombre: "Damage effects",
                foto: None,
                ajustes: &[
                    color("color-chispas", "Sparks"),
                    color("color-humo", "Smoke"),
                    barra(
                        (
                            "cantidad-chispas",
                            "Amount of sparks",
                            "%",
                            "How many sparks fly from the places that have been hit, on everybody. At 0 there are none.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "cantidad-humo",
                            "Amount of smoke",
                            "%",
                            "How much smoke the damaged ones give off. At 0 there is none.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                ],
            },
        ],
    },
    Seccion {
        nombre: "CHEATS",
        paginas: &[Pagina {
            nombre: "Cheats",
            foto: None,
            ajustes: &[
                con(
                    (
                        "godMode",
                        "God mode",
                        "",
                        "Nothing takes plates or lives away. Hovercraft still slow you down.",
                    ),
                    Control::Interruptor,
                ),
                con(
                    (
                        "noReload",
                        "No reload",
                        "",
                        "Shooting doesn't use up the bar of any weapon.",
                    ),
                    Control::Interruptor,
                ),
            ],
        }],
    },
    Seccion {
        nombre: "SHIPS",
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
        nombre: "MECHAS",
        paginas: &[
            mecha!("Bullhorn", "bullhorn"),
            mecha!("Bruiser", "bruiser"),
            mecha!("Rampart", "rampart"),
            mecha!("Warden", "warden"),
        ],
    },
    Seccion {
        nombre: "ENEMIES",
        paginas: &[
            Pagina {
                nombre: "Hovercraft",
                foto: Some("modelo-helicopteros"),
                ajustes: combate!(
                    "helicopteros",
                    [
                        barra(
                            ("dureza-helicopteros", "Toughness", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "espera-helicopteros",
                                "Time between shots",
                                "seconds",
                                ESPERA,
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        barra(
                            (
                                "atacantes-helicopteros",
                                "Shooting at once",
                                "hovercraft",
                                "How many hovercraft can shoot at you at the same time. The others wait for their turn.",
                            ),
                            [0.0, 300.0],
                            1.0,
                        )
                    ],
                    [
                        barra(
                            (
                                "multiplicador-helicopteros",
                                "Multiplier",
                                "%",
                                MULTIPLICADOR,
                            ),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(("helicopteros", "How many", "", CUANTOS), [0.0, 50.0], 1.0),
                        rapidez(
                            ("lentitud-helicopteros", "Speed", "% of the base", RAPIDEZ),
                            90.0,
                        ),
                        rapidez(
                            (
                                "lentitud-huida",
                                "Escape speed",
                                "% of the base",
                                "How fast they run away to hide when you shoot at them.",
                            ),
                            90.0,
                        ),
                        barra(
                            ("vision-helicopteros", "Sight", "cells", VISION),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-helicopteros", "Colour"),
                        con(
                            ("modelo-helicopteros", "Model", "", "Both behave the same."),
                            Control::Modelo(aerodeslizadores),
                        ),
                        color("color-cobra", "Cobra hull"),
                        color("color-libelula", "Libelula hull"),
                    ]
                ),
            },
            Pagina {
                nombre: "Mechas",
                foto: Some("tanques"),
                ajustes: combate!(
                    "tanques",
                    [
                        barra(
                            ("dureza-tanques", "Toughness", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            ("espera-tanques", "Time between shots", "seconds", ESPERA),
                            [0.2, 60.0],
                            0.2,
                        ),
                        ATACANTES
                    ],
                    [
                        barra(
                            ("multiplicador-tanques", "Multiplier", "%", MULTIPLICADOR),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(("tanques", "How many", "", CUANTOS), [0.0, 50.0], 1.0),
                        rapidez(
                            ("lentitud-tanques", "Speed", "% of the base", RAPIDEZ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-tanques",
                                "Patrol area",
                                "cells",
                                "Each mecha patrols this far around the place where it starts.",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-tanques",
                                "Time between moves",
                                "seconds",
                                "How often it climbs a wall or jumps, more or less.",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-tanques",
                                "Climbing speed",
                                "cells per second",
                                "How fast it climbs the buildings. While it climbs, it cannot shoot. With 0 it does not climb.",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-tanques",
                                "Jump length",
                                "cells",
                                "How far its jumps reach. With less than 2 it does not jump.",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-tanques",
                                "Jump height",
                                "cells",
                                "How much higher than where it stands it can land.",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            ("vision-tanques", "Sight", "cells", VISION),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-tanques", "Colour"),
                    ]
                ),
            },
            Pagina {
                nombre: "Light mechas",
                foto: Some("ligeros"),
                ajustes: combate!(
                    "ligeros",
                    [
                        barra(
                            ("dureza-ligeros", "Toughness", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-ligeros",
                                "Damage strength",
                                "%",
                                "How much of the damage of its weapons it really does, to your life and to your shield. At 60, each shot does 40 % less than the same one of a mecha.",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            ("espera-ligeros", "Time between shots", "seconds", ESPERA),
                            [0.2, 60.0],
                            0.2,
                        )
                    ],
                    [
                        barra(
                            ("multiplicador-ligeros", "Multiplier", "%", MULTIPLICADOR),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(("ligeros", "How many", "", CUANTOS), [0.0, 50.0], 1.0),
                        rapidez(
                            ("lentitud-ligeros", "Speed", "% of the base", RAPIDEZ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-ligeros",
                                "Patrol area",
                                "cells",
                                "Each mecha patrols this far around the place where it starts.",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-ligeros",
                                "Time between moves",
                                "seconds",
                                "How often it climbs a wall or jumps, more or less.",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-ligeros",
                                "Climbing speed",
                                "cells per second",
                                "How fast it climbs the buildings. While it climbs, it cannot shoot. With 0 it does not climb.",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-ligeros",
                                "Jump length",
                                "cells",
                                "How far its jumps reach. With less than 2 it does not jump.",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-ligeros",
                                "Jump height",
                                "cells",
                                "How much higher than where it stands it can land.",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            ("vision-ligeros", "Sight", "cells", VISION),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-ligeros", "Colour"),
                    ]
                ),
            },
            Pagina {
                nombre: "Biped tanks",
                foto: Some("bipedos"),
                ajustes: combate!(
                    "bipedos",
                    [
                        barra(
                            ("dureza-bipedos", "Toughness", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-bipedos",
                                "Damage strength",
                                "%",
                                "How much of the damage of its weapons it really does, to your life and to your shield. At 100, all of it.",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            (
                                "espera-bipedos",
                                "Time between shots",
                                "seconds",
                                ESPERA_DE_TANQUE
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        con(("arma-rafaga-bipedos", "Burst", "", RAFAGA), Control::Armas,),
                        barra(
                            ("rafaga-bipedos", "Shots per burst", "", TIROS_DE_RAFAGA),
                            [1.0, 12.0],
                            1.0,
                        ),
                        barra(
                            (
                                "ritmo-rafaga-bipedos",
                                "Between two of them",
                                "seconds",
                                RITMO_DE_RAFAGA
                            ),
                            [0.05, 2.0],
                            0.05,
                        )
                    ],
                    [
                        barra(
                            ("multiplicador-bipedos", "Multiplier", "%", MULTIPLICADOR),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(("bipedos", "How many", "", CUANTOS), [0.0, 50.0], 1.0),
                        rapidez(
                            ("lentitud-bipedos", "Speed", "% of the base", RAPIDEZ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-bipedos",
                                "Patrol area",
                                "cells",
                                "Each tank patrols this far around the place where it starts.",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-bipedos",
                                "Time between moves",
                                "seconds",
                                "How often it climbs a wall or jumps, more or less.",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-bipedos",
                                "Climbing speed",
                                "cells per second",
                                "How fast it climbs the buildings. While it climbs, it cannot shoot. With 0 it does not climb.",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-bipedos",
                                "Jump length",
                                "cells",
                                "How far its jumps reach. With less than 2 it does not jump.",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-bipedos",
                                "Jump height",
                                "cells",
                                "How much higher than where it stands it can land.",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            ("vision-bipedos", "Sight", "cells", VISION),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-bipedos", "Colour"),
                    ]
                ),
            },
            Pagina {
                nombre: "Heavy bipeds",
                foto: Some("acorazados"),
                ajustes: combate!(
                    "acorazados",
                    [
                        barra(
                            ("dureza-acorazados", "Toughness", "", DUREZA),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "fuerza-acorazados",
                                "Damage strength",
                                "%",
                                "How much of the damage of its weapons it really does, to your life and to your shield. At 100, all of it.",
                            ),
                            [0.0, 300.0],
                            5.0,
                        ),
                        barra(
                            (
                                "espera-acorazados",
                                "Time between shots",
                                "seconds",
                                ESPERA_DE_TANQUE
                            ),
                            [0.2, 60.0],
                            0.2,
                        ),
                        con(
                            ("arma-rafaga-acorazados", "Burst", "", RAFAGA),
                            Control::Armas,
                        ),
                        barra(
                            ("rafaga-acorazados", "Shots per burst", "", TIROS_DE_RAFAGA),
                            [1.0, 12.0],
                            1.0,
                        ),
                        barra(
                            (
                                "ritmo-rafaga-acorazados",
                                "Between two of them",
                                "seconds",
                                RITMO_DE_RAFAGA
                            ),
                            [0.05, 2.0],
                            0.05,
                        )
                    ],
                    [
                        barra(
                            ("multiplicador-acorazados", "Multiplier", "%", MULTIPLICADOR),
                            [0.0, 300.0],
                            10.0,
                        ),
                        barra(("acorazados", "How many", "", CUANTOS), [0.0, 50.0], 1.0),
                        rapidez(
                            ("lentitud-acorazados", "Speed", "% of the base", RAPIDEZ),
                            90.0,
                        ),
                        barra(
                            (
                                "zona-acorazados",
                                "Patrol area",
                                "cells",
                                "Each tank patrols this far around the place where it starts.",
                            ),
                            [1.0, 20.0],
                            1.0,
                        ),
                        barra(
                            (
                                "maniobra-acorazados",
                                "Time between moves",
                                "seconds",
                                "How often it climbs a wall or jumps, more or less.",
                            ),
                            [1.0, 60.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trepa-acorazados",
                                "Climbing speed",
                                "cells per second",
                                "How fast it climbs the buildings. While it climbs, it cannot shoot. With 0 it does not climb.",
                            ),
                            [0.0, 8.0],
                            0.2,
                        ),
                        barra(
                            (
                                "salto-acorazados",
                                "Jump length",
                                "cells",
                                "How far its jumps reach. With less than 2 it does not jump.",
                            ),
                            [0.0, 15.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alto-salto-acorazados",
                                "Jump height",
                                "cells",
                                "How much higher than where it stands it can land.",
                            ),
                            [0.0, 10.0],
                            0.5,
                        ),
                        barra(
                            ("vision-acorazados", "Sight", "cells", VISION),
                            [1.0, 50.0],
                            1.0,
                        ),
                        ALERTA,
                        SEPARACION,
                        color("color-acorazados", "Colour"),
                    ]
                ),
            },
            caza!("Dagger", "dagger"),
            caza!("Red Scorpion", "red-scorpion"),
            caza!("Aguijon", "aguijon"),
            Pagina {
                nombre: "Towers",
                foto: Some("ortoedros"),
                ajustes: combate!(
                    "ortoedros",
                    [
                        barra(
                            (
                                "dureza-ortoedros",
                                "Toughness",
                                "hits per plate",
                                "Hits it takes to break each plate, however strong your shots are.",
                            ),
                            [1.0, 50.0],
                            1.0,
                        ),
                        barra(
                            (
                                "vida-canones",
                                "Cannon life",
                                "points",
                                "Damage their cannon takes before breaking. Without it, the Tower can't do anything.",
                            ),
                            [1.0, 500.0],
                            1.0,
                        ),
                        barra(
                            ("espera-ortoedros", "Time between shots", "seconds", ESPERA),
                            [0.2, 60.0],
                            0.2,
                        )
                    ],
                    [
                        barra(
                            (
                                "ortoedros",
                                "How many",
                                "in every level",
                                "They stand still, spread evenly along both sides of the ship.",
                            ),
                            [0.0, 10.0],
                            1.0,
                        ),
                        barra(
                            (
                                "explosion-torres",
                                "Tower blast",
                                "times a mecha",
                                "How much bigger the explosion of a Tower is than the one of a mecha.",
                            ),
                            [1.0, 30.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trozos-torres",
                                "Tower debris",
                                "pieces",
                                "Pieces that fly off when a Tower explodes. The fewer there are, the bigger they get.",
                            ),
                            [0.0, 200.0],
                            5.0,
                        ),
                        barra(
                            (
                                "explosion-canones",
                                "Cannon blast",
                                "times a mecha",
                                "How much bigger the explosion of the cannon of a Tower is than the one of a mecha.",
                            ),
                            [1.0, 30.0],
                            1.0,
                        ),
                        barra(
                            (
                                "trozos-canones",
                                "Cannon debris",
                                "pieces",
                                "Pieces that fly off when the cannon of a Tower breaks. The fewer there are, the bigger they get.",
                            ),
                            [0.0, 200.0],
                            2.0,
                        ),
                        barra(
                            ("vision-ortoedros", "Sight", "cells", VISION),
                            [1.0, 100.0],
                            1.0,
                        ),
                        barra(
                            (
                                "alcance-ortoedros",
                                "Firing range",
                                "cells",
                                "How far they can shoot at you. They need to see you too.",
                            ),
                            [1.0, 100.0],
                            1.0,
                        ),
                        barra(
                            (
                                "atras-ortoedros",
                                "Parting shots",
                                "seconds",
                                "How long they can still shoot at you once you leave them behind.",
                            ),
                            [0.0, 5.0],
                            0.1,
                        ),
                        color("color-ortoedros", "Colour"),
                    ]
                ),
            },
            Pagina {
                nombre: "Rocket towers",
                foto: Some("lanzacohetes"),
                ajustes: &[
                    barra(
                        (
                            "dureza-lanzacohetes",
                            "Toughness",
                            "hits per plate",
                            "Hits it takes to break each plate, however strong your shots are.",
                        ),
                        [1.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "vida-caja",
                            "Launcher life",
                            "points",
                            "Damage its box of tubes takes before breaking. Without it, the tower can't fire any more.",
                        ),
                        [1.0, 500.0],
                        1.0,
                    ),
                    barra(
                        (
                            "escudo-lanzacohetes",
                            "Shield",
                            "points",
                            "While it is up they lose no plates. It doesn't come back. With 0, they have none.",
                        ),
                        [0.0, 200.0],
                        1.0,
                    ),
                    barra(
                        (
                            "cohetes-salva",
                            "Rockets per salvo",
                            "each half",
                            "How many it fires in a row with the top half of its tubes. Then it is the turn of the bottom half, while the other one reloads.",
                        ),
                        [1.0, 10.0],
                        1.0,
                    ),
                    barra(
                        (
                            "ritmo-cohetes",
                            "Time between rockets",
                            "seconds",
                            "The time between two rockets of the same salvo.",
                        ),
                        [0.05, 2.0],
                        0.01,
                    ),
                    barra(
                        (
                            "espera-lanzacohetes",
                            "Reload time",
                            "seconds",
                            "How long each half of the tubes needs to reload once it is empty.",
                        ),
                        [0.2, 60.0],
                        0.2,
                    ),
                    barra(
                        (
                            "velocidad-cohetes",
                            "Rocket speed",
                            "cells per second",
                            "They fly straight and don't follow you. Laser shots fly at 18.",
                        ),
                        [3.0, 30.0],
                        0.5,
                    ),
                    barra(
                        (
                            "correccion-cohetes",
                            "Aim correction",
                            "%",
                            "How well they aim where you are going to be, turns included. At 0 % they aim where you are.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "derribo-cohetes",
                            "Shooting them down",
                            "cells",
                            "How close to a rocket one of your shots has to pass to bring it down. The corvettes' too. With 0 they can't be shot down.",
                        ),
                        [0.0, 1.0],
                        0.05,
                    ),
                    barra(
                        (
                            "dano-lanzacohetes",
                            "Damage",
                            "per rocket",
                            "Life each rocket takes from your ship when your shield is down.",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        (
                            "dano-rompescudos-lanzacohetes",
                            "Shield damage",
                            "per rocket",
                            "What each rocket takes from your shield while it is up.",
                        ),
                        [1.0, 50.0],
                        1.0,
                    ),
                    barra(
                        (
                            "lanzacohetes",
                            "How many",
                            "in every level",
                            "They stand still on both sides of the ship, between the Towers.",
                        ),
                        [0.0, 10.0],
                        1.0,
                    ),
                    barra(
                        (
                            "lanzacohetes-fuera",
                            "How many on the hull",
                            "",
                            "Rocket towers on the sides and the belly, besides those of the deck. Where the deck has none, there are none here either.",
                        ),
                        [0.0, 20.0],
                        1.0,
                    ),
                    barra(
                        ("vision-lanzacohetes", "Sight", "cells", VISION),
                        [1.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "alcance-lanzacohetes",
                            "Firing range",
                            "cells",
                            "How far they can shoot at you. They need to see you too.",
                        ),
                        [1.0, 100.0],
                        1.0,
                    ),
                    barra(
                        (
                            "atras-lanzacohetes",
                            "Parting shots",
                            "seconds",
                            "How long they can still shoot at you once you leave them behind.",
                        ),
                        [0.0, 5.0],
                        0.1,
                    ),
                    barra(
                        (
                            "explosion-lanzacohetes",
                            "Tower blast",
                            "times a mecha",
                            "How much bigger the explosion of a rocket tower is than the one of a mecha.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-lanzacohetes",
                            "Tower debris",
                            "pieces",
                            "Pieces that fly off when a rocket tower explodes. The fewer there are, the bigger they get.",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    barra(
                        (
                            "explosion-caja",
                            "Launcher blast",
                            "times a mecha",
                            "How much bigger the explosion of its launcher is than the one of a mecha.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-caja",
                            "Launcher debris",
                            "pieces",
                            "Pieces that fly off when a launcher breaks. The fewer there are, the bigger they get.",
                        ),
                        [0.0, 200.0],
                        2.0,
                    ),
                    color("color-lanzacohetes", "Colour"),
                ],
            },
            Pagina {
                nombre: "Hangars",
                foto: None,
                ajustes: &[
                    con(
                        (
                            "hangares",
                            "Hangars on the deck",
                            "",
                            "Two on every deck: fighters and hovercraft come out of one, mechas out of the other. They need the maze switched off.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "reponer-cada",
                            "Time per enemy",
                            "seconds",
                            "Every this many seconds, one of the enemies you have shot down comes back.",
                        ),
                        [0.5, 120.0],
                        0.5,
                    ),
                    barra(
                        (
                            "reponer-desde",
                            "Reinforce below",
                            "% of the enemies",
                            "They start when fewer than these are left on the deck, and go on until all of them are back. At 0 they never come.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "escudo-hangares",
                            "Shield",
                            "points",
                            "Only your shield breaker wears it down. Until it falls, nothing else hurts them.",
                        ),
                        [0.0, 1000.0],
                        10.0,
                    ),
                    barra(
                        (
                            "vida-hangares",
                            "Life",
                            "points",
                            "Damage they take once the shield is down. A destroyed hangar brings nobody back.",
                        ),
                        [1.0, 1000.0],
                        1.0,
                    ),
                    barra(
                        (
                            "explosion-hangares",
                            "Hangar blast",
                            "times a mecha",
                            "How much bigger the explosion of a hangar is than the one of a mecha.",
                        ),
                        [1.0, 30.0],
                        1.0,
                    ),
                    barra(
                        (
                            "trozos-hangares",
                            "Hangar debris",
                            "pieces",
                            "Pieces that fly off when a hangar explodes. The fewer there are, the bigger they get.",
                        ),
                        [0.0, 200.0],
                        5.0,
                    ),
                    color("color-hangares", "Door colour"),
                ],
            },
        ],
    },
    Seccion {
        nombre: "ENEMY CORVETTES",
        paginas: &[
            Pagina {
                nombre: "All corvettes",
                foto: Some("corbetas"),
                ajustes: &[
                    con(
                        (
                            "corbetas",
                            "Escort corvettes",
                            "",
                            "Two escort ships, one on each side of every capital ship. They need free flight around the ship.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "activar-corbetas",
                            "They attack after",
                            "% of the deck points",
                            "They stay still until you destroy this share of the strategic points on the deck. Of the four there are, 60 % means three.",
                        ),
                        [0.0, 100.0],
                        5.0,
                    ),
                    con(
                        (
                            "despiertan-corbetas",
                            "Wake up if attacked",
                            "",
                            "A corvette you attack before then goes after you at once.",
                        ),
                        Control::Interruptor,
                    ),
                    con(
                        (
                            "modelo-corbeta-izquierda",
                            "Left corvette",
                            "",
                            "Which of the eight models escorts the left side. Random: a different one every time.",
                        ),
                        CORBETAS,
                    ),
                    con(
                        (
                            "modelo-corbeta-derecha",
                            "Right corvette",
                            "",
                            "Which of the eight models escorts the right side.",
                        ),
                        CORBETAS,
                    ),
                    barra(
                        (
                            "altura-corbetas",
                            "Hunting height",
                            "% of the ceiling",
                            "The highest they go over the capital ship when they hunt you, compared to the highest you can fly.",
                        ),
                        [20.0, 100.0],
                        5.0,
                    ),
                    barra(
                        (
                            "encima-corbetas",
                            "Height above you",
                            "cells",
                            "How far above you they fly, never higher than their hunting height nor touching the ship.",
                        ),
                        [2.0, 80.0],
                        1.0,
                    ),
                    barra(
                        (
                            "distancia-corbetas",
                            "Distance to you",
                            "cells",
                            "How far ahead of you they place themselves.",
                        ),
                        [5.0, 80.0],
                        1.0,
                    ),
                    barra(
                        (
                            "separacion-corbetas",
                            "Escort distance",
                            "cells",
                            "How far they are from the edge of the capital ship while they escort it.",
                        ),
                        [1.0, 60.0],
                        1.0,
                    ),
                    con(
                        (
                            "cara-a-cara-corbetas",
                            "Only face to face",
                            "",
                            "They only shoot when you have them in front of you, like the other enemies.",
                        ),
                        Control::Interruptor,
                    ),
                    barra(
                        (
                            "tiempo-frente-corbetas",
                            "Time head-on",
                            "seconds",
                            "How long they attack with the nose towards you before they turn side-on.",
                        ),
                        [0.0, 60.0],
                        1.0,
                    ),
                    barra(
                        (
                            "tiempo-costado-corbetas",
                            "Time side-on",
                            "seconds",
                            "How long they pass in front of you side-on, firing the turrets of that side. At 0, never.",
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
        nombre: "CAPITAL SHIPS",
        paginas: &[
            capital!("Daga", "daga"),
            capital!("Martillo", "martillo"),
            capital!("Tridente", "tridente"),
            capital!("Manta", "manta"),
            capital!("Lanza", "lanza"),
        ],
    },
    Seccion {
        nombre: "LEVELS",
        // Sin ajustes: lo suyo está en los mapas, y se enseña de otra forma.
        paginas: &[Pagina {
            nombre: "Levels",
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
