//! El idioma de lo que se lee en el juego. En el código solo hay claves: los textos están en la carpeta `languages`,
//! un fichero por idioma, con una clave y su texto en cada línea.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::{Debug, Display, Formatter};
use std::path::Path;
use std::sync::OnceLock;

/// La carpeta que va al lado del juego.
pub const CARPETA: &str = "languages";
/// El nombre de cada idioma, en ese idioma.
const NOMBRE: &str = "idioma.nombre";

/// Los que trae el juego dentro, por si falta la carpeta. El primero es el de serie, y el que dice qué claves hay.
const DE_FABRICA: [(Idioma, &str); 2] = [
    (Idioma::INGLES, include_str!("../languages/en-US.txt")),
    (Idioma::ESPANOL, include_str!("../languages/es-ES.txt")),
];

const LARGO: usize = 12;

/// El código internacional de un idioma: "es-ES", "en-US"... Acaba en ceros.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Idioma([u8; LARGO]);

impl Idioma {
    pub const INGLES: Self = Self(*b"en-US\0\0\0\0\0\0\0");
    pub const ESPANOL: Self = Self(*b"es-ES\0\0\0\0\0\0\0");

    /// El de un código, da igual con qué mayúsculas. También vale como se escribía en las versiones de antes.
    pub fn de(texto: &str) -> Option<Self> {
        match texto.to_lowercase().as_str() {
            "inglés" | "ingles" => return Some(Self::INGLES),
            "español" | "espanol" => return Some(Self::ESPANOL),
            _ => {}
        }
        let mut codigo = String::new();
        for (i, parte) in texto.replace('_', "-").split('-').enumerate() {
            let letras = parte.bytes().all(|b| b.is_ascii_alphabetic());
            let vale = match i {
                0 => letras && (2..=3).contains(&parte.len()),
                _ => parte.bytes().all(|b| b.is_ascii_alphanumeric()) && parte.len() >= 2,
            };
            if !vale {
                return None;
            }
            // Como se escriben: es-ES, zh-Hant-TW.
            let parte = match (i, parte.len()) {
                (0, _) => parte.to_ascii_lowercase(),
                (_, 2) => parte.to_ascii_uppercase(),
                _ => parte[..1].to_ascii_uppercase() + &parte[1..].to_ascii_lowercase(),
            };
            codigo += if i == 0 { "" } else { "-" };
            codigo += &parte;
        }
        let mut letras = [0; LARGO];
        letras
            .get_mut(..codigo.len())?
            .copy_from_slice(codigo.as_bytes());
        Some(Self(letras))
    }

    pub fn codigo(&self) -> &str {
        let largo = self.0.iter().position(|b| *b == 0).unwrap_or(LARGO);
        std::str::from_utf8(&self.0[..largo]).unwrap_or_default()
    }

    /// Lo de delante del guion: el mismo para el español de España y para el de México.
    fn lengua(&self) -> &str {
        self.codigo().split('-').next().unwrap_or_default()
    }
}

impl Default for Idioma {
    fn default() -> Self {
        Self::INGLES
    }
}

impl Debug for Idioma {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        f.write_str(self.codigo())
    }
}

type Textos = HashMap<String, String>;

/// Un idioma que se puede elegir, con todas las claves: las que no traiga su fichero, de otro.
pub struct Lengua {
    pub idioma: Idioma,
    textos: Textos,
}

impl Lengua {
    /// Como se llama en ese idioma o, si no lo dice, su código.
    pub fn nombre(&self) -> &str {
        (self.textos.get(NOMBRE)).map_or(self.idioma.codigo(), String::as_str)
    }
}

static LENGUAS: OnceLock<Vec<Lengua>> = OnceLock::new();

thread_local! {
    // Todo se pinta en el mismo hilo, y así cada prueba tiene el suyo.
    static ACTUAL: Cell<Option<&'static Lengua>> = const { Cell::new(None) };
}

/// Los que se pueden elegir, por su código. Sin haber leído la carpeta, los que trae el juego dentro.
pub fn lenguas() -> &'static [Lengua] {
    LENGUAS.get_or_init(|| juntar(Vec::new()))
}

/// Lee los idiomas de una carpeta. Solo cuenta la primera vez, antes de enseñar nada.
pub fn cargar(carpeta: &Path) {
    let (leidos, avisos) = leer_carpeta(carpeta);
    for aviso in avisos {
        eprintln!("aviso: {aviso}");
    }
    let _ = LENGUAS.set(juntar(leidos));
}

/// El sitio de un idioma en la lista. Si no está, el de otro país con la misma lengua, o el de serie.
pub fn sitio(idioma: Idioma) -> usize {
    let busca = |vale: &dyn Fn(Idioma) -> bool| lenguas().iter().position(|l| vale(l.idioma));
    busca(&|i| i == idioma)
        .or_else(|| busca(&|i| i.lengua() == idioma.lengua()))
        .or_else(|| busca(&|i| i == Idioma::INGLES))
        .unwrap_or(0)
}

/// Desde ahora, todo sale en ese idioma.
pub fn poner(idioma: Idioma) {
    let lengua = &lenguas()[sitio(idioma)];
    if lengua.idioma != idioma {
        let puesto = lengua.idioma.codigo();
        let falta = idioma.codigo();
        eprintln!("aviso: no está {CARPETA}/{falta}.txt: el juego sale en {puesto}");
    }
    ACTUAL.set(Some(lengua));
}

/// El texto de una clave en el idioma elegido. Lo que no es una clave se queda como está: ficheros, números...
pub fn t(clave: &str) -> &str {
    let lengua = ACTUAL
        .get()
        .unwrap_or_else(|| &lenguas()[sitio(Idioma::INGLES)]);
    lengua.textos.get(clave).map_or(clave, String::as_str)
}

/// Un texto con huecos: cada `{}` se cambia por un valor, por orden, y `{2}`, por el segundo.
pub fn con(clave: &str, valores: &[&dyn Display]) -> String {
    let (mut todo, mut van) = (String::new(), 0);
    for trozo in trozos(t(clave)) {
        let cual = match trozo {
            Trozo::Texto(texto) => {
                todo += texto;
                continue;
            }
            Trozo::Hueco(Some(n)) => n - 1,
            Trozo::Hueco(None) => {
                van += 1;
                van - 1
            }
        };
        if let Some(valor) = valores.get(cual) {
            todo += &valor.to_string();
        }
    }
    todo
}

#[derive(PartialEq, Debug)]
enum Trozo<'a> {
    Texto(&'a str),
    /// Con su número, si lo lleva: se cuentan desde el 1.
    Hueco(Option<usize>),
}

fn trozos(texto: &str) -> Vec<Trozo<'_>> {
    let (mut todos, mut resto) = (Vec::new(), texto);
    // Hasta dónde se ha mirado: una llave que no es de un hueco es texto.
    let mut desde = 0;
    while let Some(abre) = resto[desde..].find('{').map(|i| i + desde) {
        let Some(cierra) = resto[abre..].find('}').map(|i| i + abre) else {
            break;
        };
        let hueco = match &resto[abre + 1..cierra] {
            "" => Some(None),
            n => n.parse().ok().filter(|n| *n > 0).map(Some),
        };
        let Some(hueco) = hueco else {
            desde = abre + 1;
            continue;
        };
        todos.extend([Trozo::Texto(&resto[..abre]), Trozo::Hueco(hueco)]);
        (resto, desde) = (&resto[cierra + 1..], 0);
    }
    todos.push(Trozo::Texto(resto));
    todos
}

/// Si en los huecos de una traducción entran los mismos valores que en los del texto original.
fn mismos_huecos(original: &str, traducido: &str) -> bool {
    let huecos = |texto| -> Vec<_> {
        (trozos(texto).into_iter())
            .filter_map(|t| match t {
                Trozo::Hueco(n) => Some(n),
                Trozo::Texto(_) => None,
            })
            .collect()
    };
    let (cuantos, suyos) = (huecos(original).len(), huecos(traducido));
    let sin_numero = suyos.iter().all(Option::is_none) && suyos.len() == cuantos;
    let numerados = suyos.iter().all(|n| n.is_some_and(|n| n <= cuantos))
        && (1..=cuantos).all(|n| suyos.contains(&Some(n)));
    sin_numero || numerados
}

/// Las claves y los textos de un fichero, por orden, y las líneas que no se entienden.
fn leer(texto: &str) -> (Vec<(String, String)>, Vec<usize>) {
    let (mut pares, mut malas) = (Vec::new(), Vec::new());
    // Hay editores que ponen una marca al principio.
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    for (i, linea) in texto.lines().enumerate() {
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        match linea.split_once('=') {
            Some((clave, texto)) => {
                pares.push((clave.trim().to_owned(), sin_barras(texto.trim())));
            }
            None => malas.push(i + 1),
        }
    }
    (pares, malas)
}

/// `\n` es un salto de línea, y `\\`, una barra.
fn sin_barras(texto: &str) -> String {
    let (mut todo, mut letras) = (String::new(), texto.chars());
    while let Some(letra) = letras.next() {
        match (letra, letras.as_str().chars().next()) {
            ('\\', Some(otra @ ('n' | '\\'))) => {
                letras.next();
                todo.push(if otra == 'n' { '\n' } else { '\\' });
            }
            _ => todo.push(letra),
        }
    }
    todo
}

fn leer_carpeta(carpeta: &Path) -> (Vec<(Idioma, Textos)>, Vec<String>) {
    let (mut leidos, mut avisos) = (Vec::<(Idioma, Textos)>::new(), Vec::new());
    let originales: Textos = leer(DE_FABRICA[0].1).0.into_iter().collect();
    let mut ficheros: Vec<_> = (std::fs::read_dir(carpeta).into_iter().flatten())
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|f| f.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")))
        .collect();
    ficheros.sort();
    for fichero in ficheros {
        let donde = fichero.display();
        let nombre = fichero.file_stem().unwrap_or_default().to_string_lossy();
        let Some(idioma) = Idioma::de(&nombre) else {
            avisos.push(format!(
                "{donde} no se llama como un idioma: es-ES, en-GB..."
            ));
            continue;
        };
        if leidos.iter().any(|l| l.0 == idioma) {
            avisos.push(format!("{donde}: ese idioma ya está en otro fichero"));
            continue;
        }
        let texto = match std::fs::read_to_string(&fichero) {
            Ok(texto) => texto,
            Err(e) => {
                avisos.push(format!(
                    "no se puede leer {donde} (tiene que ser UTF-8): {e}"
                ));
                continue;
            }
        };
        let (pares, malas) = leer(&texto);
        for linea in malas {
            avisos.push(format!("{donde}, línea {linea}: falta el signo igual"));
        }
        let mut textos = Textos::new();
        for (clave, texto) in pares {
            match originales.get(&clave) {
                None => avisos.push(format!("{donde}: el juego no usa la clave '{clave}'")),
                // Sin traducir todavía.
                Some(_) if texto.is_empty() => {}
                Some(original) if !mismos_huecos(original, &texto) => avisos.push(format!(
                    "{donde}: '{clave}' no tiene los mismos huecos que '{original}'"
                )),
                Some(_) => {
                    textos.insert(clave, texto);
                }
            }
        }
        leidos.push((idioma, textos));
    }
    (leidos, avisos)
}

/// Los leídos y los que trae el juego, cada uno con todas las claves.
fn juntar(leidos: Vec<(Idioma, Textos)>) -> Vec<Lengua> {
    let de_fabrica = DE_FABRICA.map(|(i, texto)| (i, leer(texto).0.into_iter().collect()));
    // De más a menos: lo de los ficheros, antes que lo de dentro.
    let todos: Vec<(Idioma, Textos)> = leidos.into_iter().chain(de_fabrica).collect();
    let mut idiomas: Vec<_> = todos.iter().map(|l| l.0).collect();
    idiomas.sort();
    idiomas.dedup();
    (idiomas.into_iter())
        .map(|idioma| {
            let mut textos = Textos::new();
            let niveles: [&dyn Fn(Idioma) -> bool; 3] =
                [&|i| i == idioma, &|i| i.lengua() == idioma.lengua(), &|i| {
                    i == Idioma::INGLES
                }];
            for (nivel, vale) in niveles.iter().enumerate() {
                for (clave, texto) in todos.iter().filter(|l| vale(l.0)).flat_map(|l| &l.1) {
                    // El nombre no se toma de otro: habría dos iguales.
                    if (nivel == 0 || clave != NOMBRE) && !textos.contains_key(clave) {
                        textos.insert(clave.clone(), texto.clone());
                    }
                }
            }
            Lengua { idioma, textos }
        })
        .collect()
}

/// Si es una de las claves del juego.
#[cfg(test)]
pub fn es_clave(clave: &str) -> bool {
    lenguas()[0].textos.contains_key(clave)
}

/// Los de los ficheros del repositorio, también los que no van dentro del juego.
#[cfg(test)]
pub fn del_repositorio() -> &'static [Lengua] {
    static TODAS: OnceLock<Vec<Lengua>> = OnceLock::new();
    TODAS.get_or_init(|| juntar(leer_carpeta(Path::new(CARPETA)).0))
}

/// Uno de ellos, para esta prueba.
#[cfg(test)]
pub fn poner_lengua(lengua: &'static Lengua) {
    ACTUAL.set(Some(lengua));
}

/// Un idioma con todos los textos entre « y »: lo que salga sin ellas no está en los ficheros.
#[cfg(test)]
pub fn poner_marcado() {
    let mut lengua = juntar(Vec::new()).swap_remove(0);
    for texto in lengua.textos.values_mut() {
        // Hay textos que se pintan línea a línea.
        *texto = format!("«{}»", texto.replace('\n', "»\n«"));
    }
    ACTUAL.set(Some(Box::leak(Box::new(lengua))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Todo el código en el que hay claves.
    const CODIGO: [&str; 14] = [
        include_str!("ajustes.rs"),
        include_str!("armas.rs"),
        include_str!("juego.rs"),
        include_str!("configurador.rs"),
        include_str!("configurador/armeria.rs"),
        include_str!("partidas.rs"),
        include_str!("hangar.rs"),
        include_str!("sellado.rs"),
        include_str!("series.rs"),
        // Los nombres de las naves.
        include_str!("nave.rs"),
        include_str!("capitales.rs"),
        include_str!("caza.rs"),
        include_str!("aerodeslizador.rs"),
        include_str!("corbetas/modelos.rs"),
    ];

    #[test]
    fn los_ficheros_tienen_lo_que_usa_el_juego_y_nada_mas() {
        let [ingles, espanol] = DE_FABRICA.map(|(_, texto)| leer(texto));
        assert!(ingles.1.is_empty() && espanol.1.is_empty());
        let claves =
            |pares: &[(String, String)]| -> Vec<_> { pares.iter().map(|p| p.0.clone()).collect() };
        let todas = claves(&ingles.0);
        // En el mismo orden: así se comparan de un vistazo.
        assert_eq!(todas, claves(&espanol.0));
        let hay: HashSet<_> = todas.iter().map(String::as_str).collect();
        assert_eq!(hay.len(), todas.len(), "hay claves repetidas");
        for ((clave, en), (_, es)) in ingles.0.iter().zip(&espanol.0) {
            assert!(!en.is_empty() && !es.is_empty(), "{clave}");
            assert!(mismos_huecos(en, es), "{clave}");
            assert_eq!(en.lines().count(), es.lines().count(), "{clave}");
        }
        let codigo = CODIGO.join("\n");
        let sobran: Vec<_> = (todas.iter())
            .filter(|c| *c != NOMBRE && !codigo.contains(&format!("\"{c}\"")))
            .collect();
        assert!(sobran.is_empty(), "no se usan: {sobran:#?}");
        let grupos: HashSet<_> = (todas.iter())
            .filter_map(|c| c.split_once('.'))
            .map(|c| c.0)
            .collect();
        let faltan: Vec<_> = (codigo.split('"'))
            .filter(|c| c.split_once('.').is_some_and(|(g, _)| grupos.contains(g)))
            .filter(|c| ![".rs", ".txt"].iter().any(|f| c.ends_with(f)) && !hay.contains(c))
            .collect();
        assert!(faltan.is_empty(), "no están en los ficheros: {faltan:#?}");
    }

    #[test]
    fn los_idiomas_del_repositorio_estan_enteros() {
        let (leidos, avisos) = leer_carpeta(Path::new(CARPETA));
        assert!(avisos.is_empty(), "{avisos:#?}");
        assert!(leidos.len() >= DE_FABRICA.len());
        let claves = |texto: &str| -> Vec<_> { leer(texto).0.into_iter().map(|p| p.0).collect() };
        let todas = claves(DE_FABRICA[0].1);
        for (idioma, _) in leidos {
            let texto = std::fs::read_to_string(format!("{CARPETA}/{idioma:?}.txt")).unwrap();
            let suyas = claves(&texto);
            let faltan: Vec<_> = todas.iter().filter(|c| !suyas.contains(c)).collect();
            assert!(faltan.is_empty(), "{idioma:?}: {faltan:#?}");
            assert_eq!(suyas, todas, "{idioma:?}: en otro orden o repetidas");
        }
    }

    #[test]
    fn cambia_de_idioma_y_rellena_los_huecos() {
        assert_eq!(con("juego.nivel", &[&2, &11]), "Level: 2 of 11");
        poner(Idioma::ESPANOL);
        assert_eq!(con("juego.nivel", &[&2, &11]), "Nivel: 2 de 11");
        assert_eq!(t("portada.pausa"), "Pausa");
        assert_eq!(t("theHunt"), "theHunt");
        // Lo que se mete en un hueco no se vuelve a mirar.
        assert_eq!(con("setup.guardado", &[&"{}.conf"]), "Guardado en {}.conf");
        // Uno que no está: otro de la misma lengua, o el de serie.
        poner(Idioma::de("es-MX").unwrap());
        assert_eq!(t("portada.pausa"), "Pausa");
        poner(Idioma::de("fr-FR").unwrap());
        assert_eq!(t("portada.pausa"), "Paused");
        // Con números, en otro orden, y lo que no es un hueco se queda.
        assert_eq!(con("{2} {a} {1} {2} {", &[&"x", &"y"]), "y {a} x y {");
    }

    #[test]
    fn los_codigos_se_entienden_escritos_de_varias_maneras() {
        for (escrito, es) in [
            ("es-ES", "es-ES"),
            ("EN_gb", "en-GB"),
            ("fr", "fr"),
            ("zh-hant-tw", "zh-Hant-TW"),
            ("Español", "es-ES"),
            ("inglés", "en-US"),
        ] {
            assert_eq!(Idioma::de(escrito).unwrap().codigo(), es, "{escrito}");
        }
        for malo in ["", "e", "es-", "README", "es ES", "¿?", "en-abcdefghijk"] {
            assert_eq!(Idioma::de(malo), None, "{malo}");
        }
    }

    #[test]
    fn un_idioma_nuevo_es_un_fichero_mas() {
        let carpeta = std::env::temp_dir().join(format!("uw-lenguas-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        let escribir = |nombre: &str, texto: &[u8]| {
            std::fs::write(carpeta.join(nombre), texto).unwrap();
        };
        // Con la marca y los finales de línea de Windows.
        escribir(
            "fr-fr.txt",
            "\u{feff}# Nota\r\nidioma.nombre = Français\r\nportada.pausa = Pause = ici\r\n\
             portada.victoria =\r\njuego.nivel = {2} niveaux, {1}\\nbis\r\njuego.vidas = Vies\r\nsin igual\r\n\
             otra = x\r\n"
                .as_bytes(),
        );
        escribir("es-MX.txt", b"portada.pausa = Descanso\n");
        escribir("en-US.txt", b"portada.pausa = Break\n");
        escribir("de-DE.txt", b"portada.pausa = \xFCber\n");
        escribir("apuntes.txt", b"portada.pausa = no\n");
        escribir("README.md", b"portada.pausa = no\n");
        let (leidos, avisos) = leer_carpeta(&carpeta);
        std::fs::remove_dir_all(&carpeta).unwrap();
        // El nombre malo, el que no es UTF-8, la línea sin igual, el hueco que falta y la clave de más.
        assert_eq!(avisos.len(), 5, "{avisos:#?}");
        let todas = juntar(leidos);
        let codigos: Vec<_> = todas.iter().map(|l| l.idioma.codigo()).collect();
        assert_eq!(codigos, ["en-US", "es-ES", "es-MX", "fr-FR"]);
        let nombres: Vec<_> = todas.iter().map(Lengua::nombre).collect();
        assert_eq!(nombres, ["English", "Español", "es-MX", "Français"]);
        let lee = |i: usize, clave: &str| todas[i].textos[clave].as_str();
        let pausas = [0, 1, 2, 3].map(|i| lee(i, "portada.pausa"));
        assert_eq!(pausas, ["Break", "Pausa", "Descanso", "Pause = ici"]);
        // Lo que falta: en el de la misma lengua, o en inglés.
        let victorias = [0, 1, 2, 3].map(|i| lee(i, "portada.victoria"));
        assert_eq!(
            victorias,
            ["Victory!", "¡Victoria!", "¡Victoria!", "Victory!"]
        );
        assert_eq!(lee(3, "juego.nivel"), "{2} niveaux, {1}\nbis");
        assert_eq!(lee(3, "juego.vidas"), "Lives: {}");
    }
}
