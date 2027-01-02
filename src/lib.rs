//! UltraWing: una nave que nunca se para, por un laberinto de muros y edificios con túneles.

mod aerodeslizador;
mod ajustes;
mod armas;
mod atencion;
mod capitales;
mod casco;
mod caza;
mod chapa;
mod cohetes;
mod config;
mod configurador;
mod construcciones;
mod corbetas;
mod cuerpo;
mod danos;
mod disenos;
mod enemigos;
mod escena;
mod estela;
mod fichas;
mod flota;
mod freno;
mod gravedad;
mod hangar;
mod hangares;
mod huella;
mod idioma;
mod juego;
mod mates;
mod mecha;
mod mundo;
mod nave;
mod objetivos;
mod partidas;
mod sellado;
mod series;
mod solido;
mod sonido;
mod supercorbeta;
mod tablero;
mod torre;
mod turbo;
mod ventanas;
mod viaje;

use config::Config;
use configurador::Configurador;
use eframe::egui;
use mates::Azar;
use partidas::Partidas;
use series::{Retoques, Series};
use std::path::{Path, PathBuf};
use tablero::Tablero;

/// La configuración y el tablero de cada nivel, por orden.
type Niveles = Vec<(Config, Tablero)>;

/// Permite cambiar la entrada de cada fotograma, para manejar el juego desde un guion.
pub type Guion = Box<dyn FnMut(&egui::Context, &mut egui::RawInput)>;

/// Escribe en una carpeta los idiomas del juego, sellados, para repartirlos.
pub fn sellar_idiomas(carpeta: &Path) -> Result<(), String> {
    idioma::sellar_los_de_fabrica(carpeta)
}

/// Lee la configuración y los mapas, abre la ventana y no vuelve hasta que se cierra.
pub fn jugar(guion: Option<Guion>) -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Con `cargo run`, el .conf de al lado es el del repositorio: no se le cambia el nombre.
    let repartido = ir_a_la_carpeta_del_juego();
    let de_idioma = idioma::cargar(Path::new(idioma::CARPETA));
    let (mut fichero, mut aviso) = sellado::al_empezar(Path::new("."), repartido);
    aviso = aviso.or(de_idioma);
    let mut partidas = Partidas::leer(partidas::FICHERO.into());
    partidas.plantilla = Config::plantilla_de(&fichero)?;
    let nada = Retoques::new();
    let ultima = match partidas.ultima_serie() {
        // Lo que se pida en la línea de comandos va antes que lo de la última vez.
        Some(serie) if !args.iter().any(|a| a.starts_with("--plantilla")) => {
            (leer_niveles(&fichero, &con_plantilla(&args, serie), &nada))
                .map_err(|e| eprintln!("aviso: no se puede abrir la última serie elegida: {e}"))
                .ok()
        }
        _ => None,
    };
    let niveles = match ultima.map_or_else(|| leer_niveles(&fichero, &args, &nada), Ok) {
        Ok(niveles) => niveles,
        Err(e) => {
            // Si los que dice la configuración no se pueden abrir, los del juego.
            let suya = Config::plantilla_de(&config::de_fabrica())?;
            let otro = config::escribir_en_mapa(&fichero, "plantilla", Some(&suya));
            let Ok(niveles) = leer_niveles(&otro, &args, &nada) else {
                return Err(e);
            };
            eprintln!("aviso: {e}");
            aviso = Some(sellado::SIN_NIVELES);
            (fichero, partidas.plantilla) = (otro, suya);
            niveles
        }
    };
    // Las demás se leen cuando se eligen: si una está mal, no estropea las otras.
    let configurador = Configurador::new(PathBuf::from("."), fichero.clone())?;
    let series = Series::buscar(
        series::CARPETA,
        fichero,
        Box::new(move |fichero, plantilla, retoques| {
            leer_niveles(fichero, &con_plantilla(&args, plantilla), retoques)
        }),
    )
    .con_azar();
    // El juego no escribe texto: sin método de entrada (ibus) las teclas no se retrasan.
    // SAFETY: todavía no hay más hilos que puedan leer el entorno.
    unsafe { std::env::set_var("XMODIFIERS", "@im=none") };
    juego::abrir(niveles, series, partidas, configurador, aviso, guion)
}

/// Los niveles, la configuración y las partidas están junto al ejecutable, se abra desde donde se
/// abra. Con `cargo run` no lo están, y valen los de la carpeta actual. Devuelve si estaban.
fn ir_a_la_carpeta_del_juego() -> bool {
    let variable = |nombre| std::env::var_os(nombre).map(PathBuf::from);
    let Ok(ejecutable) = std::env::current_exe() else {
        return false;
    };
    let carpeta = carpeta_del_juego(&ejecutable, variable("APPIMAGE"), variable("APPDIR"));
    let Some(carpeta) = carpeta else {
        return false;
    };
    if let Err(e) = std::env::set_current_dir(&carpeta) {
        eprintln!("aviso: no se puede entrar en {}: {e}", carpeta.display());
        return false;
    }
    true
}

/// Un .AppImage se monta en `appdir` para ejecutarse: lo que cuenta es dónde está él.
fn carpeta_del_juego(
    ejecutable: &Path,
    appimage: Option<PathBuf>,
    appdir: Option<PathBuf>,
) -> Option<PathBuf> {
    // Si no se está dentro de `appdir`, las variables son de otro programa que ha abierto este.
    let dentro = appdir.is_some_and(|a| ejecutable.starts_with(a.canonicalize().unwrap_or(a)));
    if let (true, Some(appimage)) = (dentro, appimage) {
        return Some(appimage.parent()?.to_owned());
    }
    let carpeta = ejecutable.parent()?;
    (carpeta.join(series::CARPETA).is_dir()).then(|| carpeta.to_owned())
}

/// Los argumentos, con otra plantilla: manda la última.
fn con_plantilla(args: &[String], plantilla: &str) -> Vec<String> {
    let mut args = args.to_vec();
    args.extend(["--plantilla".into(), plantilla.into()]);
    args
}

/// Se leen todos al empezar: si uno está mal, se sabe antes de jugar.
fn leer_niveles(fichero: &str, args: &[String], retoques: &Retoques) -> Result<Niveles, String> {
    let mut niveles = Config::leer(fichero, args, |nombre| {
        if let Some(texto) = retoques.get(nombre) {
            return Ok(texto.clone());
        }
        std::fs::read_to_string(nombre)
            .map_err(|e| format!("no se puede leer el mapa {nombre}: {e}"))
    })?;
    config::sortear(niveles.iter_mut().map(|n| &mut n.0), &mut Azar::new());
    (niveles.into_iter())
        .map(|(config, mapa)| {
            let tablero = Tablero::new(&config, mapa.as_deref())?;
            if tablero.aislados() {
                let mapa = &config.mapa;
                eprintln!("aviso: hay zonas del mapa {mapa} a las que no se puede llegar");
            }
            Ok((config, tablero))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_niveles_se_buscan_junto_al_ejecutable() {
        let raiz = std::env::temp_dir().join(format!("ico-carpeta-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("juego/levels")).unwrap();
        let raiz = raiz.canonicalize().unwrap();
        let buscar = |ejecutable: &str, appdir: &str| {
            let appimage = raiz.join("descargas/ICO.AppImage");
            carpeta_del_juego(
                &raiz.join(ejecutable),
                Some(appimage),
                Some(raiz.join(appdir)),
            )
        };
        let montado = buscar("montado/usr/bin/icosaedro", "montado");
        let ajeno = buscar("juego/icosaedro", "montado");
        let de_cargo = buscar("target/debug/icosaedro", "montado");
        std::fs::remove_dir_all(&raiz).unwrap();
        assert_eq!(montado, Some(raiz.join("descargas")));
        assert_eq!(ajeno, Some(raiz.join("juego")));
        assert_eq!(de_cargo, None);
    }
}
