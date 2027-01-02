//! Los ficheros sellados, el de la configuración y los de los idiomas: el texto de siempre, para que nadie lo cambie sin querer con un editor.
//! No es un secreto: solo evita accidentes. Al lado se guarda una copia, por si se estropea.

use crate::config::{self, FICHERO};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub const EXTENSION: &str = ".dat";
/// La del texto que se importa y se exporta.
pub const TEXTO: &str = ".conf";
/// El que se leía antes de sellarlo, y el nombre con el que se aparta.
const ANTIGUO: &str = "ultrawing.conf";
const APARTADO: &str = "ultrawing.original.conf";
/// Con lo que empieza: ningún editor lo toma por texto. El último número es la versión.
type Marca = [u8; 8];
const MARCA: Marca = [0x89, b'U', b'W', b'C', 0x0D, 0x0A, 0x1A, 1];
/// La de un idioma: así no se confunde con una configuración.
pub const DE_IDIOMA: Marca = [0x89, b'U', b'W', b'L', 0x0D, 0x0A, 0x1A, 1];

// Lo que se dice en la portada si ha pasado algo con la configuración.
const DE_COPIA: &str = "avisos.el-fichero-de-ajustes-estaba";
const RECIEN_SELLADO: &str = "avisos.tus-ajustes-estan-ahora";
const SIN_COPIA: &str = "avisos.el-fichero-de-ajustes-estaba-estropeado";
const CON_ERRORES: &str = "avisos.algunos-ajustes-tenian-errores";
pub const SIN_NIVELES: &str = "avisos.los-niveles-de-tus-ajustes";
pub const IDIOMA_DE_COPIA: &str = "avisos.un-idioma-estaba-estropeado";
pub const IDIOMA_PERDIDO: &str = "avisos.un-idioma-se-ha-perdido";

#[derive(Debug, PartialEq)]
pub enum Fallo {
    NoEsta,
    Estropeado,
    /// No se puede leer, pero puede estar bien.
    Otro(String),
}

/// La suma de comprobación (FNV-1a): con un solo byte distinto, sale otra.
fn suma(marca: &Marca, texto: &[u8]) -> u64 {
    marca
        .iter()
        .chain(texto)
        .fold(0xCBF2_9CE4_8422_2325, |s, b| {
            (s ^ *b as u64).wrapping_mul(0x0000_0100_0000_01B3)
        })
}

/// Los bytes con los que se mezcla el texto, y con los que se recupera.
fn mezclar(texto: &[u8], semilla: u64) -> Vec<u8> {
    let mut n = semilla;
    let mezclado = texto.iter().map(|b| {
        n = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let otro = (n ^ (n >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        b ^ (otro >> 56) as u8
    });
    mezclado.collect()
}

fn sellar(texto: &str) -> Vec<u8> {
    sellar_con(&MARCA, texto)
}

pub fn sellar_con(marca: &Marca, texto: &str) -> Vec<u8> {
    let suma = suma(marca, texto.as_bytes());
    let mezclado = mezclar(texto.as_bytes(), suma);
    [&marca[..], &suma.to_le_bytes(), &mezclado].concat()
}

fn abrir(marca: &Marca, sellado: &[u8]) -> Option<String> {
    let (cifras, mezclado) = sellado.strip_prefix(marca)?.split_first_chunk()?;
    let esperada = u64::from_le_bytes(*cifras);
    let texto = mezclar(mezclado, esperada);
    (suma(marca, &texto) == esperada).then(|| String::from_utf8(texto).ok())?
}

pub fn leer(fichero: &Path) -> Result<String, Fallo> {
    leer_con(&MARCA, fichero)
}

pub fn leer_con(marca: &Marca, fichero: &Path) -> Result<String, Fallo> {
    match std::fs::read(fichero) {
        Ok(sellado) => abrir(marca, &sellado).ok_or(Fallo::Estropeado),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(Fallo::NoEsta),
        Err(e) => Err(Fallo::Otro(e.to_string())),
    }
}

/// Otro fichero al lado, con algo más detrás del nombre.
pub fn al_lado(fichero: &Path, detras: &str) -> PathBuf {
    let mut nombre = fichero.as_os_str().to_owned();
    nombre.push(detras);
    nombre.into()
}

/// Escribe primero en otro: si algo falla a medias, no se pierde el que había.
pub fn escribir(fichero: &Path, contenido: &[u8]) -> Result<(), String> {
    let nuevo = al_lado(fichero, ".tmp");
    let escrito = std::fs::File::create(&nuevo)
        .and_then(|mut f| f.write_all(contenido).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&nuevo, fichero));
    escrito.map_err(|e| {
        let _ = std::fs::remove_file(&nuevo);
        format!("no se puede escribir {}: {e}", fichero.display())
    })
}

/// Guarda una configuración sellada. De la que se lee al abrir el juego se hace también una copia.
pub fn guardar(fichero: &Path, texto: &str) -> Result<(), String> {
    let sellado = sellar(texto);
    escribir(fichero, &sellado)?;
    if fichero.file_name().is_some_and(|n| n == FICHERO)
        && let Err(e) = escribir(&al_lado(fichero, ".bak"), &sellado)
    {
        eprintln!("aviso: {e}");
    }
    Ok(())
}

/// Lee la configuración al abrir el juego. Siempre devuelve una que vale y, si ha pasado algo, lo que hay que
/// decirle a quien juega. Con `apartar`, el fichero de texto de antes cambia de nombre al sellarlo.
pub fn al_empezar(carpeta: &Path, apartar: bool) -> (String, Option<&'static str>) {
    let fichero = carpeta.join(FICHERO);
    let copia = al_lado(&fichero, ".bak");
    let antiguo = carpeta.join(ANTIGUO);
    let leido = leer(&fichero);
    let bien = leido.is_ok();
    let mut de_texto = false;
    let (texto, mut aviso) = match leido {
        Ok(texto) => (texto, None),
        Err(fallo) => {
            if fallo != Fallo::NoEsta {
                eprintln!("aviso: no se puede usar {}: {fallo:?}", fichero.display());
            }
            if fallo == Fallo::Estropeado {
                // Se aparta en vez de pisarlo.
                let _ = std::fs::rename(&fichero, al_lado(&fichero, ".damaged"));
            }
            if let Ok(texto) = leer(&copia) {
                (texto, Some(DE_COPIA))
            } else if let Ok(texto) = std::fs::read(&antiguo) {
                de_texto = true;
                (
                    String::from_utf8_lossy(&texto).into_owned(),
                    Some(RECIEN_SELLADO),
                )
            } else {
                (
                    config::de_fabrica(),
                    (fallo != Fallo::NoEsta).then_some(SIN_COPIA),
                )
            }
        }
    };
    // La de una versión de antes, puesta al día.
    let al_dia = config::al_dia(&texto);
    let bien = bien && al_dia.is_none();
    let (texto, malas) = config::sin_lineas_malas(&al_dia.unwrap_or(texto));
    if malas > 0 {
        aviso = Some(CON_ERRORES);
    }
    if !bien || malas > 0 {
        match guardar(&fichero, &texto) {
            Err(e) => eprintln!("aviso: {e}"),
            Ok(()) if de_texto && apartar => {
                // Sin pisar otro que se apartara antes.
                let libre = (1..)
                    .map(|i| match i {
                        1 => carpeta.join(APARTADO),
                        _ => carpeta.join(format!("ultrawing.original-{i}.conf")),
                    })
                    .find(|f| !f.exists());
                if let Some(Err(e)) = libre.map(|f| std::fs::rename(&antiguo, f)) {
                    eprintln!("aviso: no se puede apartar {ANTIGUO}: {e}");
                }
            }
            Ok(()) => {}
        }
    } else if std::fs::read(&copia).ok() != Some(sellar(&texto))
        && let Err(e) = escribir(&copia, &sellar(&texto))
    {
        eprintln!("aviso: {e}");
    }
    (texto, aviso)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const AVISOS: [&str; 7] = [
        DE_COPIA,
        RECIEN_SELLADO,
        SIN_COPIA,
        CON_ERRORES,
        SIN_NIVELES,
        IDIOMA_DE_COPIA,
        IDIOMA_PERDIDO,
    ];

    /// Una carpeta vacía para una prueba, que se borra al acabar.
    struct Carpeta(PathBuf);

    impl Carpeta {
        fn new(nombre: &str) -> Self {
            let c = std::env::temp_dir().join(format!("uw-sello-{nombre}-{}", std::process::id()));
            std::fs::create_dir_all(&c).unwrap();
            Self(c)
        }

        fn hay(&self) -> Vec<String> {
            let mut hay: Vec<_> = (std::fs::read_dir(&self.0).unwrap())
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            hay.sort();
            hay
        }
    }

    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn lo_sellado_se_recupera_y_cualquier_cambio_se_nota() {
        for texto in [
            "",
            "vidas = 3\n",
            "# Ñandú\r\ncolor = verde",
            &config::de_fabrica(),
        ] {
            assert_eq!(abrir(&MARCA, &sellar(texto)).as_deref(), Some(texto));
        }
        let bueno = sellar("# Mío\nvidas = 3\n");
        assert!(!String::from_utf8_lossy(&bueno).contains("vidas"));
        for i in 0..bueno.len() {
            for cambio in 1..=255 {
                let mut malo = bueno.clone();
                malo[i] ^= cambio;
                assert_eq!(abrir(&MARCA, &malo), None, "byte {i}");
            }
            assert_eq!(abrir(&MARCA, &bueno[..i]), None, "cortado en {i}");
        }
        assert_eq!(abrir(&MARCA, &[&bueno[..], b"\n"].concat()), None);
        assert_eq!(abrir(&MARCA, b"vidas = 3\n"), None);
        // Un idioma no vale como configuración.
        assert_eq!(abrir(&DE_IDIOMA, &bueno), None);
    }

    #[test]
    fn estropeado_o_borrado_vuelve_la_copia_y_sin_ella_lo_de_fabrica() {
        let c = Carpeta::new("copia");
        let fichero = c.0.join(FICHERO);
        // La primera vez, lo de fábrica, sin decir nada.
        assert_eq!(al_empezar(&c.0, true), (config::de_fabrica(), None));
        guardar(&fichero, "vidas = 7\n").unwrap();
        assert_eq!(al_empezar(&c.0, true), ("vidas = 7\n".into(), None));
        for borrar in [false, true] {
            if borrar {
                std::fs::remove_file(&fichero).unwrap();
            } else {
                std::fs::write(&fichero, "vidas = 9\n").unwrap();
            }
            let (texto, aviso) = al_empezar(&c.0, true);
            assert!(texto == "vidas = 7\n" && aviso.is_some());
            // Queda arreglado.
            assert_eq!(al_empezar(&c.0, true), ("vidas = 7\n".into(), None));
        }
        std::fs::write(&fichero, "nada").unwrap();
        std::fs::write(al_lado(&fichero, ".bak"), "nada").unwrap();
        let (texto, aviso) = al_empezar(&c.0, true);
        assert!(texto == config::de_fabrica() && aviso.is_some());
        // Si se pierde la copia, se hace otra.
        std::fs::remove_file(al_lado(&fichero, ".bak")).unwrap();
        al_empezar(&c.0, true);
        let hay = [
            "ultrawing.dat",
            "ultrawing.dat.bak",
            "ultrawing.dat.damaged",
        ];
        assert_eq!(c.hay(), hay);
    }

    #[test]
    fn el_texto_de_antes_se_sella_con_sus_valores_y_se_aparta() {
        let c = Carpeta::new("antes");
        let antes = "# Mío\nvidas = 5\ncazas = muchos\ncazsa = 6\nvolumen = 20\n";
        std::fs::write(c.0.join(ANTIGUO), antes).unwrap();
        // Sin apartarlo, como con `cargo run`, sigue donde estaba.
        let (texto, aviso) = al_empezar(&c.0, false);
        assert!(aviso.is_some() && c.hay().contains(&ANTIGUO.to_owned()));
        // Lo que estaba mal queda como comentario.
        let esperado = "# Mío\nvidas = 5\n# cazas = muchos\n# cazsa = 6\nvolumen = 20\n";
        assert_eq!(texto, esperado);
        assert_eq!(al_empezar(&c.0, false), (esperado.into(), None));
        for f in [FICHERO, "ultrawing.dat.bak"] {
            std::fs::remove_file(c.0.join(f)).unwrap();
        }
        std::fs::write(c.0.join(APARTADO), "otro").unwrap();
        al_empezar(&c.0, true);
        let apartado = c.0.join("ultrawing.original-2.conf");
        assert_eq!(std::fs::read_to_string(apartado).unwrap(), antes);
        assert_eq!(std::fs::read_to_string(c.0.join(APARTADO)).unwrap(), "otro");
        assert!(!c.hay().contains(&ANTIGUO.to_owned()));
    }

    #[test]
    fn sin_poder_escribir_se_juega_igual() {
        let (texto, aviso) = al_empezar(Path::new("/no/existe"), true);
        assert!(texto == config::de_fabrica() && aviso.is_none());
    }
}
