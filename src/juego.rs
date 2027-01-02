//! La ventana: teclado, ratón, marcadores y pausa.

use crate::armas::{Arma, Auxiliar, Premio};
use crate::capitales::CAPITALES;
use crate::config::{self, Config, Eleccion, EscenaFinal};
use crate::configurador::{Configurador, Orden};
use crate::enemigos::se_ven;
use crate::escena::{APERTURA_MIN, Camara, Escena};
use crate::flota::Camino;
use crate::hangar::{Hangar, Salida};
use crate::idioma::{self, con, t};
use crate::mates::{Azar, V3, largo, por, resta, suma, unitario};
use crate::mundo::{self, Final, Mundo, Ordenes};
use crate::objetivos::{Meta, Objetivo};
use crate::partidas::{self, HUECOS, Hueco, Partida, Partidas, recortado};
use crate::series::Series;
use crate::sonido::{Altavoz, Sonido, Suceso};
use crate::supercorbeta::{self, Elegida, SuperCorbeta};
use crate::viaje::{self, REVIENTA, Viaje};
use crate::{Guion, Niveles};
use eframe::egui::{
    self, Align2, CentralPanel, Color32, CursorGrab, CursorIcon, Event, FontData, FontDefinitions,
    FontFamily, FontId, Frame, Key, MouseWheelUnit, PointerButton, Rect, Role, Sense, Stroke,
    TextureHandle, ViewportBuilder, ViewportCommand, WidgetInfo, vec2,
};

struct Juego {
    niveles: Niveles,
    /// El que se está jugando, desde 0, y su configuración.
    nivel: usize,
    config: Config,
    /// Segundos que faltan para pasar al siguiente, si ya se ha superado este.
    cuenta: Option<f32>,
    /// La escena que lleva de un nivel superado al siguiente, y desde dónde miraba la cámara al empezarla.
    viaje: Option<(Viaje, (V3, V3))>,
    /// La última que se vio: la siguiente es otra.
    ultima_escena: Option<viaje::Escena>,
    /// Segundos desde que acabó esa escena.
    llegada: f32,
    mundo: Mundo,
    /// Las armas con las que se empezó el nivel: al repetirlo se vuelve a tener esas.
    al_entrar: Option<(Arma, usize)>,
    camara: Camara,
    escena: Option<Escena>,
    altavoz: Altavoz,
    logo: Option<TextureHandle>,
    guion: Option<Guion>,
    empezada: bool,
    /// Si el ratón está atrapado y mueve la mira. Si no, el juego está en pausa.
    jugando: bool,
    /// Si el botón se apretó jugando: el clic que quita la pausa no dispara.
    gatillo: bool,
    /// El botón derecho: la auxiliar elegida o, sin las armas avanzadas, contra los escudos.
    gatillo_derecho: bool,
    /// Segundos que lleva parado el juego.
    parado: f32,
    partidas: Partidas,
    /// La pantalla de las partidas guardadas, si está abierta.
    ranuras: Option<Ranuras>,
    /// Las series de niveles, y cuál se juega.
    series: Series,
    serie: usize,
    /// La pantalla para elegir serie, si está abierta.
    eligiendo: Option<Eligiendo>,
    /// La pantalla para elegir nave, si está abierta, y la nave que dice la configuración.
    hangar: Option<Hangar>,
    configurada: Elegida,
    /// La pantalla de la configuración, y si está abierta.
    configurador: Configurador,
    configurando: bool,
    /// Si han cambiado las naves capitales desde que se hizo la escena.
    sorteada: bool,
    /// Lo que ha pasado con la configuración al abrir el juego. Se ve en la portada hasta que se elige algo.
    aviso: Option<&'static str>,
}

#[derive(Clone, Default)]
struct Eligiendo {
    pagina: usize,
    mensaje: String,
}

/// Lo que se está haciendo en la pantalla de las partidas guardadas.
#[derive(Clone, Default)]
struct Ranuras {
    /// Guardar o cargar.
    guardar: bool,
    /// El hueco lleno que se ha pulsado una vez: con otra se pisa.
    pisar: Option<usize>,
    mensaje: String,
}

/// Lo que se elige con los botones.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Opcion {
    Seguir,
    Otra,
    Guardar,
    Cargar,
    /// Elegir otra serie de niveles, y volver a la portada.
    Series,
    /// Cambiar la configuración.
    Configurar,
    Portada,
    Cerrar,
}

/// Segundos que tardan en funcionar los botones al acabar una partida: quien está disparando
/// no los pulsa sin querer.
const SIN_QUERER: f32 = 0.6;
/// Segundos de la cuenta atrás entre un nivel y el siguiente.
const CUENTA: f32 = 5.0;

/// Nombre del juego, el del logo.
const NOMBRE: &str = "UltraWing";
/// La que dice `Cargo.toml`.
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const LOGO: &[u8] = include_bytes!("../logo.png");
/// La letra de los títulos y los botones: la de «Adventures» en el logo, con el resto del alfabeto
/// dibujado igual. También tiene las rusas. Solo tiene mayúsculas, que valen también por las minúsculas, cifras, «!» y «?».
const LETRA: &[u8] = include_bytes!("letra.ttf");
/// Lo que se inclina esa letra, y con ella los botones.
const INCLINA: f32 = 0.2;
/// Lo que se le corta a la esquina de un botón.
const ESQUINA: f32 = 11.0;

const OBJETIVO: &str = "portada.objetivo-destruye-a-todos";
const OBJETIVO_PUENTE: &str = "portada.objetivo-destruye-los-puntos";
/// La barra de la vida de los enemigos.
const VIDA: Color32 = Color32::from_rgb(255, 214, 51);
/// A cuántos huecos del límite de la zona se avisa, y a partir de cuántos algo está a otra altura.
const AL_LIMITE: f32 = 14.0;
const OTRA_ALTURA: f32 = 12.0;
/// Los segundos que se avisa de que ha caído el escudo del puente.
const AVISO: f32 = 5.0;

/// Las teclas que pasan a la siguiente arma y a la siguiente auxiliar.
pub const TECLA_ARMAS: &str = "Q";
pub const TECLA_AUXILIARES: &str = "E";

const AYUDA: &str = "portada.controles";
/// Con las armas avanzadas.
const AYUDA_AVANZADA: &str = "portada.controles-avanzados";
/// En la Super Corbeta.
const AYUDA_DE_ARTILLERO: &str = "super.controles";

impl Juego {
    fn new(
        niveles: Niveles,
        mut series: Series,
        guion: Option<Guion>,
        partidas: Partidas,
        configurador: Configurador,
    ) -> Self {
        let (config, tablero) = niveles[0].clone();
        idioma::poner(config.idioma);
        let mundo = Mundo::new(&config, tablero);
        let serie = series.la_de(&niveles);
        let mut camara = Camara::new(config.apertura);
        camara.mirar(mundo.tablero.rumbo());
        camara.seguir(mundo.centro(), &mundo.tablero, 0.0);
        if let Some(s) = &mundo.super_corbeta {
            camara.en_primera(s.ojo(), s.punteria(), 0.0);
        }
        Self {
            niveles,
            nivel: 0,
            cuenta: None,
            viaje: None,
            ultima_escena: None,
            llegada: f32::INFINITY,
            al_entrar: None,
            mundo,
            camara,
            escena: None,
            altavoz: Altavoz::mudo(),
            logo: None,
            guion,
            empezada: false,
            jugando: false,
            gatillo: false,
            gatillo_derecho: false,
            parado: 0.0,
            partidas,
            ranuras: None,
            serie,
            series,
            eligiendo: None,
            hangar: None,
            configurada: Elegida::de(&config),
            configurador,
            config,
            configurando: false,
            sorteada: false,
            aviso: None,
        }
    }

    fn objetivo(&self) -> &'static str {
        if self.mundo.hay_objetivos() {
            OBJETIVO_PUENTE
        } else {
            OBJETIVO
        }
    }

    /// Empieza un nivel desde el principio, con todas las vidas y las caras.
    fn empezar(&mut self, nivel: usize) {
        let (config, tablero) = self.niveles[nivel].clone();
        if let Some(escena) = &mut self.escena
            && (nivel != self.nivel || self.sorteada || config.mapa != self.config.mapa)
        {
            escena.cambiar(&self.niveles, nivel);
        }
        self.sorteada = false;
        (self.nivel, self.cuenta, self.gatillo) = (nivel, None, false);
        (self.viaje, self.llegada) = (None, f32::INFINITY);
        self.gatillo_derecho = false;
        self.mundo = Mundo::new(&config, tablero);
        if let Some((arma, auxiliar)) = self.al_entrar {
            self.mundo.arsenal.elegir(arma);
            self.mundo.elegir_auxiliar(auxiliar);
        }
        self.config = config;
        // La cámara se queda como la haya dejado la rueda.
        let pedida = self.camara.apertura_pedida();
        self.camara = Camara::new(pedida);
        self.camara.mirar(self.mundo.tablero.rumbo());
        match &self.mundo.super_corbeta {
            Some(s) => self.camara.en_primera(s.ojo(), s.punteria(), 0.0),
            // La de una torreta se puede haber acercado más.
            None if pedida < APERTURA_MIN => {
                self.camara = {
                    let mut camara = Camara::new(self.config.apertura);
                    camara.mirar(self.mundo.tablero.rumbo());
                    camara
                }
            }
            None => {}
        }
    }

    /// Cómo ha acabado la partida. Superar un nivel no la acaba si queda otro.
    fn fin(&self) -> Option<Final> {
        // Antes de la victoria se ve reventar la nave.
        let visto = !self.config.secuencia || self.viaje.as_ref().is_some_and(|(v, _)| v.acabado());
        (self.mundo.fin()).filter(|fin| *fin == Final::Derrota || self.es_el_ultimo() && visto)
    }

    fn es_el_ultimo(&self) -> bool {
        self.nivel + 1 == self.niveles.len()
    }

    /// Al superar un nivel empieza la escena que lleva al siguiente.
    fn emprender(&mut self) {
        if !self.config.secuencia || self.viaje.is_some() || self.fin().is_some() {
            return;
        }
        if self.mundo.fin() != Some(Final::Victoria) {
            return;
        }
        self.mundo.emprender();
        self.camara.enderezar();
        let tablero = &self.mundo.tablero;
        let desde = self.mundo.centro();
        let camino = Camino::new(&self.niveles, self.nivel, desde);
        let nave = &self.mundo.nave;
        let mecha = self.mundo.andante.is_some();
        let elegida = match mecha {
            true => self.config.escena_final_mechas,
            false => self.config.escena_final,
        };
        let cual = match elegida {
            EscenaFinal::Aleatoria => {
                viaje::Escena::sortear(self.ultima_escena, mecha, &mut Azar::new())
            }
            EscenaFinal::Una(escena) => escena,
        };
        self.ultima_escena = Some(cual);
        let (venia, de_pie) = self.mundo.como_estaba();
        let viaje = Viaje::new(desde, nave, tablero, self.nivel, camino.as_ref(), cual)
            .que_venia(venia, de_pie);
        if let Some(s) = &mut self.mundo.super_corbeta {
            s.escapar(camino.map(|c| c.centro));
        }
        self.viaje = Some((viaje, self.camara.vista()));
        if let Some(escena) = &mut self.escena {
            escena.preparar_final(&self.niveles, self.nivel);
        }
    }

    /// Un instante de esa escena. Devuelve si la hay.
    fn viajar(&mut self, segundos: f32, saltar: bool) -> bool {
        let Some((viaje, antes)) = &mut self.viaje else {
            return false;
        };
        let (hacia_atras, entero) = (viaje.hace, viaje.ha_reventado());
        viaje.avanzar(segundos);
        let suenan = viaje.sonidos(hacia_atras);
        // El clic con el que se disparaba no cuenta.
        if saltar && hacia_atras > 0.5 {
            viaje.saltar();
        }
        let (sitio, angulos) = viaje.nave();
        let prisa = if viaje.de_camino() { 2.4 } else { 1.7 };
        let suya = self.mundo.escapar(segundos, viaje.hace);
        if suya.is_none() {
            self.mundo
                .llevar(segundos, sitio, angulos, prisa, &viaje.pose());
        }
        let (apertura, de_golpe) = match suya {
            Some(_) => (viaje::APERTURA, true),
            None => viaje.apertura(),
        };
        let tarda = if de_golpe { f32::INFINITY } else { segundos };
        let (mut ojo, blanco) = suya.unwrap_or_else(|| viaje.camara(*antes));
        if self.mundo.andante.is_some() && !viaje.ha_reventado() {
            // El mecha sale desde el suelo, y puede haber un edificio al lado.
            let hasta = resta(ojo, sitio);
            let cabe = mundo::despejado(&self.mundo.tablero, sitio, unitario(hasta), largo(hasta));
            ojo = suma(sitio, por(unitario(hasta), cabe.max(1.2).min(largo(hasta))));
        }
        self.camara.enfocar((ojo, blanco), apertura, tarda);
        if viaje.ha_reventado() && !entero {
            self.mundo.vaciar();
        }
        let acabado = viaje.acabado();
        let yo = self.mundo.centro();
        let sucesos: Vec<_> = (suenan.into_iter())
            .map(|(sonido, tono, lejos)| Suceso {
                sonido,
                tono,
                sitio: suma(yo, por(self.camara.frente_llano(), lejos)),
            })
            .collect();
        self.altavoz.sonar(&sucesos, yo, self.camara.derecha());
        if acabado && !self.es_el_ultimo() {
            // Se sigue con el arma que se llevaba, y con todas las barras llenas.
            self.al_entrar = Some((self.mundo.arsenal.actual, self.mundo.auxiliar()));
            self.empezar(self.nivel + 1);
            self.llegada = 0.0;
        }
        true
    }

    /// Sin la escena, al superar un nivel cuenta los segundos y pasa al siguiente.
    fn contar(&mut self, segundos: f32) {
        self.cuenta = match self.cuenta {
            Some(falta) => Some(falta - segundos),
            None if self.es_el_ultimo() || self.config.secuencia => None,
            None => (self.mundo.fin() == Some(Final::Victoria)).then_some(CUENTA),
        };
        if let Some(falta) = self.cuenta {
            // Un aviso en cada segundo; el primero es el de haber superado el nivel.
            let antes = falta + segundos;
            if falta == CUENTA {
                self.avisar(Sonido::Superado);
            } else if falta <= 0.0 {
                self.avisar(Sonido::Salida);
            } else if falta.ceil() < antes.ceil() && falta.ceil() < CUENTA {
                self.avisar(Sonido::Cuenta);
            }
        }
        if self.cuenta.is_some_and(|falta| falta <= 0.0) {
            // Se sigue con el arma que se llevaba, y con todas las barras llenas.
            self.al_entrar = Some((self.mundo.arsenal.actual, self.mundo.auxiliar()));
            self.empezar(self.nivel + 1);
        }
    }

    /// Hace sonar algo que no pasa en ningún sitio.
    fn avisar(&mut self, sonido: Sonido) {
        let sitio = self.mundo.centro();
        let suceso = Suceso {
            sonido,
            sitio,
            tono: 1.0,
        };
        self.altavoz.sonar(&[suceso], sitio, self.camara.derecha());
    }

    /// Lo que se guardaría ahora: el nivel, desde el principio. Si ya se ha superado, el
    /// siguiente.
    fn por_guardar(&self) -> Partida {
        let superado = self.cuenta.is_some() || self.viaje.is_some() && !self.es_el_ultimo();
        let nivel = self.nivel + superado as usize;
        let mut partida = Partida::new(nivel, &self.niveles[nivel].0.mapa);
        let al_azar = |c: &Config| c.nave_capital == Eleccion::Aleatoria;
        if self.niveles.iter().any(|(c, _)| al_azar(c)) {
            let cual = |c: &Config| CAPITALES.iter().position(|n| *n == c.capital);
            partida.naves = self.niveles.iter().filter_map(|(c, _)| cual(c)).collect();
        }
        partida.nave = Some(Elegida::de(&self.config));
        partida
    }

    /// Se lleva otra nave en todos los niveles.
    fn poner_nave(&mut self, nave: Elegida) {
        for (config, _) in &mut self.niveles {
            nave.poner(config);
        }
    }

    /// Las siete naves, antes de empezar la partida.
    fn pantalla_hangar(&mut self, ui: &egui::Ui, zona: Rect) {
        let Some(hangar) = &mut self.hangar else {
            return;
        };
        let nave = match hangar.mostrar(ui, zona, &self.config, &self.configurador) {
            None => return,
            Some(Salida::Volver) => {
                self.hangar = None;
                return ui.ctx().request_repaint();
            }
            Some(Salida::Despegar(nave)) => nave,
        };
        self.hangar = None;
        if let Err(e) = self.partidas.recordar_nave(nave, self.configurada) {
            eprintln!("aviso: {e}");
        }
        self.poner_nave(nave);
        self.al_entrar = None;
        self.empezar(0);
        self.jugar(ui.ctx(), true);
        ui.ctx().request_repaint();
    }

    /// Cambia a otra serie de niveles y la deja en el primero. Si no se puede leer, sigue con la
    /// que estaba y devuelve lo que hay que decir.
    fn abrir_serie(&mut self, serie: usize) -> Result<(), String> {
        match self.series.leer(serie) {
            Ok(niveles) => {
                (self.niveles, self.serie) = (niveles, serie);
                self.configurada = Elegida::de(&self.niveles[0].0);
                let plantilla = &self.series.lista()[serie].plantilla;
                if let Err(e) = self.partidas.recordar(plantilla) {
                    eprintln!("aviso: {e}");
                }
                self.al_principio();
                Ok(())
            }
            Err(e) => {
                eprintln!("aviso: {e}");
                Err(t("partidas.estos-niveles-tienen-un-error").into())
            }
        }
    }

    /// Juega con lo que dice la pantalla de la configuración, aunque no se haya guardado. Si no se
    /// puede, sigue como estaba.
    fn aplicar_configuracion(&mut self, ctx: &egui::Context) -> Result<(), String> {
        let texto = self.configurador.texto_nuevo()?;
        let serie = self.configurador.serie().unwrap_or(self.serie);
        if texto == self.series.conf && serie == self.serie && !self.configurador.mapas_tocados {
            return Ok(());
        }
        let retoques = self.configurador.retoques();
        let antes_retoques = std::mem::replace(&mut self.series.retoques, retoques);
        let antes = std::mem::replace(&mut self.series.conf, texto);
        let niveles = match self.series.leer(serie) {
            Ok(niveles) => niveles,
            Err(e) => {
                (self.series.conf, self.series.retoques) = (antes, antes_retoques);
                return Err(e);
            }
        };
        self.configurador.mapas_tocados = false;
        let antes = self.config.clone();
        (self.niveles, self.serie) = (niveles, serie);
        self.configurada = Elegida::de(&self.niveles[0].0);
        self.al_principio();
        let ahora = &self.config;
        if let Some(escena) = &mut self.escena {
            escena.cambiar(&self.niveles, self.nivel);
            if ahora.volumen != antes.volumen {
                self.altavoz = Altavoz::new(ahora.volumen / 100.0);
            }
        }
        if ahora.apertura != antes.apertura {
            self.camara = Camara::new(ahora.apertura);
        }
        if (ahora.ancho, ahora.alto) != (antes.ancho, antes.alto) {
            let tamano = vec2(ahora.ancho, ahora.alto);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(tamano));
        }
        Ok(())
    }

    fn pantalla_configuracion(&mut self, ui: &mut egui::Ui, zona: Rect) {
        let (color, serie) = (self.config.color_menus, self.serie);
        let antes = self.configurador.pantalla_completa();
        let hablaba = self.configurador.idioma();
        let menus = self.configurador.color_menus();
        let orden = (self.configurador).mostrar(ui, zona, color, &self.series, serie);
        // Esto se ve en el momento, sin esperar a volver.
        if self.configurador.color_menus() != menus {
            self.config.color_menus = self.configurador.color_menus();
        }
        let completa = self.configurador.pantalla_completa();
        if completa != antes {
            (ui.ctx()).send_viewport_cmd(ViewportCommand::Fullscreen(completa));
        }
        let habla = self.configurador.idioma();
        if habla != hablaba {
            idioma::poner(habla);
        }
        match orden {
            Orden::Nada => return,
            Orden::Guardada => {
                // La próxima vez se empieza con los niveles de ahora.
                self.partidas.plantilla = self.configurador.plantilla();
                let serie = self.configurador.serie().unwrap_or(self.serie);
                let plantilla = &self.series.lista()[serie].plantilla;
                if let Err(e) = self.partidas.recordar(plantilla) {
                    eprintln!("aviso: {e}");
                }
            }
            Orden::Volver => match self.aplicar_configuracion(ui.ctx()) {
                Ok(()) => self.configurando = false,
                Err(e) => {
                    eprintln!("aviso: {e}");
                    (self.configurador).avisar(t("juego.el-juego-no-puede-usar"));
                }
            },
        }
        ui.ctx().request_repaint();
    }

    /// Prepara el primer nivel, con las armas del principio.
    fn al_principio(&mut self) {
        // En cada partida, otro reparto.
        self.sorteada |=
            config::sortear(self.niveles.iter_mut().map(|n| &mut n.0), &mut Azar::new());
        self.al_entrar = None;
        self.empezar(0);
    }

    /// Se ha pulsado un hueco de la pantalla de las partidas.
    fn pulsar_ranura(&mut self, ctx: &egui::Context, i: usize) {
        let Some(mut ranuras) = self.ranuras.take() else {
            return;
        };
        let hueco = self.partidas.huecos()[i].clone();
        if ranuras.guardar {
            if hueco != Hueco::Vacio && ranuras.pisar != Some(i) {
                (ranuras.pisar, ranuras.mensaje) = (Some(i), String::new());
            } else {
                ranuras.pisar = None;
                ranuras.mensaje = match self.partidas.guardar(i, self.por_guardar()) {
                    Ok(()) => con("partidas.partida-guardada-en-el-hueco", &[&(i + 1)]),
                    Err(e) => {
                        eprintln!("aviso: {e}");
                        t("partidas.no-se-ha-podido-guardar").into()
                    }
                };
            }
        } else if let Hueco::Lleno(partida) = &hueco
            && let Some((serie, nivel)) = partida.donde(self.series.lista(), self.serie)
        {
            if serie != self.serie
                && let Err(mensaje) = self.abrir_serie(serie)
            {
                ranuras.mensaje = mensaje;
                self.ranuras = Some(ranuras);
                return;
            }
            // Al abrirla puede haber menos niveles que cuando se vio la lista.
            let nivel = nivel.min(self.niveles.len() - 1);
            // Las que se sortearon son las de entonces.
            if partida.naves.len() == self.niveles.len() {
                for ((config, _), nave) in self.niveles.iter_mut().zip(&partida.naves) {
                    if config.nave_capital == Eleccion::Aleatoria {
                        config.poner_capital(CAPITALES[*nave]);
                        self.sorteada = true;
                    }
                }
            }
            self.poner_nave(partida.nave.unwrap_or(self.configurada));
            self.al_entrar = None;
            self.empezar(nivel);
            self.jugar(ctx, true);
            return;
        }
        self.ranuras = Some(ranuras);
    }

    /// Atrapa o suelta el ratón.
    fn jugar(&mut self, ctx: &egui::Context, jugando: bool) {
        self.jugando = jugando;
        self.empezada |= jugando;
        self.gatillo = false;
        self.gatillo_derecho = false;
        self.parado = 0.0;
        if jugando {
            // Wayland sabe dejarlo quieto; X11, solo que no se salga de la ventana. Se piden
            // los dos, y se queda el último que se pueda.
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Confined));
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::Locked));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::CursorGrab(CursorGrab::None));
        }
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(!jugando));
    }

    fn ordenes(&mut self, ui: &egui::Ui) -> Ordenes {
        let (mover, raton, rueda, izquierdo, derecho) = ui.input(|i| {
            let alguna = |teclas: [Key; 2]| teclas.iter().any(|t| i.key_down(*t)) as i8 as f32;
            let mover = [
                alguna([Key::ArrowRight, Key::D]) - alguna([Key::ArrowLeft, Key::A]),
                alguna([Key::ArrowUp, Key::W]) - alguna([Key::ArrowDown, Key::S]),
            ];
            let raton = (i.events.iter())
                .filter_map(|e| {
                    if let Event::MouseMoved(d) = e {
                        Some(*d)
                    } else {
                        None
                    }
                })
                .fold(vec2(0.0, 0.0), |a, b| a + b);
            // Un paso de la rueda; un panel táctil la da en puntos.
            let rueda = (i.events.iter())
                .map(|e| match e {
                    Event::MouseWheel { unit, delta, .. } => match unit {
                        MouseWheelUnit::Point => delta.y / 50.0,
                        _ => delta.y,
                    },
                    _ => 0.0,
                })
                .sum::<f32>();
            let boton = |b| (i.pointer.button_pressed(b), i.pointer.button_down(b));
            (
                mover,
                raton,
                rueda,
                boton(PointerButton::Primary),
                boton(PointerButton::Secondary),
            )
        });
        let turbo = ui.input(|i| i.key_down(Key::Space));
        let [otra_arma, otra_auxiliar, tabulador] = ui.input(|i| {
            let pulsada = |tecla: Key| {
                (i.events.iter()).any(|e| {
                    matches!(e, Event::Key { key, pressed: true, repeat: false, .. } if *key == tecla)
                })
            };
            [Key::Q, Key::E, Key::Tab].map(pulsada)
        });
        if tabulador {
            // En egui el tabulador pasa de un botón a otro: que no quede uno elegido en la pausa.
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        if self.mundo.super_corbeta.is_some() {
            let sensibilidad = self.config.sensibilidad * self.camara.cerca();
            self.camara.apuntar(raton, sensibilidad);
            self.camara.abrir_la_mira(rueda);
        } else {
            self.camara.apuntar(raton, self.config.sensibilidad);
            self.camara.abrir(rueda);
        }
        // Apretado desde antes de empezar a jugar no cuenta.
        let sigue = |antes: bool, (apretado, sigue): (bool, bool)| apretado || (antes && sigue);
        self.gatillo = sigue(self.gatillo, izquierdo);
        self.gatillo_derecho = sigue(self.gatillo_derecho, derecho);
        Ordenes {
            mover,
            turbo,
            disparar: self.gatillo,
            disparar_auxiliar: self.gatillo_derecho,
            otra_arma,
            otra_auxiliar,
            arma: None,
            auxiliar: None,
            frente: self.camara.frente,
            alza: self.camara.alza,
            mira: self.camara.mira_en(&self.mundo),
        }
    }

    fn mostrar(&mut self, ui: &mut egui::Ui) {
        let zona = ui.max_rect();
        let ctx = ui.ctx().clone();
        let (escape, foco, segundos) =
            ui.input(|i| (i.key_pressed(Key::Escape), i.focused, i.stable_dt.min(0.1)));
        if self.jugando && (escape || !foco || self.fin().is_some()) {
            self.jugar(&ctx, false);
            if self.fin() == Some(Final::Victoria) {
                self.avisar(Sonido::Victoria);
            }
        } else if !self.jugando {
            self.parado += segundos;
            if escape {
                (self.ranuras, self.eligiendo, self.hangar) = (None, None, None);
            }
        } else if self.viaje.is_some() {
            let saltar = ui.input(|i| {
                // El turbo apretado desde antes no cuenta.
                i.pointer.any_pressed()
                    || (i.events.iter()).any(|e| {
                        matches!(
                            e,
                            Event::Key {
                                key: Key::Space | Key::Enter,
                                pressed: true,
                                repeat: false,
                                ..
                            }
                        )
                    })
            });
            self.viajar(segundos, saltar);
        } else {
            self.llegada += segundos;
            let ordenes = self.ordenes(ui);
            let estaba = self.mundo.vivo();
            self.mundo.avanzar(segundos, &ordenes);
            if !estaba && self.mundo.vivo() {
                // Vuelve a salir: mira hacia donde sale la nave.
                self.camara.mirar(self.mundo.tablero.rumbo());
            }
            let sucesos = std::mem::take(&mut self.mundo.sucesos);
            let yo = self.mundo.centro();
            self.altavoz.sonar(&sucesos, yo, self.camara.derecha());
            // Apretado dispara sin parar hasta quedarse sin energía. Para seguir hay que volver a
            // apretar.
            self.gatillo &= !self.mundo.agotado();
            self.contar(segundos);
            self.emprender();
        }
        let bombardea = self.mundo.vivo() && self.mundo.arsenal.actual == Arma::Bombas;
        let estalla = bombardea.then(|| self.mundo.donde_se_vera_estallar());
        if let Some(s) = &self.mundo.super_corbeta {
            if self.viaje.is_none() && s.desde_fuera {
                (self.camara).enfocar(s.vista_de_fuera(), viaje::APERTURA, f32::INFINITY);
            } else if self.viaje.is_none() {
                self.camara.en_primera(s.ojo(), s.punteria(), segundos);
            }
        } else if self.viaje.is_none() {
            self.camara.base = self.mundo.nave.base;
            self.camara.asomarse(estalla, segundos);
            self.camara
                .seguir(self.mundo.centro(), &self.mundo.tablero, segundos);
        }
        if self.configurando {
            self.fondo(ui, zona);
            self.pantalla_configuracion(ui, zona);
            return;
        }
        if !self.empezada {
            let opcion = self.portada(ui, zona);
            self.elegir(&ctx, opcion);
            self.pantalla_ranuras(ui, zona);
            self.pantalla_series(ui, zona);
            self.pantalla_hangar(ui, zona);
            return;
        }
        if let Some(escena) = &self.escena {
            let viaje = self.viaje.as_ref().map(|(v, _)| v);
            escena.dibujar(ui, zona, &self.mundo, &self.camara, viaje);
        }
        if self.viaje.is_some() {
            self.cine(ui, zona);
        } else {
            self.marcadores(ui, zona);
            // Después de la escena, la imagen vuelve poco a poco.
            velo(ui.painter(), zona, Color32::BLACK, 1.0 - self.llegada / 0.7);
        }
        if self.jugando {
            if self.mundo.a_salvo() && self.mundo.vivo() {
                let alto = if self.mundo.super_corbeta.is_some() {
                    122.0
                } else {
                    84.0
                };
                let sitio = zona.center_bottom() - vec2(0.0, alto);
                let linea = con("juego.proteccion", &[&self.mundo.escudo().ceil()]);
                texto(ui.painter(), sitio, Align2::CENTER_CENTER, 18.0, &linea);
            }
            if let Some(falta) = self.cuenta {
                self.anuncio(ui, zona, falta);
            }
            ctx.request_repaint();
        } else {
            if self.ranuras.is_none() {
                let opcion = self.cartel(ui, zona);
                self.elegir(&ctx, opcion);
            }
            self.pantalla_ranuras(ui, zona);
        }
    }

    fn elegir(&mut self, ctx: &egui::Context, opcion: Option<Opcion>) {
        match opcion {
            None => return,
            Some(_) if self.aviso.take().is_some() => return self.elegir(ctx, opcion),
            Some(Opcion::Cerrar) => ctx.send_viewport_cmd(ViewportCommand::Close),
            Some(Opcion::Seguir) if !self.empezada => {
                let mirada = self.partidas.ultima_nave(self.configurada);
                self.hangar = Some(Hangar { mirada });
            }
            Some(Opcion::Seguir) => self.jugar(ctx, true),
            Some(o @ (Opcion::Guardar | Opcion::Cargar)) => {
                self.ranuras = Some(Ranuras {
                    guardar: o == Opcion::Guardar,
                    ..Default::default()
                });
            }
            Some(Opcion::Series) => self.eligiendo = Some(Eligiendo::default()),
            Some(Opcion::Configurar) => {
                self.configurador.abrir();
                self.configurando = true;
            }
            Some(Opcion::Portada) => {
                self.al_principio();
                self.empezada = false;
            }
            Some(Opcion::Otra) => {
                // Al perder se repite el nivel; después del último, se vuelve al primero.
                let ganada = self.fin() == Some(Final::Victoria);
                if ganada {
                    self.al_principio();
                } else {
                    self.empezar(self.nivel);
                }
                self.jugar(ctx, true);
            }
        }
        ctx.request_repaint();
    }

    /// La mira, la energía, las vidas y lo que queda por eliminar.
    fn marcadores(&self, ui: &egui::Ui, zona: Rect) {
        let pintor = ui.painter();
        let arma = self.mundo.arsenal.actual;
        let color = if self.mundo.puede_disparar() {
            // La de siempre es blanca; las otras, del color de su arma.
            match arma {
                Arma::Normal => Color32::WHITE,
                _ => opaco(arma.color(self.config.ficha())),
            }
        } else {
            Color32::from_rgb(230, 80, 70)
        };
        let mira = self.camara.mira(zona);
        let mira = if self.jugando {
            mira
        } else {
            egui::pos2(-100.0, -100.0)
        };
        if let Some(s) = &self.mundo.super_corbeta {
            if self.mundo.vivo() {
                self.mira_del_artillero(pintor, mira, s);
            }
        } else if arma != Arma::Bombas {
            reticula(pintor, mira, arma, color);
        } else if self.jugando && self.mundo.vivo() {
            let (cae, _) = self.mundo.donde_caeria();
            if self.camara.delante(cae) {
                visor(pintor, self.camara.proyectar(zona, cae), color);
            }
            // Las auxiliares no van a donde caen las bombas, sino al frente.
            if let Some(cual) = self.config.auxiliares()[self.mundo.auxiliar()] {
                mira_auxiliar(pintor, mira, opaco(cual.color(self.config.ficha())));
            }
        }

        self.estado(pintor, zona);
        if let Some(s) = &self.mundo.super_corbeta {
            if self.mundo.vivo() {
                self.torretas(pintor, zona, s);
            }
        } else {
            self.armas(pintor, zona);
            self.auxiliares(pintor, zona);
        }
        self.barras_enemigos(pintor, zona);
        self.barras_hangares(pintor, zona);
        self.barras_corbetas(pintor, zona);
        let mundo = &self.mundo;
        let mut lineas = Vec::new();
        if self.niveles.len() > 1 {
            let (nivel, cuantos) = (self.nivel + 1, self.niveles.len());
            lineas.push(con("juego.nivel", &[&nivel, &cuantos]));
        }
        lineas.push(con("juego.vidas", &[&mundo.vidas]));
        if mundo.hay_objetivos() {
            let [quedan, habia] = mundo.quedan(Meta::Punto);
            lineas.push(con("juego.puntos-estrategicos", &[&quedan, &habia]));
            let [quedan, habia] = mundo.quedan(Meta::Luz);
            lineas.push(if mundo.puente_protegido() {
                t("juego.puente-con-escudo").to_owned()
            } else {
                con("juego.luces-del-puente", &[&quedan, &habia])
            });
        }
        if mundo.total_enemigos > 0 {
            let (quedan, habia) = (mundo.enemigos_en_pie(), mundo.total_enemigos);
            lineas.push(con("juego.enemigos", &[&quedan, &habia]));
        }
        if mundo.corbetas_activas.is_some() {
            lineas.push(con("juego.corbetas", &[&mundo.corbetas.len(), &2]));
        }
        if mundo.total_dianas > 0 {
            lineas.push(con("juego.dianas", &[&mundo.dianas.len()]));
        }
        let trucos = [
            (self.config.sin_dano, t("juego.modo-dios")),
            (self.config.sin_gasto, t("juego.sin-recarga")),
        ];
        let trucos: Vec<_> = (trucos.iter()).filter(|t| t.0).map(|t| t.1).collect();
        if !trucos.is_empty() {
            lineas.push(con("juego.trucos", &[&trucos.join(", ")]));
        }
        let esquina = zona.left_top() + vec2(16.0, 14.0);
        texto(pintor, esquina, Align2::LEFT_TOP, 20.0, &lineas.join("\n"));

        if self.jugando {
            self.senalar_objetivos(pintor, zona);
        }
        if self.con_lo_suyo().radar > 0.0 {
            self.radar(pintor, zona);
        }

        // Al recibir un impacto, el borde de la ventana se pone rojo un instante.
        let golpe = 1.0 - mundo.herido / 0.35;
        if golpe > 0.0 {
            let rojo = Color32::from_rgba_unmultiplied(230, 40, 30, (golpe * 140.0) as u8);
            let trazo = Stroke::new(9.0, rojo);
            pintor.rect_stroke(zona, 0.0, trazo, egui::StrokeKind::Inside);
        }
    }

    /// Encima del objetivo que toca, lo lejos que está y la vida que le queda. Si el más cercano no sale en la
    /// imagen, una flecha en el borde hacia él.
    fn senalar_objetivos(&self, pintor: &egui::Painter, zona: Rect) {
        let mundo = &self.mundo;
        let color = opaco(self.config.color_objetivos);
        let lejos = |o: &Objetivo| largo(resta(o.centro, mundo.centro()));
        let protegido = mundo.puente_protegido();
        let ahora = |o: &&Objetivo| o.vivo() && (o.clase == Meta::Punto || !protegido);
        let cerca = (mundo.objetivos.iter().filter(ahora))
            .map(lejos)
            .min_by(f32::total_cmp);
        for o in mundo.objetivos.iter().filter(ahora) {
            let encima = suma(o.centro, [0.0, o.medios[1] + 1.6, 0.0]);
            if !self.camara.delante(encima) {
                continue;
            }
            let sitio = self.camara.proyectar(zona, encima);
            let luz = o.clase == Meta::Luz;
            // De los puntos, solo el más cercano; las luces, si ya les han dado: están muy juntas.
            let sobra = if luz {
                o.vida == o.total
            } else {
                Some(lejos(o)) != cerca
            };
            if !zona.contains(sitio) || sobra {
                continue;
            }
            let barra = Rect::from_center_size(sitio, vec2(if luz { 26.0 } else { 54.0 }, 7.0));
            pintor.rect_filled(barra.expand(2.0), 2.0, Color32::from_black_alpha(200));
            let mut llena = barra;
            llena.set_width(barra.width() * o.parte());
            pintor.rect_filled(llena, 1.0, color);
            if !luz {
                let arriba = barra.center_top() - vec2(0.0, 5.0);
                let linea = format!("{:.0}", lejos(o));
                texto(pintor, arriba, Align2::CENTER_BOTTOM, 15.0, &linea);
            }
        }
        // Cerca del límite, que no se ve, hay que decirlo.
        let falta = mundo.tablero.al_limite(mundo.centro());
        if mundo.super_corbeta.is_none() && falta.is_some_and(|f| f < AL_LIMITE) {
            let sitio = zona.center_top() + vec2(0.0, zona.height() * 0.3);
            let linea = t("juego.limite-de-la-zona-vuelve");
            texto(pintor, sitio, Align2::CENTER_CENTER, 20.0, linea);
        }
        let cayo = mundo.sin_escudo.filter(|hace| *hace < AVISO);
        if cayo.is_none() && mundo.corbetas_activas.is_some_and(|hace| hace < AVISO) {
            let sitio = zona.center_top() + vec2(0.0, 90.0);
            titulo_en(pintor, sitio, 30.0, t("juego.las-corbetas-atacan"));
            let linea = t("juego.te-buscan-desde-arriba");
            let debajo = sitio + vec2(0.0, 34.0);
            texto(pintor, debajo, Align2::CENTER_CENTER, 18.0, linea);
        }
        if cayo.is_some() {
            let sitio = zona.center_top() + vec2(0.0, 90.0);
            titulo_en(pintor, sitio, 30.0, t("juego.el-puente-se-ha-quedado"));
            let linea = t("juego.destruye-las-luces-del-puente");
            let debajo = sitio + vec2(0.0, 34.0);
            texto(pintor, debajo, Align2::CENTER_CENTER, 18.0, linea);
        }
        let quedan = mundo.objetivos.iter().filter(ahora);
        let Some(o) = quedan.min_by(|a, b| lejos(a).total_cmp(&lejos(b))) else {
            return;
        };
        let delante = self.camara.delante(o.centro);
        if delante && zona.contains(self.camara.proyectar(zona, o.centro)) {
            return;
        }
        let (hacia, _, sube) = self.en_radar(o.centro, 1.0);
        // En un óvalo alrededor del centro, con la punta hacia fuera.
        let punta = zona.center() + hacia * vec2(zona.width() * 0.36, zona.height() * 0.32);
        let lado = vec2(-hacia.y, hacia.x);
        let atras = punta - hacia * 22.0;
        pintor.add(egui::Shape::convex_polygon(
            vec![punta, atras + lado * 13.0, atras - lado * 13.0],
            color,
            Stroke::new(2.0, Color32::BLACK),
        ));
        let linea = format!("{:.0}", lejos(o));
        texto(
            pintor,
            atras - hacia * 16.0,
            Align2::CENTER_CENTER,
            15.0,
            &linea,
        );
        altura(pintor, atras - hacia * 16.0 + vec2(24.0, 0.0), sube, color);
    }

    /// La configuración de lo que se lleva: en la Super Corbeta, la suya.
    fn con_lo_suyo(&self) -> &Config {
        match self.mundo.super_corbeta {
            Some(_) => self.mundo.config(),
            None => &self.config,
        }
    }

    /// La del artillero: una cruz abierta, dentro de un aro que se cierra según se recargan los cañones.
    fn mira_del_artillero(&self, pintor: &egui::Painter, mira: egui::Pos2, s: &SuperCorbeta) {
        let carga = s.carga();
        let color = match carga >= 1.0 {
            true => opaco(s.ajustes.color_disparos),
            false => Color32::from_rgb(255, 190, 90),
        };
        for (grueso, color) in [(4.0, Color32::from_black_alpha(150)), (1.8, color)] {
            let raya = Stroke::new(grueso, color);
            for hacia in [
                vec2(1.0, 0.0),
                vec2(-1.0, 0.0),
                vec2(0.0, 1.0),
                vec2(0.0, -1.0),
            ] {
                pintor.line_segment([mira + hacia * 9.0, mira + hacia * 24.0], raya);
            }
            let vuelta: Vec<_> = (0..=48)
                .map(|i| {
                    let a = std::f32::consts::TAU * carga * i as f32 / 48.0;
                    mira + 34.0 * egui::Vec2::angled(a - std::f32::consts::FRAC_PI_2)
                })
                .collect();
            pintor.add(egui::Shape::line(vuelta, raya));
        }
        pintor.circle_filled(mira, 2.0, color);
    }

    /// Las seis torretas de la Super Corbeta: dónde está cada una, su escudo y su vida. La que se lleva, con el borde
    /// grueso y las teclas que pasan a otra.
    fn torretas(&self, pintor: &egui::Painter, zona: Rect, s: &SuperCorbeta) {
        const CASILLA: egui::Vec2 = vec2(66.0, 66.0);
        const HUECO: f32 = 8.0;
        let cuantas = supercorbeta::TORRETAS as f32;
        let ancho = cuantas * (CASILLA.x + HUECO) - HUECO;
        let esquina = zona.center_bottom() - vec2(ancho / 2.0, CASILLA.y + 16.0);
        let suyo = opaco(s.ajustes.color_disparos);
        for (i, t) in s.torretas.iter().enumerate() {
            let x = i as f32 * (CASILLA.x + HUECO);
            let sitio = Rect::from_min_size(esquina + vec2(x, 0.0), CASILLA);
            let (viva, actual) = (t.viva(), i == s.actual && self.mundo.vivo());
            pintor.rect_filled(sitio, 5.0, Color32::from_black_alpha(190));
            let borde = match actual {
                true => Stroke::new(3.0, suyo),
                false => Stroke::new(1.0, Color32::from_gray(if viva { 150 } else { 70 })),
            };
            pintor.rect_stroke(sitio, 5.0, borde, egui::StrokeKind::Inside);
            // La nave, vista desde arriba, con la torreta en su sitio.
            let medio = sitio.center_top() + vec2(0.0, 25.0);
            let gris = Color32::from_gray(if viva { 120 } else { 55 });
            let silueta = [
                (0.0, -20.0),
                (5.0, -14.0),
                (9.0, 9.0),
                (9.0, 15.0),
                (4.0, 18.0),
            ];
            let otro = silueta.iter().rev().map(|(x, y)| (-x, *y));
            let silueta: Vec<_> = (silueta.iter().copied().chain(otro))
                .map(|(x, y)| medio + vec2(x, y))
                .collect();
            pintor.add(egui::Shape::closed_line(silueta, Stroke::new(1.5, gris)));
            let [x, _, z] = s.soporte(i).sitio;
            let en = medio + vec2(if x == 0.0 { 0.0 } else { 10.0 * x.signum() }, 17.0 * z);
            let color = match (viva, actual) {
                (false, _) => Color32::from_rgb(170, 50, 40),
                (_, true) => suyo,
                _ => Color32::WHITE,
            };
            if !viva {
                for lado in [1.0, -1.0] {
                    let v = vec2(4.5, 4.5 * lado);
                    pintor.line_segment([en - v, en + v], Stroke::new(2.5, color));
                }
            } else if i == supercorbeta::TORRETAS - 1 {
                // La de abajo, hueca: está al otro lado.
                pintor.circle_stroke(en, 4.0, Stroke::new(2.0, color));
            } else {
                pintor.circle_filled(en, 4.5, color);
            }
            let a = &s.ajustes;
            let golpe = (1.0 - t.tocada / 0.3).clamp(0.0, 1.0);
            let barras = [
                (t.escudo, a.escudo_torretas, opaco(mundo::ESCUDO)),
                (t.vida, a.vida_torretas, VIDA),
            ];
            for (j, (queda, entero, color)) in barras.into_iter().enumerate() {
                let barra = Rect::from_min_size(
                    sitio.left_bottom() + vec2(7.0, -17.0 + 7.0 * j as f32),
                    vec2(CASILLA.x - 14.0, 5.0),
                );
                pintor.rect_filled(barra, 1.0, Color32::from_gray(45));
                let mut llena = barra;
                llena.set_width(barra.width() * (queda / entero.max(1) as f32).clamp(0.0, 1.0));
                pintor.rect_filled(llena, 1.0, color.lerp_to_gamma(Color32::WHITE, 0.7 * golpe));
            }
        }
        if s.quedan() > 1 {
            let medio = CASILLA.y / 2.0;
            for (x, tecla) in [(-16.0, TECLA_AUXILIARES), (ancho + 16.0, TECLA_ARMAS)] {
                texto(
                    pintor,
                    esquina + vec2(x, medio),
                    Align2::CENTER_CENTER,
                    18.0,
                    tecla,
                );
            }
        }
        let nombre = t(supercorbeta::NOMBRES[s.actual]);
        let encima = esquina + vec2(ancho / 2.0, -14.0);
        texto(pintor, encima, Align2::CENTER_CENTER, 17.0, nombre);
    }

    /// Lo que miden de radio el círculo del estado y el del radar.
    fn radio(&self) -> f32 {
        93.6 * self.config.tamano_circulos / 100.0
    }

    /// Abajo a la izquierda, un círculo en cuartos. Arriba, la vida de la nave y su escudo; en medio, el turbo; abajo, la energía y
    /// el símbolo del arma y de la auxiliar que se llevan. Todas las barras siguen el borde.
    fn estado(&self, pintor: &egui::Painter, zona: Rect) {
        let (mundo, config, radio) = (&self.mundo, self.con_lo_suyo(), self.radio());
        let veces = radio / 93.6;
        let centro = zona.left_bottom() + vec2(radio + 16.0, -radio - 16.0);
        let gris = Color32::from_gray;
        // Entre los dos semicírculos, la barra del turbo.
        let franja = if config.ficha().turbo > 0.0 {
            FRANJA * radio
        } else {
            0.0
        };
        let arriba = centro - vec2(0.0, franja);
        let borde: Vec<_> = (0..=96)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / 48.0;
                (if i <= 48 { centro } else { arriba }) + egui::Vec2::angled(a) * radio
            })
            .collect();
        let fondo = Color32::from_black_alpha(170);
        pintor.add(egui::Shape::convex_polygon(
            borde.clone(),
            fondo,
            Stroke::NONE,
        ));
        let [ancho, alto] = [centro.x, centro.y].map(|c| c - radio..=c + radio);
        // Sin auxiliares, la de abajo es toda del arma.
        let auxiliar = config.auxiliares()[mundo.auxiliar()];
        let solo_el_arma = config.auxiliares().iter().all(Option::is_none);
        let alto = if solo_el_arma {
            (arriba.y - radio..=arriba.y).into()
        } else {
            egui::Rangef::new(arriba.y - radio, *alto.end())
        };
        pintor.vline(centro.x, alto, Stroke::new(1.0, gris(70)));
        let raya = Stroke::new(1.5, gris(110));
        if franja > 0.0 {
            let sitio = Rect::from_min_max(arriba - vec2(radio, 0.0), centro + vec2(radio, 0.0));
            let parte = mundo.turbo.parte(config);
            barra_del_turbo(pintor, sitio, parte, opaco(config.ficha().color_turbo));
            pintor.hline(ancho.clone(), arriba.y, raya);
        }
        pintor.hline(ancho, centro.y, raya);
        pintor.add(egui::Shape::closed_line(borde, Stroke::new(1.5, gris(130))));
        // Cada barra empieza junto a la línea de en medio: ahí queda lo último que se gasta.
        let barra = |lado: f32, abajo: f32, grosor: f32, parte: f32, color: Color32| {
            let centro = if abajo < 0.0 { arriba } else { centro };
            let radios = [radio - 6.0 * veces - grosor * veces, radio - 6.0 * veces];
            for (parte, color) in [(1.0, gris(52)), (parte, color)] {
                pintor.add(arco(centro, radios, [lado, abajo], parte, color));
            }
        };
        let numero = |lado: f32, parte: f32, color: Color32| {
            let sitio = arriba + vec2(lado * 32.0, -27.0) * veces;
            let letra = FontId::proportional(18.0 * veces);
            let texto = format!("{} %", porcentaje(parte));
            let ancla = Align2::CENTER_CENTER;
            let sombra = sitio + vec2(1.5, 1.5);
            pintor.text(sombra, ancla, &texto, letra.clone(), Color32::BLACK);
            pintor.text(sitio, ancla, &texto, letra, color);
        };

        let [queda, entera] = mundo.vida().map(|n| n as f32);
        let azul = opaco(config.color_vida);
        barra(-1.0, -1.0, 17.0, queda / entera, azul);
        numero(
            -1.0,
            queda / entera,
            azul.lerp_to_gamma(Color32::WHITE, 0.35),
        );

        let [queda, entero] = mundo.barrera();
        if entero > 0.0 {
            // Blanco un instante al recibir un impacto, y apagado mientras no protege.
            let suyo = opaco(config.color_escudo);
            let golpe = (1.0 - mundo.tocada / 0.3).clamp(0.0, 1.0);
            let color = match mundo.con_barrera() {
                true => suyo.lerp_to_gamma(Color32::WHITE, 0.8 * golpe),
                false => suyo.gamma_multiply(0.45),
            };
            barra(1.0, -1.0, 17.0, queda / entero, color);
            numero(1.0, queda / entero, color);
        }

        let apagado = gris(75);
        let arma = mundo.arsenal.actual;
        let color = opaco(arma.color(config.ficha()));
        let tinta = match mundo.arsenal.agotada(arma) {
            true => apagado,
            false => color,
        };
        let parte = match &mundo.super_corbeta {
            Some(s) => s.carga(),
            None => mundo.arsenal.parte(arma, config),
        };
        barra(-1.0, 1.0, 12.0, parte, color);
        let sitio = |lado: f32| centro + vec2(lado * 33.0, 33.0) * veces;
        if solo_el_arma {
            barra(1.0, 1.0, 12.0, parte, color);
            icono_de(pintor, sitio(0.0), Premio::Arma(arma), tinta, 1.5 * veces);
        } else {
            icono_de(pintor, sitio(-1.0), Premio::Arma(arma), tinta, 1.15 * veces);
        }

        if let Some(cual) = auxiliar {
            let cargador = mundo.cargador(cual);
            let color = opaco(cual.color(config.ficha()));
            let tinta = if cargador.agotado() { apagado } else { color };
            barra(1.0, 1.0, 12.0, cargador.parte(config), color);
            icono_auxiliar(pintor, sitio(1.0), cual, tinta, 1.15 * veces);
        }
    }

    /// Los controles.
    fn ayuda(&self) -> &'static str {
        if self.mundo.super_corbeta.is_some() {
            return t(AYUDA_DE_ARTILLERO);
        }
        t(match self.config.armas_avanzadas {
            true => AYUDA_AVANZADA,
            false => AYUDA,
        })
    }

    /// Los huecos de las armas, y lo último que se ha recogido.
    fn armas(&self, pintor: &egui::Painter, zona: Rect) {
        let arsenal = &self.mundo.arsenal;
        // Los huecos vacíos no se enseñan.
        let suyas = self.config.ficha().llevadas();
        for (hueco, arma) in suyas.iter().copied().enumerate() {
            let sitio = hueco_arma(zona, hueco, &self.config);
            let (puede, actual) = (!arsenal.agotada(arma), arsenal.actual == arma);
            let color = opaco(arma.color(self.config.ficha()));
            pintor.rect_filled(sitio, 5.0, Color32::from_black_alpha(190));
            let borde = match actual {
                true => Stroke::new(3.0, color),
                false => Stroke::new(1.0, Color32::from_gray(150)),
            };
            pintor.rect_stroke(sitio, 5.0, borde, egui::StrokeKind::Inside);
            let tinta = if puede { color } else { Color32::from_gray(75) };
            icono(
                pintor,
                sitio.center() + vec2(0.0, -5.0),
                Premio::Arma(arma),
                tinta,
            );
            if actual && suyas.len() > 1 {
                letra_del_hueco(pintor, sitio, TECLA_ARMAS);
            }
            if actual && !self.config.armas_avanzadas {
                // Con el derecho, contra los escudos.
                let rosa = opaco(self.config.ficha().color_rompescudos);
                icono_raton(pintor, sitio.right_top() + vec2(-12.0, 14.0), rosa);
            }
            barra_del_hueco(pintor, sitio, arsenal.parte(arma, &self.config), color);
        }
        if let Some((premio, cuanto, hace)) = self.mundo.recogido
            && hace < 2.0
        {
            let linea = match premio {
                Premio::Salud => con("juego.de-vida", &[&cuanto]),
                Premio::Arma(a) => con("juego.barra-llena", &[&t(a.nombre())]),
            };
            let centro = zona.center_bottom() - vec2(0.0, 84.0);
            texto(pintor, centro, Align2::CENTER_CENTER, 18.0, &linea);
            let color = opaco(premio.color(&self.config));
            icono(pintor, centro - vec2(96.0, 0.0), premio, color);
        }
    }

    /// Los huecos de las auxiliares, junto a los de las armas.
    fn auxiliares(&self, pintor: &egui::Painter, zona: Rect) {
        let suyas = self.config.auxiliares().into_iter().enumerate();
        let suyas = suyas.filter_map(|(hueco, cual)| Some((hueco, cual?)));
        for (i, (hueco, cual)) in suyas.enumerate() {
            let sitio = hueco_auxiliar(zona, &self.config, i);
            self.auxiliar(pintor, sitio, hueco, cual);
        }
    }

    /// Una, con su barra. La elegida lleva el borde grueso, la tecla que pasa a la otra y el botón con el que se
    /// dispara.
    fn auxiliar(&self, pintor: &egui::Painter, sitio: Rect, hueco: usize, cual: Auxiliar) {
        let cargador = self.mundo.cargador(cual);
        let apagado = Color32::from_gray(75);
        let color = opaco(cual.color(self.config.ficha()));
        let tinta = if cargador.agotado() { apagado } else { color };
        pintor.rect_filled(sitio, 5.0, Color32::from_black_alpha(190));
        let elegida = self.mundo.auxiliar() == hueco;
        let borde = match elegida {
            true => Stroke::new(3.0, color),
            false => Stroke::new(1.0, Color32::from_gray(150)),
        };
        pintor.rect_stroke(sitio, 5.0, borde, egui::StrokeKind::Inside);
        if elegida {
            if self.config.auxiliares().iter().flatten().count() > 1 {
                letra_del_hueco(pintor, sitio, TECLA_AUXILIARES);
            }
            icono_raton(pintor, sitio.right_top() + vec2(-12.0, 14.0), tinta);
        }
        icono_auxiliar(pintor, sitio.center() + vec2(0.0, -5.0), cual, tinta, 1.0);
        barra_del_hueco(pintor, sitio, cargador.parte(&self.config), color);
    }

    /// Encima de cada enemigo que se ve de cerca, lo que le queda de escudo y, debajo, de vida.
    fn barras_enemigos(&self, pintor: &egui::Painter, zona: Rect) {
        const LEJOS: f32 = 16.0;
        let mundo = &self.mundo;
        for e in mundo.enemigos.iter().filter(|e| !e.desarmada()) {
            let (centro, _) = e.bulto();
            let lejos = largo(resta(centro, mundo.centro()));
            // El que acaba de recibir uno, también de lejos.
            let encima = suma(centro, por(e.cuerpo.arriba(), e.alto_de_las_barras()));
            if (lejos > LEJOS && e.tocado > 2.0)
                || !self.camara.delante(encima)
                || !se_ven(&mundo.tablero, mundo.centro(), centro)
            {
                continue;
            }
            let sitio = self.camara.proyectar(zona, encima);
            if !zona.contains(sitio) {
                continue;
            }
            let ancho = (260.0 / lejos.max(1.0)).clamp(20.0, 60.0);
            let escudo = e.escudo as f32 / e.escudo_entero.max(1) as f32;
            // Al que le queda algo se le ve algo.
            let vida = (1.0 - e.danado()).max(0.06);
            let barras = [(-7.0, escudo, opaco(mundo::ESCUDO)), (0.0, vida, VIDA)];
            dos_barras(pintor, sitio, ancho, barras);
        }
    }

    /// Lo mismo, encima de cada hangar: de cerca, o si acaba de recibir un impacto.
    fn barras_hangares(&self, pintor: &egui::Painter, zona: Rect) {
        const LEJOS: f32 = 30.0;
        let (mundo, config) = (&self.mundo, &self.config);
        for h in mundo.hangares.iter().filter(|h| h.en_pie()) {
            let lejos = h.hangar.lejos(mundo.centro());
            let [centro, medios] = h.hangar.bulto();
            let encima = suma(centro, [0.0, medios[1] + 1.2, 0.0]);
            if lejos > LEJOS && h.tocado > 2.0 || !self.camara.delante(encima) {
                continue;
            }
            let sitio = self.camara.proyectar(zona, encima);
            if !zona.contains(sitio) || !se_ven(&mundo.tablero, mundo.centro(), encima) {
                continue;
            }
            let parte = |queda: usize, entero: usize| queda as f32 / entero.max(1) as f32;
            let escudo = parte(h.escudo, config.escudo_hangares);
            let vida = parte(h.vida, config.vida_hangares);
            let color = opaco(config.color_hangares);
            let barras = [(-9.0, escudo, opaco(mundo::ESCUDO)), (0.0, vida, color)];
            dos_barras(pintor, sitio, 84.0, barras);
        }
    }

    /// Lo mismo, encima de cada corbeta que va a por el jugador, o que acaba de recibir un impacto.
    fn barras_corbetas(&self, pintor: &egui::Painter, zona: Rect) {
        let mundo = &self.mundo;
        for c in (mundo.corbetas.iter()).filter(|c| c.activa || c.tocado < 2.0) {
            let encima = suma(c.centro, [0.0, 0.5 * c.escala() + 0.6, 0.0]);
            if !self.camara.delante(encima) || !se_ven(&mundo.tablero, mundo.centro(), encima) {
                continue;
            }
            let sitio = self.camara.proyectar(zona, encima);
            if !zona.contains(sitio) {
                continue;
            }
            let parte = |queda: usize, entero: usize| queda as f32 / entero.max(1) as f32;
            let suyo = self.config.corbetas.de(c.modelo);
            let escudo = parte(c.escudo, suyo.escudo);
            let vida = parte(c.vida, suyo.vida).max(0.04);
            let barras = [(-9.0, escudo, opaco(mundo::ESCUDO)), (0.0, vida, VIDA)];
            dos_barras(pintor, sitio, 84.0, barras);
        }
    }

    /// Dónde sale en el radar un punto, si está a su alcance y lo que está más alto que la nave: todo según lo que
    /// ella tiene por arriba.
    fn en_radar(&self, punto: V3, alcance: f32) -> (egui::Vec2, bool, f32) {
        let [x, y, z] = (self.camara.base).traer(resta(punto, self.mundo.centro()));
        let (sitio, cerca) = en_radar([0.0; 2], self.camara.frente, alcance, [x, z]);
        (sitio, cerca, y)
    }

    /// Los enemigos que hay alrededor, con el frente hacia arriba.
    fn radar(&self, pintor: &egui::Painter, zona: Rect) {
        let radio = self.radio();
        let centro = zona.right_bottom() - vec2(radio + 16.0, radio + 16.0);
        let linea = Stroke::new(1.0, Color32::from_gray(70));
        pintor.circle_filled(centro, radio, Color32::from_black_alpha(170));
        pintor.circle_stroke(centro, radio / 2.0, linea);
        pintor.hline(centro.x - radio..=centro.x + radio, centro.y, linea);
        pintor.vline(centro.x, centro.y - radio..=centro.y + radio, linea);
        pintor.circle_stroke(centro, radio, Stroke::new(1.5, Color32::from_gray(130)));
        for e in &self.mundo.enemigos {
            let (sitio, cerca, sube) = self.en_radar(e.cuerpo.centro(), self.con_lo_suyo().radar);
            let punto = centro + sitio * (radio - 6.0);
            // Las torres, cuadradas.
            if e.tipo.vigila() {
                let lado = if cerca { 10.0 } else { 7.0 };
                // Sin cañón ya no son un peligro.
                let suyo = if e.desarmada() {
                    Color32::from_gray(60)
                } else {
                    opaco(e.color)
                };
                for (borde, color) in [(2.0, Color32::BLACK), (0.0, suyo)] {
                    let cuadro = Rect::from_center_size(punto, vec2(lado + borde, lado + borde));
                    pintor.rect_filled(cuadro, 0.0, color);
                }
                continue;
            }
            altura(pintor, punto + vec2(9.0, 0.0), sube, opaco(e.color));
            let punta = if cerca { 4.5 } else { 3.0 };
            pintor.circle_filled(punto, punta + 1.0, Color32::BLACK);
            pintor.circle_filled(punto, punta, opaco(e.color));
        }
        // Los puntos estratégicos y el puente, un aro.
        let color = opaco(self.config.color_objetivos);
        let puntos = (self.mundo.objetivos.iter()).filter(|o| o.clase == Meta::Punto && o.vivo());
        let mut aros: Vec<_> = puntos.map(|o| (o.centro, color)).collect();
        if self.mundo.quedan(Meta::Luz)[0] > 0 {
            let tablero = &self.mundo.tablero;
            let suyo = if self.mundo.puente_protegido() {
                opaco(mundo::ESCUDO)
            } else {
                color
            };
            let [ancho, largo] = [tablero.columnas, tablero.filas].map(|n| n as f32);
            aros.push(([ancho / 2.0, 20.0, largo + 8.0], suyo));
        }
        for (donde, color) in aros {
            let (sitio, _, sube) = self.en_radar(donde, self.con_lo_suyo().radar);
            let punto = centro + sitio * (radio - 8.0);
            pintor.circle_stroke(punto, 6.5, Stroke::new(6.0, Color32::BLACK));
            pintor.circle_stroke(punto, 6.5, Stroke::new(3.0, color));
            altura(pintor, punto + vec2(13.0, 0.0), sube, color);
        }
        // Los hangares, un portón.
        for h in self.mundo.hangares.iter().filter(|h| h.en_pie()) {
            let (sitio, cerca, sube) = self.en_radar(h.hangar.bulto()[0], self.con_lo_suyo().radar);
            // Los que están lejos, por dentro de los aros del borde: así no se tapan.
            let punto = centro + sitio * (radio - if cerca { 8.0 } else { 23.0 });
            let color = opaco(self.config.color_hangares);
            let puerta = [
                vec2(-6.0, 5.0),
                vec2(-6.0, -2.0),
                vec2(-3.0, -5.0),
                vec2(3.0, -5.0),
                vec2(6.0, -2.0),
                vec2(6.0, 5.0),
            ];
            let puerta = puerta.map(|v| punto + v).to_vec();
            for (grueso, color) in [(5.5, Color32::BLACK), (2.5, color)] {
                let linea = Stroke::new(grueso, color);
                pintor.add(egui::Shape::closed_line(puerta.clone(), linea));
            }
            altura(pintor, punto + vec2(12.0, 0.0), sube, color);
        }
        // Las corbetas, un huso que mira hacia donde ellas.
        for c in &self.mundo.corbetas {
            let (sitio, cerca, sube) = self.en_radar(c.centro, self.con_lo_suyo().radar);
            let punto = centro + sitio * (radio - if cerca { 8.0 } else { 36.0 });
            let [x, _, z] = self.camara.base.traer(c.frente());
            let (hacia, _) = en_radar([0.0; 2], self.camara.frente, 1.0, [100.0 * x, 100.0 * z]);
            let hacia = hacia.normalized();
            let lado = vec2(-hacia.y, hacia.x);
            let huso = [
                (9.0, 0.0),
                (2.0, 4.5),
                (-8.0, 3.0),
                (-8.0, -3.0),
                (2.0, -4.5),
            ];
            let huso = huso.map(|(a, b)| punto + hacia * a + lado * b).to_vec();
            let color = match c.activa {
                true => opaco(self.config.corbetas.de(c.modelo).color_disparos),
                false => opaco(self.config.corbetas.de(c.modelo).color),
            };
            let borde = Stroke::new(1.5, Color32::BLACK);
            pintor.add(egui::Shape::convex_polygon(huso, color, borde));
            altura(pintor, punto + vec2(13.0, 0.0), sube, color);
        }
        // Las ayudas, un rombo.
        for a in &self.mundo.ayudas {
            let [x, z] = a.sitio;
            let (sitio, ..) = self.en_radar([x, 1.0, z], self.con_lo_suyo().radar);
            let punto = centro + sitio * (radio - 7.0);
            let rombo = [(0.0, -6.0), (6.0, 0.0), (0.0, 6.0), (-6.0, 0.0)];
            pintor.add(egui::Shape::convex_polygon(
                rombo.map(|(x, y)| punto + vec2(x, y)).to_vec(),
                opaco(a.color),
                Stroke::new(1.5, Color32::BLACK),
            ));
        }
        // La nave, una flecha hacia el frente.
        let flecha = [vec2(0.0, -7.0), vec2(5.0, 5.0), vec2(-5.0, 5.0)];
        let flecha = flecha.map(|v| centro + v).to_vec();
        let borde = Stroke::new(1.0, Color32::BLACK);
        pintor.add(egui::Shape::convex_polygon(
            flecha,
            opaco(self.con_lo_suyo().ficha().color_disparos),
            borde,
        ));
    }

    /// El logo, que llena la pantalla entera.
    fn fondo(&self, ui: &egui::Ui, zona: Rect) {
        let pintor = ui.painter_at(zona);
        pintor.rect_filled(zona, 0.0, Color32::BLACK);
        if let Some(logo) = &self.logo {
            let tamano = logo.resolution_vec2();
            let escala = (zona.width() / tamano.x).max(zona.height() / tamano.y);
            let sitio = Rect::from_center_size(zona.center(), tamano * escala);
            let entero = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            pintor.image(logo.id(), sitio, entero, Color32::WHITE);
        }
    }

    /// La pantalla de inicio: el logo y, debajo, los botones y las
    /// instrucciones. Devuelve el botón que se ha pulsado.
    fn portada(&self, ui: &egui::Ui, zona: Rect) -> Option<Opcion> {
        let pintor = ui.painter_at(zona);
        self.fondo(ui, zona);
        let esquina = zona.right_bottom() - vec2(16.0, 12.0);
        texto(&pintor, esquina, Align2::RIGHT_BOTTOM, 15.0, VERSION);
        if self.ranuras.is_some() || self.eligiendo.is_some() || self.hangar.is_some() {
            return None;
        }
        let abajo = zona.center_bottom();
        if self.mundo.hay_que_eliminar() {
            let sitio = abajo - vec2(0.0, 188.0);
            let serie = &self.series.lista()[self.serie].nombre;
            let linea = format!("{}  ·  {}", recortado(t(serie), 24), t(self.objetivo()));
            texto(&pintor, sitio, Align2::CENTER_CENTER, 18.0, &linea);
        }
        if let Some(aviso) = self.aviso {
            let (sitio, letra) = (abajo - vec2(0.0, 222.0), FontId::proportional(18.0));
            let amarillo = Color32::from_rgb(0xFD, 0xD8, 0x35);
            pintor.text(sitio, Align2::CENTER_CENTER, t(aviso), letra, amarillo);
        }
        let ayuda = abajo - vec2(0.0, 104.0);
        texto(&pintor, ayuda, Align2::CENTER_TOP, 16.0, self.ayuda());
        self.botones(ui, zona, &PORTADA, true)
    }

    /// Una fila de botones. Devuelve lo que se elige, si se pulsa alguno.
    fn botones(&self, ui: &egui::Ui, zona: Rect, fila: &Fila, activos: bool) -> Option<Opcion> {
        let (pintor, verde) = (ui.painter(), opaco(self.config.color_menus));
        let mut elegida = None;
        for (i, (nombre, opcion)) in fila.botones.iter().enumerate() {
            let sitio = fila.sitio(zona, i);
            let sentido = if activos {
                Sense::click()
            } else {
                Sense::hover()
            };
            let boton = ui.interact(sitio, ui.scope_id().with(nombre), sentido);
            boton.widget_info(|| WidgetInfo::labeled(Role::Button, activos, t(nombre)));
            // Con el ratón encima se enciende.
            let encima = activos && (boton.hovered() || boton.has_focus());
            let (fondo, letras) = if encima {
                (verde, Color32::BLACK)
            } else {
                (Color32::from_black_alpha(200), Color32::WHITE)
            };
            placa(pintor, sitio, fondo, Stroke::new(2.0, verde));
            rotulo(pintor, sitio, t(nombre), letras, 22.0);
            if boton.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                elegida = Some(*opcion);
            }
        }
        elegida
    }

    /// Las diez partidas guardadas, para cargar una o para guardar en ella.
    fn pantalla_ranuras(&mut self, ui: &egui::Ui, zona: Rect) {
        let Some(ranuras) = self.ranuras.clone() else {
            return;
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(190));
        let titulo = if ranuras.guardar {
            t("partidas.guardar-partida")
        } else {
            t("partidas.cargar-partida")
        };
        let centro = zona.center();
        let sitio = centro - vec2(0.0, 240.0);
        titulo_en(pintor, sitio, 38.0, titulo);
        let sitio = centro - vec2(0.0, 196.0);
        let mensaje = if ranuras.mensaje.is_empty() {
            t("partidas.de-cada-partida-se-guarda")
        } else {
            &ranuras.mensaje
        };
        texto(pintor, sitio, Align2::CENTER_CENTER, 17.0, mensaje);
        let (mut pulsada, series) = (None, self.series.lista());
        for i in 0..=HUECOS {
            let volver = i == HUECOS;
            let (lineas, lleno, vale) = match self.partidas.huecos().get(i) {
                None => ([t("portada.volver").into(), String::new()], true, true),
                Some(Hueco::Vacio) => (
                    [t("partidas.vacia").into(), String::new()],
                    false,
                    ranuras.guardar,
                ),
                Some(Hueco::Ilegible(_)) => {
                    let lineas = [
                        t("partidas.no-se-puede-leer").into(),
                        partidas::FICHERO.into(),
                    ];
                    (lineas, false, ranuras.guardar)
                }
                Some(Hueco::Lleno(p)) => {
                    let vale = ranuras.guardar || p.donde(series, self.serie).is_some();
                    (p.resumen(series, self.serie), true, vale)
                }
            };
            let lineas = if ranuras.pisar == Some(i) {
                [
                    "partidas.guardar-encima",
                    "partidas.pulsa-otra-vez-para-confirmarlo",
                ]
                .map(|l| t(l).to_owned())
            } else {
                lineas
            };
            let numero = (!volver).then_some(i + 1);
            if self.casilla(ui, hueco_partida(zona, i), numero, &lineas, lleno, vale) {
                pulsada = Some(i);
            }
        }
        match pulsada {
            None => return,
            Some(HUECOS) => self.ranuras = None,
            Some(i) => self.pulsar_ranura(ui.ctx(), i),
        }
        ui.ctx().request_repaint();
    }

    /// Las series de niveles que hay, de diez en diez.
    fn pantalla_series(&mut self, ui: &egui::Ui, zona: Rect) {
        let Some(mut eligiendo) = self.eligiendo.clone() else {
            return;
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(190));
        let centro = zona.center();
        let sitio = centro - vec2(0.0, 240.0);
        titulo_en(pintor, sitio, 38.0, t("partidas.elige-los-niveles"));
        let mensaje = if eligiendo.mensaje.is_empty() {
            t("partidas.las-carpetas-de-levels")
        } else {
            &eligiendo.mensaje
        };
        let sitio = centro - vec2(0.0, 196.0);
        texto(pintor, sitio, Align2::CENTER_CENTER, 17.0, mensaje);
        let series = self.series.lista();
        let desde = eligiendo.pagina * HUECOS;
        let mut elegida = None;
        for (i, serie) in series.iter().enumerate().skip(desde).take(HUECOS) {
            let cuantos = match serie.mapas.len() {
                1 => t("partidas.1-nivel").to_owned(),
                n => con("partidas.niveles", &[&n]),
            };
            let actual = if i == self.serie {
                format!("  ·  {}", t("partidas.elegida"))
            } else {
                String::new()
            };
            let lineas = [recortado(t(&serie.nombre), 30), cuantos + &actual];
            if self.casilla(
                ui,
                hueco_partida(zona, i - desde),
                Some(i + 1),
                &lineas,
                true,
                true,
            ) {
                elegida = Some(i);
            }
        }
        let volver = hueco_partida(zona, HUECOS);
        let lineas = |nombre: &str| [nombre.to_owned(), String::new()];
        let sale = self.casilla(ui, volver, None, &lineas(t("portada.volver")), true, true);
        let mas = volver.translate(vec2(180.0, 0.0));
        let pasa = series.len() > HUECOS
            && self.casilla(ui, mas, None, &lineas(t("portada.mas")), true, true);
        if sale {
            self.eligiendo = None;
        } else if pasa {
            eligiendo.pagina = (eligiendo.pagina + 1) % series.len().div_ceil(HUECOS);
            self.eligiendo = Some(eligiendo);
        } else if let Some(i) = elegida {
            self.eligiendo = self.abrir_serie(i).err().map(|mensaje| Eligiendo {
                mensaje,
                ..eligiendo
            });
        } else {
            return;
        }
        ui.ctx().request_repaint();
    }

    /// Un recuadro que se puede pulsar, con su número y dos líneas, o con una en el centro.
    /// Devuelve si se ha pulsado.
    fn casilla(
        &self,
        ui: &egui::Ui,
        sitio: Rect,
        numero: Option<usize>,
        lineas: &[String; 2],
        lleno: bool,
        vale: bool,
    ) -> bool {
        let (pintor, verde) = (ui.painter(), opaco(self.config.color_menus));
        let sentido = if vale { Sense::click() } else { Sense::hover() };
        let id = ui.scope_id().with(("casilla", numero, sitio.min.x as i32));
        let boton = ui.interact(sitio, id, sentido);
        let nombre = match numero {
            Some(n) => format!("{n}: {}", lineas[0]),
            None => lineas[0].clone(),
        };
        boton.widget_info(|| WidgetInfo::labeled(Role::Button, vale, nombre.clone()));
        let encima = vale && (boton.hovered() || boton.has_focus());
        let (fondo, letras) = if encima {
            (verde, Color32::BLACK)
        } else if lleno && vale {
            (Color32::from_black_alpha(200), Color32::WHITE)
        } else {
            (Color32::from_black_alpha(200), Color32::from_gray(150))
        };
        let borde = if vale {
            Stroke::new(2.0, verde)
        } else {
            Stroke::new(1.0, Color32::from_gray(90))
        };
        placa(pintor, sitio, fondo, borde);
        let pon = |sitio, ancla, tamano: FontId, linea: &str| {
            pintor.text(sitio, ancla, linea, tamano, letras);
        };
        if let Some(n) = numero {
            let izquierda = sitio.left_center();
            let centro = izquierda + vec2(26.0, 0.0);
            pon(centro, Align2::CENTER_CENTER, titular(24.0), &n.to_string());
            let alto = if lineas[1].is_empty() { 0.0 } else { -11.0 };
            let arriba = izquierda + vec2(54.0, alto);
            pon(
                arriba,
                Align2::LEFT_CENTER,
                FontId::proportional(18.0),
                &lineas[0],
            );
            let abajo = izquierda + vec2(54.0, 13.0);
            pon(
                abajo,
                Align2::LEFT_CENTER,
                FontId::proportional(13.0),
                &lineas[1],
            );
        } else {
            rotulo(pintor, sitio, &lineas[0], letras, 22.0);
        }
        boton.on_hover_cursor(CursorIcon::PointingHand).clicked()
    }

    /// Lo que se ve encima de la escena: el fogonazo, las franjas y qué ha pasado.
    fn cine(&self, ui: &egui::Ui, zona: Rect) {
        let Some((viaje, _)) = &self.viaje else {
            return;
        };
        let pintor = ui.painter();
        velo(pintor, zona, LUZ, viaje.fogonazo());
        velo(pintor, zona, Color32::BLACK, viaje.fundido());
        let alto = zona.height() * 0.09 * (viaje.hace / 0.6).min(1.0);
        for y in [zona.top(), zona.bottom() - alto] {
            let franja = Rect::from_min_size(egui::pos2(zona.left(), y), vec2(zona.width(), alto));
            pintor.rect_filled(franja, 0.0, Color32::BLACK);
        }
        if !self.jugando {
            return;
        }
        let abajo = |y: f32| zona.center_bottom() - vec2(0.0, zona.height() * 0.09 + y);
        if viaje.de_camino() {
            // Arriba: abajo está la nave.
            let siguiente = self.niveles[self.nivel + 1].0.capital.nombre();
            let siguiente = t(siguiente);
            let linea = con(
                "juego.siguiente-objetivo-nivel",
                &[&siguiente, &(self.nivel + 2)],
            );
            let sitio = zona.center_top() + vec2(0.0, zona.height() * 0.09 + 44.0);
            titulo_en(pintor, sitio, 30.0, &linea);
        } else if (0.6..REVIENTA).contains(&viaje.hace) {
            let linea = if self.niveles.len() > 1 {
                con("juego.nivel-superado", &[&(self.nivel + 1)])
            } else {
                t("juego.objetivo-destruido").to_owned()
            };
            titulo_en(pintor, abajo(44.0), 34.0, &linea);
        }
        let sitio = zona.right_bottom() - vec2(16.0, zona.height() * 0.045);
        texto(
            pintor,
            sitio,
            Align2::RIGHT_CENTER,
            14.0,
            t("juego.pulsa-para-saltarla"),
        );
    }

    /// La cuenta atrás para el nivel siguiente. Mientras, se puede seguir rodando.
    fn anuncio(&self, ui: &egui::Ui, zona: Rect, falta: f32) {
        let (pintor, centro) = (ui.painter(), zona.center());
        let franja = Rect::from_center_size(centro - vec2(0.0, 130.0), vec2(zona.width(), 210.0));
        pintor.rect_filled(franja, 0.0, Color32::from_black_alpha(150));
        let segundos = falta.ceil().max(1.0);
        let siguiente = con("juego.el-nivel-empieza", &[&(self.nivel + 2)]);
        let en = |alto| centro - vec2(0.0, alto);
        let completo = con("juego.nivel-superado", &[&(self.nivel + 1)]);
        titulo_en(pintor, en(200.0), 40.0, &completo);
        texto(pintor, en(150.0), Align2::CENTER_CENTER, 20.0, &siguiente);
        titulo_en(pintor, en(85.0), 72.0, &format!("{segundos}"));
    }

    /// La pausa y los finales. Devuelve lo que se elige.
    fn cartel(&self, ui: &egui::Ui, zona: Rect) -> Option<Opcion> {
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(130));
        let fin = self.fin();
        let (titulo, fila) = match fin {
            Some(Final::Victoria) => (t("portada.victoria"), FINAL),
            Some(Final::Derrota) => (t("portada.fin-de-la-partida"), DERROTA),
            None => (t("portada.pausa"), PAUSA),
        };
        let centro = zona.center();
        if self.mundo.hay_que_eliminar() {
            let linea = match fin {
                Some(Final::Victoria) if self.niveles.len() > 1 => {
                    con("portada.has-superado-los-niveles", &[&self.niveles.len()])
                }
                Some(Final::Victoria) if self.mundo.hay_objetivos() => {
                    t("portada.has-destruido-la-nave-capital").into()
                }
                Some(Final::Victoria) => t("portada.has-destruido-a-todos").into(),
                Some(Final::Derrota) if self.mundo.hay_objetivos() => {
                    let [puntos, luces] = [Meta::Punto, Meta::Luz].map(|c| self.mundo.quedan(c)[0]);
                    con(
                        "portada.puntos-estrategicos-que-quedaban",
                        &[&puntos, &luces],
                    )
                }
                Some(Final::Derrota) => con(
                    "portada.enemigos-que-quedaban",
                    &[&self.mundo.enemigos_en_pie()],
                ),
                None => t(self.objetivo()).to_owned(),
            };
            let sitio = centro - vec2(0.0, 20.0);
            texto(pintor, sitio, Align2::CENTER_CENTER, 18.0, &linea);
        }
        titulo_en(pintor, centro - vec2(0.0, 120.0), 44.0, titulo);
        texto(
            pintor,
            centro + vec2(0.0, 110.0),
            Align2::CENTER_TOP,
            17.0,
            self.ayuda(),
        );
        let activos = fin.is_none() || self.parado > SIN_QUERER;
        if !activos {
            ui.ctx().request_repaint();
        }
        self.botones(ui, zona, &fila, activos)
    }
}

/// Unos botones, uno al lado del otro.
struct Fila {
    botones: &'static [(&'static str, Opcion)],
    /// Lo que su centro está por encima del borde de abajo, o del centro de la ventana.
    desde_abajo: Option<f32>,
}

const PORTADA: Fila = Fila {
    botones: &[
        ("portada.empezar", Opcion::Seguir),
        ("portada.niveles", Opcion::Series),
        ("portada.cargar", Opcion::Cargar),
        ("portada.ajustes", Opcion::Configurar),
        ("portada.salir", Opcion::Cerrar),
    ],
    desde_abajo: Some(144.0),
};
const PAUSA: Fila = Fila {
    botones: &[
        ("portada.seguir", Opcion::Seguir),
        ("portada.repetir", Opcion::Otra),
        ("portada.guardar", Opcion::Guardar),
        ("portada.cargar", Opcion::Cargar),
        ("portada.menu", Opcion::Portada),
        ("portada.salir", Opcion::Cerrar),
    ],
    desde_abajo: None,
};
const FINAL: Fila = Fila {
    botones: &[
        ("portada.otra-vez", Opcion::Otra),
        ("portada.cargar", Opcion::Cargar),
        ("portada.menu", Opcion::Portada),
        ("portada.salir", Opcion::Cerrar),
    ],
    desde_abajo: None,
};
const DERROTA: Fila = Fila {
    botones: &[
        ("portada.otra-vez", Opcion::Otra),
        ("portada.guardar", Opcion::Guardar),
        ("portada.cargar", Opcion::Cargar),
        ("portada.menu", Opcion::Portada),
        ("portada.salir", Opcion::Cerrar),
    ],
    desde_abajo: None,
};

impl Fila {
    fn sitio(&self, zona: Rect, i: usize) -> Rect {
        let centro = match self.desde_abajo {
            Some(alto) => zona.center_bottom() - vec2(0.0, alto),
            None => zona.center() - vec2(0.0, 60.0),
        };
        let lado = i as f32 - (self.botones.len() - 1) as f32 / 2.0;
        // Si son muchos, más juntos: caben en la ventana más pequeña.
        let (entre, ancho) = match self.botones.len() {
            0..=3 => (180.0, 150.0),
            4..=5 => (154.0, 140.0),
            _ => (130.0, 120.0),
        };
        Rect::from_center_size(centro + vec2(lado * entre, 0.0), vec2(ancho, 42.0))
    }
}

/// Una de las partidas guardadas: dos columnas de cinco. Después de la última va el de volver.
fn hueco_partida(zona: Rect, i: usize) -> Rect {
    let centro = zona.center();
    if i == HUECOS {
        return Rect::from_center_size(centro + vec2(0.0, 235.0), vec2(150.0, 42.0));
    }
    let (columna, fila) = ((i / 5) as f32 - 0.5, (i % 5) as f32 - 2.0);
    let sitio = centro + vec2(columna * 392.0, fila * 70.0 + 10.0);
    Rect::from_center_size(sitio, vec2(370.0, 60.0))
}

/// Lo alta que es la barra del turbo, en partes de un semicírculo.
const FRANJA: f32 = 0.2;

/// La barra del turbo, con su nombre: blanco sobre lo que queda, y del color de la barra sobre lo gastado.
fn barra_del_turbo(pintor: &egui::Painter, sitio: Rect, parte: f32, color: Color32) {
    pintor.rect_filled(sitio, 0.0, Color32::from_rgb(8, 12, 10));
    let (lleno, vacio) = sitio.split_left_right_at_fraction(parte);
    pintor.rect_filled(lleno, 0.0, color);
    // Más claro que la barra: sobre negro se lee mejor.
    let [r, g, b, _] = color.to_array().map(f32::from);
    let aclara = 226.0 / r.max(g).max(b).max(1.0);
    let claro = |c: f32| (c * aclara).min(255.0) as u8;
    let claro = Color32::from_rgb(claro(r), claro(g), claro(b));
    let letra = titular(0.86 * sitio.height());
    for (trozo, tinta) in [(lleno, Color32::WHITE), (vacio, claro)] {
        let pintor = pintor.with_clip_rect(trozo.intersect(pintor.clip_rect()));
        pintor.text(
            sitio.center(),
            Align2::CENTER_CENTER,
            t("juego.turbo"),
            letra.clone(),
            tinta,
        );
    }
}

/// La luz de una nave que revienta.
const LUZ: Color32 = Color32::from_rgb(255, 246, 226);

/// Un color que tapa la imagen, de 0 a 1.
fn velo(pintor: &egui::Painter, zona: Rect, color: Color32, fuerza: f32) {
    if fuerza > 0.0 {
        pintor.rect_filled(zona, 0.0, color.gamma_multiply(fuerza.min(1.0)));
    }
}

/// Un trozo de anillo en un cuarto de círculo, de la horizontal a la vertical, con lo llena que está la barra.
fn arco(
    centro: egui::Pos2,
    radios: [f32; 2],
    [lado, abajo]: [f32; 2],
    parte: f32,
    color: Color32,
) -> egui::Shape {
    // Los grados que cubre, sin llegar a las líneas que separan los cuartos.
    const TRAMO: [f32; 2] = [2.5, 88.5];
    const TROZOS: u32 = 40;
    let mut malla = egui::Mesh::default();
    if parte <= 0.0 {
        return malla.into();
    }
    for i in 0..=TROZOS {
        let grados = TRAMO[0] + (TRAMO[1] - TRAMO[0]) * parte.min(1.0) * i as f32 / TROZOS as f32;
        let (s, c) = grados.to_radians().sin_cos();
        for radio in radios {
            malla.colored_vertex(centro + vec2(c * lado, s * abajo) * radio, color);
        }
        if i < TROZOS {
            let k = 2 * i;
            malla.add_triangle(k, k + 1, k + 2);
            malla.add_triangle(k + 1, k + 2, k + 3);
        }
    }
    malla.into()
}

/// Mientras quede algo no dice 0, y solo dice 100 si está entero.
fn porcentaje(parte: f32) -> u32 {
    match parte {
        p if p <= 0.0 => 0,
        p if p >= 1.0 => 100,
        p => (p * 100.0).round().clamp(1.0, 99.0) as u32,
    }
}

/// El hueco de un arma, abajo. Con los de las auxiliares, quedan centrados entre los dos círculos.
fn hueco_arma(zona: Rect, i: usize, config: &Config) -> Rect {
    let auxiliares = config.auxiliares().iter().flatten().count();
    let cuantas = config.ficha().llevadas().len() + auxiliares;
    let separadas = if auxiliares > 0 { SEPARADAS } else { 0.0 };
    let x = (i as f32 - (cuantas - 1) as f32 / 2.0) * 76.0 - separadas / 2.0;
    Rect::from_center_size(zona.center_bottom() + vec2(x, -36.0), vec2(70.0, 46.0))
}

/// La tecla que pasa a la siguiente, en la esquina del hueco de la que se lleva.
fn letra_del_hueco(pintor: &egui::Painter, sitio: Rect, tecla: &str) {
    let letra = FontId::proportional(14.0);
    let esquina = sitio.left_top() + vec2(7.0, 4.0);
    pintor.text(esquina, Align2::LEFT_TOP, tecla, letra, Color32::WHITE);
}

/// Lo que se apartan los huecos de las auxiliares de los demás.
const SEPARADAS: f32 = 12.0;

/// Lo llena que está la barra de un arma, al pie de su hueco.
fn barra_del_hueco(pintor: &egui::Painter, sitio: Rect, parte: f32, color: Color32) {
    let barra = Rect::from_min_max(
        sitio.left_bottom() + vec2(7.0, -11.0),
        sitio.right_bottom() - vec2(7.0, 6.0),
    );
    pintor.rect_filled(barra, 1.0, Color32::from_gray(70));
    let llena = vec2(barra.width() * parte, barra.height());
    pintor.rect_filled(Rect::from_min_size(barra.min, llena), 1.0, color);
}

/// Los de las auxiliares, algo separados de los demás: se eligen aparte.
fn hueco_auxiliar(zona: Rect, config: &Config, i: usize) -> Rect {
    hueco_arma(zona, config.ficha().llevadas().len() + i, config).translate(vec2(SEPARADAS, 0.0))
}

/// Un ratón con el botón derecho encendido.
pub fn icono_raton(pintor: &egui::Painter, centro: egui::Pos2, color: Color32) {
    let raton = Rect::from_center_size(centro, vec2(12.0, 17.0));
    let boton = Rect::from_min_max(raton.center_top(), raton.right_center());
    let borde = Stroke::new(1.0, Color32::from_gray(200));
    pintor.rect_filled(boton, 3.0, color);
    pintor.rect_stroke(raton, 5.0, borde, egui::StrokeKind::Inside);
}

/// El icono de un arma auxiliar, tantas veces mayor.
pub fn icono_auxiliar(
    pintor: &egui::Painter,
    centro: egui::Pos2,
    cual: Auxiliar,
    color: Color32,
    veces: f32,
) {
    match cual {
        // Un escudo partido: la mitad, hueca, y la otra, separada y con una mella.
        Auxiliar::Rompescudos => {
            let en = |(x, y): (f32, f32)| centro + vec2(x, y) * veces;
            let hueca = [
                (-1.0, -12.0),
                (-11.0, -8.0),
                (-11.0, 0.0),
                (-8.5, 7.0),
                (-1.0, 12.5),
            ];
            let hueca = hueca.map(en).to_vec();
            pintor.add(egui::Shape::line(hueca, Stroke::new(2.4 * veces, color)));
            // En trozos convexos, para que se rellene bien.
            for trozo in [
                [(4.0, -12.0), (13.0, -8.0), (13.0, -1.0), (6.0, -4.0)],
                [(6.0, -4.0), (13.0, -1.0), (12.0, 3.0), (1.0, 1.0)],
                [(1.0, 1.0), (12.0, 3.0), (10.0, 8.0), (6.0, 5.0)],
                [(6.0, 5.0), (10.0, 8.0), (4.0, 12.5), (4.0, 12.0)],
            ] {
                let trozo = trozo.map(en).to_vec();
                pintor.add(egui::Shape::convex_polygon(trozo, color, Stroke::NONE));
            }
        }
        // Un rayo que se quiebra, como los que rodean al que va más despacio.
        Auxiliar::Ralentizador => {
            let puntos = [(4.0, -11.0), (-6.0, 1.5), (5.0, -1.5), (-4.0, 11.0)];
            let puntos = puntos.map(|(x, y)| centro + vec2(x, y) * veces).to_vec();
            pintor.add(egui::Shape::line(puntos, Stroke::new(3.0 * veces, color)));
        }
    }
}

/// Unas esquinas pequeñas, para apuntar con las auxiliares cuando se llevan las bombas.
fn mira_auxiliar(pintor: &egui::Painter, mira: egui::Pos2, color: Color32) {
    for (borde, color) in [(2.0, Color32::from_black_alpha(140)), (0.0, color)] {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let puntos = [(9.0, 4.0), (9.0, 9.0), (4.0, 9.0)];
            let puntos = puntos.map(|(a, b)| mira + vec2(a * x, b * y)).to_vec();
            pintor.add(egui::Shape::line(puntos, Stroke::new(2.0 + borde, color)));
        }
        pintor.circle_filled(mira, 1.5 + borde / 2.0, color);
    }
}

/// El punto de mira de cada arma, con un borde oscuro para que se vea también sobre el suelo claro.
/// Todos son un anillo con marcas hacia el centro, y cada uno tiene un detalle de su arma.
fn reticula(pintor: &egui::Painter, mira: egui::Pos2, arma: Arma, color: Color32) {
    const CRUZ: [f32; 4] = [0.0, 90.0, 180.0, 270.0];
    const TRES: [f32; 3] = [90.0, 210.0, 330.0];
    let sombra = Color32::from_black_alpha(140);
    for (borde, color) in [(2.0, sombra), (0.0, color)] {
        let anillo = |radio: f32, grosor: f32| {
            pintor.circle_stroke(mira, radio, Stroke::new(grosor + borde, color));
        };
        // Una marca en cada ángulo, de una distancia del centro a otra. 90 es hacia arriba.
        let marcas = |angulos: &[f32], desde: f32, hasta: f32, grosor: f32| {
            for angulo in angulos {
                let (s, c) = angulo.to_radians().sin_cos();
                let puntos = [desde, hasta].map(|d| mira + vec2(c, -s) * d);
                pintor.line_segment(puntos, Stroke::new(grosor + borde, color));
            }
        };
        // El borde también se ve en las puntas de las marcas.
        let punta = borde / 2.0;
        match arma {
            Arma::Normal => {
                anillo(11.0, 2.0);
                marcas(&CRUZ, 7.0, 17.0, 2.0);
            }
            // Las marcas acaban en puntos, como una ráfaga.
            Arma::Rapida => {
                anillo(11.0, 2.0);
                for (desde, hasta) in [(7.0, 15.0), (17.5, 20.0), (22.5, 25.0)] {
                    marcas(&CRUZ, desde - punta, hasta + punta, 2.0);
                }
            }
            // Un proyectil en cada punta del triángulo, como salen.
            Arma::Tridente => {
                anillo(13.0, 2.0);
                marcas(&TRES, 9.0 - punta, 19.0 + punta, 2.0);
                for angulo in TRES {
                    let (s, c) = angulo.to_radians().sin_cos();
                    pintor.circle_filled(mira + vec2(c, -s) * 6.0, 2.2 + punta, color);
                }
            }
            // La boca de un cañón.
            Arma::Canon => {
                anillo(15.0, 4.0);
                anillo(8.0, 1.5);
                marcas(&CRUZ, 12.0 - punta, 23.0 + punta, 3.5);
            }
            // Tienen su visor, donde van a caer.
            Arma::Bombas => {}
        }
    }
    let centro = match arma {
        Arma::Normal | Arma::Rapida => 1.8,
        Arma::Tridente => 1.2,
        Arma::Canon => 2.4,
        Arma::Bombas => return,
    };
    pintor.circle_filled(mira, centro, color);
}

/// El visor de las bombas, en el sitio del suelo en el que van a caer: un anillo con su cruz, un rombo en
/// el centro y una escala hacia arriba, como los de los bombarderos.
fn visor(pintor: &egui::Painter, sitio: egui::Pos2, color: Color32) {
    const RADIO: f32 = 38.0;
    const ROMBO: f32 = 6.0;
    for (borde, color) in [(2.0, Color32::from_black_alpha(140)), (0.0, color)] {
        let linea = |a: [f32; 2], b: [f32; 2]| {
            let puntos = [a, b].map(|p| sitio + egui::Vec2::from(p));
            pintor.line_segment(puntos, Stroke::new(2.0 + borde, color));
        };
        // El borde también se ve en las puntas.
        let punta = borde / 2.0;
        pintor.circle_stroke(sitio, RADIO, Stroke::new(2.0 + borde, color));
        let (desde, hasta) = (12.0 - punta, 48.0 + punta);
        linea([-hasta, 0.0], [-desde, 0.0]);
        linea([desde, 0.0], [hasta, 0.0]);
        linea([0.0, desde], [0.0, hasta]);
        linea([0.0, -desde], [0.0, -106.0 - punta]);
        for i in 1..=5 {
            let (y, medio) = (-12.0 - 19.0 * i as f32, [7.0, 12.0][i % 2]);
            linea([-medio - punta, y], [medio + punta, y]);
        }
        let puntas = [[0.0, -ROMBO], [ROMBO, 0.0], [0.0, ROMBO], [-ROMBO, 0.0]];
        for i in 0..4 {
            linea(puntas[i], puntas[(i + 1) % 4]);
        }
    }
}

/// El icono de un arma o de la salud, de unos 34 puntos de ancho.
pub fn icono(pintor: &egui::Painter, centro: egui::Pos2, premio: Premio, color: Color32) {
    icono_de(pintor, centro, premio, color, 1.0);
}

/// El mismo, tantas veces mayor.
pub fn icono_de(
    pintor: &egui::Painter,
    centro: egui::Pos2,
    premio: Premio,
    color: Color32,
    veces: f32,
) {
    let linea = |a: (f32, f32), b: (f32, f32), grosor: f32| {
        let puntos = [a, b].map(|(x, y)| centro + vec2(x, y) * veces);
        pintor.line_segment(puntos, Stroke::new(grosor * veces, color));
    };
    let bola = |x: f32, y: f32, radio: f32| {
        pintor.circle_filled(centro + vec2(x, y) * veces, radio * veces, color);
    };
    match premio {
        Premio::Salud => {
            linea((-10.0, 0.0), (10.0, 0.0), 7.0);
            linea((0.0, -10.0), (0.0, 10.0), 7.0);
        }
        // Una bala con su estela.
        Premio::Arma(Arma::Normal) => {
            linea((-13.0, 0.0), (6.0, 0.0), 3.0);
            bola(8.0, 0.0, 5.5);
        }
        // Una ráfaga.
        Premio::Arma(Arma::Rapida) => {
            for (x, y) in [(-4.0, -7.0), (4.0, 0.0), (-4.0, 7.0)] {
                linea((x - 11.0, y), (x - 6.0, y), 2.0);
                linea((x - 3.0, y), (x + 6.0, y), 3.0);
                bola(x + 8.0, y, 2.8);
            }
        }
        // Tres proyectiles en triángulo.
        Premio::Arma(Arma::Tridente) => {
            for (x, y) in [(0.0, -8.0), (-9.5, 7.5), (9.5, 7.5)] {
                bola(x, y, 4.6);
            }
            linea((0.0, -8.0), (-9.5, 7.5), 1.5);
            linea((-9.5, 7.5), (9.5, 7.5), 1.5);
            linea((9.5, 7.5), (0.0, -8.0), 1.5);
        }
        // Una bala enorme con su onda.
        Premio::Arma(Arma::Canon) => {
            bola(-1.0, 0.0, 9.0);
            let onda = centro - vec2(veces, 0.0);
            pintor.circle_stroke(onda, 13.0 * veces, Stroke::new(2.0 * veces, color));
        }
        // Una bomba que cae, con las aletas arriba.
        Premio::Arma(Arma::Bombas) => {
            let (cuerpo, radios) = (centro + vec2(0.0, 3.0) * veces, vec2(6.0, 9.5) * veces);
            pintor.add(egui::epaint::EllipseShape::filled(cuerpo, radios, color));
            linea((0.0, -4.0), (0.0, -12.0), 3.0);
            linea((-6.5, -13.0), (0.0, -7.0), 2.5);
            linea((6.5, -13.0), (0.0, -7.0), 2.5);
            linea((-6.5, -13.0), (6.5, -13.0), 2.0);
        }
    }
}

pub fn opaco(color: u32) -> Color32 {
    let [_, r, g, b] = color.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Dónde sale en el radar algo que está en un sitio, de -1 a 1 y con el frente hacia arriba, y
/// si está a su alcance. Lo que no, queda en el borde.
fn en_radar(yo: [f32; 2], frente: f32, alcance: f32, sitio: [f32; 2]) -> (egui::Vec2, bool) {
    let (dx, dz) = (sitio[0] - yo[0], sitio[1] - yo[1]);
    let [fx, fz] = mundo::hacia(frente);
    // La derecha del frente (fx, fz) es (-fz, fx).
    let v = vec2(fx * dz - fz * dx, -(dx * fx + dz * fz)) / alcance;
    let largo = v.length();
    (v / largo.max(1.0), largo <= 1.0)
}

/// Una barra de escudo y otra de vida, si queda algo de ellas: lo que suben, la parte llena y el color.
fn dos_barras(
    pintor: &egui::Painter,
    sitio: egui::Pos2,
    ancho: f32,
    barras: [(f32, f32, Color32); 2],
) {
    for (sube, parte, color) in barras.into_iter().filter(|b| b.1 > 0.0) {
        let barra = Rect::from_center_size(sitio + vec2(0.0, sube), vec2(ancho, 5.0));
        pintor.rect_filled(barra.expand(1.5), 1.0, Color32::from_black_alpha(200));
        let llena = Rect::from_min_size(barra.min, vec2(ancho * parte, 5.0));
        pintor.rect_filled(llena, 1.0, color);
    }
}

/// Una punta hacia arriba o hacia abajo junto a algo que está a otra altura.
fn altura(pintor: &egui::Painter, sitio: egui::Pos2, sube: f32, color: Color32) {
    if sube.abs() < OTRA_ALTURA {
        return;
    }
    let s = -sube.signum();
    let puntas = [(0.0, 4.5), (4.0, -3.0), (-4.0, -3.0)];
    pintor.add(egui::Shape::convex_polygon(
        puntas.map(|(x, y)| sitio + vec2(x, y * s)).to_vec(),
        color,
        Stroke::new(1.0, Color32::BLACK),
    ));
}

/// Texto blanco con sombra. Las líneas se alinean como el conjunto.
fn texto(pintor: &egui::Painter, sitio: egui::Pos2, ancla: Align2, tamano: f32, texto: &str) {
    for (i, linea) in texto.lines().enumerate() {
        let sitio = sitio + vec2(0.0, i as f32 * tamano * 1.6);
        con_sombra(pintor, sitio, ancla, FontId::proportional(tamano), linea);
    }
}

/// El título de una pantalla, centrado y con la letra del logo.
fn titulo_en(pintor: &egui::Painter, sitio: egui::Pos2, tamano: f32, titulo: &str) {
    con_sombra(
        pintor,
        sitio,
        Align2::CENTER_CENTER,
        titular(tamano),
        titulo,
    );
}

fn con_sombra(
    pintor: &egui::Painter,
    sitio: egui::Pos2,
    ancla: Align2,
    letra: FontId,
    linea: &str,
) {
    let sombra = sitio + vec2(1.5, 1.5);
    pintor.text(sombra, ancla, linea, letra.clone(), Color32::BLACK);
    pintor.text(sitio, ancla, linea, letra, Color32::WHITE);
}

/// La letra del logo.
pub fn titular(tamano: f32) -> FontId {
    FontId::new(tamano, FontFamily::Name("titulos".into()))
}

/// Añade la letra del logo a las que trae egui. Hay que hacerlo antes del primer fotograma.
fn poner_letras(ctx: &egui::Context) {
    let mut letras = FontDefinitions::default();
    let nuestra = FontData::from_static(LETRA);
    letras.font_data.insert("logo".into(), nuestra.into());
    // Lo que no tenga, con la de siempre.
    let mut familia = vec!["logo".to_owned()];
    familia.extend(letras.families[&FontFamily::Proportional].iter().cloned());
    (letras.families).insert(FontFamily::Name("titulos".into()), familia);
    ctx.set_fonts(letras);
}

/// El fondo de un botón: inclinado como la letra, y con una esquina cortada.
pub fn placa(pintor: &egui::Painter, sitio: Rect, fondo: Color32, borde: Stroke) {
    let sale = sitio.height() * INCLINA / 2.0;
    let puntos = vec![
        sitio.left_top() + vec2(sale, 0.0),
        sitio.right_top() + vec2(sale, 0.0),
        sitio.right_bottom() + vec2(ESQUINA * INCLINA - sale, -ESQUINA),
        sitio.right_bottom() - vec2(ESQUINA + sale, 0.0),
        sitio.left_bottom() - vec2(sale, 0.0),
    ];
    pintor.add(egui::Shape::convex_polygon(puntos, fondo, borde));
}

/// Lo que pone en un botón: con letra de ese tamaño, o más pequeña si no cabe.
pub fn rotulo(pintor: &egui::Painter, sitio: Rect, nombre: &str, color: Color32, mayor: f32) {
    let largo = |tamano| {
        let linea = pintor.layout_no_wrap(nombre.to_owned(), titular(tamano), color);
        linea.size().x
    };
    let tamano = mayor * ((sitio.width() - 18.0) / largo(mayor)).min(1.0);
    let centro = sitio.center();
    pintor.text(
        centro,
        Align2::CENTER_CENTER,
        nombre,
        titular(tamano),
        color,
    );
}

impl eframe::App for Juego {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| self.mostrar(ui));
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, entrada: &mut egui::RawInput) {
        if let Some(guion) = &mut self.guion {
            guion(ctx, entrada);
        }
    }
}

pub fn abrir(
    niveles: Niveles,
    series: Series,
    partidas: Partidas,
    configurador: Configurador,
    aviso: Option<&'static str>,
    guion: Option<Guion>,
) -> Result<(), String> {
    let config = &niveles[0].0;
    let opciones = eframe::NativeOptions {
        // Las capturas de un guion son del tamaño que se les pide; jugando sale siempre maximizada.
        viewport: ViewportBuilder::default()
            .with_inner_size([config.ancho, config.alto])
            .with_maximized(guion.is_none())
            .with_fullscreen(config.pantalla_completa),
        depth_buffer: 24,
        multisampling: 4,
        ..Default::default()
    };
    let mut juego = Juego::new(niveles, series, guion, partidas, configurador);
    juego.aviso = aviso;
    eframe::run_native(
        NOMBRE,
        opciones,
        Box::new(move |cc| {
            let gl = cc.gl.as_ref().ok_or("no hay OpenGL")?;
            poner_letras(&cc.egui_ctx);
            juego.altavoz = Altavoz::new(juego.config.volumen / 100.0);
            juego.escena = Some(Escena::new(gl, &juego.niveles, juego.nivel)?);
            let logo = image::load_from_memory(LOGO)?.into_rgba8();
            let tamano = [logo.width() as usize, logo.height() as usize];
            let logo = egui::ColorImage::from_rgba_unmultiplied(tamano, &logo);
            juego.configurador.cargar_fotos(&cc.egui_ctx)?;
            juego.logo = Some((cc.egui_ctx).load_texture("logo", logo, Default::default()));
            Ok(Box::new(juego))
        }),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nave::Modelo;
    use crate::series::Retoques;
    use crate::series::tests::{inventadas, nivel as nivel_de};
    use crate::tablero::Tablero;
    use eframe::egui::{Modifiers, RawInput, pos2};

    /// Pasa unos fotogramas. Devuelve si en alguno se ha pedido cerrar la ventana.
    fn pasar(ctx: &egui::Context, juego: &mut Juego, veces: usize, events: Vec<Event>) -> bool {
        let mut events = Some(events);
        let mut cierra = false;
        poner_letras(ctx);
        for _ in 0..veces {
            let entrada = RawInput {
                screen_rect: Some(Rect::from_min_size(Default::default(), vec2(800.0, 600.0))),
                events: events.take().unwrap_or_default(),
                predicted_dt: 1.0 / 60.0,
                ..Default::default()
            };
            let mut salida = ctx.run_ui(entrada, |ui| juego.mostrar(ui));
            salida.textures_delta.clear();
            cierra |= (salida.viewport_output.values())
                .any(|v| v.commands.contains(&ViewportCommand::Close));
        }
        cierra
    }

    fn tecla(key: Key, pressed: bool) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn boton(pressed: bool) -> Event {
        boton_en(pos2(400.0, 300.0), pressed)
    }

    /// Pulsa el botón de una fila que está en ese puesto.
    fn pulsar(ctx: &egui::Context, juego: &mut Juego, fila: &Fila, cual: usize) -> bool {
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = fila.sitio(zona, cual).center();
        pasar(ctx, juego, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, true)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, false)])
    }

    /// START y, con la nave que sale elegida, TAKE OFF.
    fn despegar(ctx: &egui::Context, juego: &mut Juego) -> bool {
        pulsar(ctx, juego, &PORTADA, 0);
        assert!(juego.hangar.is_some() && !juego.jugando);
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = zona.center() + (vec2(1149.0, 675.0) - vec2(640.0, 360.0)) * 0.625;
        pasar(ctx, juego, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, true)]);
        pasar(ctx, juego, 1, vec![boton_en(pos, false)])
    }

    /// Pulsa una casilla de la pantalla de las partidas o de la de las series.
    fn ranura(ctx: &egui::Context, j: &mut Juego, i: usize) {
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = hueco_partida(zona, i).center();
        pasar(ctx, j, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, j, 1, vec![boton_en(pos, true)]);
        pasar(ctx, j, 1, vec![boton_en(pos, false)]);
    }

    fn boton_en(pos: egui::Pos2, pressed: bool) -> Event {
        let button = PointerButton::Primary;
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn sin_partidas() -> Partidas {
        Partidas::leer(partidas::tests::fichero_de_prueba())
    }

    fn sin_configurar() -> Configurador {
        Configurador::new("/no/existe".into(), String::new()).unwrap()
    }

    fn juego() -> Juego {
        let config = Config {
            ..Config::default().sin_escudos().sin_proteccion()
        }
        .sin_enemigos();
        let tablero = Tablero::new(&config, Some("")).unwrap();
        Juego::new(
            vec![(config, tablero)],
            inventadas(&[]),
            None,
            sin_partidas(),
            sin_configurar(),
        )
    }

    #[test]
    fn se_empieza_con_su_boton_que_no_dispara_y_el_siguiente_clic_si() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        pasar(&ctx, &mut j, 3, vec![tecla(Key::W, true)]);
        assert_eq!(j.mundo.cuerpo.sitio, j.mundo.tablero.inicio());
        // Un clic en otro sitio no hace nada, y EXIT cierra.
        assert!(!pasar(&ctx, &mut j, 2, vec![boton(true), boton(false)]));
        assert!(pulsar(&ctx, &mut j, &PORTADA, 4));
        assert!(!j.jugando && !j.empezada);
        assert!(!despegar(&ctx, &mut j));
        pasar(&ctx, &mut j, 5, vec![]);
        assert!(j.jugando && j.mundo.disparos.is_empty());
        // Un clic tan corto que cabe entero en un fotograma también cuenta.
        pasar(&ctx, &mut j, 1, vec![boton(true), boton(false)]);
        let canones = j.config.nave.canones().len();
        assert_eq!(j.mundo.disparos.len(), canones);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        assert!(!j.jugando);
    }

    #[test]
    fn apretado_dispara_hasta_soltar_o_quedarse_sin_energia() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        despegar(&ctx, &mut j);
        pasar(&ctx, &mut j, 5, vec![]);
        // Cuenta los disparos que salen en unos fotogramas: cada uno gasta una parte de la barra.
        let salen = |j: &mut Juego, veces: usize| {
            let mut cuantos = 0;
            for _ in 0..veces {
                let antes = j.mundo.brillo();
                pasar(&ctx, j, 1, vec![]);
                cuantos += (j.mundo.brillo() < antes - 0.1) as usize;
            }
            cuantos
        };
        // Al soltar, para: en medio segundo le da tiempo a dos.
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 30), 1);
        pasar(&ctx, &mut j, 1, vec![boton(false)]);
        assert_eq!(salen(&mut j, 180), 0);
        assert_eq!(j.mundo.brillo(), 1.0);
        // Sin soltar, los cinco de la barra y ninguno más, aunque se recargue entera.
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 300), 4);
        assert_eq!(j.mundo.brillo(), 1.0);
        // Al volver a apretar, sigue.
        pasar(&ctx, &mut j, 1, vec![boton(false)]);
        pasar(&ctx, &mut j, 1, vec![boton(true)]);
        assert_eq!(salen(&mut j, 90), 4);
    }

    #[test]
    fn la_rueda_abre_la_camara_y_se_mantiene_en_otra_partida() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        let rueda = |y| Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        };
        despegar(&ctx, &mut j);
        pasar(&ctx, &mut j, 1, vec![rueda(-1.0), rueda(-1.0)]);
        assert_eq!(j.camara.apertura_pedida(), 85.0);
        pasar(&ctx, &mut j, 5, vec![rueda(1.0)]);
        assert_eq!(j.camara.apertura_pedida(), 80.0);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && j.camara.apertura_pedida() == 80.0);
    }

    #[test]
    fn al_destruir_una_nave_revienta_y_se_pone_rumbo_a_la_siguiente() {
        let nivel = |lado: usize| {
            let mut config = Config {
                columnas: lado,
                filas: lado,
                ..Config::default().sin_escudos()
            }
            .sin_enemigos();
            config.clases[0].cuantos = 1;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        let ctx = egui::Context::default();
        let mut j = Juego::new(
            vec![nivel(11), nivel(13)],
            inventadas(&[]),
            None,
            sin_partidas(),
            sin_configurar(),
        );
        despegar(&ctx, &mut j);
        let suena = |j: &Juego, s| j.altavoz.historia.iter().filter(|h| **h == s).count();
        j.mundo.enemigos.clear();
        j.mundo.arsenal.elegir(Arma::Canon);
        j.mundo.arsenal.gastar();
        pasar(&ctx, &mut j, 2, vec![]);
        assert!(j.viaje.is_some() && j.cuenta.is_none() && j.fin().is_none());
        // La pausa la detiene.
        pasar(&ctx, &mut j, 60, vec![]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        let hace = |j: &Juego| j.viaje.as_ref().unwrap().0.hace;
        let antes = hace(&j);
        pasar(&ctx, &mut j, 60, vec![]);
        assert!(!j.jugando && hace(&j) == antes);
        pulsar(&ctx, &mut j, &PAUSA, 0);
        assert!(
            j.jugando && hace(&j) < antes + 0.3,
            "el clic de seguir no la salta"
        );
        // No se maneja la nave, ni se dispara.
        pasar(&ctx, &mut j, 60, vec![tecla(Key::W, true)]);
        assert!(j.mundo.disparos.is_empty() && suena(&j, Sonido::TiroNormal) == 0);
        pasar(&ctx, &mut j, 60 * 13, vec![tecla(Key::W, false)]);
        assert!(j.nivel == 1 && j.viaje.is_none() && j.jugando);
        // Con el arma que se llevaba, y su barra llena.
        assert_eq!(j.mundo.arsenal.actual, Arma::Canon);
        assert_eq!(j.mundo.arsenal.queda(Arma::Canon), 20.0);
        assert_eq!(
            [Sonido::Acelera, Sonido::EstallaNave].map(|s| suena(&j, s)),
            [1, 1]
        );
        // El turbo va mientras se aprieta la barra espaciadora.
        pasar(&ctx, &mut j, 60, vec![tecla(Key::Space, true)]);
        let queda = j.mundo.turbo.parte(&j.config);
        assert!((queda - 0.75).abs() < 0.02, "{queda}");
        pasar(&ctx, &mut j, 30, vec![tecla(Key::Space, false)]);
        assert!(j.mundo.turbo.parte(&j.config) > queda);
        // La última acaba en la victoria, y se puede saltar. Tenerla apretada desde antes no la salta.
        pasar(&ctx, &mut j, 5, vec![tecla(Key::Space, true)]);
        j.mundo.enemigos.clear();
        for _ in 0..60 {
            pasar(&ctx, &mut j, 1, vec![tecla(Key::Space, true)]);
        }
        assert!(j.viaje.is_some() && j.fin().is_none());
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Space, false)]);
        assert!(j.viaje.is_some() && j.fin().is_none());
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Space, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Space, false)]);
        assert!(!j.jugando && j.fin() == Some(Final::Victoria));
        assert_eq!(suena(&j, Sonido::Victoria), 1);
        pasar(&ctx, &mut j, 60, vec![]);
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(j.jugando && j.nivel == 0 && j.viaje.is_none());
        // Cada vez se ve una distinta, o siempre la que se diga.
        let otra = |j: &mut Juego| {
            j.empezar(0);
            j.mundo.enemigos.clear();
            pasar(&ctx, j, 2, vec![]);
            assert!(j.viaje.is_some());
            j.ultima_escena
        };
        for _ in 0..8 {
            let antes = j.ultima_escena;
            assert!(antes.is_some() && otra(&mut j) != antes);
        }
        for (config, _) in &mut j.niveles {
            config.escena_final = EscenaFinal::Una(viaje::Escena::Quilla);
        }
        for _ in 0..3 {
            assert_eq!(otra(&mut j), Some(viaje::Escena::Quilla));
        }
    }

    #[test]
    fn al_superar_un_nivel_cuenta_cinco_segundos_y_pasa_al_siguiente() {
        let nivel = |lado: usize| {
            let mut config = Config {
                columnas: lado,
                filas: lado,
                secuencia: false,
                ..Config::default().sin_escudos()
            }
            .sin_enemigos();
            config.clases[0].cuantos = lado - 10;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        let ctx = egui::Context::default();
        let mut j = Juego::new(
            vec![nivel(11), nivel(13), nivel(15)],
            inventadas(&[]),
            None,
            sin_partidas(),
            sin_configurar(),
        );
        despegar(&ctx, &mut j);
        for (i, lado) in [11, 13].into_iter().enumerate() {
            pasar(&ctx, &mut j, 60, vec![]);
            assert_eq!((j.nivel, j.mundo.tablero.columnas), (i, lado));
            assert_eq!((j.mundo.total_enemigos, j.cuenta), (lado - 10, None));
            j.mundo.vidas = 1;
            j.mundo.enemigos.clear();
            j.mundo.arsenal.elegir(Arma::Canon);
            pasar(&ctx, &mut j, 1, vec![]);
            assert_eq!((j.cuenta, j.fin()), (Some(CUENTA), None));
            assert!(j.altavoz.historia.contains(&Sonido::Superado));
            j.altavoz.historia.clear();
            // La pausa detiene la cuenta, y mientras cuenta se puede rodar.
            pasar(&ctx, &mut j, 120, vec![]);
            pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
            pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
            let falta = j.cuenta.unwrap();
            assert!((falta - 3.0).abs() < 0.1, "{falta}");
            pasar(&ctx, &mut j, 60, vec![]);
            assert_eq!(j.cuenta, Some(falta));
            pulsar(&ctx, &mut j, &PAUSA, 0);
            pasar(&ctx, &mut j, 165, vec![tecla(Key::W, true)]);
            assert!(j.nivel == i && j.mundo.cuerpo.sitio != j.mundo.tablero.inicio());
            pasar(&ctx, &mut j, 30, vec![tecla(Key::W, false)]);
            assert!(j.nivel == i + 1 && j.jugando && j.mundo.vidas == 3);
            // Ha sonado cada segundo: 4, 3, 2, 1 y la salida.
            let suena = |s| j.altavoz.historia.iter().filter(|h| **h == s).count();
            assert_eq!([suena(Sonido::Cuenta), suena(Sonido::Salida)], [4, 1]);
            // Las armas se conservan.
            assert_eq!(j.mundo.arsenal.actual, Arma::Canon);
        }
        // Al perder se repite el nivel; el último acaba la partida, y se vuelve al primero.
        j.empezar(1);
        j.mundo.enemigos.truncate(1);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert_eq!((j.nivel, j.mundo.enemigos.len()), (1, 3));
        j.empezar(2);
        j.mundo.enemigos.clear();
        pasar(&ctx, &mut j, 60, vec![tecla(Key::Escape, false)]);
        assert!(!j.jugando && j.fin() == Some(Final::Victoria));
        let suena = |s| j.altavoz.historia.iter().filter(|h| **h == s).count();
        assert_eq!([suena(Sonido::Victoria), suena(Sonido::Superado)], [1, 0]);
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(j.jugando && j.nivel == 0);
    }

    #[test]
    fn se_guarda_en_un_hueco_y_se_sigue_en_otra_partida() {
        let nivel = |mapa: &str| {
            let mut config = Config {
                mapa: mapa.into(),
                ..Config::default().sin_escudos()
            }
            .sin_enemigos();
            config.clases[0].cuantos = 1;
            let tablero = Tablero::new(&config, Some("")).unwrap();
            (config, tablero)
        };
        let niveles = || vec![nivel("a"), nivel("b"), nivel("c")];
        let fichero = partidas::tests::fichero_de_prueba();
        let nuevo = || {
            Juego::new(
                niveles(),
                inventadas(&[]),
                None,
                Partidas::leer(fichero.clone()),
                sin_configurar(),
            )
        };
        let lleno = |j: &Juego, i: usize| match &j.partidas.huecos()[i] {
            Hueco::Lleno(p) => p.donde(j.series.lista(), j.serie).map(|d| d.1),
            _ => None,
        };
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        despegar(&ctx, &mut j);
        // En la cuenta atrás se guarda el nivel siguiente.
        j.mundo.enemigos.clear();
        pasar(&ctx, &mut j, 5, vec![]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        pulsar(&ctx, &mut j, &PAUSA, 2);
        ranura(&ctx, &mut j, 9);
        assert!(
            !j.jugando && lleno(&j, 9) == Some(1),
            "{:?}",
            j.partidas.huecos()
        );
        // Uno lleno pide otra pulsación. Escape vuelve a la pausa.
        j.empezar(0);
        ranura(&ctx, &mut j, 9);
        assert_eq!(lleno(&j, 9), Some(1));
        ranura(&ctx, &mut j, 9);
        assert_eq!(lleno(&j, 9), Some(0));
        j.nivel = 1;
        ranura(&ctx, &mut j, 3);
        assert_eq!(lleno(&j, 3), Some(1));
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        assert!(j.ranuras.is_none() && !j.jugando);

        // Otro día, desde la portada. Los vacíos no hacen nada, y BACK vuelve.
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 0);
        assert!(!j.jugando && j.ranuras.is_some());
        ranura(&ctx, &mut j, HUECOS);
        assert!(!j.empezada && j.ranuras.is_none());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 3);
        assert!(j.jugando && j.ranuras.is_none() && j.nivel == 1);
        pasar(&ctx, &mut j, 3, vec![]);
        assert!(j.mundo.arsenal.queda(Arma::Canon) == 20.0 && j.mundo.disparos.is_empty());
        std::fs::remove_file(fichero).unwrap();
        // Todo cabe en una ventana pequeña.
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        for i in 0..=HUECOS {
            let hueco = hueco_partida(zona, i);
            assert!(zona.contains_rect(hueco));
            assert!((0..i).all(|k| !hueco.intersects(hueco_partida(zona, k))));
        }
        assert!([PORTADA, PAUSA, FINAL, DERROTA].iter().all(|fila| {
            (0..fila.botones.len()).all(|i| zona.contains_rect(fila.sitio(zona, i)))
        }));
    }

    #[test]
    fn se_elige_la_serie_en_la_portada_y_load_abre_la_de_la_partida() {
        let fichero = partidas::tests::fichero_de_prueba();
        let series = || {
            inventadas(&[
                ("Una", &["a", "b"]),
                ("Otra", &["c", "d"]),
                ("Mal", &["roto"]),
            ])
        };
        let nuevo = || {
            let niveles = ["a", "b"].map(|m| nivel_de(m).unwrap()).into();
            Juego::new(
                niveles,
                series(),
                None,
                Partidas::leer(fichero.clone()),
                sin_configurar(),
            )
        };
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        assert_eq!((j.serie, j.series.lista().len()), (0, 3));
        // Una con errores no se abre, y se dice. BACK vuelve.
        pulsar(&ctx, &mut j, &PORTADA, 1);
        ranura(&ctx, &mut j, 2);
        assert!(j.serie == 0 && !j.eligiendo.as_ref().unwrap().mensaje.is_empty());
        ranura(&ctx, &mut j, HUECOS);
        assert!(j.eligiendo.is_none() && !j.empezada);
        pulsar(&ctx, &mut j, &PORTADA, 1);
        ranura(&ctx, &mut j, 1);
        assert!(j.eligiendo.is_none() && !j.empezada && j.serie == 1);
        assert_eq!((j.config.mapa.as_str(), j.niveles.len()), ("c", 2));
        assert_eq!(j.partidas.ultima_serie(), Some("c,d"));
        // Se juega, se guarda en su segundo nivel y se vuelve a la portada.
        despegar(&ctx, &mut j);
        pasar(&ctx, &mut j, 5, vec![]);
        assert!(j.jugando);
        j.empezar(1);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        pulsar(&ctx, &mut j, &PAUSA, 2);
        ranura(&ctx, &mut j, 0);
        ranura(&ctx, &mut j, HUECOS);
        pulsar(&ctx, &mut j, &PAUSA, 4);
        assert!(!j.empezada && !j.jugando && (j.serie, j.nivel) == (1, 0));

        // Al abrir el juego está la primera; LOAD pasa a la otra.
        let (ctx, mut j) = (egui::Context::default(), nuevo());
        pulsar(&ctx, &mut j, &PORTADA, 2);
        ranura(&ctx, &mut j, 0);
        std::fs::remove_file(&fichero).unwrap();
        assert!(j.jugando && (j.serie, j.nivel) == (1, 1) && j.config.mapa == "d");
    }

    #[test]
    fn cada_nivel_empieza_con_las_barras_llenas_y_el_arma_que_se_llevaba() {
        let nivel = |mapa: &str| {
            let (mut config, tablero) = nivel_de(mapa).unwrap();
            (config.secuencia, config.armas_avanzadas) = (false, true);
            (config, tablero)
        };
        let ctx = egui::Context::default();
        let mut j = Juego::new(
            ["una/1", "otra/1"].map(nivel).into(),
            inventadas(&[]),
            None,
            sin_partidas(),
            sin_configurar(),
        );
        despegar(&ctx, &mut j);
        assert_eq!(j.mundo.arsenal.actual, Arma::Normal);
        j.mundo.arsenal.elegir(Arma::Rapida);
        (0..150).for_each(|_| j.mundo.arsenal.gastar());
        j.mundo.elegir_auxiliar(1);
        j.mundo.enemigos.clear();
        pasar(&ctx, &mut j, 330, vec![]);
        for _ in 0..2 {
            assert_eq!((j.nivel, j.mundo.arsenal.actual), (1, Arma::Rapida));
            assert_eq!(j.mundo.auxiliar(), 1);
            assert_eq!(j.mundo.arsenal.queda(Arma::Rapida), 200.0);
            // También al repetirlo.
            j.mundo.arsenal.gastar();
            j.empezar(1);
        }
    }

    #[test]
    fn los_menus_tienen_su_color_y_la_nave_el_suyo() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        let color = |c: u32| opaco(c);
        for (config, _) in &mut j.niveles {
            config.ficha_mut().color_disparos = 0x123456;
            config.color_menus = 0x654321;
        }
        j.config = j.niveles[0].0.clone();
        let formas = |j: &mut Juego| {
            pasar(&ctx, j, 2, vec![]);
            let entrada = RawInput {
                screen_rect: Some(Rect::from_min_size(Default::default(), vec2(800.0, 600.0))),
                ..Default::default()
            };
            let mut salida = ctx.run_ui(entrada, |ui| j.mostrar(ui));
            salida.textures_delta.clear();
            format!("{:?}", salida.shapes)
        };
        // La portada, el hangar y la pausa.
        for pantalla in 0..3 {
            match pantalla {
                1 => {
                    pulsar(&ctx, &mut j, &PORTADA, 0);
                }
                2 => {
                    pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
                    pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
                    despegar(&ctx, &mut j);
                    pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, true)]);
                    pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
                    assert!(!j.jugando && j.empezada);
                }
                _ => {}
            }
            let salen = formas(&mut j);
            assert!(
                salen.contains(&format!("{:?}", color(0x654321))),
                "{pantalla}"
            );
            let de_la_nave = salen.contains(&format!("{:?}", color(0x123456)));
            assert!(!de_la_nave || pantalla == 2, "{pantalla}");
        }
    }

    #[test]
    fn con_muchas_series_hay_varias_paginas() {
        let nombres: Vec<_> = (0..12).map(|i| format!("m{i}")).collect();
        let mapas: Vec<[&str; 1]> = nombres.iter().map(|n| [n.as_str()]).collect();
        let lista: Vec<_> = (mapas.iter()).map(|m| (m[0], &m[..])).collect();
        let niveles = vec![nivel_de("m0").unwrap()];
        let (ctx, mut j) = (
            egui::Context::default(),
            Juego::new(
                niveles,
                inventadas(&lista),
                None,
                sin_partidas(),
                sin_configurar(),
            ),
        );
        pulsar(&ctx, &mut j, &PORTADA, 1);
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let pos = hueco_partida(zona, HUECOS).center() + vec2(180.0, 0.0);
        pasar(&ctx, &mut j, 2, vec![Event::PointerMoved(pos)]);
        pasar(&ctx, &mut j, 1, vec![boton_en(pos, true)]);
        pasar(&ctx, &mut j, 1, vec![boton_en(pos, false)]);
        ranura(&ctx, &mut j, 1);
        assert_eq!((j.serie, j.config.mapa.as_str()), (11, "m11"));
    }

    #[test]
    fn se_cambia_de_arma_con_la_q_y_de_auxiliar_con_la_e() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        for (config, _) in &mut j.niveles {
            config.armas_avanzadas = true;
            config.fichas[0].principales = [Arma::Canon, Arma::Bombas, Arma::Normal].map(Some);
        }
        j.config = j.niveles[0].0.clone();
        despegar(&ctx, &mut j);
        let pulsa = |j: &mut Juego, key| {
            pasar(&ctx, j, 1, vec![tecla(key, true)]);
            pasar(&ctx, j, 1, vec![tecla(key, false)]);
            j.mundo.arsenal.actual
        };
        // En el orden de los huecos, sin las que no se llevan, y al acabar se vuelve a empezar.
        assert_eq!(j.mundo.arsenal.actual, Arma::Normal);
        assert_eq!(pulsa(&mut j, Key::Q), Arma::Canon);
        assert_eq!(pulsa(&mut j, Key::Q), Arma::Bombas);
        assert_eq!(pulsa(&mut j, Key::Q), Arma::Normal);
        assert_eq!(pulsa(&mut j, Key::Q), Arma::Canon);
        assert_eq!(pulsa(&mut j, Key::Q), Arma::Bombas);
        // Las auxiliares, igual, sin dejar la principal.
        for elegida in [1, 0, 1, 0] {
            assert_eq!(pulsa(&mut j, Key::E), Arma::Bombas);
            assert_eq!(j.mundo.auxiliar(), elegida);
        }
        // Las teclas de antes ya no hacen nada.
        for key in [Key::Num1, Key::Num2, Key::Num3, Key::Num7, Key::Num8] {
            assert_eq!(pulsa(&mut j, key), Arma::Bombas);
            assert_eq!(j.mundo.auxiliar(), 0);
        }
        // El tabulador tampoco, y no deja elegido ningún botón de la pausa.
        assert_eq!(pulsa(&mut j, Key::Tab), Arma::Bombas);
        pulsa(&mut j, Key::Escape);
        assert!(!j.jugando && ctx.memory(|m| m.focused()).is_none());
        // Al empezar de nuevo se lleva el arma con la que se entró.
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && j.mundo.arsenal.actual == Arma::Normal);
    }

    #[test]
    fn los_huecos_de_las_armas_no_se_pisan_con_nada() {
        use crate::fichas::{HUECOS, HUECOS_AUXILIARES};
        let zona = Rect::from_min_size(Default::default(), vec2(800.0, 600.0));
        let mira = Camara::new(75.0).mira(zona);
        let config = &Config {
            armas_avanzadas: true,
            ..Default::default()
        };
        let principales = (0..HUECOS).map(|i| hueco_arma(zona, i, config));
        let auxiliares = (0..HUECOS_AUXILIARES).map(|i| hueco_auxiliar(zona, config, i));
        let huecos: Vec<_> = principales.chain(auxiliares).collect();
        for (i, hueco) in huecos.iter().enumerate() {
            assert!(zona.contains_rect(*hueco) && !hueco.contains(mira));
            assert!(huecos[..i].iter().all(|otro| !hueco.intersects(*otro)));
        }
        // Ni con los círculos de los lados, tampoco en una ventana pequeña.
        let ocupan = 16.0 + 2.0 * juego().radio();
        assert!(huecos[0].left() > zona.left() + ocupan - 3.0);
        assert!(huecos.last().unwrap().right() < zona.right() - ocupan + 3.0);
    }

    #[test]
    fn el_porcentaje_solo_dice_0_o_100_cuando_lo_es() {
        let casos = [(0.0, 0), (0.001, 1), (0.704, 70), (0.999, 99), (1.0, 100)];
        for (parte, dice) in casos {
            assert_eq!(porcentaje(parte), dice, "{parte}");
        }
    }

    #[test]
    fn las_barras_no_se_salen_de_su_cuarto() {
        let centro = egui::pos2(100.0, 100.0);
        for (lado, abajo) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let egui::Shape::Mesh(malla) =
                arco(centro, [60.0, 80.0], [lado, abajo], 1.0, Color32::WHITE)
            else {
                panic!("no es una malla");
            };
            for v in &malla.vertices {
                let d = v.pos - centro;
                assert!(d.x * lado > 0.0 && d.y * abajo > 0.0 && d.length() < 80.1);
            }
        }
    }

    #[test]
    fn los_botones_de_la_pausa_y_de_los_finales() {
        let (ctx, mut j) = (egui::Context::default(), juego());
        despegar(&ctx, &mut j);
        let pausar = |j: &mut Juego| {
            pasar(&ctx, j, 1, vec![tecla(Key::Escape, true)]);
            pasar(&ctx, j, 1, vec![tecla(Key::Escape, false)]);
            assert!(!j.jugando);
        };
        // RESUME sigue la misma partida, sin disparar. Un clic en otro sitio, no.
        pasar(&ctx, &mut j, 5, vec![]);
        pausar(&mut j);
        let reloj = j.mundo.reloj;
        pasar(&ctx, &mut j, 2, vec![boton(true), boton(false)]);
        assert!(!j.jugando);
        pulsar(&ctx, &mut j, &PAUSA, 0);
        pasar(&ctx, &mut j, 2, vec![]);
        assert!(j.jugando && j.mundo.reloj > reloj && j.mundo.disparos.is_empty());
        // RESTART empieza otra, y EXIT cierra.
        pausar(&mut j);
        pulsar(&ctx, &mut j, &PAUSA, 1);
        assert!(j.jugando && j.mundo.reloj == 0.0);
        pausar(&mut j);
        assert!(pulsar(&ctx, &mut j, &PAUSA, 5) && !j.jugando);

        // Al acabar, los botones no hacen caso hasta pasado un momento.
        pulsar(&ctx, &mut j, &PAUSA, 0);
        (j.mundo.total_dianas, j.mundo.total_enemigos) = (1, 0);
        j.config.secuencia = false;
        assert!(j.mundo.fin().is_some());
        pasar(&ctx, &mut j, 1, vec![]);
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(!j.jugando && j.mundo.fin().is_some());
        pasar(&ctx, &mut j, 60, vec![]);
        assert!(pulsar(&ctx, &mut j, &FINAL, 3));
        pulsar(&ctx, &mut j, &FINAL, 0);
        assert!(j.jugando && j.mundo.fin().is_none());
    }

    #[test]
    fn el_radar_gira_con_la_mira_y_lo_lejano_queda_en_el_borde() {
        let cuarto = std::f32::consts::FRAC_PI_2;
        let cerca = |frente, sitio, (x, y): (f32, f32), dentro| {
            let (v, a_tiro) = en_radar([10.0, 10.0], frente, 20.0, sitio);
            assert!((v - vec2(x, y)).length() < 1e-4, "{v:?}");
            assert_eq!(a_tiro, dentro);
        };
        // Mirando al fondo (-z): lo de delante, arriba; lo de +x, a la derecha.
        cerca(0.0, [10.0, 0.0], (0.0, -0.5), true);
        cerca(0.0, [20.0, 10.0], (0.5, 0.0), true);
        cerca(0.0, [10.0, 20.0], (0.0, 0.5), true);
        // Mirando a la derecha, lo de +x queda delante, y lo del fondo, a la izquierda.
        cerca(cuarto, [20.0, 10.0], (0.0, -0.5), true);
        cerca(cuarto, [10.0, 0.0], (-0.5, 0.0), true);
        // Fuera del alcance.
        cerca(0.0, [60.0, 10.0], (1.0, 0.0), false);
        cerca(0.0, [10.0, 10.0], (0.0, 0.0), true);
    }

    #[test]
    fn las_flechas_y_wasd_hacen_lo_mismo_y_siempre_avanza() {
        // Lo que avanza y lo que se va a la derecha en un tercio de segundo.
        let vuela = |t: Option<Key>| {
            let (ctx, mut j) = (egui::Context::default(), juego());
            despegar(&ctx, &mut j);
            pasar(
                &ctx,
                &mut j,
                20,
                t.map(|t| tecla(t, true)).into_iter().collect(),
            );
            let [x, z] = j.mundo.tablero.inicio();
            // Sale mirando hacia la popa: la derecha es la x más baja.
            [j.mundo.cuerpo.sitio[1] - z, x - j.mundo.cuerpo.sitio[0]]
        };
        let [normal, _] = vuela(None);
        assert!(normal > 0.5, "{normal}");
        for (flecha, letra) in [
            (Key::ArrowUp, Key::W),
            (Key::ArrowLeft, Key::A),
            (Key::ArrowDown, Key::S),
            (Key::ArrowRight, Key::D),
        ] {
            let ([avanza, derecha], otro) = (vuela(Some(flecha)), vuela(Some(letra)));
            assert!((avanza - otro[0]).abs() < 1e-3 && (derecha - otro[1]).abs() < 1e-3);
            assert!(avanza > 0.3, "{letra:?} {avanza}");
            let bien = match letra {
                Key::W => avanza > normal * 1.1,
                Key::S => avanza < normal * 0.9,
                Key::D => derecha > 0.2,
                _ => derecha < -0.2,
            };
            assert!(bien, "{letra:?} {avanza} {derecha}");
        }
    }

    /// Pulsa un punto de la pantalla de la configuración, en las medidas de su diseño.
    fn en_setup(ctx: &egui::Context, j: &mut Juego, x: f32, y: f32) {
        let pos = pos2(400.0, 300.0) + (vec2(x, y) - vec2(640.0, 360.0)) * 0.625;
        pasar(ctx, j, 2, vec![Event::PointerMoved(pos)]);
        pasar(ctx, j, 1, vec![boton_en(pos, true)]);
        pasar(ctx, j, 2, vec![boton_en(pos, false)]);
    }

    /// Un juego de verdad, con sus series, y la configuración en una carpeta de prueba.
    fn con_setup(nombre: &str, conf: &str) -> (Juego, std::path::PathBuf) {
        con_setup_en("levels", nombre, conf)
    }

    fn con_setup_en(raiz: &str, nombre: &str, conf: &str) -> (Juego, std::path::PathBuf) {
        let carpeta = std::env::temp_dir().join(format!("uw-{nombre}-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        crate::sellado::guardar(&carpeta.join("ultrawing.dat"), conf).unwrap();
        let leer = |conf: &str, plantilla: &str, retoques: &Retoques| {
            crate::leer_niveles(conf, &crate::con_plantilla(&[], plantilla), retoques)
        };
        let niveles = leer(conf, &format!("{raiz}/default"), &Retoques::new()).unwrap();
        let series = Series::buscar(raiz, conf.into(), Box::new(leer)).con_azar();
        let configurador = Configurador::new(carpeta.clone(), conf.into()).unwrap();
        let mut partidas = Partidas::leer(carpeta.join("partidas.txt"));
        partidas.plantilla = configurador.plantilla();
        (
            Juego::new(niveles, series, None, partidas, configurador),
            carpeta,
        )
    }

    #[test]
    fn full_screen_cambia_la_ventana_en_el_momento() {
        let (mut j, carpeta) = con_setup("completa", "vidas = 3\n");
        let ctx = egui::Context::default();
        // Lo que se le pide a la ventana al pulsar en un sitio de SETUP.
        let pide = |j: &mut Juego, x: f32, y: f32| {
            let pos = pos2(400.0, 300.0) + (vec2(x, y) - vec2(640.0, 360.0)) * 0.625;
            let mut pedidos = Vec::new();
            let pasos = [
                vec![Event::PointerMoved(pos)],
                vec![],
                vec![boton_en(pos, true)],
                vec![boton_en(pos, false)],
                vec![],
            ];
            for events in pasos {
                let entrada = RawInput {
                    screen_rect: Some(Rect::from_min_size(Default::default(), vec2(800.0, 600.0))),
                    events,
                    ..Default::default()
                };
                let mut salida = ctx.run_ui(entrada, |ui| j.mostrar(ui));
                salida.textures_delta.clear();
                for c in salida.viewport_output.values().flat_map(|v| &v.commands) {
                    if let ViewportCommand::Fullscreen(completa) = c {
                        pedidos.push(*completa);
                    }
                }
            }
            pedidos
        };
        pulsar(&ctx, &mut j, &PORTADA, 3);
        // GENERAL > Controls, y el interruptor: una vez lo pone y otra lo quita.
        assert_eq!(pide(&mut j, 149.0, 212.0), []);
        assert_eq!(pide(&mut j, 864.0, 180.0), [true]);
        assert_eq!(pide(&mut j, 864.0, 180.0), [false]);
        assert_eq!(pide(&mut j, 864.0, 180.0), [true]);
        // Al volver se queda así, y la configuración también.
        assert_eq!(pide(&mut j, 1166.0, 670.0), []);
        assert!(!j.configurando && j.config.pantalla_completa);
        std::fs::remove_dir_all(&carpeta).unwrap();
    }

    #[test]
    fn el_color_de_los_menus_se_ve_al_cambiarlo_en_general_y_no_toca_la_nave() {
        let conf = "plantilla = levels/default\ncolor = azul\n";
        let (mut j, carpeta) = con_setup("menus", conf);
        let ctx = egui::Context::default();
        let azul = j.config.ficha().color_disparos;
        pulsar(&ctx, &mut j, &PORTADA, 3);
        en_setup(&ctx, &mut j, 116.0, 244.0);
        en_setup(&ctx, &mut j, 624.0, 84.0);
        let rojo = j.configurador.color_menus();
        assert_ne!(rojo, Config::default().color_menus);
        assert_eq!(
            (j.config.color_menus, j.config.ficha().color_disparos),
            (rojo, azul)
        );
        en_setup(&ctx, &mut j, 512.0, 670.0);
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        assert!(!j.configurando);
        assert_eq!(
            (j.config.color_menus, j.config.ficha().color_disparos),
            (rojo, azul)
        );
        let escrito = crate::sellado::leer(&carpeta.join("ultrawing.dat")).unwrap();
        assert!(escrito.contains("color-menus = rojo\n") && escrito.contains("color = azul\n"));
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn en_setup_se_cambia_se_juega_y_solo_se_escribe_al_guardar() {
        let conf = "# Mío\nplantilla = levels/default\nvidas = 3\n";
        let (mut j, carpeta) = con_setup("cambia", conf);
        let ctx = egui::Context::default();
        let en_disco = |f: &str| crate::sellado::leer(&carpeta.join(f)).unwrap();
        let tanques = |j: &Juego| {
            let es = |e: &&crate::enemigos::Enemigo| e.tipo == crate::enemigos::Tipo::Mecha;
            j.mundo.enemigos.iter().filter(es).count()
        };
        let antes = tanques(&j);
        pulsar(&ctx, &mut j, &PORTADA, 3);
        assert!(j.configurando);
        // Un truco, y el multiplicador de los mechas al 200 %.
        en_setup(&ctx, &mut j, 149.0, 439.0);
        en_setup(&ctx, &mut j, 864.0, 81.0);
        en_setup(&ctx, &mut j, 149.0, 265.0);
        en_setup(&ctx, &mut j, 160.0, 320.0);
        for _ in 0..10 {
            en_setup(&ctx, &mut j, 819.0, 117.0);
        }
        // BACK: se juega con ello, y el fichero sigue igual.
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        assert!(!j.configurando && j.config.sin_dano);
        assert_eq!(tanques(&j), 2 * antes);
        assert_eq!(en_disco("ultrawing.dat"), conf);
        // Al volver a entrar sigue ahí, y SAVE lo escribe sin perder lo demás.
        pulsar(&ctx, &mut j, &PORTADA, 3);
        en_setup(&ctx, &mut j, 512.0, 670.0);
        let texto = en_disco("ultrawing.dat");
        assert!(texto.starts_with(conf), "{texto}");
        assert!(
            texto.contains("\ngodMode = 1\n") && texto.contains("\nmultiplicador-tanques = 200\n")
        );
        std::fs::remove_dir_all(&carpeta).unwrap();
    }

    #[test]
    fn leer_otro_fichero_no_toca_el_de_siempre_hasta_guardar_como() {
        let conf = "plantilla = levels/default\nvidas = 3\n";
        let (mut j, carpeta) = con_setup("lee", conf);
        let otro = "plantilla = ninguna\nvidas = 9\nedificios = 3\n";
        crate::sellado::guardar(&carpeta.join("dificil.dat"), otro).unwrap();
        std::fs::write(carpeta.join("roto.dat"), "vidas = 1").unwrap();
        let ctx = egui::Context::default();
        let en_disco = |f: &str| crate::sellado::leer(&carpeta.join(f)).unwrap();
        pulsar(&ctx, &mut j, &PORTADA, 3);
        // OPEN: el primero es ultrawing.dat, luego dificil y roto. El roto no cambia nada.
        en_setup(&ctx, &mut j, 360.0, 670.0);
        en_setup(&ctx, &mut j, 430.0, 256.0 + 152.0);
        en_setup(&ctx, &mut j, 430.0, 256.0 + 76.0);
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        assert!(!j.configurando);
        // Se juega con él: un laberinto al azar.
        assert_eq!(
            (
                j.config.ficha().vidas,
                j.config.mapa.as_str(),
                j.niveles.len()
            ),
            (9, "", 1)
        );
        assert_eq!(
            (en_disco("ultrawing.dat"), en_disco("dificil.dat")),
            (conf.into(), otro.into())
        );
        // SAVE AS con el nombre del de siempre: a la primera avisa, y a la segunda lo pisa.
        pulsar(&ctx, &mut j, &PORTADA, 3);
        en_setup(&ctx, &mut j, 664.0, 670.0);
        en_setup(&ctx, &mut j, 430.0, 256.0);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        assert_eq!(en_disco("ultrawing.dat"), conf);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        assert_eq!(en_disco("ultrawing.dat"), otro);
        // Y con otro nombre, escribiéndolo.
        en_setup(&ctx, &mut j, 664.0, 670.0);
        pasar(&ctx, &mut j, 2, vec![]);
        pasar(&ctx, &mut j, 2, vec![Event::Text("mio/2".into())]);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        assert_eq!(en_disco("mio2.dat"), otro);
        // Escape vuelve, y no queda ningún fichero a medias.
        pasar(&ctx, &mut j, 2, vec![tecla(Key::Escape, true)]);
        assert!(!j.configurando && !j.empezada);
        let restos = std::fs::read_dir(&carpeta).unwrap();
        assert!(
            !restos
                .flatten()
                .any(|e| e.file_name().to_string_lossy().ends_with("tmp"))
        );
        std::fs::remove_dir_all(&carpeta).unwrap();
    }

    #[test]
    fn se_exporta_a_texto_y_se_importa_sin_guardar_nada_que_este_mal() {
        let conf = "# Mío\nplantilla = levels/default\nvidas = 3\n";
        let (mut j, carpeta) = con_setup("texto", conf);
        let ctx = egui::Context::default();
        let texto = |f: &str| std::fs::read_to_string(carpeta.join(f)).unwrap();
        let sellado = || crate::sellado::leer(&carpeta.join("ultrawing.dat")).unwrap();
        let lee =
            |j: &mut Juego, algo: &str| letreros(&ctx, j).iter().any(|(t, _)| t.contains(algo));
        // Un truco sin guardar: se exporta también, con los comentarios.
        pulsar(&ctx, &mut j, &PORTADA, 3);
        en_setup(&ctx, &mut j, 149.0, 439.0);
        en_setup(&ctx, &mut j, 864.0, 81.0);
        en_setup(&ctx, &mut j, 1029.0, 670.0);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        assert_eq!(texto("ultrawing.conf"), format!("{conf}godMode = 1\n"));
        assert_eq!(sellado(), conf);
        // IMPORT: a-malo no cambia nada y dice la línea; b-bueno se queda puesto, sin guardar.
        std::fs::write(carpeta.join("a-malo.conf"), "vidas = 8\ncazas = muchos\n").unwrap();
        std::fs::write(carpeta.join("b-bueno.conf"), "vidas = 9\n").unwrap();
        en_setup(&ctx, &mut j, 894.0, 670.0);
        en_setup(&ctx, &mut j, 430.0, 256.0);
        assert!(lee(&mut j, "line 2: cazas = muchos"));
        en_setup(&ctx, &mut j, 430.0, 256.0 + 76.0);
        assert!(lee(&mut j, "b-bueno.conf is imported"));
        assert_eq!(sellado(), conf);
        // SAVE lo sella en el de siempre, y también su copia.
        en_setup(&ctx, &mut j, 489.0, 670.0);
        assert!(
            (crate::nave::MODELOS.iter())
                .all(|m| sellado().contains(&format!("vidas{} = 9\n", m.clave())))
        );
        let copia = crate::sellado::leer(&carpeta.join("ultrawing.dat.bak")).unwrap();
        assert_eq!(copia, sellado());
        assert_eq!(texto("b-bueno.conf"), "vidas = 9\n");
        std::fs::remove_dir_all(&carpeta).unwrap();
    }

    /// Lo que se lee en un fotograma de 1280 x 720, y dónde. La sombra de un texto no cuenta.
    fn letreros(ctx: &egui::Context, j: &mut Juego) -> Vec<(String, Rect)> {
        fn mirar(forma: &egui::Shape, todos: &mut Vec<(String, Rect)>) {
            match forma {
                egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => {
                    let sitio = t.galley.rect.translate(t.pos.to_vec2());
                    let igual = |(texto, otro): &(String, Rect)| {
                        texto == t.galley.text() && otro.min.distance(sitio.min) < 3.0
                    };
                    if !todos.iter().any(igual) {
                        todos.push((t.galley.text().to_owned(), sitio));
                    }
                }
                egui::Shape::Vec(formas) => formas.iter().for_each(|f| mirar(f, todos)),
                _ => {}
            }
        }
        let mut todos = Vec::new();
        for vez in 0..2 {
            let entrada = RawInput {
                screen_rect: Some(Rect::from_min_size(Default::default(), vec2(1280.0, 720.0))),
                ..Default::default()
            };
            let mut salida = ctx.run_ui(entrada, |ui| j.mostrar(ui));
            salida.textures_delta.clear();
            if vez == 1 {
                (salida.shapes.iter()).for_each(|f| mirar(&f.shape, &mut todos));
            }
        }
        todos
    }

    /// Que nada se salga ni pise a lo demás.
    fn sin_pisarse(textos: &[(String, Rect)], donde: &str) {
        for (i, (texto, sitio)) in textos.iter().enumerate() {
            assert!(
                sitio.min.x >= 0.0 && sitio.max.x <= 1280.0 && sitio.max.y <= 720.0,
                "{donde}: se sale {texto:?} {sitio:?}"
            );
            for (otro, suyo) in &textos[..i] {
                let junto = sitio.intersect(*suyo);
                assert!(
                    junto.width() < 1.0 || junto.height() < 5.0,
                    "{donde}: {texto:?} pisa a {otro:?}"
                );
            }
        }
    }

    #[test]
    fn todas_las_pantallas_estan_en_todos_los_idiomas_y_caben() {
        use crate::ajustes::SECCIONES;
        use crate::idioma::Idioma;
        let ctx = egui::Context::default();
        poner_letras(&ctx);
        let (mut j, carpeta) = con_setup("idiomas", "");
        j.jugando = false;
        let mut marcado = Vec::new();
        let lenguas = idioma::lenguas().iter().map(Some);
        for lengua in lenguas.chain([None]) {
            // A la última, con todos los textos entre « y ».
            lengua.map_or_else(idioma::poner_marcado, idioma::poner_lengua);
            let mut ver = |j: &mut Juego, donde: &str| {
                let textos = letreros(&ctx, j);
                assert!(!textos.is_empty(), "{donde}");
                match lengua {
                    Some(l) => sin_pisarse(&textos, &format!("{:?}, {donde}", l.idioma)),
                    None => marcado.extend(textos.into_iter().map(|t| t.0)),
                }
            };
            (j.empezada, j.configurando) = (false, false);
            ver(&mut j, "portada");
            for aviso in crate::sellado::tests::AVISOS {
                j.aviso = Some(aviso);
                ver(&mut j, aviso);
            }
            j.aviso = None;
            for guardar in [true, false] {
                j.elegir(
                    &ctx,
                    Some(if guardar {
                        Opcion::Guardar
                    } else {
                        Opcion::Cargar
                    }),
                );
                ver(&mut j, "partidas");
                j.ranuras = None;
            }
            j.elegir(&ctx, Some(Opcion::Series));
            ver(&mut j, "series");
            j.eligiendo = None;
            for mirada in crate::nave::MODELOS {
                j.hangar = Some(Hangar {
                    mirada: Elegida::Nave(mirada),
                });
                ver(&mut j, mirada.nombre());
            }
            j.hangar = None;
            j.empezada = true;
            ver(&mut j, "pausa");
            j.empezada = false;
            j.configurando = true;
            for i in 0..6 {
                j.configurador.ir_a_ventana(Some(i));
                ver(&mut j, &format!("ventana {i}"));
            }
            j.configurador.ir_a_ventana(None);
            for (s, seccion) in SECCIONES.iter().enumerate() {
                for (p, pagina) in seccion.paginas.iter().enumerate() {
                    if pagina.ajustes.is_empty() {
                        j.configurador.ir_a(s, p, None);
                        ver(&mut j, pagina.nombre);
                    }
                    for ajuste in pagina.ajustes {
                        j.configurador.ir_a(s, p, Some(ajuste.nombre));
                        ver(&mut j, &format!("{}, {}", pagina.nombre, ajuste.nombre));
                    }
                    // En las naves, lo de cada hueco, y con todos vacíos.
                    if seccion.nombre == "hangar.naves" {
                        for hueco in 0..5 {
                            j.configurador.ir_a(s, p, None);
                            j.configurador.ver_hueco(hueco);
                            ver(&mut j, &format!("{}, hueco {hueco}", pagina.nombre));
                        }
                    }
                    // En los enemigos, la otra pestaña.
                    let con_armas = (pagina.ajustes.iter())
                        .any(|a| matches!(a.control, crate::ajustes::Control::Armas));
                    if seccion.nombre == "setup.enemigos" && con_armas {
                        j.configurador.ver_pestana(1);
                        for hueco in 0..3 {
                            j.configurador.ir_a(s, p, None);
                            j.configurador.ver_hueco(hueco);
                            ver(&mut j, &format!("{}, armas {hueco}", pagina.nombre));
                        }
                        j.configurador.ver_pestana(0);
                    }
                }
            }
        }
        std::fs::remove_dir_all(carpeta).unwrap();
        idioma::poner(Idioma::INGLES);
        // Lo que no sale de los ficheros tiene que ser un número, otro fichero o una tecla.
        marcado.retain(|t| t.chars().any(char::is_alphabetic) && !t.contains('«'));
        marcado.sort();
        marcado.dedup();
        let sueltos = [
            "theHunt",
            // El nombre de un idioma sale siempre en el suyo.
            "English",
            ".conf",
            ".dat",
            ".txt",
            "en-US",
            TECLA_ARMAS,
            TECLA_AUXILIARES,
            "ultrawing",
            "ultrawing.dat",
            VERSION,
        ];
        marcado.retain(|t| !sueltos.contains(&t.as_str()) && !t.contains("  ·  mapa"));
        assert!(marcado.is_empty(), "no están en los ficheros: {marcado:#?}");
    }

    #[test]
    fn cada_nivel_se_cambia_en_setup_y_se_guarda_en_su_mapa() {
        // Con una copia de los niveles: aquí se escribe en ellos.
        let raiz = std::env::temp_dir().join(format!("uw-copia-{}", std::process::id()));
        std::fs::create_dir_all(raiz.join("default")).unwrap();
        for i in 1..=3 {
            let mapa = format!("default/mapa{i}.txt");
            std::fs::copy(format!("levels/{mapa}"), raiz.join(mapa)).unwrap();
        }
        let ruta = raiz.join("default/mapa2.txt");
        let antes = std::fs::read_to_string(&ruta).unwrap();
        let conf = "tanques-lanza = 3\n";
        let (mut j, carpeta) = con_setup_en(raiz.to_str().unwrap(), "niveles", conf);
        let ctx = egui::Context::default();
        let suyo = |j: &Juego| {
            let c = &j.niveles[1].0;
            (c.capital, c.clases.each_ref().map(|c| c.cuantos))
        };
        let (_, antes_de_nada) = suyo(&j);
        let (tanques, cazas) = (antes_de_nada[1], antes_de_nada[2]);
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let seccion = crate::ajustes::SECCIONES.len() - 1;
        j.configurador.ir_a(seccion, 0, None);
        // La segunda fila: la nave, una hacia atrás y otra más (al azar y la Lanza); y dos cazas más.
        let y = 116.0 + 33.0 * 1.5;
        for _ in 0..2 {
            en_setup(&ctx, &mut j, 540.0 - 91.0, y);
            en_setup(&ctx, &mut j, 1188.0 + 38.0, y);
        }
        // Los mechas los pone la Lanza: ahí ya no hay botón.
        en_setup(&ctx, &mut j, 792.0 + 38.0, y);
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), antes);
        // BACK juega con ello sin guardarlo.
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        let mut quiero = (crate::capitales::Capital::Lanza, antes_de_nada);
        (quiero.1[1], quiero.1[2]) = (3, cazas + 2);
        assert!(!j.configurando && suyo(&j) == quiero);
        assert_eq!(std::fs::read_to_string(&ruta).unwrap(), antes);
        // SAVE lo escribe, sin tocar lo demás ni los otros mapas.
        pulsar(&ctx, &mut j, &PORTADA, 3);
        en_setup(&ctx, &mut j, 512.0, 670.0);
        let ahora = std::fs::read_to_string(&ruta).unwrap();
        let sin_esas = |t: &str| {
            let otra = |l: &&str| !l.starts_with("cazas") && !l.starts_with("nave-capital");
            t.lines()
                .filter(otra)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert!(ahora.contains("nave-capital = Lanza\n"));
        assert!(ahora.contains(&format!("\ntanques = {tanques}\n")));
        assert_eq!(sin_esas(&ahora), sin_esas(&antes));
        // Una más y se guarda antes de volver: también se juega con ella.
        en_setup(&ctx, &mut j, 1188.0 + 38.0, y);
        en_setup(&ctx, &mut j, 512.0, 670.0);
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        assert_eq!(suyo(&j).1[2], cazas + 3);
        assert!(j.configurador.retoques().is_empty());
        for i in [1, 3] {
            let mapa = format!("default/mapa{i}.txt");
            let igual = std::fs::read_to_string(raiz.join(&mapa)).unwrap();
            assert_eq!(
                igual,
                std::fs::read_to_string(format!("levels/{mapa}")).unwrap()
            );
        }
        std::fs::remove_dir_all(raiz).unwrap();
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn las_naves_al_azar_se_guardan_con_la_partida_y_cambian_en_otra() {
        let (mut j, carpeta) = con_setup("azar", "nave-capital = Aleatoria\n");
        let ctx = egui::Context::default();
        let naves = |j: &Juego| j.niveles.iter().map(|(c, _)| c.capital).collect::<Vec<_>>();
        let primeras = naves(&j);
        // Repetir el nivel no las cambia.
        j.jugar(&ctx, true);
        j.empezar(j.nivel);
        assert_eq!(naves(&j), primeras);
        let guardada = j.por_guardar();
        j.partidas.guardar(0, guardada).unwrap();
        // Volver a la portada, sí: con once niveles, que salga siempre el mismo reparto es imposible.
        let otra = (0..20).any(|_| {
            j.elegir(&ctx, Some(Opcion::Portada));
            naves(&j) != primeras
        });
        assert!(otra);
        j.partidas = Partidas::leer(carpeta.join("partidas.txt"));
        j.elegir(&ctx, Some(Opcion::Cargar));
        j.pulsar_ranura(&ctx, 0);
        assert_eq!(naves(&j), primeras);
        assert_eq!(j.config.capital, primeras[0]);
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn el_idioma_cambia_en_el_momento() {
        let (ctx, (mut j, carpeta)) = (egui::Context::default(), con_setup("idioma", ""));
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let lee = |j: &mut Juego, texto: &str| (letreros(&ctx, j).iter()).any(|(t, _)| t == texto);
        j.configurador.ir_a(0, 6, None);
        assert!(lee(&mut j, "SAVE") && !lee(&mut j, "GUARDAR"));
        en_setup(&ctx, &mut j, 881.0, 80.0);
        assert!(lee(&mut j, "GUARDAR") && !lee(&mut j, "SAVE"));
        // VOLVER no lo cambia, y con la flecha se vuelve al inglés.
        en_setup(&ctx, &mut j, 623.0, 80.0);
        assert!(lee(&mut j, "SAVE"));
        en_setup(&ctx, &mut j, 881.0, 80.0);
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        assert!(!j.configurando && j.config.idioma == idioma::Idioma::ESPANOL);
        assert!(lee(&mut j, "EMPEZAR"));
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn un_idioma_se_exporta_se_traduce_y_se_importa_en_setup() {
        let (ctx, (mut j, carpeta)) = (egui::Context::default(), con_setup("lenguas", ""));
        let lee = |j: &mut Juego, algo: &str| {
            (letreros(&ctx, j).iter()).any(|(texto, _)| texto.contains(algo))
        };
        pulsar(&ctx, &mut j, &PORTADA, 3);
        j.configurador.ir_a(0, 6, None);
        // EXPORT con otro código, para traducirlo: sale en inglés, que es el elegido.
        en_setup(&ctx, &mut j, 783.0, 128.0);
        pasar(&ctx, &mut j, 2, vec![]);
        pasar(&ctx, &mut j, 2, vec![Event::Text("no es".into())]);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        assert!(!carpeta.join("languages").exists());
        en_setup(&ctx, &mut j, 755.0, 657.0);
        en_setup(&ctx, &mut j, 783.0, 128.0);
        pasar(&ctx, &mut j, 2, vec![]);
        pasar(&ctx, &mut j, 2, vec![Event::Text("pt_br".into())]);
        en_setup(&ctx, &mut j, 525.0, 657.0);
        let fichero = carpeta.join("languages/pt-BR.txt");
        let texto = std::fs::read_to_string(&fichero).unwrap();
        assert!(texto.contains(".volver = BACK\n"));
        assert!(lee(&mut j, "languages/pt-BR.txt"));
        // Con un error dice la línea y no cambia nada.
        let malo = texto.replace("volver = BACK", "volver BACK");
        std::fs::write(&fichero, malo).unwrap();
        en_setup(&ctx, &mut j, 551.0, 128.0);
        en_setup(&ctx, &mut j, 430.0, 256.0);
        let linea = 1
            + (texto.lines())
                .position(|l| l.starts_with("portada.volver"))
                .unwrap();
        assert!(lee(&mut j, &format!("line {linea}:")));
        assert!(!carpeta.join("languages/pt-BR.dat").exists());
        // Bien traducido, se pone en el momento.
        let bueno = texto.replace("volver = BACK", "volver = VOLTAR");
        std::fs::write(&fichero, &bueno).unwrap();
        en_setup(&ctx, &mut j, 430.0, 256.0);
        assert!(lee(&mut j, "VOLTAR") && lee(&mut j, "pt-BR.txt"));
        assert!(carpeta.join("languages/pt-BR.dat").exists());
        // Si ya está, hay que pedirlo dos veces.
        std::fs::write(&fichero, bueno.replace("VOLTAR", "ATRAS")).unwrap();
        en_setup(&ctx, &mut j, 551.0, 128.0);
        en_setup(&ctx, &mut j, 430.0, 256.0);
        en_setup(&ctx, &mut j, 640.0, 200.0);
        assert!(!lee(&mut j, "ATRAS"));
        en_setup(&ctx, &mut j, 430.0, 256.0);
        assert!(lee(&mut j, "ATRAS") && !lee(&mut j, "VOLTAR"));
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn al_empezar_se_elige_nave_y_se_recuerda() {
        let (mut j, carpeta) = con_setup("hangar", "nave = Kross\n");
        let ctx = egui::Context::default();
        pulsar(&ctx, &mut j, &PORTADA, 0);
        assert_eq!(
            j.hangar.as_ref().map(|h| h.mirada),
            Some(Elegida::Nave(Modelo::Kross))
        );
        // Con la flecha: detrás de las naves van los mechas; después, la Super Corbeta, y otra vez la primera.
        for quiero in [
            Elegida::Nave(Modelo::FlatWing),
            Elegida::Nave(Modelo::Bullhorn),
            Elegida::Nave(Modelo::Bruiser),
            Elegida::Nave(Modelo::Rampart),
            Elegida::Nave(Modelo::Warden),
            Elegida::Super,
            Elegida::Nave(Modelo::Arrow),
            Elegida::Nave(Modelo::Claw),
        ] {
            pasar(&ctx, &mut j, 1, vec![tecla(Key::ArrowRight, true)]);
            pasar(&ctx, &mut j, 1, vec![tecla(Key::ArrowRight, false)]);
            assert_eq!(j.hangar.as_ref().map(|h| h.mirada), Some(quiero));
        }
        // Los botones de arriba pasan de unas a otros.
        en_setup(&ctx, &mut j, 250.0, 45.0);
        assert_eq!(
            j.hangar.as_ref().map(|h| h.mirada),
            Some(Elegida::Nave(Modelo::Bullhorn))
        );
        en_setup(&ctx, &mut j, 100.0, 45.0);
        assert_eq!(
            j.hangar.as_ref().map(|h| h.mirada),
            Some(Elegida::Nave(Modelo::Arrow))
        );
        // Escape vuelve sin empezar nada.
        pasar(&ctx, &mut j, 2, vec![tecla(Key::Escape, true)]);
        assert!(j.hangar.is_none() && !j.empezada && j.config.nave == Modelo::Kross);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Escape, false)]);
        pulsar(&ctx, &mut j, &PORTADA, 0);
        j.hangar.as_mut().unwrap().mirada = Elegida::Nave(Modelo::Claw);
        pasar(&ctx, &mut j, 1, vec![tecla(Key::Enter, true)]);
        assert!(j.jugando && j.hangar.is_none());
        assert!(j.niveles.iter().all(|(c, _)| c.nave == Modelo::Claw));
        assert_eq!(j.mundo.modelo(), Modelo::Claw);
        assert_eq!(j.mundo.arsenal.queda(Arma::Rapida), 300.0);
        // Se guarda con la partida, y al cargarla vuelve aunque se haya elegido otra.
        let partida = j.por_guardar();
        assert_eq!(partida.nave, Some(Elegida::Nave(Modelo::Claw)));
        j.partidas.guardar(0, partida).unwrap();
        j.elegir(&ctx, Some(Opcion::Portada));
        j.poner_nave(Elegida::Nave(Modelo::Gunner));
        j.elegir(&ctx, Some(Opcion::Cargar));
        j.pulsar_ranura(&ctx, 0);
        assert_eq!(j.mundo.modelo(), Modelo::Claw);
        // La próxima vez sale ya elegida, salvo que se cambie la de SETUP.
        let partidas = Partidas::leer(carpeta.join("partidas.txt"));
        assert_eq!(
            partidas.ultima_nave(Elegida::Nave(Modelo::Kross)),
            Elegida::Nave(Modelo::Claw)
        );
        assert_eq!(
            partidas.ultima_nave(Elegida::Nave(Modelo::Falcon)),
            Elegida::Nave(Modelo::Falcon)
        );
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn los_huecos_de_una_nave_se_llenan_con_clics_y_arrastrando() {
        let (mut j, carpeta) = con_setup("huecos", "vidas = 3\nnave = Claw\narmas-avanzadas = 1\n");
        let ctx = egui::Context::default();
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let naves = (crate::ajustes::SECCIONES.iter())
            .position(|s| s.nombre == "hangar.naves")
            .unwrap();
        j.configurador.ir_a(naves, Modelo::Claw as usize, None);
        let ve = |j: &Juego| j.configurador.huecos(Modelo::Claw);
        assert_eq!(ve(&j), "Blaster, Rapida, Bombas");
        // El segundo hueco, y el triGun de la bandeja.
        en_setup(&ctx, &mut j, 463.0, 296.0);
        en_setup(&ctx, &mut j, 465.0, 393.0);
        assert_eq!(ve(&j), "Blaster, Tridente, Bombas");
        // Una que ya está puesta solo enseña su hueco: el clic siguiente cambia ese.
        en_setup(&ctx, &mut j, 323.0, 393.0);
        assert_eq!(ve(&j), "Blaster, Tridente, Bombas");
        en_setup(&ctx, &mut j, 536.0, 393.0);
        assert_eq!(ve(&j), "Canon, Tridente, Bombas");
        // Arrastrar una de un hueco a otro las cambia de sitio, y una de la bandeja, sustituye.
        let arrastra = |j: &mut Juego, de: [f32; 2], a: [f32; 2]| {
            let en =
                |[x, y]: [f32; 2]| pos2(400.0, 300.0) + (vec2(x, y) - vec2(640.0, 360.0)) * 0.625;
            pasar(&ctx, j, 2, vec![Event::PointerMoved(en(de))]);
            pasar(&ctx, j, 1, vec![boton_en(en(de), true)]);
            let medio = [(de[0] + a[0]) / 2.0, (de[1] + a[1]) / 2.0];
            pasar(&ctx, j, 2, vec![Event::PointerMoved(en(medio))]);
            pasar(&ctx, j, 2, vec![Event::PointerMoved(en(a))]);
            pasar(&ctx, j, 2, vec![boton_en(en(a), false)]);
        };
        arrastra(&mut j, [581.0, 296.0], [345.0, 296.0]);
        assert_eq!(ve(&j), "Bombas, Tridente, Canon");
        arrastra(&mut j, [323.0, 393.0], [581.0, 296.0]);
        assert_eq!(ve(&j), "Bombas, Tridente, Blaster");
        // Fuera de los huecos, o en los de las auxiliares, no pasa nada.
        arrastra(&mut j, [394.0, 393.0], [719.0, 296.0]);
        arrastra(&mut j, [394.0, 393.0], [600.0, 560.0]);
        assert_eq!(ve(&j), "Bombas, Tridente, Blaster");
        // Con la cruz se vacía, pero siempre queda alguna.
        en_setup(&ctx, &mut j, 387.0, 266.0);
        assert_eq!(ve(&j), "Ninguna, Tridente, Blaster");
        en_setup(&ctx, &mut j, 623.0, 266.0);
        assert_eq!(ve(&j), "Ninguna, Tridente, Ninguna");
        en_setup(&ctx, &mut j, 505.0, 266.0);
        assert_eq!(ve(&j), "Ninguna, Tridente, Ninguna");
        // Las auxiliares se cambian de sitio entre ellas, y se pueden quitar.
        let otras = |j: &Juego| j.configurador.valor("auxiliares-claw");
        assert_eq!(otras(&j), "Rompescudos, Ralentizador");
        arrastra(&mut j, [719.0, 296.0], [837.0, 296.0]);
        assert_eq!(otras(&j), "Ralentizador, Rompescudos");
        en_setup(&ctx, &mut j, 761.0, 266.0);
        assert_eq!(otras(&j), "Ninguna, Rompescudos");
        // Se guarda, y se juega con ellas.
        en_setup(&ctx, &mut j, 512.0, 670.0);
        let escrito = crate::sellado::leer(&carpeta.join("ultrawing.dat")).unwrap();
        assert!(escrito.contains("armas-claw = Ninguna, Tridente, Ninguna\n"));
        assert!(escrito.contains("auxiliares-claw = Ninguna, Rompescudos\n"));
        en_setup(&ctx, &mut j, 1166.0, 670.0);
        despegar(&ctx, &mut j);
        let ficha = j.config.ficha();
        assert_eq!(ficha.llevadas(), [Arma::Tridente]);
        assert_eq!(ficha.auxiliares, [None, Some(Auxiliar::Rompescudos)]);
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn las_armas_de_un_enemigo_se_cambian_en_su_pestana() {
        let (mut j, carpeta) = con_setup("armas-enemigo", "vidas = 3\n");
        let ctx = egui::Context::default();
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let secciones = crate::ajustes::SECCIONES;
        let seccion = |que: &str| secciones.iter().position(|s| s.nombre == que).unwrap();
        let enemigos = seccion("setup.enemigos");
        let cazas = (secciones[enemigos].paginas.iter())
            .position(|p| p.nombre == "Dagger")
            .unwrap();
        j.configurador.ir_a(enemigos, cazas, None);
        let ve = |j: &Juego| ["arma-dagger", "auxiliares-dagger"].map(|n| j.configurador.valor(n));
        let de_serie = ["Blaster", "Rompescudos, Ninguna"];
        assert_eq!(ve(&j), de_serie);
        // En la primera pestaña no hay huecos.
        en_setup(&ctx, &mut j, 536.0, 393.0);
        assert_eq!(ve(&j), de_serie);
        en_setup(&ctx, &mut j, 605.0, 76.0);
        // El cañón, y el ralentizador en el hueco vacío.
        en_setup(&ctx, &mut j, 536.0, 393.0);
        en_setup(&ctx, &mut j, 833.0, 393.0);
        assert_eq!(ve(&j), ["Canon", "Rompescudos, Ralentizador"]);
        // No llevan bombas. Y se pueden quedar sin la principal.
        en_setup(&ctx, &mut j, 607.0, 393.0);
        en_setup(&ctx, &mut j, 387.0, 266.0);
        assert_eq!(ve(&j), ["Ninguna", "Rompescudos, Ralentizador"]);
        en_setup(&ctx, &mut j, 512.0, 670.0);
        let escrito = crate::sellado::leer(&carpeta.join("ultrawing.dat")).unwrap();
        assert!(escrito.contains("arma-dagger = Ninguna\n"));
        assert!(escrito.contains("auxiliares-dagger = Rompescudos, Ralentizador\n"));
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn el_boton_del_color_por_defecto_solo_toca_los_colores_de_esa_nave() {
        let (mut j, carpeta) = con_setup("color-defecto", "color-aguijon = verde\n");
        let ctx = egui::Context::default();
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let secciones = crate::ajustes::SECCIONES;
        let enemigos = (secciones.iter()).position(|s| s.nombre == "setup.enemigos");
        let enemigos = enemigos.unwrap();
        let paginas = secciones[enemigos].paginas;
        let pagina = paginas.iter().position(|p| p.nombre == "Red Scorpion");
        j.configurador.ir_a(enemigos, pagina.unwrap(), None);
        let ve = |j: &Juego| {
            [
                "color-red-scorpion",
                "color-disparos-red-scorpion",
                "vision-red-scorpion",
                "color-aguijon",
            ]
            .map(|n| j.configurador.valor(n))
        };
        // Los colores, y una casilla más de vista.
        en_setup(&ctx, &mut j, 646.0, 381.0);
        en_setup(&ctx, &mut j, 672.0, 414.0);
        en_setup(&ctx, &mut j, 819.0, 282.0);
        assert_eq!(ve(&j), ["verde", "azul", "13", "verde"]);
        en_setup(&ctx, &mut j, 793.0, 453.0);
        assert_eq!(ve(&j), ["FF3B30", "FF3B30", "13", "verde"]);
        std::fs::remove_dir_all(carpeta).unwrap();
    }

    #[test]
    fn el_boton_del_color_por_defecto_devuelve_a_una_nave_su_perfil_y_nada_mas() {
        let (mut j, carpeta) = con_setup("color-nave", "color-arrow = verde\n");
        let ctx = egui::Context::default();
        pulsar(&ctx, &mut j, &PORTADA, 3);
        let secciones = crate::ajustes::SECCIONES;
        let naves = (secciones.iter())
            .position(|s| s.nombre == "hangar.naves")
            .unwrap();
        j.configurador.ir_a(naves, 1, None);
        j.configurador.ver_pestana(2);
        let ve = |j: &Juego| {
            [
                "color-claw",
                "color-aristas-claw",
                "ancho-aristas-claw",
                "velocidad-claw",
                "color-arrow",
            ]
            .map(|n| j.configurador.valor(n))
        };
        let antes = ve(&j);
        // El color de la nave, el de sus aristas y su ancho, y también lo que corre.
        en_setup(&ctx, &mut j, 646.0, 281.0);
        en_setup(&ctx, &mut j, 672.0, 314.0);
        en_setup(&ctx, &mut j, 819.0, 347.0);
        en_setup(&ctx, &mut j, 819.0, 116.0);
        let luego = ve(&j);
        assert_eq!(luego[..2], ["verde", "azul"]);
        assert!(luego[2] != antes[2] && luego[3] != antes[3]);
        en_setup(&ctx, &mut j, 793.0, 518.0);
        let ahora = ve(&j);
        assert_eq!(ahora[..3], antes[..3]);
        assert_eq!(ahora[3..], luego[3..]);
        assert_eq!(ahora[4], "verde");
        std::fs::remove_dir_all(carpeta).unwrap();
    }
}
