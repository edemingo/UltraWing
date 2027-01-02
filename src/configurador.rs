//! La pantalla SETUP: cambia la configuración, la guarda en un fichero y lee otros.

use crate::ajustes::{self, Ajuste, Barra, Control, Pagina, SECCIONES};
use crate::armas::Pieza;
use crate::capitales::CAPITALES;
use crate::config::{self, ALEATORIA, COLORES, Config, FICHERO, en_mapa, escribir_en_mapa};
use crate::enemigos::TIPOS;
use crate::idioma::{self, Idioma, Motivo, con, t};
use crate::juego::{opaco, placa, rotulo, titular};
use crate::nave::Modelo;
use crate::partidas::recortado;
use crate::sellado::{self, EXTENSION, Fallo, TEXTO};
use crate::series::{Retoques, Series};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::text_edit::TextEditState;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Event, FontId, Key, Rect, Response, Role, Sense, Stroke,
    TextEdit, TextureHandle, WidgetInfo, pos2, vec2,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

mod armeria;

/// Las fotos de los modelos: el parámetro que los elige y el nombre de cada uno.
const FOTOS: [(&str, &str, &[u8]); 37] = [
    ("nave-arrow", "", include_bytes!("modelos/arrow.png")),
    ("nave-claw", "", include_bytes!("modelos/claw.png")),
    ("nave-gunner", "", include_bytes!("modelos/gunner.png")),
    ("nave-harpoon", "", include_bytes!("modelos/harpoon.png")),
    ("nave-falcon", "", include_bytes!("modelos/falcon.png")),
    ("nave-kross", "", include_bytes!("modelos/kross.png")),
    ("nave-flatwing", "", include_bytes!("modelos/flatwing.png")),
    ("nave-bullhorn", "", include_bytes!("modelos/bullhorn.png")),
    ("nave-bruiser", "", include_bytes!("modelos/bruiser.png")),
    ("nave-rampart", "", include_bytes!("modelos/rampart.png")),
    ("nave-warden", "", include_bytes!("modelos/warden.png")),
    (
        "modelo-helicopteros",
        "Cobra",
        include_bytes!("modelos/cobra.png"),
    ),
    (
        "modelo-helicopteros",
        "Libelula",
        include_bytes!("modelos/libelula.png"),
    ),
    ("tanques", "", include_bytes!("modelos/mecha.png")),
    ("ligeros", "", include_bytes!("modelos/ligero.png")),
    ("bipedos", "", include_bytes!("modelos/bipedo.png")),
    ("acorazados", "", include_bytes!("modelos/acorazado.png")),
    ("caza-dagger", "", include_bytes!("modelos/dagger.png")),
    (
        "caza-red-scorpion",
        "",
        include_bytes!("modelos/red-scorpion.png"),
    ),
    ("caza-aguijon", "", include_bytes!("modelos/aguijon.png")),
    ("ortoedros", "", include_bytes!("modelos/torre.png")),
    (
        "lanzacohetes",
        "",
        include_bytes!("modelos/lanzacohetes.png"),
    ),
    ("super", "", include_bytes!("modelos/super-corbeta.png")),
    ("corbetas", "", include_bytes!("modelos/corbetas.png")),
    (
        "corbeta-anvil",
        "",
        include_bytes!("modelos/corbeta-anvil.png"),
    ),
    (
        "corbeta-cyclops",
        "",
        include_bytes!("modelos/corbeta-cyclops.png"),
    ),
    (
        "corbeta-moray",
        "",
        include_bytes!("modelos/corbeta-moray.png"),
    ),
    (
        "corbeta-sentinel",
        "",
        include_bytes!("modelos/corbeta-sentinel.png"),
    ),
    (
        "corbeta-mastiff",
        "",
        include_bytes!("modelos/corbeta-mastiff.png"),
    ),
    (
        "corbeta-javelin",
        "",
        include_bytes!("modelos/corbeta-javelin.png"),
    ),
    (
        "corbeta-barracuda",
        "",
        include_bytes!("modelos/corbeta-barracuda.png"),
    ),
    (
        "corbeta-nautilus",
        "",
        include_bytes!("modelos/corbeta-nautilus.png"),
    ),
    (
        "capital-daga",
        "",
        include_bytes!("modelos/capital-daga.png"),
    ),
    (
        "capital-martillo",
        "",
        include_bytes!("modelos/capital-martillo.png"),
    ),
    (
        "capital-tridente",
        "",
        include_bytes!("modelos/capital-tridente.png"),
    ),
    (
        "capital-manta",
        "",
        include_bytes!("modelos/capital-manta.png"),
    ),
    (
        "capital-lanza",
        "",
        include_bytes!("modelos/capital-lanza.png"),
    ),
];

/// Las secciones en las que cada página lleva su foto.
const CON_FOTOS: [&str; 6] = [
    "super.super-corbetas",
    "hangar.naves",
    "hangar.mechas",
    "setup.enemigos",
    "setup.corbetas-enemigas",
    "setup.naves-capitales",
];

/// Los ficheros que caben en la ventana de elegir uno.
const POR_PAGINA: usize = 10;
/// Lo más abajo que puede empezar lo que va detrás de las filas.
const HASTA_LOS_BOTONES: f32 = 612.0;
/// Las letras que puede tener el nombre de un fichero.
const LETRAS: usize = 32;
/// Los que solo cuentan en un laberinto al azar.
const AL_AZAR: [&str; 3] = ["bloqueados", "obstaculos", "edificios"];

const AMARILLO: Color32 = Color32::from_rgb(0xFD, 0xD8, 0x35);
const APAGADO: Color32 = Color32::from_rgb(0x33, 0x40, 0x3A);
const SUAVE: Color32 = Color32::from_rgb(0xAA, 0xB5, 0xB0);

/// Lo que tiene que hacer el juego.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orden {
    Nada,
    /// Se vuelve a la portada: a partir de ahora se juega con lo que hay aquí.
    Volver,
    /// Se ha escrito el fichero que se lee al abrir el juego.
    Guardada,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ventana {
    Abrir,
    Guardar,
    /// De un fichero de texto, y a uno.
    Importar,
    Exportar,
    /// Lo mismo, con los de la carpeta de los idiomas.
    ImportarIdioma,
    ExportarIdioma,
}

impl Ventana {
    /// Cómo acaban los ficheros que enseña.
    fn extension(self) -> &'static str {
        match self {
            Self::Abrir | Self::Guardar => EXTENSION,
            Self::Importar | Self::Exportar => TEXTO,
            Self::ImportarIdioma | Self::ExportarIdioma => idioma::TEXTO,
        }
    }

    /// Si en ella se escribe un nombre.
    fn escribe(self) -> bool {
        matches!(self, Self::Guardar | Self::Exportar | Self::ExportarIdioma)
    }

    fn de_idiomas(self) -> bool {
        matches!(self, Self::ImportarIdioma | Self::ExportarIdioma)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Boton {
    Abrir,
    Guardar,
    GuardarComo,
    DeSerie,
    Importar,
    Exportar,
    Volver,
}

const BOTONES: [(&str, Boton, f32); 7] = [
    ("setup.abrir", Boton::Abrir, 290.0),
    ("portada.guardar", Boton::Guardar, 425.0),
    ("setup.guardar-como", Boton::GuardarComo, 560.0),
    ("setup.restaurar", Boton::DeSerie, 695.0),
    ("setup.importar", Boton::Importar, 830.0),
    ("setup.exportar", Boton::Exportar, 965.0),
    ("portada.volver", Boton::Volver, 1100.0),
];

pub struct Configurador {
    carpeta: PathBuf,
    /// El fichero que se está cambiando, y lo que decía al leerlo o al guardarlo.
    fichero: String,
    texto: String,
    guardada: Config,
    config: Config,
    /// La serie que se elige aquí; si no, sigue la que esté.
    serie: Option<usize>,
    seccion: usize,
    paginas: [usize; SECCIONES.len()],
    /// El ajuste que se explica.
    mirado: Option<&'static str>,
    /// En la página de una nave: el hueco elegido, la pieza que se señala y la que se arrastra.
    hueco: usize,
    apuntada: Option<Pieza>,
    arrastrada: Option<Pieza>,
    /// La que se ve en las páginas de los enemigos.
    pestana: usize,
    ventana: Option<Ventana>,
    ficheros: Vec<String>,
    hoja: usize,
    /// Lo que se escribe para guardar con otro nombre, y el que se va a pisar si se insiste.
    nombre: String,
    /// Si hay que seleccionarlo entero, para escribir otro encima.
    seleccionar: bool,
    pisar: Option<String>,
    mensaje: String,
    /// Lo que dicen los niveles de una serie, para no leerlos en cada fotograma.
    fijados: Option<(usize, HashSet<String>)>,
    fotos: Vec<TextureHandle>,
    /// Los mapas que se han mirado o cambiado.
    mapas: Vec<Mapa>,
    /// Si alguno ha cambiado desde que se juega con ellos, aunque ya se haya guardado.
    pub mapas_tocados: bool,
    hoja_de_niveles: usize,
}

/// Un mapa en la página de los niveles.
struct Mapa {
    fichero: String,
    /// Lo que dice el fichero, y lo que diría al guardarlo.
    guardado: String,
    texto: String,
}

/// Lo que se cambia de cada mapa: la nave y, por su puesto en `Config::clases`, los enemigos.
const DE_MAPA: [&str; 7] = [
    "nave-capital",
    "helicopteros",
    "tanques",
    "ligeros",
    "bipedos",
    "acorazados",
    "cazas",
];
/// Los niveles que caben en una hoja.
const NIVELES_POR_HOJA: usize = 14;

/// La pantalla se diseña en 1280 x 720 y se estira a lo que mida la ventana.
#[derive(Clone, Copy)]
pub struct Lienzo {
    origen: egui::Pos2,
    pub escala: f32,
    pub verde: Color32,
}

impl Lienzo {
    pub fn new(zona: Rect, verde: Color32) -> Self {
        let escala = (zona.width() / 1280.0).min(zona.height() / 720.0);
        Self {
            origen: zona.center() - vec2(640.0, 360.0) * escala,
            escala,
            verde,
        }
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let esquina = self.origen + vec2(x, y) * self.escala;
        Rect::from_min_size(esquina, vec2(w, h) * self.escala)
    }

    pub fn punto(&self, x: f32, y: f32) -> egui::Pos2 {
        self.origen + vec2(x, y) * self.escala
    }

    pub fn letra(&self, tamano: f32) -> FontId {
        FontId::proportional(tamano * self.escala)
    }

    pub fn escribe(&self, ui: &egui::Ui, (x, y): (f32, f32), tamano: f32, color: Color32, t: &str) {
        let (sitio, letra) = (self.punto(x, y), self.letra(tamano));
        ui.painter()
            .text(sitio, Align2::LEFT_CENTER, t, letra, color);
    }

    /// Un trozo que se puede pulsar o arrastrar.
    pub fn toca(
        &self,
        ui: &egui::Ui,
        sitio: Rect,
        id: impl std::hash::Hash + std::fmt::Debug,
        nombre: &str,
    ) -> Response {
        let r = ui.interact(sitio, ui.scope_id().with(id), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, nombre));
        r.on_hover_cursor(CursorIcon::PointingHand)
    }

    /// Un botón como los de la portada. Devuelve si se ha pulsado.
    pub fn boton(&self, ui: &egui::Ui, sitio: Rect, nombre: &str, puesto: bool) -> bool {
        self.boton_de(ui, sitio, nombre, puesto, 19.0)
    }

    /// Con las letras de otro tamaño.
    pub fn boton_de(
        &self,
        ui: &egui::Ui,
        sitio: Rect,
        nombre: &str,
        puesto: bool,
        letra: f32,
    ) -> bool {
        let r = self.toca(ui, sitio, ("boton", nombre), t(nombre));
        let encendido = puesto || r.hovered() || r.has_focus();
        let (fondo, letras) = if encendido {
            (self.verde, Color32::BLACK)
        } else {
            (Color32::from_black_alpha(200), Color32::WHITE)
        };
        let borde = Stroke::new(2.0 * self.escala, self.verde);
        placa(ui.painter(), sitio, fondo, borde);
        rotulo(ui.painter(), sitio, t(nombre), letras, letra * self.escala);
        r.clicked()
    }
}

/// Los centros de las columnas de la página de los niveles.
const COLUMNAS: [f32; 7] = [540.0, 693.0, 792.0, 891.0, 990.0, 1089.0, 1188.0];

/// Lo que mide una fila.
const ALTO: f32 = 33.0;

/// El sitio de una fila de la página, en el lienzo.
fn fila(i: usize) -> f32 {
    64.0 + i as f32 * ALTO
}

/// De una sección a la siguiente, en el menú.
const ENTRE_SECCIONES: f32 = 35.0;

/// Lo que mide el botón de cada página de una sección, y lo que queda entre dos, según las que tenga.
fn juntas(paginas: usize) -> (f32, f32) {
    match paginas {
        0..=5 => (44.0, 4.0),
        6..=7 => (37.0, 4.0),
        8..=10 => (28.0, 4.0),
        _ => (21.0, 1.0),
    }
}

impl Configurador {
    pub fn new(carpeta: PathBuf, texto: String) -> Result<Self, String> {
        let config = ajustes::leer(&texto)?;
        Ok(Self {
            carpeta,
            fichero: FICHERO.into(),
            texto,
            guardada: config.clone(),
            config,
            serie: None,
            seccion: 0,
            paginas: [0; SECCIONES.len()],
            mirado: None,
            hueco: 0,
            apuntada: None,
            arrastrada: None,
            pestana: 0,
            ventana: None,
            ficheros: Vec::new(),
            hoja: 0,
            nombre: String::new(),
            seleccionar: false,
            pisar: None,
            mensaje: String::new(),
            fijados: None,
            fotos: Vec::new(),
            mapas: Vec::new(),
            mapas_tocados: false,
            hoja_de_niveles: 0,
        })
    }

    pub fn cargar_fotos(&mut self, ctx: &egui::Context) -> Result<(), image::ImageError> {
        for (parametro, modelo, png) in FOTOS {
            let foto = image::load_from_memory(png)?.into_rgba8();
            let tamano = [foto.width() as usize, foto.height() as usize];
            let foto = egui::ColorImage::from_rgba_unmultiplied(tamano, &foto);
            let nombre = format!("{parametro}-{modelo}");
            (self.fotos).push(ctx.load_texture(nombre, foto, Default::default()));
        }
        Ok(())
    }

    /// Al entrar.
    pub fn abrir(&mut self) {
        (self.serie, self.ventana, self.mensaje) = (None, None, String::new());
        self.fijados = None;
        // Los ficheros pueden haber cambiado: solo se conserva lo que está sin guardar.
        self.mapas.retain(|m| m.texto != m.guardado);
        self.hoja_de_niveles = 0;
    }

    /// Los mapas cambiados y sin guardar.
    pub fn retoques(&self) -> Retoques {
        (self.mapas.iter().filter(|m| m.texto != m.guardado))
            .map(|m| (m.fichero.clone(), m.texto.clone()))
            .collect()
    }

    /// Lo que se ha cambiado y no se ha guardado, en la configuración y en los mapas.
    fn sin_guardar(&self) -> usize {
        let en_mapas = self.mapas.iter().map(|m| {
            let cambia = |n: &&&str| en_mapa(&m.texto, n) != en_mapa(&m.guardado, n);
            DE_MAPA.iter().filter(cambia).count()
        });
        self.cambios().len() + en_mapas.sum::<usize>()
    }

    fn guardar_mapas(&mut self) -> Result<(), String> {
        for m in self.mapas.iter_mut().filter(|m| m.texto != m.guardado) {
            // Primero en otro: si algo falla a medias, no se pierde el que había.
            let nuevo = format!("{}.tmp", m.fichero);
            std::fs::write(&nuevo, &m.texto)
                .and_then(|()| std::fs::rename(&nuevo, &m.fichero))
                .map_err(|e| format!("no se puede guardar {}: {e}", m.fichero))?;
            m.guardado.clone_from(&m.texto);
        }
        self.fijados = None;
        Ok(())
    }

    /// Lo que habría en el fichero si se guardara ahora.
    pub fn texto_nuevo(&self) -> Result<String, String> {
        ajustes::escribir(&self.texto, &self.cambios())
    }

    pub fn serie(&self) -> Option<usize> {
        self.serie
    }

    /// Los niveles que dice el fichero.
    pub fn plantilla(&self) -> String {
        ajustes::valor(&self.config, "plantilla")
    }

    pub fn color_menus(&self) -> u32 {
        self.config.color_menus
    }

    /// Si se ha elegido jugar a pantalla completa.
    pub fn pantalla_completa(&self) -> bool {
        self.config.pantalla_completa
    }

    pub fn idioma(&self) -> Idioma {
        self.config.idioma
    }

    /// Enseña una página, con lo que explica uno de sus ajustes.
    #[cfg(test)]
    pub fn ir_a(&mut self, seccion: usize, pagina: usize, mirado: Option<&'static str>) {
        self.seccion = seccion;
        self.paginas[seccion] = pagina;
        self.mirado = mirado;
    }

    /// Abre una de las ventanas, o cierra la que haya.
    #[cfg(test)]
    pub fn ir_a_ventana(&mut self, cual: Option<usize>) {
        use Ventana::*;
        self.ventana = None;
        if let Some(i) = cual {
            let todas = [
                Abrir,
                Guardar,
                Importar,
                Exportar,
                ImportarIdioma,
                ExportarIdioma,
            ];
            self.abrir_ventana(todas[i]);
        }
    }

    pub fn avisar(&mut self, mensaje: &str) {
        self.mensaje = mensaje.into();
    }

    fn cambios(&self) -> Vec<(&'static str, String)> {
        ajustes::cambios(&self.guardada, &self.config)
    }

    fn pagina(&self) -> &'static Pagina {
        &SECCIONES[self.seccion].paginas[self.paginas[self.seccion]]
    }

    /// Lee otro fichero. Lo que hubiera sin guardar se pierde; si está mal, no cambia nada.
    fn leer(&mut self, fichero: &str, series: &Series) {
        let leido = sellado::leer(&self.carpeta.join(fichero)).and_then(|texto| {
            let texto = config::al_dia(&texto).unwrap_or(texto);
            let (texto, _) = config::sin_lineas_malas(&texto);
            Ok((ajustes::leer(&texto).map_err(Fallo::Otro)?, texto))
        });
        self.mensaje = match leido {
            Ok((config, texto)) => {
                self.cambiar_a(config.clone(), series);
                (self.guardada, self.texto) = (config, texto);
                self.fichero = fichero.into();
                con("setup.se-ha-leido", &[&fichero])
            }
            Err(e) => {
                eprintln!("aviso: {fichero}: {e:?}");
                t("setup.este-fichero-esta-estropeado").into()
            }
        };
    }

    /// Pone lo que dice un fichero de texto, sin guardarlo. Si algo está mal, dice dónde y no cambia nada.
    fn importar(&mut self, fichero: &str, series: &Series) {
        let texto = match std::fs::read_to_string(self.carpeta.join(fichero)) {
            Ok(texto) => texto,
            Err(e) => {
                eprintln!("aviso: no se puede leer {fichero}: {e}");
                self.mensaje = t("setup.este-fichero-no-se-puede").into();
                return;
            }
        };
        if let Some((numero, linea, error)) = config::linea_mala(&texto) {
            eprintln!("aviso: {fichero}, línea {numero}: {error}");
            self.mensaje = con(
                "setup.no-ha-cambiado-nada",
                &[&numero, &recortado(linea, 40)],
            );
            return;
        }
        let texto = config::al_dia(&texto).unwrap_or(texto);
        match ajustes::leer(&texto) {
            Ok(config) => {
                self.cambiar_a(config, series);
                self.mensaje = con(
                    "setup.importado-guardar-lo-conserva",
                    &[&recortado(fichero, 24)],
                );
            }
            Err(e) => eprintln!("aviso: {fichero}: {e}"),
        }
    }

    /// Escribe en un fichero de texto lo que hay ahora, guardado o no.
    fn exportar(&mut self, fichero: &str) {
        let escrito = (self.texto_nuevo())
            .and_then(|texto| sellado::escribir(&self.carpeta.join(fichero), texto.as_bytes()));
        self.mensaje = match escrito {
            Ok(()) => {
                self.ventana = None;
                con("setup.exportado", &[&fichero])
            }
            Err(e) => {
                eprintln!("aviso: {e}");
                t("setup.no-se-ha-podido-guardar").into()
            }
        };
    }

    fn carpeta_de_idiomas(&self) -> PathBuf {
        self.carpeta.join(idioma::CARPETA)
    }

    /// Sella un idioma de un fichero de texto y lo elige. Si ya estaba, hay que pedirlo dos veces.
    fn importar_idioma(&mut self, fichero: &str) {
        let carpeta = self.carpeta_de_idiomas();
        let suyo = idioma::de_fichero(fichero);
        let esta = suyo.is_some_and(|i| idioma::lenguas().iter().any(|l| l.idioma == i));
        if esta && self.pisar.as_deref() != Some(fichero) {
            self.mensaje = con("setup.ese-idioma-ya-esta", &[&recortado(fichero, 24)]);
            self.pisar = Some(fichero.into());
            return;
        }
        self.pisar = None;
        self.mensaje = match idioma::importar(&carpeta, fichero) {
            Ok((cual, faltan)) => {
                self.poner("idioma", cual.codigo());
                self.ventana = None;
                let fichero = recortado(fichero, 24);
                match faltan {
                    0 => con("setup.importado-guardar-lo-conserva", &[&fichero]),
                    n => con("setup.idioma-importado-faltan", &[&fichero, &n]),
                }
            }
            Err(fallo) => match fallo {
                idioma::Fallo::Nombre => t("setup.no-es-un-codigo-de-idioma").into(),
                idioma::Fallo::NoSeLee => t("setup.este-fichero-no-se-puede").into(),
                idioma::Fallo::NoEsUtf8 => t("setup.el-idioma-no-esta-en-utf-8").into(),
                idioma::Fallo::Vacio => t("setup.el-idioma-no-tiene-textos").into(),
                idioma::Fallo::NoSeEscribe => t("setup.no-se-ha-podido-guardar").into(),
                idioma::Fallo::Linea(numero, motivo) => {
                    let motivo = t(match motivo {
                        Motivo::SinIgual => "setup.linea-sin-igual",
                        Motivo::NoExiste => "setup.linea-clave-desconocida",
                        Motivo::Repetida => "setup.linea-clave-repetida",
                        Motivo::Huecos => "setup.linea-con-otros-huecos",
                    });
                    con("setup.no-ha-cambiado-nada", &[&numero, &motivo])
                }
            },
        };
    }

    /// Escribe en un fichero de texto el idioma elegido, para traducirlo o mejorarlo.
    fn exportar_idioma(&mut self, fichero: &str) {
        let carpeta = self.carpeta_de_idiomas();
        self.mensaje = match idioma::exportar(&carpeta, self.config.idioma, fichero) {
            Ok(()) => {
                self.ventana = None;
                con(
                    "setup.exportado",
                    &[&format!("{}/{fichero}", idioma::CARPETA)],
                )
            }
            Err(e) => {
                eprintln!("aviso: {e}");
                t("setup.no-se-ha-podido-guardar").into()
            }
        };
    }

    /// Debajo del idioma, los botones para traer uno de un fichero de texto y para sacarlo.
    fn botones_de_idioma(&mut self, ui: &egui::Ui, l: Lienzo, pagina: &'static Pagina) {
        if !(pagina.ajustes.iter()).any(|a| matches!(a.control, Control::Idioma)) {
            return;
        }
        for (x, nombre, ventana) in [
            (440.0, "setup.importar-idioma", Ventana::ImportarIdioma),
            (672.0, "setup.exportar-idioma", Ventana::ExportarIdioma),
        ] {
            if l.boton_de(ui, l.rect(x, 112.0, 222.0, 32.0), nombre, false, 15.0) {
                self.abrir_ventana(ventana);
                ui.ctx().request_repaint();
            }
        }
    }

    /// Pone otra configuración, y cierra la ventana.
    fn cambiar_a(&mut self, config: Config, series: &Series) {
        // Si pide otros niveles, se cambia a ellos.
        let plantilla = ajustes::valor(&config, "plantilla");
        if plantilla != self.plantilla() {
            self.serie = (series.lista().iter()).position(|s| s.plantilla == plantilla);
        }
        (self.config, self.ventana) = (config, None);
    }

    /// Escribe la configuración en un fichero, que pasa a ser el que se está cambiando.
    fn guardar(&mut self, fichero: &str) -> Orden {
        if let Err(e) = self.guardar_mapas() {
            eprintln!("aviso: {e}");
            self.mensaje = t("setup.no-se-ha-podido-guardar").into();
            return Orden::Nada;
        }
        let sitio = self.carpeta.join(fichero);
        // Si es el mismo, se respeta lo que se le haya cambiado por fuera.
        let texto = match sellado::leer(&sitio) {
            Ok(texto) if fichero == self.fichero => texto,
            _ => self.texto.clone(),
        };
        let escrito = ajustes::escribir(&texto, &self.cambios()).and_then(|texto| {
            let config = ajustes::leer(&texto)?;
            sellado::guardar(&sitio, &texto)?;
            Ok((config, texto))
        });
        match escrito {
            Ok((config, texto)) => {
                (self.guardada, self.config, self.texto) = (config.clone(), config, texto);
                (self.fichero, self.ventana) = (fichero.into(), None);
                self.mensaje = con("setup.guardado", &[&fichero]);
                if fichero == FICHERO {
                    return Orden::Guardada;
                }
            }
            Err(e) => {
                eprintln!("aviso: no se puede guardar {fichero}: {e}");
                self.mensaje = t("setup.no-se-ha-podido-guardar").into();
            }
        }
        Orden::Nada
    }

    /// Guarda, o exporta, con el nombre escrito. Si ya hay uno que se llama así, hay que pedirlo dos veces.
    fn guardar_como(&mut self, ventana: Ventana) -> Orden {
        let fichero = if ventana.de_idiomas() {
            // Con sus mayúsculas: es-ES.
            idioma::de_fichero(self.nombre.trim()).map(|i| format!("{i:?}{}", idioma::TEXTO))
        } else {
            nombre_de_fichero(&self.nombre, ventana.extension())
        };
        let Some(fichero) = fichero else {
            self.mensaje = t(if ventana.de_idiomas() {
                "setup.no-es-un-codigo-de-idioma"
            } else {
                "setup.escribe-antes-un-nombre"
            })
            .into();
            return Orden::Nada;
        };
        if self.carpeta_de(ventana).join(&fichero).exists() && self.pisar.as_ref() != Some(&fichero)
        {
            self.mensaje = con("setup.ya-existe-pulsa-guardar-otra", &[&fichero]);
            self.pisar = Some(fichero);
            return Orden::Nada;
        }
        self.pisar = None;
        if ventana == Ventana::Exportar {
            self.exportar(&fichero);
            return Orden::Nada;
        }
        if ventana == Ventana::ExportarIdioma {
            self.exportar_idioma(&fichero);
            return Orden::Nada;
        }
        self.guardar(&fichero)
    }

    fn carpeta_de(&self, ventana: Ventana) -> PathBuf {
        if ventana.de_idiomas() {
            self.carpeta_de_idiomas()
        } else {
            self.carpeta.clone()
        }
    }

    fn abrir_ventana(&mut self, ventana: Ventana) {
        self.ficheros = configuraciones(&self.carpeta_de(ventana), ventana.extension());
        self.nombre = if ventana.de_idiomas() {
            self.config.idioma.codigo().into()
        } else {
            sin_extension(&self.fichero).into()
        };
        (self.ventana, self.hoja, self.pisar) = (Some(ventana), 0, None);
        self.seleccionar = true;
        self.mensaje.clear();
    }

    /// Deja la página como viene de serie.
    fn de_serie(&mut self) {
        if self.en_los_niveles() {
            // De los mapas no hay otros valores de serie que los de sus ficheros.
            for m in &mut self.mapas {
                m.texto.clone_from(&m.guardado);
            }
            self.mapas_tocados = true;
            self.mensaje = t("setup.los-niveles-estan-otra-vez").into();
            return;
        }
        let serie = Config::default();
        for ajuste in self.pagina().ajustes {
            // Los niveles no se tocan: el programa no trae ninguno.
            if !matches!(ajuste.control, Control::Niveles) {
                self.poner(ajuste.nombre, &ajustes::valor(&serie, ajuste.nombre));
            }
        }
        self.mensaje = con(
            "setup.puestos-los-valores-de-serie",
            &[&t(self.pagina().nombre)],
        );
    }

    fn poner(&mut self, nombre: &'static str, valor: &str) {
        if let Err(e) = self.config.aplicar(nombre, valor) {
            eprintln!("aviso: {e}");
        }
        self.mensaje.clear();
    }

    /// `actual` es la serie que se está jugando.
    pub fn mostrar(
        &mut self,
        ui: &mut egui::Ui,
        zona: Rect,
        verde: u32,
        series: &Series,
        actual: usize,
    ) -> Orden {
        let l = Lienzo::new(zona, opaco(verde));
        ui.painter()
            .rect_filled(zona, 0.0, Color32::from_black_alpha(238));
        let escape = ui.input(|i| i.key_pressed(Key::Escape));
        if let Some(ventana) = self.ventana {
            if escape {
                self.ventana = None;
                self.mensaje.clear();
                return Orden::Nada;
            }
            return self.elegir_fichero(ui, l, series, ventana);
        }
        self.menu(ui, l);
        let serie = self.serie.unwrap_or(actual);
        let fijados = match self.fijados.take() {
            Some((de, fijados)) if de == serie => fijados,
            _ => fijados_por(&series.lista()[serie].mapas),
        };
        let pagina = self.pagina();
        ui.painter().text(
            l.punto(290.0, 40.0),
            Align2::LEFT_CENTER,
            t(pagina.nombre),
            titular(22.0 * l.escala),
            Color32::WHITE,
        );
        if self.en_los_niveles() {
            let serie = &series.lista()[serie];
            self.niveles(ui, l, &serie.mapas);
            let carpeta = Path::new(&serie.plantilla).to_string_lossy();
            let ficheros = con("setup.ficheros", &[&recortado(&carpeta, 40)]);
            return self.pie(ui, l, escape, ficheros);
        }
        self.armeria(ui, l, pagina);
        for (y, ajuste) in self.filas(pagina) {
            let fijo = fijados.contains(ajuste.nombre);
            self.fila(ui, l, y, ajuste, fijo, series, serie);
        }
        self.color_por_defecto(ui, l, pagina);
        self.botones_de_idioma(ui, l, pagina);
        for ajuste in pagina.ajustes {
            if let Control::Modelo(nombres) = ajuste.control
                && self.con_modelos(pagina)
            {
                self.modelos(ui, l, ajuste.nombre, &nombres());
            }
        }
        self.explicacion(ui, l, pagina, &fijados);
        self.fijados = Some((serie, fijados));
        let fichero = con("setup.fichero", &[&self.fichero]);
        self.pie(ui, l, escape, fichero)
    }

    /// Las secciones, y las páginas de la que está abierta.
    fn menu(&mut self, ui: &egui::Ui, l: Lienzo) {
        ui.painter().text(
            l.punto(44.0, 46.0),
            Align2::LEFT_CENTER,
            t("portada.ajustes"),
            titular(34.0 * l.escala),
            Color32::WHITE,
        );
        let mut y = 88.0;
        for (i, seccion) in SECCIONES.iter().enumerate() {
            let abierta = self.seccion == i;
            if l.boton(ui, l.rect(44.0, y, 210.0, 31.0), seccion.nombre, abierta) {
                (self.seccion, self.mirado) = (i, None);
                self.mensaje.clear();
            }
            y += ENTRE_SECCIONES;
            // La de las auxiliares, solo si se usan.
            let avanzadas = self.config.armas_avanzadas;
            let vale = |j: usize| avanzadas || seccion.paginas[j].nombre != "armas.ralentizador";
            if !vale(self.paginas[i]) {
                self.paginas[i] = 0;
            }
            if !abierta || seccion.paginas.len() < 2 {
                continue;
            }
            // Si son muchas, más juntas.
            let (alto, hueco) = juntas(seccion.paginas.len());
            for (j, pagina) in (seccion.paginas.iter().enumerate()).filter(|(j, _)| vale(*j)) {
                let sitio = l.rect(70.0, y, 184.0, alto);
                let r = l.toca(ui, sitio, ("pagina", i, j), t(pagina.nombre));
                let puesta = self.paginas[i] == j;
                let fondo = match (puesta, r.hovered() || r.has_focus()) {
                    (true, _) => l.verde.gamma_multiply(0.18),
                    (_, true) => l.verde.gamma_multiply(0.09),
                    _ => Color32::TRANSPARENT,
                };
                let pintor = ui.painter();
                pintor.rect_filled(sitio, 0.0, fondo);
                let raya = if puesta { l.verde } else { APAGADO };
                pintor.rect_filled(l.rect(70.0, y, 3.0, alto), 0.0, raya);
                let mut x = 86.0;
                // En lo común a todas las naves, la foto sería siempre la misma.
                if CON_FOTOS.contains(&SECCIONES[i].nombre)
                    && let Some(foto) = pagina.foto.and_then(|p| self.foto(p))
                {
                    let margen = if alto > 30.0 { 4.0 } else { 2.0 };
                    let foto_alto = alto - 2.0 * margen;
                    let ancho = foto_alto * 4.0 / 3.0;
                    let sitio = l.rect(130.0 - ancho, y + margen, ancho, foto_alto);
                    pintar(ui, foto, sitio, Color32::WHITE);
                    x = 140.0;
                }
                l.escribe(
                    ui,
                    (x, y + alto / 2.0),
                    15.0,
                    Color32::WHITE,
                    t(pagina.nombre),
                );
                if r.clicked() {
                    (self.paginas[i], self.mirado, self.hueco) = (j, None, 0);
                    self.mensaje.clear();
                }
                y += alto + hueco;
            }
            y += 6.0;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fila(
        &mut self,
        ui: &egui::Ui,
        l: Lienzo,
        y: f32,
        ajuste: &'static Ajuste,
        fijo: bool,
        series: &Series,
        serie: usize,
    ) {
        let nombre = ajuste.nombre;
        let sitio = l.rect(290.0, y, 610.0, ALTO);
        let encima = ui.rect_contains_pointer(sitio);
        if encima {
            self.mirado = Some(nombre);
        }
        if self.mirado == Some(nombre) {
            (ui.painter()).rect_filled(sitio, 0.0, Color32::from_white_alpha(10));
        }
        let raya = l.rect(290.0, y + ALTO - 1.0, 610.0, 1.0);
        ui.painter().rect_filled(raya, 0.0, Color32::from_gray(38));
        let medio = y + ALTO / 2.0;
        let color = if fijo {
            Color32::from_gray(140)
        } else {
            Color32::WHITE
        };
        l.escribe(ui, (298.0, medio), 16.0, color, t(ajuste.titulo));
        let largo = (ui.painter())
            .layout_no_wrap(t(ajuste.titulo).into(), l.letra(16.0), color)
            .size();
        let x = 308.0 + largo.x / l.escala;
        let (unidad, tono) = match (fijo, AL_AZAR.contains(&nombre)) {
            (true, false) => (t("setup.lo-dicen-los-niveles"), AMARILLO),
            _ => (t(ajuste.unidad), SUAVE),
        };
        l.escribe(ui, (x, medio + 1.0), 12.5, tono, unidad);
        let ahora = ajustes::valor(&self.config, nombre);
        let cambiado = ahora != ajustes::valor(&self.guardada, nombre);
        let color = if cambiado { AMARILLO } else { color };
        match ajuste.control {
            Control::Barra(barra) => {
                let visto = barra.visto(ahora.parse().unwrap_or_default());
                if let Some(nuevo) = barra_en(ui, l, medio, ajuste, &barra, visto, encima)
                    && nuevo.to_string() != ahora
                {
                    self.poner(nombre, &nuevo.to_string());
                }
                let (sitio, letra) = (l.punto(892.0, medio), l.letra(16.0));
                let valor = self.numero(nombre);
                let visto = if ajustes::segun_el_nivel(nombre, valor) {
                    t("setup.nivel").into()
                } else {
                    barra.visto(valor).to_string()
                };
                (ui.painter()).text(sitio, Align2::RIGHT_CENTER, visto, letra, color);
            }
            Control::Interruptor => {
                let puesto = ahora == "1";
                let sitio = l.rect(836.0, y + 5.0, 56.0, 23.0);
                let r = l.toca(ui, sitio, ("interruptor", nombre), t(ajuste.titulo));
                let (fondo, lado) = if puesto {
                    (l.verde, 866.0)
                } else {
                    (APAGADO, 840.0)
                };
                let borde = if r.hovered() || r.has_focus() {
                    Color32::WHITE
                } else {
                    l.verde
                };
                placa(
                    ui.painter(),
                    sitio,
                    fondo,
                    Stroke::new(1.5 * l.escala, borde),
                );
                let boton = l.rect(lado, y + 8.0, 20.0, 17.0);
                placa(ui.painter(), boton, Color32::WHITE, Stroke::NONE);
                let (texto, letra) = (
                    if puesto { t("setup.si") } else { t("setup.no") },
                    l.letra(16.0),
                );
                let sitio = l.punto(824.0, medio);
                (ui.painter()).text(sitio, Align2::RIGHT_CENTER, texto, letra, color);
                if r.clicked() {
                    self.poner(nombre, if puesto { "0" } else { "1" });
                }
            }
            Control::Color => self.colores(ui, l, y, nombre, &ahora),
            Control::Niveles => {
                let cuantas = series.lista().len();
                let mut elegida = None;
                for (signo, x, paso) in [("<", 610.0, cuantas - 1), (">", 868.0, 1)] {
                    if pulsador(ui, l, l.rect(x, y + 4.0, 26.0, 25.0), signo, nombre).clicked() {
                        elegida = Some((serie + paso) % cuantas);
                    }
                }
                let (sitio, letra) = (l.punto(752.0, medio), l.letra(16.0));
                let texto = recortado(t(&series.lista()[serie].nombre), 24);
                (ui.painter()).text(sitio, Align2::CENTER_CENTER, texto, letra, color);
                if let Some(i) = elegida {
                    self.serie = Some(i);
                    self.poner(nombre, &series.lista()[i].plantilla);
                }
            }
            Control::Idioma => {
                let lenguas = idioma::lenguas();
                let (cuantas, puesta) = (lenguas.len(), idioma::sitio(self.config.idioma));
                for (signo, x, paso) in [("<", 610.0, cuantas - 1), (">", 868.0, 1)] {
                    if pulsador(ui, l, l.rect(x, y + 4.0, 26.0, 25.0), signo, nombre).clicked() {
                        let otra = lenguas[(puesta + paso) % cuantas].idioma;
                        self.poner(nombre, otra.codigo());
                    }
                }
                let (sitio, letra) = (l.punto(752.0, medio), l.letra(16.0));
                let texto = recortado(lenguas[puesta].nombre(), 24);
                (ui.painter()).text(sitio, Align2::CENTER_CENTER, texto, letra, color);
            }
            Control::Lista(nombres) => {
                let cuantos = nombres.len();
                let puesto = nombres.iter().position(|(n, _)| *n == ahora).unwrap_or(0);
                for (signo, x, paso) in [("<", 610.0, cuantos - 1), (">", 868.0, 1)] {
                    if pulsador(ui, l, l.rect(x, y + 4.0, 26.0, 25.0), signo, nombre).clicked() {
                        self.poner(nombre, nombres[(puesto + paso) % cuantos].0);
                    }
                }
                let (sitio, letra) = (l.punto(752.0, medio), l.letra(16.0));
                let texto = t(nombres[puesto].1);
                (ui.painter()).text(sitio, Align2::CENTER_CENTER, texto, letra, color);
            }
            Control::Modelo(_) | Control::Armas | Control::Auxiliares => {}
        }
    }

    fn numero(&self, nombre: &str) -> f32 {
        (ajustes::valor(&self.config, nombre).parse()).unwrap_or_default()
    }

    /// Los colores con nombre y, si es otro, el que tiene.
    fn colores(&mut self, ui: &egui::Ui, l: Lienzo, y: f32, nombre: &'static str, ahora: &str) {
        let otro = !COLORES.iter().any(|(n, _)| *n == ahora);
        let suyo = u32::from_str_radix(ahora, 16).ok().filter(|_| otro);
        let de_serie = ajustes::valor(&Config::default(), nombre);
        let el_de_serie = u32::from_str_radix(&de_serie, 16).ok();
        let muestras = (COLORES.iter().map(|(n, c)| (n.to_string(), *c)))
            .chain(suyo.or(el_de_serie).map(|c| (format!("{c:06X}"), c)));
        for (i, (texto, color)) in muestras.enumerate() {
            let sitio = l.rect(610.0 + i as f32 * 26.0, y + 6.0, 21.0, 21.0);
            let r = l.toca(ui, sitio, ("color", nombre, i), &texto);
            let borde = if texto == ahora {
                Stroke::new(3.0 * l.escala, l.verde)
            } else if r.hovered() || r.has_focus() {
                Stroke::new(2.0 * l.escala, Color32::WHITE)
            } else {
                Stroke::new(1.0, Color32::from_gray(90))
            };
            let pintor = ui.painter();
            pintor.rect_filled(sitio, 0.0, opaco(color));
            pintor.rect_stroke(sitio, 0.0, borde, egui::StrokeKind::Outside);
            if r.clicked() {
                self.poner(nombre, &texto);
            }
        }
    }

    /// El botón que devuelve los colores que se ven a los de fábrica, debajo de la última fila. Apagado, si ya lo son.
    fn color_por_defecto(&mut self, ui: &egui::Ui, l: Lienzo, pagina: &'static Pagina) {
        let filas = self.filas(pagina);
        let serie = Config::default();
        let colores: Vec<_> = (filas.iter())
            .filter(|(_, a)| {
                // De una nave, también cómo se ven sus aristas.
                let de_aristas = ["ancho-aristas-", "brillo-aristas-"];
                matches!(a.control, Control::Color)
                    || de_aristas.iter().any(|p| a.nombre.starts_with(p))
            })
            .map(|(_, a)| (a.nombre, ajustes::valor(&serie, a.nombre)))
            .collect();
        let ultima = filas.iter().map(|(y, _)| *y).fold(0.0, f32::max);
        if colores.is_empty() {
            return;
        }
        let y = (ultima + ALTO + 8.0).min(HASTA_LOS_BOTONES);
        let sitio = l.rect(690.0, y, 206.0, 29.0);
        let cambiados = (colores.iter()).any(|(n, v)| ajustes::valor(&self.config, n) != *v);
        let nombre = "setup.color-por-defecto";
        if !cambiados {
            ui.painter().text(
                sitio.center(),
                Align2::CENTER_CENTER,
                t(nombre).to_uppercase(),
                titular(14.0 * l.escala),
                APAGADO,
            );
            return;
        }
        if l.boton_de(ui, sitio, nombre, false, 14.0) {
            for (nombre, valor) in colores {
                self.poner(nombre, &valor);
            }
            self.mensaje = con("setup.los-colores-vuelven-a-ser", &[&t(pagina.nombre)]);
        }
    }

    /// Las fotos de los modelos, para elegir uno.
    fn modelos(&mut self, ui: &egui::Ui, l: Lienzo, nombre: &'static str, nombres: &[&str]) {
        let ahora = ajustes::valor(&self.config, nombre);
        for (i, modelo) in nombres.iter().enumerate() {
            let sitio = l.rect(290.0 + i as f32 * 206.0, 499.0, 198.0, 110.0);
            let r = l.toca(ui, sitio, ("modelo", nombre, i), t(modelo));
            if r.hovered() {
                self.mirado = Some(nombre);
            }
            let puesto = *modelo == ahora;
            let encendido = puesto || r.hovered() || r.has_focus();
            if let Some(foto) = self.foto_de(nombre, modelo) {
                let tinte = Color32::from_gray(if encendido { 255 } else { 130 });
                pintar(ui, foto, sitio, tinte);
            }
            let borde = if puesto { l.verde } else { APAGADO };
            let borde = Stroke::new(2.0 * l.escala, borde);
            let pintor = ui.painter();
            pintor.rect_stroke(sitio, 0.0, borde, egui::StrokeKind::Inside);
            let pie = sitio.center_bottom() - vec2(0.0, 13.0) * l.escala;
            for (corre, color) in [(1.0, Color32::BLACK), (0.0, Color32::WHITE)] {
                let sitio = pie + vec2(corre, corre);
                pintor.text(
                    sitio,
                    Align2::CENTER_CENTER,
                    t(modelo),
                    l.letra(14.0),
                    color,
                );
            }
            if r.clicked() {
                self.poner(nombre, modelo);
            }
        }
    }

    fn foto_de(&self, parametro: &str, modelo: &str) -> Option<&TextureHandle> {
        let cual = FOTOS
            .iter()
            .position(|f| (f.0, f.1) == (parametro, modelo))?;
        self.fotos.get(cual)
    }

    /// La del modelo que está elegido.
    fn foto(&self, parametro: &str) -> Option<&TextureHandle> {
        let modelo = match parametro {
            "nave" => return self.foto_de_nave(self.config.nave),
            "ortoedros" | "lanzacohetes" | "tanques" | "ligeros" | "bipedos" | "acorazados"
            | "corbetas" | "super" => String::new(),
            p if ["capital-", "nave-", "caza-", "corbeta-"]
                .iter()
                .any(|c| p.starts_with(c)) =>
            {
                String::new()
            }
            _ => ajustes::valor(&self.config, parametro),
        };
        self.foto_de(parametro, &modelo)
    }

    pub fn foto_de_la_super(&self) -> Option<&TextureHandle> {
        self.foto_de("super", "")
    }

    pub fn foto_de_nave(&self, nave: Modelo) -> Option<&TextureHandle> {
        self.foto_de(&format!("nave{}", nave.clave()), "")
    }

    /// A la derecha: la foto, y para qué sirve lo que se está mirando.
    fn explicacion(
        &self,
        ui: &egui::Ui,
        l: Lienzo,
        pagina: &'static Pagina,
        fijados: &HashSet<String>,
    ) {
        let mut y = 64.0;
        if let Some(foto) = pagina.foto.and_then(|p| self.foto(p)) {
            let sitio = l.rect(930.0, y, 306.0, 230.0);
            pintar(ui, foto, sitio, Color32::WHITE);
            let borde = Stroke::new(2.0 * l.escala, l.verde);
            (ui.painter()).rect_stroke(sitio, 0.0, borde, egui::StrokeKind::Inside);
            y += 250.0;
        }
        let ajustes = pagina.ajustes;
        let mirado = ajustes.iter().find(|a| Some(a.nombre) == self.mirado);
        // Sin nada señalado, la primera fila de la pestaña que se ve.
        let ajuste = mirado
            .or_else(|| self.filas(pagina).first().map(|f| f.1))
            .unwrap_or(&ajustes[0]);
        let (titulo, detalles) = match self.de_la_armeria(pagina) {
            Some((titulo, lineas)) => (titulo, lineas.into_iter().map(|l| (l, SUAVE)).collect()),
            None => (t(ajuste.titulo).to_owned(), self.detalles(ajuste, fijados)),
        };
        l.escribe(ui, (930.0, y + 8.0), 17.0, Color32::WHITE, &titulo);
        y += 26.0;
        for (texto, color) in detalles {
            let ancho = 306.0 * l.escala;
            let letra = l.letra(15.0);
            let texto = ui.painter().layout(texto, letra, color, ancho);
            let alto = texto.size().y / l.escala;
            ui.painter().galley(l.punto(930.0, y), texto, color);
            y += alto + 10.0;
        }
    }

    fn detalles(&self, ajuste: &Ajuste, fijados: &HashSet<String>) -> Vec<(String, Color32)> {
        let nombre = ajuste.nombre;
        let mut lineas = vec![(t(ajuste.ayuda).to_owned(), SUAVE)];
        if let Some(tiros) = ajustes::aguante(nombre, &self.config) {
            lineas.push((con("setup.ahora-disparos-normales", &[&tiros]), SUAVE));
        }
        if let Control::Barra(barra) = ajuste.control {
            let [a, b] = barra.extremos();
            let serie = ajustes::valor(&Config::default(), nombre);
            let serie = serie.parse().unwrap_or_default();
            let limites = if ajustes::segun_el_nivel(nombre, serie) {
                con("setup.de-a-o-nivel", &[&(a + 1.0), &b])
            } else {
                con("setup.de-a-de-serie", &[&a, &b, &barra.visto(serie)])
            };
            lineas.push((limites, Color32::from_gray(140)));
        }
        if fijados.contains(nombre) {
            let aviso = if AL_AZAR.contains(&nombre) {
                t("setup.solo-para-los-laberintos")
            } else {
                t("setup.los-niveles-que-juegas-dicen")
            };
            lineas.push((aviso.into(), AMARILLO));
        }
        lineas
    }

    fn en_los_niveles(&self) -> bool {
        self.pagina().ajustes.is_empty()
    }

    /// Todos los niveles de la serie, uno en cada fila: su nave capital y cuántos enemigos la defienden.
    fn niveles(&mut self, ui: &egui::Ui, l: Lienzo, mapas: &[String]) {
        let ayuda = if mapas.iter().any(String::is_empty) {
            t("setup.el-laberinto-al-azar")
        } else {
            t("setup.la-nave-capital")
        };
        l.escribe(ui, (298.0, 70.0), 14.0, SUAVE, ayuda);
        let mapas: Vec<_> = (mapas.iter().enumerate())
            .filter(|(_, m)| !m.is_empty())
            .collect();
        if mapas.is_empty() {
            return;
        }
        l.escribe(ui, (298.0, 100.0), 15.0, SUAVE, t("setup.nivel"));
        let titulos = [
            "setup.nave-capital",
            "setup.aerodeslizadores",
            "setup.mechas",
            "setup.mechas-ligeros",
            "setup.tanques-bipedos",
            "setup.bipedos-pesados",
            "setup.cazas",
        ];
        for (x, titulo) in COLUMNAS.into_iter().zip(titulos) {
            let sitio = l.punto(x, 100.0);
            let letra = l.letra(if x > COLUMNAS[0] { 12.5 } else { 15.0 });
            (ui.painter()).text(sitio, Align2::CENTER_CENTER, t(titulo), letra, SUAVE);
        }
        let hojas = mapas.len().div_ceil(NIVELES_POR_HOJA);
        self.hoja_de_niveles %= hojas;
        let desde = self.hoja_de_niveles * NIVELES_POR_HOJA;
        let vistos = mapas.iter().skip(desde).take(NIVELES_POR_HOJA);
        for (fila, (nivel, mapa)) in vistos.enumerate() {
            let y = 116.0 + fila as f32 * ALTO;
            let sitio = l.rect(290.0, y, 946.0, ALTO);
            if ui.rect_contains_pointer(sitio) {
                (ui.painter()).rect_filled(sitio, 0.0, Color32::from_white_alpha(10));
            }
            let raya = l.rect(290.0, y + ALTO - 1.0, 946.0, 1.0);
            ui.painter().rect_filled(raya, 0.0, Color32::from_gray(38));
            let medio = y + ALTO / 2.0;
            let nombre = Path::new(mapa).file_stem().unwrap_or_default();
            let nombre = recortado(&nombre.to_string_lossy(), 12);
            let texto = format!("{}  ·  {nombre}", nivel + 1);
            l.escribe(ui, (298.0, medio), 16.0, Color32::WHITE, &texto);
            self.nivel(ui, l, medio, *nivel, mapa);
        }
        let nota = t("setup.general-lo-que-digan");
        l.escribe(ui, (298.0, 596.0), 13.0, SUAVE, nota);
        if hojas > 1 && l.boton(ui, l.rect(930.0, 650.0, 140.0, 40.0), "portada.mas", false) {
            self.hoja_de_niveles += 1;
        }
    }

    /// Lo que se puede cambiar de un nivel, en su fila.
    fn nivel(&mut self, ui: &egui::Ui, l: Lienzo, medio: f32, nivel: usize, fichero: &str) {
        let cual = match self.mapas.iter().position(|m| m.fichero == fichero) {
            Some(cual) => cual,
            None => {
                let guardado = std::fs::read_to_string(fichero).unwrap_or_default();
                self.mapas.push(Mapa {
                    fichero: fichero.to_owned(),
                    texto: guardado.clone(),
                    guardado,
                });
                self.mapas.len() - 1
            }
        };
        // Lo que vale si el mapa no dice nada, y con lo que diga.
        let mut general = self.config.clone();
        general.mapa = fichero.to_owned();
        let _ = general.aplicar_serie();
        let mut suya = general.nave_capital;
        let dicha = en_mapa(&self.mapas[cual].texto, DE_MAPA[0]).map(str::to_owned);
        if let Some(nave) = &dicha
            && general.aplicar(DE_MAPA[0], nave).is_ok()
        {
            suya = general.nave_capital;
        }
        let como = suya.fija(nivel).map_or("setup.al-azar", |c| c.nombre());
        let mut cambio = None;
        // La nave: la general, cada una de las cinco, y al azar.
        let mut opciones = vec![None];
        opciones.extend(CAPITALES.map(|c| Some(c.nombre())));
        opciones.push(Some(ALEATORIA));
        let ahora = dicha.as_ref().map(|_| suya.nombre());
        let puesto = opciones.iter().position(|o| *o == ahora).unwrap_or(0);
        let x = COLUMNAS[0];
        let id = format!("{} {fichero}", DE_MAPA[0]);
        for (signo, corre, paso) in [("<", -104.0, opciones.len() - 1), (">", 78.0, 1)] {
            let sitio = l.rect(x + corre, medio - 12.5, 26.0, 25.0);
            if pulsador(ui, l, sitio, signo, &id).clicked() {
                cambio = Some((
                    DE_MAPA[0],
                    opciones[(puesto + paso) % opciones.len()].map(str::to_owned),
                ));
            }
        }
        let texto = match dicha {
            Some(_) => t(como).to_owned(),
            None => con("setup.general", &[&t(como)]),
        };
        let mapa = &self.mapas[cual];
        let color = |nombre: &str| {
            if en_mapa(&mapa.texto, nombre) != en_mapa(&mapa.guardado, nombre) {
                AMARILLO
            } else {
                Color32::WHITE
            }
        };
        let escribe = |x: f32, color: Color32, texto: &str| {
            let sitio = l.punto(x, medio);
            (ui.painter()).text(sitio, Align2::CENTER_CENTER, texto, l.letra(15.0), color);
        };
        escribe(x, color(DE_MAPA[0]), &texto);
        for (nombre, x) in DE_MAPA.into_iter().zip(COLUMNAS).skip(1) {
            let clase = (TIPOS.iter()).position(|t| t.nombre() == nombre);
            if let Some(cuantos) = suya.fija(nivel).and_then(|c| general.los_de(c, clase?)) {
                escribe(x, Color32::from_gray(140), &cuantos.to_string());
                continue;
            }
            let ahora: Option<i32> = en_mapa(&mapa.texto, nombre).and_then(|n| n.parse().ok());
            let mut pasos = 0;
            let id = format!("{nombre} {fichero}");
            for (signo, corre, paso) in [("-", -48.0, -1), ("+", 29.0, 1)] {
                let sitio = l.rect(x + corre, medio - 12.5, 19.0, 25.0);
                if pulsador(ui, l, sitio, signo, &id).clicked() {
                    pasos += paso;
                }
            }
            if ui.rect_contains_pointer(l.rect(x - 48.0, medio - 16.0, 96.0, 32.0)) {
                pasos += vueltas(ui) as i32;
            }
            escribe(
                x,
                color(nombre),
                &ahora.map_or(t("setup.general-general").to_owned(), |n| n.to_string()),
            );
            // Por debajo de 0 está lo general.
            let nuevo = (ahora.unwrap_or(-1) + pasos).clamp(-1, 50);
            if pasos != 0 && nuevo != ahora.unwrap_or(-1) {
                cambio = Some((nombre, (nuevo >= 0).then(|| nuevo.to_string())));
            }
        }
        if let Some((nombre, valor)) = cambio {
            let mapa = &mut self.mapas[cual];
            mapa.texto = escribir_en_mapa(&mapa.texto, nombre, valor.as_deref());
            self.mapas_tocados = true;
            self.mensaje.clear();
            ui.ctx().request_repaint();
        }
    }

    /// El fichero y los botones de abajo.
    fn pie(&mut self, ui: &egui::Ui, l: Lienzo, escape: bool, texto: String) -> Orden {
        l.escribe(ui, (290.0, 624.0), 15.0, Color32::WHITE, &texto);
        let largo = (ui.painter())
            .layout_no_wrap(texto, l.letra(15.0), Color32::WHITE)
            .size();
        let cuantos = self.sin_guardar();
        let (estado, color) = match (self.mensaje.as_str(), cuantos) {
            ("", 0) => (String::new(), SUAVE),
            ("", 1) => (t("setup.1-cambio-sin-guardar").into(), AMARILLO),
            ("", n) => (con("setup.cambios-sin-guardar", &[&n]), AMARILLO),
            (mensaje, _) => (mensaje.into(), l.verde),
        };
        l.escribe(
            ui,
            (306.0 + largo.x / l.escala, 624.0),
            15.0,
            color,
            &estado,
        );
        let mut pulsado = escape.then_some(Boton::Volver);
        for (nombre, boton, x) in BOTONES {
            if l.boton(ui, l.rect(x, 650.0, 128.0, 40.0), nombre, false) {
                pulsado = Some(boton);
            }
        }
        match pulsado {
            None => return Orden::Nada,
            Some(Boton::Volver) => return Orden::Volver,
            Some(Boton::Guardar) => return self.guardar(&self.fichero.clone()),
            Some(Boton::Abrir) => self.abrir_ventana(Ventana::Abrir),
            Some(Boton::GuardarComo) => self.abrir_ventana(Ventana::Guardar),
            Some(Boton::Importar) => self.abrir_ventana(Ventana::Importar),
            Some(Boton::Exportar) => self.abrir_ventana(Ventana::Exportar),
            Some(Boton::DeSerie) => self.de_serie(),
        }
        ui.ctx().request_repaint();
        Orden::Nada
    }

    /// La ventana para leer otro fichero o para guardar con otro nombre.
    fn elegir_fichero(
        &mut self,
        ui: &mut egui::Ui,
        l: Lienzo,
        series: &Series,
        ventana: Ventana,
    ) -> Orden {
        let guardar = ventana.escribe();
        let centrado = |ui: &egui::Ui, y: f32, letra: FontId, color: Color32, texto: &str| {
            let sitio = l.punto(640.0, y);
            (ui.painter()).text(sitio, Align2::CENTER_CENTER, texto, letra, color);
        };
        let titulo = t(match ventana {
            Ventana::Abrir => "setup.abrir-open",
            Ventana::Guardar => "setup.guardar-como-save-as",
            Ventana::Importar => "setup.importar-import",
            Ventana::Exportar => "setup.exportar-export",
            Ventana::ImportarIdioma => "setup.importar-un-idioma",
            Ventana::ExportarIdioma => "setup.exportar-un-idioma",
        });
        centrado(ui, 90.0, titular(34.0 * l.escala), Color32::WHITE, titulo);
        let (mensaje, color) = match (self.mensaje.as_str(), guardar) {
            ("", true) if ventana.de_idiomas() => (t("setup.escribe-el-codigo"), SUAVE),
            ("", true) => (t("setup.escribe-un-nombre-o-elige"), SUAVE),
            ("", false) if ventana.de_idiomas() && self.ficheros.is_empty() => {
                (t("setup.no-hay-ningun-idioma-txt"), AMARILLO)
            }
            ("", false) if ventana.de_idiomas() => (t("setup.elige-el-idioma-txt"), SUAVE),
            ("", false) if ventana == Ventana::Importar && self.ficheros.is_empty() => {
                (t("setup.no-hay-ningun-fichero-conf"), AMARILLO)
            }
            ("", false) if self.cambios().is_empty() => {
                (t("setup.solo-se-lee-ningun-fichero"), SUAVE)
            }
            ("", false) => (t("setup.se-perderan-los-cambios"), AMARILLO),
            (mensaje, _) => (mensaje, AMARILLO),
        };
        centrado(ui, 130.0, l.letra(16.0), color, mensaje);
        let mut orden = Orden::Nada;
        if guardar {
            let sitio = l.rect(440.0, 158.0, 320.0, 40.0);
            let borde = Stroke::new(2.0 * l.escala, l.verde);
            ui.painter()
                .rect(sitio, 0.0, Color32::BLACK, borde, egui::StrokeKind::Inside);
            let campo = TextEdit::singleline(&mut self.nombre)
                .font(l.letra(19.0))
                .text_color(Color32::WHITE)
                .char_limit(LETRAS)
                .frame(egui::Frame::NONE)
                .desired_width(f32::INFINITY);
            let r = ui.put(sitio.shrink(9.0 * l.escala), campo);
            if std::mem::take(&mut self.seleccionar) {
                let mut estado = TextEditState::load(ui.ctx(), r.id).unwrap_or_default();
                let fin = CCursor::new(self.nombre.chars().count());
                let todo = CCursorRange::two(CCursor::new(0), fin);
                estado.cursor.set_char_range(Some(todo));
                estado.store(ui.ctx(), r.id);
                r.request_focus();
            }
            if r.changed() {
                self.pisar = None;
                self.mensaje.clear();
            }
            let intro = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if ui.memory(|m| m.focused().is_none()) && !intro {
                r.request_focus();
            }
            l.escribe(ui, (770.0, 178.0), 17.0, SUAVE, ventana.extension());
            if l.boton(
                ui,
                l.rect(420.0, 636.0, 210.0, 42.0),
                "portada.guardar",
                false,
            ) || intro
            {
                orden = self.guardar_como(ventana);
            }
        }
        if self.ventana.is_none() {
            return orden;
        }
        let desde = self.hoja * POR_PAGINA;
        let mut elegido = None;
        let vistos = self.ficheros.iter().skip(desde).take(POR_PAGINA);
        for (i, fichero) in vistos.enumerate() {
            let sitio = hueco_de_fichero(l, i);
            let r = l.toca(ui, sitio, ("fichero", i), fichero);
            let encima = r.hovered() || r.has_focus();
            let (fondo, letras) = if encima {
                (l.verde, Color32::BLACK)
            } else {
                (Color32::from_black_alpha(200), Color32::WHITE)
            };
            placa(
                ui.painter(),
                sitio,
                fondo,
                Stroke::new(2.0 * l.escala, l.verde),
            );
            let izquierda = sitio.left_center() + vec2(24.0, 0.0) * l.escala;
            let texto = recortado(fichero, 30);
            (ui.painter()).text(izquierda, Align2::LEFT_CENTER, texto, l.letra(18.0), letras);
            let nota = match (*fichero == self.fichero, fichero == FICHERO) {
                (true, _) => t("setup.abierto-ahora"),
                (_, true) => t("setup.el-que-se-usa"),
                _ => "",
            };
            let derecha = sitio.right_center() - vec2(20.0, 0.0) * l.escala;
            (ui.painter()).text(derecha, Align2::RIGHT_CENTER, nota, l.letra(13.0), letras);
            if r.clicked() {
                elegido = Some(fichero.clone());
            }
        }
        if let Some(fichero) = elegido {
            if guardar {
                self.nombre = sin_extension(&fichero).into();
                self.pisar = None;
                self.mensaje.clear();
            } else if ventana == Ventana::Importar {
                self.importar(&fichero, series);
            } else if ventana == Ventana::ImportarIdioma {
                self.importar_idioma(&fichero);
            } else {
                self.leer(&fichero, series);
            }
            ui.ctx().request_repaint();
        }
        if self.ficheros.len() > POR_PAGINA
            && l.boton(ui, l.rect(900.0, 636.0, 150.0, 42.0), "portada.mas", false)
        {
            self.hoja = (self.hoja + 1) % self.ficheros.len().div_ceil(POR_PAGINA);
        }
        let x = if guardar { 650.0 } else { 535.0 };
        if l.boton(ui, l.rect(x, 636.0, 210.0, 42.0), "setup.cancelar", false) {
            self.ventana = None;
            self.mensaje.clear();
        }
        orden
    }
}

fn hueco_de_fichero(l: Lienzo, i: usize) -> Rect {
    let (columna, fila) = ((i / 5) as f32, (i % 5) as f32);
    l.rect(230.0 + columna * 420.0, 226.0 + fila * 76.0, 400.0, 60.0)
}

/// Los parámetros en los que no manda la configuración, con unos mapas.
fn fijados_por(mapas: &[String]) -> HashSet<String> {
    if mapas.iter().any(String::is_empty) {
        return HashSet::new();
    }
    let mut fijados = config::los_que_fijan(mapas);
    fijados.extend(AL_AZAR.map(str::to_owned));
    fijados
}

/// Los ficheros de configuración de la carpeta del juego: primero, el que se lee al abrirlo.
fn configuraciones(carpeta: &Path, extension: &str) -> Vec<String> {
    let mut ficheros: Vec<_> = std::fs::read_dir(carpeta)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(extension) && !n.starts_with('.'))
        .collect();
    ficheros.sort_by_cached_key(|n| (n != FICHERO, n.to_lowercase()));
    ficheros
}

fn sin_extension(fichero: &str) -> &str {
    let sin = |e| fichero.strip_suffix(e);
    (sin(EXTENSION).or_else(|| sin(TEXTO)))
        .or_else(|| sin(idioma::TEXTO))
        .unwrap_or(fichero)
}

/// El fichero que corresponde a lo que se ha escrito, siempre dentro de la carpeta del juego.
fn nombre_de_fichero(escrito: &str, extension: &str) -> Option<String> {
    let nombre = sin_extension(escrito.trim());
    let vale = |c: char| c.is_alphanumeric() || " -_.".contains(c);
    let nombre: String = nombre.chars().filter(|c| vale(*c)).collect();
    let nombre = nombre.trim().trim_start_matches('.');
    (!nombre.is_empty()).then(|| format!("{nombre}{extension}"))
}

/// Una foto que llena su sitio, aunque haya que recortarla.
pub fn pintar(ui: &egui::Ui, foto: &TextureHandle, sitio: Rect, tinte: Color32) {
    let tamano = foto.resolution_vec2();
    let escala = (sitio.width() / tamano.x).max(sitio.height() / tamano.y);
    let parte = sitio.size() / (tamano * escala);
    let trozo = Rect::from_center_size(pos2(0.5, 0.5), parte);
    ui.painter().image(foto.id(), sitio, trozo, tinte);
}

/// Un cuadro pequeño con un signo.
fn pulsador(ui: &egui::Ui, l: Lienzo, sitio: Rect, signo: &str, nombre: &str) -> Response {
    let r = l.toca(
        ui,
        sitio,
        ("signo", nombre, signo),
        &format!("{signo} {nombre}"),
    );
    let (fondo, color) = if r.hovered() || r.has_focus() {
        (l.verde, Color32::BLACK)
    } else {
        (Color32::BLACK, Color32::WHITE)
    };
    let borde = Stroke::new(1.5 * l.escala, l.verde);
    let pintor = ui.painter();
    pintor.rect(sitio, 0.0, fondo, borde, egui::StrokeKind::Inside);
    let centro = sitio.center();
    // Los signos son rayas: así quedan centrados con cualquier letra.
    let raya = Stroke::new(2.0 * l.escala, color);
    let linea = |a: (f32, f32), b: (f32, f32)| {
        let puntos = [a, b].map(|(x, y)| centro + vec2(x, y) * l.escala);
        pintor.line_segment(puntos, raya);
    };
    match signo {
        "<" | ">" => {
            let punta = if signo == "<" { -3.0 } else { 3.0 };
            linea((-punta, -6.0), (punta, 0.0));
            linea((punta, 0.0), (-punta, 6.0));
        }
        _ => {
            linea((-5.5, 0.0), (5.5, 0.0));
            if signo == "+" {
                linea((0.0, -5.5), (0.0, 5.5));
            }
        }
    }
    r
}

/// Lo que se ha girado la rueda del ratón.
fn vueltas(ui: &egui::Ui) -> f32 {
    ui.input(|i| {
        let vueltas = i.events.iter().map(|e| match e {
            Event::MouseWheel { delta, .. } if delta.y != 0.0 => delta.y.signum(),
            _ => 0.0,
        });
        vueltas.sum()
    })
}

/// La barra de un número, con un botón a cada lado. Devuelve el valor nuevo del fichero si se
/// cambia: arrastrando, con los botones, con la rueda o, si se llega a ella con el tabulador, con
/// las flechas.
fn barra_en(
    ui: &egui::Ui,
    l: Lienzo,
    medio: f32,
    ajuste: &Ajuste,
    barra: &Barra,
    visto: f32,
    encima: bool,
) -> Option<f32> {
    let nombre = ajuste.nombre;
    let mut pasos = 0.0;
    for (signo, x, paso) in [("-", 610.0, -1.0), ("+", 806.0, 1.0)] {
        let sitio = l.rect(x, medio - 12.5, 26.0, 25.0);
        if pulsador(ui, l, sitio, signo, nombre).clicked() {
            pasos += paso;
        }
    }
    let r = l.toca(
        ui,
        l.rect(642.0, medio - 14.0, 158.0, 28.0),
        ("barra", nombre),
        ajuste.titulo,
    );
    let via = l.rect(648.0, medio - 3.0, 146.0, 6.0);
    let pintor = ui.painter();
    pintor.rect_filled(via, 3.0, APAGADO);
    let x = via.left() + via.width() * barra.parte(visto);
    let lleno = Rect::from_min_max(via.min, pos2(x, via.bottom()));
    pintor.rect_filled(lleno, 3.0, l.verde);
    let mango = Rect::from_center_size(pos2(x, via.center().y), vec2(9.0, 19.0) * l.escala);
    let color = if r.hovered() || r.dragged() || r.has_focus() {
        l.verde
    } else {
        Color32::WHITE
    };
    let sale = vec2(2.0 * l.escala, 0.0);
    let puntos = vec![
        mango.left_top() + sale,
        mango.right_top() + sale,
        mango.right_bottom() - sale,
        mango.left_bottom() - sale,
    ];
    pintor.add(egui::Shape::convex_polygon(puntos, color, Stroke::NONE));
    if encima {
        pasos += vueltas(ui);
    }
    if r.has_focus() {
        pasos += ui.input(|i| {
            i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32
        });
    }
    if pasos != 0.0 {
        return Some(barra.siguiente(visto, pasos));
    }
    let raton = r.interact_pointer_pos()?;
    Some(barra.en((raton.x - via.left()) / via.width()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn con_cualquier_seccion_abierta_caben_todos_los_botones() {
        for seccion in SECCIONES.iter().filter(|s| s.paginas.len() > 1) {
            let (alto, hueco) = juntas(seccion.paginas.len());
            let suyas = seccion.paginas.len() as f32 * (alto + hueco);
            let acaba = 88.0 + ENTRE_SECCIONES * SECCIONES.len() as f32 + suyas + 6.0;
            assert!(acaba < 708.0, "{}: {acaba}", seccion.nombre);
        }
    }
}
