//! El idioma de lo que se lee en el juego. En el código solo hay claves: los textos están en la carpeta `languages`,
//! un fichero por idioma, con una clave y su texto en cada línea. Junto al juego van sellados, en un .dat: se traduce en
//! un .txt, que se importa, y de cualquiera se exporta otro .txt.

use crate::sellado::{self, DE_IDIOMA, EXTENSION, IDIOMA_DE_COPIA, IDIOMA_PERDIDO};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Display, Formatter};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// La carpeta que va al lado del juego.
pub const CARPETA: &str = "languages";
/// El nombre de cada idioma, en ese idioma.
const NOMBRE: &str = "idioma.nombre";
/// La de los ficheros que se traducen.
pub const TEXTO: &str = ".txt";
/// Lo que va delante de los que faltan, al exportar.
const SIN_TRADUCIR: &str = "# Not translated yet · Sin traducir todavía";

/// Los que trae el juego dentro, por si falta la carpeta o se estropea un fichero. El primero es el de serie, y el que
/// dice qué claves hay.
const DE_FABRICA: [(Idioma, &str); 6] = [
    (Idioma::INGLES, include_str!("../languages/en-US.txt")),
    (Idioma::ESPANOL, include_str!("../languages/es-ES.txt")),
    (
        Idioma(*b"fr-FR\0\0\0\0\0\0\0"),
        include_str!("../languages/fr-FR.txt"),
    ),
    (
        Idioma(*b"it-IT\0\0\0\0\0\0\0"),
        include_str!("../languages/it-IT.txt"),
    ),
    (
        Idioma(*b"de-DE\0\0\0\0\0\0\0"),
        include_str!("../languages/de-DE.txt"),
    ),
    (
        Idioma(*b"ru-RU\0\0\0\0\0\0\0"),
        include_str!("../languages/ru-RU.txt"),
    ),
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
    /// Lo que dice su fichero, y las claves que no ha habido que tomar de otro idioma.
    fuente: String,
    propias: HashSet<String>,
}

impl Lengua {
    /// Como se llama en ese idioma o, si no lo dice, su código.
    pub fn nombre(&self) -> &str {
        (self.textos.get(NOMBRE)).map_or(self.idioma.codigo(), String::as_str)
    }

    /// El fichero de texto que se traduce: el suyo y, al final, lo que le falte.
    fn exportado(&self) -> String {
        let (lineas, _) = revisar(&self.fuente);
        let buenas: HashMap<usize, String> =
            (lineas.into_iter()).map(|l| (l.numero, l.clave)).collect();
        let fuente = sin_marca(&self.fuente);
        let (mut todo, mut estan) = (String::new(), HashSet::new());
        for (i, linea) in fuente.lines().enumerate() {
            let nota = linea.trim().is_empty() || linea.trim_start().starts_with('#');
            let clave = buenas.get(&(i + 1));
            // Lo que este juego no usa se queda fuera.
            if nota || clave.is_some() {
                todo += linea;
                todo.push('\n');
            }
            estan.extend(clave.cloned());
        }
        let faltan: Vec<_> = (leer(DE_FABRICA[0].1).0.into_iter())
            .filter(|l| !estan.contains(&l.clave))
            .collect();
        for l in faltan.iter().filter(|l| self.propias.contains(&l.clave)) {
            todo += &format!("{} = {}\n", l.clave, con_barras(&self.textos[&l.clave]));
        }
        for (i, l) in (faltan.iter())
            .filter(|l| !self.propias.contains(&l.clave))
            .enumerate()
        {
            if i == 0 {
                todo += &format!("\n{SIN_TRADUCIR}\n");
            }
            todo += &format!("# {}\n{} =\n", con_barras(&l.texto), l.clave);
        }
        todo
    }
}

thread_local! {
    // Todo se pinta en el mismo hilo, y así cada prueba tiene los suyos.
    static LENGUAS: Cell<Option<&'static [Lengua]>> = const { Cell::new(None) };
    static ACTUAL: Cell<Option<&'static Lengua>> = const { Cell::new(None) };
}

/// Los que se pueden elegir, por su código. Sin haber leído la carpeta, los que trae el juego dentro.
pub fn lenguas() -> &'static [Lengua] {
    static DE_DENTRO: OnceLock<Vec<Lengua>> = OnceLock::new();
    (LENGUAS.get()).unwrap_or_else(|| DE_DENTRO.get_or_init(|| juntar(Vec::new())))
}

/// Lee los idiomas de una carpeta. Si alguno estaba estropeado, devuelve lo que hay que decirle a quien juega.
pub fn cargar(carpeta: &Path) -> Option<&'static str> {
    let (leidos, aviso) = leer_carpeta(carpeta);
    // Se leen al abrir el juego y al importar uno: lo de antes no se libera, porque se puede estar enseñando.
    LENGUAS.set(Some(Box::leak(juntar(leidos).into_boxed_slice())));
    aviso
}

/// Por qué no se puede importar un fichero.
#[derive(PartialEq, Debug)]
pub enum Fallo {
    /// No se llama como un idioma.
    Nombre,
    NoSeLee,
    NoEsUtf8,
    /// No tiene ningún texto.
    Vacio,
    /// La primera línea que está mal.
    Linea(usize, Motivo),
    NoSeEscribe,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Motivo {
    SinIgual,
    NoExiste,
    Repetida,
    Huecos,
}

/// El idioma de un fichero, por su nombre.
pub fn de_fichero(fichero: &str) -> Option<Idioma> {
    Idioma::de(Path::new(fichero).file_stem()?.to_str()?)
}

/// Donde se guarda sellado.
pub fn sitio_de(carpeta: &Path, idioma: Idioma) -> PathBuf {
    carpeta.join(format!("{idioma:?}{EXTENSION}"))
}

/// Sella un fichero de texto de la carpeta y lo deja puesto. Si algo está mal, no cambia nada. Devuelve el idioma y
/// cuántos textos le faltan.
pub fn importar(carpeta: &Path, fichero: &str) -> Result<(Idioma, usize), Fallo> {
    let idioma = de_fichero(fichero).ok_or(Fallo::Nombre)?;
    let bytes = std::fs::read(carpeta.join(fichero)).map_err(|e| {
        eprintln!("aviso: no se puede leer {fichero}: {e}");
        Fallo::NoSeLee
    })?;
    let texto = String::from_utf8(bytes).map_err(|_| Fallo::NoEsUtf8)?;
    let (lineas, malas) = revisar(&texto);
    for (numero, motivo) in &malas {
        eprintln!("aviso: {fichero}, línea {numero}: {motivo:?}");
    }
    if let Some((numero, motivo)) = malas.first() {
        return Err(Fallo::Linea(*numero, *motivo));
    }
    if lineas.is_empty() {
        return Err(Fallo::Vacio);
    }
    let sitio = sitio_de(carpeta, idioma);
    let sellado = sellado::sellar_con(&DE_IDIOMA, &texto);
    // La copia, antes: si se estropea el fichero, vuelve ella.
    (sellado::escribir(&sellado::al_lado(&sitio, ".bak"), &sellado))
        .and_then(|()| sellado::escribir(&sitio, &sellado))
        .map_err(|e| {
            eprintln!("aviso: {e}");
            Fallo::NoSeEscribe
        })?;
    cargar(carpeta);
    poner(idioma);
    Ok((idioma, leer(DE_FABRICA[0].1).0.len() - lineas.len()))
}

/// Escribe en un fichero de texto de la carpeta los textos de un idioma.
pub fn exportar(carpeta: &Path, idioma: Idioma, fichero: &str) -> Result<(), String> {
    std::fs::create_dir_all(carpeta)
        .map_err(|e| format!("no se puede crear {}: {e}", carpeta.display()))?;
    let texto = lenguas()[sitio(idioma)].exportado();
    sellado::escribir(&carpeta.join(fichero), texto.as_bytes())
}

/// Sella en una carpeta los que trae el juego: es lo que se reparte.
pub fn sellar_los_de_fabrica(carpeta: &Path) -> Result<(), String> {
    for (idioma, texto) in DE_FABRICA {
        let sellado = sellado::sellar_con(&DE_IDIOMA, texto);
        sellado::escribir(&sitio_de(carpeta, idioma), &sellado)?;
    }
    Ok(())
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
        eprintln!("aviso: no está {CARPETA}/{falta}{EXTENSION}: el juego sale en {puesto}");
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

/// Hay editores que ponen una marca al principio.
fn sin_marca(texto: &str) -> &str {
    texto.strip_prefix('\u{feff}').unwrap_or(texto)
}

/// Una línea de un fichero con una clave. Se cuentan desde el 1.
struct Linea {
    numero: usize,
    clave: String,
    texto: String,
}

/// Las claves y los textos de un fichero, por orden, y las líneas que no se entienden.
fn leer(texto: &str) -> (Vec<Linea>, Vec<usize>) {
    let (mut lineas, mut malas) = (Vec::new(), Vec::new());
    for (i, linea) in sin_marca(texto).lines().enumerate() {
        let (numero, linea) = (i + 1, linea.trim());
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }
        match linea.split_once('=') {
            Some((clave, texto)) => lineas.push(Linea {
                numero,
                clave: clave.trim().to_owned(),
                texto: sin_barras(texto.trim()),
            }),
            None => malas.push(numero),
        }
    }
    (lineas, malas)
}

/// Las líneas que valen, ya traducidas, y las que no, con lo que les pasa. Las que están sin traducir no son un error.
fn revisar(texto: &str) -> (Vec<Linea>, Vec<(usize, Motivo)>) {
    let originales = de_la(DE_FABRICA[0].1);
    let (lineas, malas) = leer(texto);
    let mut malas: Vec<_> = malas.into_iter().map(|n| (n, Motivo::SinIgual)).collect();
    let (mut buenas, mut vistas) = (Vec::new(), HashSet::new());
    for l in lineas {
        let motivo = match originales.get(&l.clave) {
            None => Some(Motivo::NoExiste),
            Some(_) if !vistas.insert(l.clave.clone()) => Some(Motivo::Repetida),
            Some(_) if l.texto.is_empty() => continue,
            Some(original) => (!mismos_huecos(original, &l.texto)).then_some(Motivo::Huecos),
        };
        match motivo {
            Some(motivo) => malas.push((l.numero, motivo)),
            None => buenas.push(l),
        }
    }
    malas.sort_by_key(|m| m.0);
    (buenas, malas)
}

/// Los textos que valen de un fichero.
fn de_la(texto: &str) -> Textos {
    let lineas = leer(texto).0.into_iter();
    lineas.map(|l| (l.clave, l.texto)).collect()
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

/// Lo contrario.
fn con_barras(texto: &str) -> String {
    texto.replace('\\', "\\\\").replace('\n', "\\n")
}

/// Los idiomas sellados de una carpeta, y lo que hay que decir si alguno estaba estropeado.
fn leer_carpeta(carpeta: &Path) -> (Vec<(Idioma, String)>, Option<&'static str>) {
    let (mut leidos, mut aviso) = (Vec::<(Idioma, String)>::new(), None);
    let mut ficheros: Vec<_> = (std::fs::read_dir(carpeta).into_iter().flatten())
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|f| f.extension().is_some_and(|e| *e == EXTENSION[1..]))
        .collect();
    ficheros.sort();
    for fichero in ficheros {
        let donde = fichero.display();
        let nombre = fichero.file_stem().unwrap_or_default().to_string_lossy();
        let Some(idioma) = Idioma::de(&nombre) else {
            eprintln!("aviso: {donde} no se llama como un idioma: es-ES, en-GB...");
            continue;
        };
        if leidos.iter().any(|l| l.0 == idioma) {
            eprintln!("aviso: {donde}: ese idioma ya está en otro fichero");
            continue;
        }
        match sellado::leer_con(&DE_IDIOMA, &fichero) {
            Ok(texto) => leidos.push((idioma, texto)),
            Err(sellado::Fallo::Estropeado) => {
                eprintln!("aviso: {donde} está estropeado");
                // Se aparta en vez de pisarlo, y vuelve la copia de cuando se importó o, sin ella, el que trae el juego.
                let _ = std::fs::rename(&fichero, sellado::al_lado(&fichero, ".damaged"));
                let copia = sellado::leer_con(&DE_IDIOMA, &sellado::al_lado(&fichero, ".bak"));
                let de_dentro = DE_FABRICA.iter().find(|d| d.0 == idioma);
                let Some(texto) = copia.ok().or(de_dentro.map(|d| d.1.to_owned())) else {
                    aviso = Some(IDIOMA_PERDIDO);
                    continue;
                };
                aviso = aviso.or(Some(IDIOMA_DE_COPIA));
                let sellado = sellado::sellar_con(&DE_IDIOMA, &texto);
                if let Err(e) = sellado::escribir(&fichero, &sellado) {
                    eprintln!("aviso: {e}");
                }
                leidos.push((idioma, texto));
            }
            Err(e) => eprintln!("aviso: no se puede leer {donde}: {e:?}"),
        }
    }
    (leidos, aviso)
}

/// Los leídos y los que trae el juego, cada uno con todas las claves.
fn juntar(leidos: Vec<(Idioma, String)>) -> Vec<Lengua> {
    let de_fabrica = DE_FABRICA.map(|(i, texto)| (i, texto.to_owned()));
    // De más a menos: lo de los ficheros, antes que lo de dentro. Uno de otra versión puede tener claves que ya no valen.
    let todos: Vec<(Idioma, String, Textos)> = (leidos.into_iter().chain(de_fabrica))
        .map(|(i, fuente)| {
            let lineas = revisar(&fuente).0.into_iter();
            let textos = lineas.map(|l| (l.clave, l.texto)).collect();
            (i, fuente, textos)
        })
        .collect();
    let mut idiomas: Vec<_> = todos.iter().map(|l| l.0).collect();
    idiomas.sort();
    idiomas.dedup();
    (idiomas.into_iter())
        .map(|idioma| {
            let (mut textos, mut propias) = (Textos::new(), HashSet::new());
            let niveles: [&dyn Fn(Idioma) -> bool; 3] =
                [&|i| i == idioma, &|i| i.lengua() == idioma.lengua(), &|i| {
                    i == Idioma::INGLES
                }];
            for (nivel, vale) in niveles.iter().enumerate() {
                for (clave, texto) in todos.iter().filter(|l| vale(l.0)).flat_map(|l| &l.2) {
                    // El nombre no se toma de otro: habría dos iguales.
                    if (nivel == 0 || clave != NOMBRE) && !textos.contains_key(clave) {
                        textos.insert(clave.clone(), texto.clone());
                        if nivel == 0 {
                            propias.insert(clave.clone());
                        }
                    }
                }
            }
            let fuente = (todos.iter().find(|l| l.0 == idioma))
                .map(|l| l.1.clone())
                .unwrap_or_default();
            Lengua {
                idioma,
                textos,
                fuente,
                propias,
            }
        })
        .collect()
}

/// Si es una de las claves del juego.
#[cfg(test)]
pub fn es_clave(clave: &str) -> bool {
    lenguas()[0].textos.contains_key(clave)
}

/// Uno de los de la lista, para esta prueba.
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
    const CODIGO: [&str; 15] = [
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
        include_str!("supercorbeta.rs"),
    ];

    #[test]
    fn los_ficheros_tienen_lo_que_usa_el_juego_y_nada_mas() {
        let ingles = leer(DE_FABRICA[0].1).0;
        let claves =
            |lineas: &[Linea]| -> Vec<_> { lineas.iter().map(|l| l.clave.clone()).collect() };
        let todas = claves(&ingles);
        let hay: HashSet<_> = todas.iter().map(String::as_str).collect();
        for (idioma, texto) in DE_FABRICA {
            let (lineas, malas) = revisar(texto);
            assert!(malas.is_empty(), "{idioma:?}: {malas:?}");
            // En el mismo orden: así se comparan de un vistazo.
            assert_eq!(claves(&lineas), todas, "{idioma:?}");
            for (suya, original) in lineas.iter().zip(&ingles) {
                let (suyas, las) = (suya.texto.lines(), original.texto.lines());
                assert_eq!(suyas.count(), las.count(), "{idioma:?}: {}", suya.clave);
            }
        }
        // Todos los del repositorio van dentro del juego.
        let mut ficheros: Vec<_> = (std::fs::read_dir(CARPETA).unwrap())
            .filter_map(|e| e.unwrap().file_name().into_string().ok())
            .filter(|f| f.ends_with(TEXTO))
            .collect();
        ficheros.sort();
        let mut dentro = DE_FABRICA.map(|d| format!("{:?}{TEXTO}", d.0));
        dentro.sort();
        assert_eq!(ficheros, dentro);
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
        poner(Idioma::de("pt-PT").unwrap());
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

    /// Una carpeta de idiomas vacía, que se borra al acabar.
    struct Carpeta(PathBuf);

    impl Carpeta {
        fn new(nombre: &str) -> Self {
            let c = format!("uw-lenguas-{nombre}-{}", std::process::id());
            let c = std::env::temp_dir().join(c);
            let _ = std::fs::remove_dir_all(&c);
            std::fs::create_dir_all(&c).unwrap();
            Self(c)
        }

        fn escribe(&self, nombre: &str, texto: &[u8]) {
            std::fs::write(self.0.join(nombre), texto).unwrap();
        }

        fn lee(&self, nombre: &str) -> String {
            std::fs::read_to_string(self.0.join(nombre)).unwrap()
        }

        fn hay(&self) -> Vec<String> {
            let mut todos: Vec<_> = (std::fs::read_dir(&self.0).unwrap())
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            todos.sort();
            todos
        }
    }

    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn lee(codigo: &str, clave: &str) -> String {
        let idioma = Idioma::de(codigo).unwrap();
        let lengua = lenguas().iter().find(|l| l.idioma == idioma).unwrap();
        lengua.textos[clave].clone()
    }

    #[test]
    fn un_idioma_nuevo_se_importa_de_un_fichero_de_texto() {
        let c = Carpeta::new("nuevo");
        // Con la marca y los finales de línea de Windows.
        c.escribe(
            "pt-br.txt",
            "\u{feff}# Nota\r\nidioma.nombre = Português\r\nportada.pausa = Pausa = aqui\r\n\
             portada.victoria =\r\njuego.nivel = {2} níveis, {1}\\nbis\r\n"
                .as_bytes(),
        );
        c.escribe("es-MX.txt", b"portada.pausa = Descanso\n");
        c.escribe("en-US.txt", b"portada.pausa = Break\n");
        // Un .txt sin importar no cuenta.
        assert_eq!(cargar(&c.0), None);
        assert_eq!(lenguas().len(), DE_FABRICA.len());
        let todas = leer(DE_FABRICA[0].1).0.len();
        let brasil = Idioma::de("pt-BR").unwrap();
        assert_eq!(importar(&c.0, "pt-br.txt"), Ok((brasil, todas - 3)));
        // Queda puesto.
        assert_eq!(t("portada.pausa"), "Pausa = aqui");
        for otro in ["es-MX.txt", "en-US.txt"] {
            importar(&c.0, otro).unwrap();
        }
        let nombres: Vec<_> = lenguas().iter().map(Lengua::nombre).collect();
        let esperados = [
            "Deutsch",
            "English",
            "Español",
            "es-MX",
            "Français",
            "Italiano",
        ];
        assert_eq!(
            nombres,
            [&esperados[..], &["Português", "Русский"]].concat()
        );
        assert_eq!(lee("en-US", "portada.pausa"), "Break");
        assert_eq!(lee("es-MX", "portada.pausa"), "Descanso");
        assert_eq!(lee("pt-BR", "juego.nivel"), "{2} níveis, {1}\nbis");
        // Lo que falta: en el de la misma lengua, o en inglés.
        assert_eq!(lee("es-MX", "portada.victoria"), "¡Victoria!");
        assert_eq!(lee("pt-BR", "portada.victoria"), "Victory!");
        // Al abrir el juego otra vez sigue ahí, sin el fichero de texto.
        std::fs::remove_file(c.0.join("pt-br.txt")).unwrap();
        assert_eq!(cargar(&c.0), None);
        assert_eq!(lee("pt-BR", "portada.pausa"), "Pausa = aqui");
    }

    #[test]
    fn lo_que_esta_mal_no_se_importa() {
        let c = Carpeta::new("mal");
        let bien = "portada.pausa = Pausa\n";
        for (fichero, texto, fallo) in [
            ("apuntes.txt", bien.as_bytes(), Fallo::Nombre),
            ("pt-BR.txt", b"portada.pausa = \xFCber\n", Fallo::NoEsUtf8),
            ("pt-BR.txt", b"# Nada\nportada.pausa =\n", Fallo::Vacio),
            (
                "pt-BR.txt",
                b"\nsin igual\nportada.pausa = x\n",
                Fallo::Linea(2, Motivo::SinIgual),
            ),
            (
                "pt-BR.txt",
                b"portada.pauza = x\nsin igual\n",
                Fallo::Linea(1, Motivo::NoExiste),
            ),
            (
                "pt-BR.txt",
                b"portada.pausa = x\nportada.pausa = y\n",
                Fallo::Linea(2, Motivo::Repetida),
            ),
            (
                "pt-BR.txt",
                b"portada.pausa = x\njuego.vidas = Vidas\n",
                Fallo::Linea(2, Motivo::Huecos),
            ),
        ] {
            c.escribe(fichero, texto);
            assert_eq!(importar(&c.0, fichero), Err(fallo));
        }
        assert_eq!(importar(&c.0, "fr-FR.txt"), Err(Fallo::NoSeLee));
        assert_eq!(c.hay(), ["apuntes.txt", "pt-BR.txt"]);
        assert_eq!(lenguas().len(), DE_FABRICA.len());
    }

    #[test]
    fn lo_exportado_se_vuelve_a_importar_y_dice_lo_que_falta() {
        let c = Carpeta::new("exporta");
        // Los del juego salen tal cual.
        for (idioma, texto) in DE_FABRICA {
            exportar(&c.0, idioma, "x.txt").unwrap();
            assert_eq!(c.lee("x.txt"), texto, "{idioma:?}");
        }
        c.escribe(
            "pt-BR.txt",
            b"# De Ana\nportada.pausa = Pausa\nportada.victoria =\njuego.nivel = a\\nb {} {}",
        );
        let (brasil, faltan) = importar(&c.0, "pt-BR.txt").unwrap();
        exportar(&c.0, brasil, "pt-BR.txt").unwrap();
        let texto = c.lee("pt-BR.txt");
        let suyo = "# De Ana\nportada.pausa = Pausa\njuego.nivel = a\\nb {} {}\n";
        assert!(texto.starts_with(&format!("{suyo}\n{SIN_TRADUCIR}\n")));
        assert!(texto.contains("\n# Victory!\nportada.victoria =\n"));
        assert_eq!(texto.matches(" =\n").count(), faltan);
        assert_eq!(importar(&c.0, "pt-BR.txt"), Ok((brasil, faltan)));
        // Uno del juego al que le falte algo lo toma del que va dentro.
        c.escribe("es-ES.txt", b"portada.pausa = Descanso\n");
        let (espanol, _) = importar(&c.0, "es-ES.txt").unwrap();
        exportar(&c.0, espanol, "es-ES.txt").unwrap();
        let texto = c.lee("es-ES.txt");
        assert!(texto.starts_with("portada.pausa = Descanso\n") && !texto.contains(SIN_TRADUCIR));
        assert_eq!(importar(&c.0, "es-ES.txt"), Ok((espanol, 0)));
        assert_eq!(
            t("portada.controles"),
            de_la(DE_FABRICA[1].1)["portada.controles"]
        );
    }

    #[test]
    fn un_idioma_estropeado_vuelve_de_la_copia_o_de_dentro() {
        let c = Carpeta::new("roto");
        sellar_los_de_fabrica(&c.0).unwrap();
        assert_eq!(c.hay().len(), DE_FABRICA.len());
        assert_eq!(cargar(&c.0), None);
        c.escribe("fr-FR.dat", b"portada.pausa = x\n");
        c.escribe("pt-BR.txt", b"portada.pausa = Pausa\n");
        importar(&c.0, "pt-BR.txt").unwrap();
        for (roto, pausa) in [("fr-FR", "Pause"), ("pt-BR", "Pausa")] {
            c.escribe(&format!("{roto}.dat"), b"nada");
            assert_eq!(cargar(&c.0), Some(IDIOMA_DE_COPIA));
            assert_eq!(lee(roto, "portada.pausa"), pausa);
            // Queda arreglado.
            assert_eq!(cargar(&c.0), None);
            assert!(c.hay().contains(&format!("{roto}.dat.damaged")));
        }
        // Sin copia, se pierde, y los demás siguen.
        std::fs::remove_file(c.0.join("pt-BR.dat.bak")).unwrap();
        c.escribe("pt-BR.dat", b"nada");
        assert_eq!(cargar(&c.0), Some(IDIOMA_PERDIDO));
        assert_eq!(lenguas().len(), DE_FABRICA.len());
    }
}
