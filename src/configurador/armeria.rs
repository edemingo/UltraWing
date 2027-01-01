//! Los huecos de las armas en la página de cada nave y de cada enemigo: se rellenan con los iconos, a clics o arrastrándolos.

use super::{AMARILLO, APAGADO, Configurador, Lienzo, SUAVE, fila};
use crate::ajustes::{self, Pagina};
use crate::armas::{ARMAS, AUXILIARES, Arma, Auxiliar, Pieza, Premio};
use crate::caza::{self, Modelo as ModeloDeCaza};
use crate::config::{Clase, Config};
use crate::enemigos::{TIPOS, Tipo};
use crate::fichas::{self, Auxiliares, Ficha, HUECOS, HUECOS_AUXILIARES};
use crate::idioma::{con, t};
use crate::juego::{icono_auxiliar, icono_de, opaco, titular};
use crate::nave::{Modelo, TODOS};
use eframe::egui::{self, Align2, Color32, Order, Rect, Stroke, StrokeKind};

/// De quién son los huecos de una página.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dueno {
    Nave(Modelo),
    Enemigo(Tipo),
    Caza(ModeloDeCaza),
}

impl Dueno {
    /// Los huecos de armas principales. Los de las auxiliares van detrás.
    fn principales(self) -> usize {
        match self {
            Self::Nave(_) => HUECOS,
            Self::Enemigo(tipo) if tipo.con_rafaga() => 2,
            _ => 1,
        }
    }

    fn es_enemigo(self) -> bool {
        !matches!(self, Self::Nave(_))
    }

    /// Lo que tiene de los enemigos, para cambiarlo.
    fn clase(self, config: &mut Config) -> Option<&mut Clase> {
        match self {
            Self::Nave(_) => None,
            Self::Enemigo(tipo) => Some(&mut config.clases[tipo as usize]),
            Self::Caza(modelo) => Some(&mut config.cazas[modelo as usize].clase),
        }
    }

    /// Si se le ponen auxiliares: a las naves, solo con las armas avanzadas.
    fn con_auxiliares(self, config: &Config) -> bool {
        config.armas_avanzadas || self.es_enemigo()
    }

    fn huecos(self, config: &Config) -> usize {
        match self.con_auxiliares(config) {
            true => self.principales() + HUECOS_AUXILIARES,
            false => self.principales(),
        }
    }

    /// La nave de la que son los colores de las armas: la suya o, en los enemigos, la elegida.
    fn ficha(self, config: &Config) -> &Ficha {
        match self {
            Self::Nave(nave) => &config.fichas[nave as usize],
            _ => config.ficha(),
        }
    }

    /// Las que se le pueden poner. Los enemigos no llevan bombas.
    fn piezas(self, config: &Config) -> impl Iterator<Item = Pieza> {
        let con_ellas = self.con_auxiliares(config);
        let vale = move |a: &Arma| !self.es_enemigo() || *a != Arma::Bombas;
        let principales = ARMAS.into_iter().filter(vale).map(Pieza::Principal);
        let auxiliares = AUXILIARES.into_iter().map(Pieza::Auxiliar);
        principales.chain(auxiliares.filter(move |_| con_ellas))
    }

    fn cabe(self, pieza: Pieza, hueco: usize) -> bool {
        matches!(pieza, Pieza::Auxiliar(_)) == (hueco >= self.principales())
    }

    fn auxiliares(self, config: &Config) -> Auxiliares {
        match self {
            Self::Nave(nave) => config.fichas[nave as usize].auxiliares,
            Self::Enemigo(tipo) => config.clases[tipo as usize].auxiliares,
            Self::Caza(modelo) => config.cazas[modelo as usize].clase.auxiliares,
        }
    }

    /// Lo que hay en un hueco.
    fn puesta(self, config: &Config, hueco: usize) -> Option<Pieza> {
        if let Some(i) = hueco.checked_sub(self.principales()) {
            return self.auxiliares(config)[i].map(Pieza::Auxiliar);
        }
        let arma = match self {
            Self::Nave(nave) => config.fichas[nave as usize].principales[hueco],
            Self::Enemigo(tipo) => {
                let suyas = &config.clases[tipo as usize];
                [suyas.principal, suyas.segunda][hueco]
            }
            Self::Caza(modelo) => config.cazas[modelo as usize].clase.principal,
        };
        arma.map(Pieza::Principal)
    }
}

impl Pieza {
    fn nombre(self) -> &'static str {
        match self {
            Self::Principal(arma) => arma.nombre(),
            Self::Auxiliar(cual) => cual.nombre(),
        }
    }

    fn color(self, ficha: &Ficha) -> Color32 {
        opaco(match self {
            Self::Principal(arma) => arma.color(ficha),
            Self::Auxiliar(cual) => cual.color(ficha),
        })
    }

    fn dibujar(self, ui: &egui::Ui, sitio: egui::Pos2, color: Color32, veces: f32) {
        match self {
            Self::Principal(arma) => {
                icono_de(ui.painter(), sitio, Premio::Arma(arma), color, veces);
            }
            Self::Auxiliar(cual) => icono_auxiliar(ui.painter(), sitio, cual, color, veces),
        }
    }

    fn para_que(self) -> &'static str {
        match self {
            Self::Principal(Arma::Normal) => {
                "The all-round weapon. Its bar refills much faster than the others."
            }
            Self::Principal(Arma::Rapida) => {
                "It shoots very fast. The power-ups of each level fill its bar."
            }
            Self::Principal(Arma::Tridente) => {
                "Three shots at once, in a triangle. The power-ups fill its bar."
            }
            Self::Principal(Arma::Canon) => {
                "Slow, but every shot hits very hard. The power-ups fill its bar."
            }
            Self::Principal(Arma::Bombas) => {
                "They fall to the ground and hurt every enemy near. They come back on their own."
            }
            Self::Auxiliar(Auxiliar::Rompescudos) => {
                "The only weapon that wears shields down. It takes no life. It reloads on its own."
            }
            Self::Auxiliar(Auxiliar::Ralentizador) => {
                "It slows down the enemies it hits. It reloads on its own."
            }
        }
    }

    /// Lo que hace en la de un caza o de un tanque bípedo, que tienen su propio ritmo.
    fn para_que_un_caza(self) -> &'static str {
        match self {
            Self::Principal(Arma::Rapida) => "Small, quick shots.",
            Self::Principal(Arma::Canon) => "A single heavy shot.",
            _ => self.para_que_un_enemigo(),
        }
    }

    /// Lo que hace en manos de un enemigo.
    fn para_que_un_enemigo(self) -> &'static str {
        match self {
            Self::Principal(Arma::Rapida) => "It shoots three times faster than the Blaster.",
            Self::Principal(Arma::Tridente) => "Three shots at once, in a triangle.",
            Self::Principal(Arma::Canon) => "Half as fast as the Blaster, but it hits harder.",
            Self::Principal(_) => "One shot each time.",
            Self::Auxiliar(Auxiliar::Rompescudos) => {
                "It only wears your shield down, and it is the one they use while it is up."
            }
            Self::Auxiliar(Auxiliar::Ralentizador) => {
                "It slows you down and takes no life. They use it when your shield is down and, once you are slow, they change to the main weapon."
            }
        }
    }
}

/// Dónde está cada hueco, en el lienzo.
fn sitio(dueno: Dueno, hueco: usize) -> [f32; 4] {
    let x = match hueco.checked_sub(dueno.principales()) {
        Some(i) => 664.0 + i as f32 * 118.0,
        None => 290.0 + hueco as f32 * 118.0,
    };
    [x, 253.0, 110.0, 86.0]
}

/// Y cada pieza en la bandeja.
fn en_bandeja(pieza: Pieza) -> [f32; 4] {
    let (x, ancho) = match pieza {
        Pieza::Principal(arma) => (290.0 + arma as usize as f32 * 72.0, 70.0),
        Pieza::Auxiliar(cual) => (664.0 + cual as usize as f32 * 114.0, 110.0),
    };
    [x, 365.0, ancho, 56.0]
}

/// Donde empiezan las filas de los enemigos, debajo de las pestañas, y las del arma elegida.
const BAJO_LAS_PESTANAS: f32 = 36.0;
const DEL_ARMA: f32 = 460.0;

/// Las pestañas de los enemigos: lo que hacen, y su escudo con sus armas.
const PESTANAS: [&str; 2] = ["Behaviour and colour", "Defence and weapons"];
/// Las de las naves del jugador.
const DE_LAS_NAVES: [&str; 3] = ["Weapons", "Defence", "Flight and colours"];

/// Las de los mechas que lleva.
const DE_LOS_MECHAS: [&str; 3] = ["Weapons", "Defence", "Movement and colours"];

/// Las de cada corbeta.
const DE_LAS_CORBETAS: [&str; 3] = ["Defence and colours", "Weapons", "Turrets"];

fn de_una_corbeta(pagina: &Pagina) -> bool {
    pagina.foto.is_some_and(|f| f.starts_with("corbeta-"))
}

fn trozo(l: Lienzo, [x, y, ancho, alto]: [f32; 4]) -> Rect {
    l.rect(x, y, ancho, alto)
}

/// De quién es una página, si tiene huecos.
fn dueno_de(pagina: &Pagina) -> Option<Dueno> {
    let suyo = (pagina.ajustes.iter()).find(|a| matches!(a.control, ajustes::Control::Armas))?;
    let nave = (TODOS.into_iter()).find(|m| suyo.nombre.ends_with(m.clave()));
    let enemigo = || {
        let tipo = (TIPOS.into_iter()).find(|t| suyo.nombre.ends_with(t.nombre()));
        tipo.map(Dueno::Enemigo)
    };
    let caza = (caza::MODELOS.into_iter()).find(|m| suyo.nombre.ends_with(m.clave()));
    (nave.map(Dueno::Nave))
        .or(caza.map(Dueno::Caza))
        .or_else(enemigo)
}

/// Las pestañas en las que va una página. La de las torres de cohetes no tiene huecos: su arma es la que es.
fn pestanas_de(pagina: &Pagina) -> &'static [&'static str] {
    match dueno_de(pagina) {
        Some(Dueno::Nave(nave)) if nave.mecha().is_some() => &DE_LOS_MECHAS,
        Some(Dueno::Nave(_)) => &DE_LAS_NAVES,
        Some(_) => &PESTANAS,
        None if pagina.foto == Some("lanzacohetes") => &PESTANAS,
        None if de_una_corbeta(pagina) => &DE_LAS_CORBETAS,
        None => &[],
    }
}

impl Configurador {
    /// La pestaña que se ve de una página: al pasar a otra que tiene menos, la última.
    fn pestana_de(&self, pagina: &Pagina) -> usize {
        self.pestana
            .min(pestanas_de(pagina).len().saturating_sub(1))
    }

    /// De quién son los huecos que se ven: solo están en su pestaña.
    fn dueno(&self, pagina: &Pagina) -> Option<Dueno> {
        dueno_de(pagina).filter(|d| self.pestana_de(pagina) == d.es_enemigo() as usize)
    }

    /// Si se ven los modelos de una página: en un enemigo, con lo que hace.
    pub(super) fn con_modelos(&self, pagina: &Pagina) -> bool {
        self.pestana_de(pagina) == 0
    }

    /// Si un ajuste va en la pestaña que se ve.
    fn en_su_pestana(&self, pagina: &Pagina, nombre: &str) -> bool {
        let puesta = self.pestana_de(pagina);
        match dueno_de(pagina) {
            // El ralentizador solo se usa con las armas avanzadas.
            Some(Dueno::Nave(_)) if nombre.starts_with("color-ralentizador") => {
                puesta == 2 && self.config.armas_avanzadas
            }
            Some(Dueno::Nave(_)) => ajustes::pestana_de_nave(nombre) == puesta,
            None if de_una_corbeta(pagina) => ajustes::pestana_de_corbeta(nombre) == puesta,
            _ => pestanas_de(pagina).is_empty() || ajustes::de_combate(nombre) == (puesta == 1),
        }
    }

    /// Las filas de una página: de las armas solo están las del hueco elegido, y en la de un enemigo, las de su
    /// pestaña.
    pub(super) fn filas(&self, pagina: &'static Pagina) -> Vec<(f32, &'static ajustes::Ajuste)> {
        use crate::ajustes::Control::{Armas, Auxiliares, Modelo};
        let suyo = dueno_de(pagina);
        let elegida = self
            .dueno(pagina)
            .and_then(|d| d.puesta(&self.config, self.hueco));
        let baja = match pestanas_de(pagina) {
            [] => 0.0,
            _ => BAJO_LAS_PESTANAS,
        };
        // Con el hueco vacío, encima de su ritmo va la nota que lo dice.
        let nota = matches!(suyo, Some(Dueno::Caza(_))) && elegida.is_none();
        let (mut arriba, mut abajo) = (0, nota as usize);
        (pagina.ajustes.iter())
            .filter(|a| !matches!(a.control, Armas | Auxiliares | Modelo(_)))
            .filter(|a| self.en_su_pestana(pagina, a.nombre))
            .filter_map(|ajuste| {
                let arma = suyo
                    .and_then(|_| ajustes::arma_de(ajuste.nombre))
                    .filter(|_| !ajuste.nombre.starts_with("color-"));
                // El ritmo de un caza va con su arma, sea la que sea.
                let ritmo = matches!(suyo, Some(Dueno::Caza(_)))
                    && ["espera-", "atacantes"]
                        .iter()
                        .any(|n| ajuste.nombre.starts_with(n));
                // Los de la ráfaga de un tanque, con la suya.
                let de_rafaga = (ajuste.nombre.contains("rafaga-"))
                    .then(|| elegida.is_some() && self.hueco == 1);
                if let Some(se_ve) = de_rafaga {
                    return se_ve.then(|| {
                        abajo += 1;
                        (DEL_ARMA + (abajo - 1) as f32 * super::ALTO, ajuste)
                    });
                }
                if arma.is_none() && !ritmo {
                    arriba += 1;
                    return Some((fila(arriba - 1) + baja, ajuste));
                }
                (ritmo || elegida == arma).then(|| {
                    abajo += 1;
                    (DEL_ARMA + (abajo - 1) as f32 * super::ALTO, ajuste)
                })
            })
            .collect()
    }

    fn pestanas(&mut self, ui: &egui::Ui, l: Lienzo, pagina: &Pagina) {
        let puesta = self.pestana_de(pagina);
        let suyas = pestanas_de(pagina);
        // Caben en el ancho de las filas: a su derecha va la foto.
        let (ancho, letra) = match suyas.len() {
            0..=2 => (206.0, 14.0),
            3 => (198.0, 14.0),
            _ => (147.0, 11.5),
        };
        for (i, nombre) in suyas.iter().enumerate() {
            let zona = l.rect(290.0 + i as f32 * (ancho + 6.0), 62.0, ancho, 29.0);
            if l.boton_de(ui, zona, nombre, puesta == i, letra) {
                (self.pestana, self.mirado) = (i, None);
                self.mensaje.clear();
            }
        }
    }

    /// Los huecos, las armas que se pueden poner y el nombre de la que se está mirando.
    pub(super) fn armeria(&mut self, ui: &egui::Ui, l: Lienzo, pagina: &'static Pagina) {
        self.apuntada = None;
        self.pestanas(ui, l, pagina);
        let Some(dueno) = self.dueno(pagina) else {
            return;
        };
        self.hueco = self.hueco.min(dueno.huecos(&self.config) - 1);
        // En las naves, con la tecla que las va pasando.
        let [principales, auxiliares] = match dueno {
            Dueno::Nave(_) => [
                format!("{} · {}", t("Main weapons"), crate::juego::TECLA_ARMAS),
                format!("{} · {}", t("Auxiliaries"), crate::juego::TECLA_AUXILIARES),
            ],
            _ => {
                let suya = match dueno.principales() {
                    1 => "Main weapon",
                    _ => "Main weapon and burst",
                };
                [suya, "Auxiliaries"].map(|n| t(n).to_owned())
            }
        };
        l.escribe(ui, (290.0, 241.0), 14.0, Color32::WHITE, &principales);
        if dueno.con_auxiliares(&self.config) {
            l.escribe(ui, (664.0, 241.0), 14.0, Color32::WHITE, &auxiliares);
        }
        for hueco in 0..dueno.huecos(&self.config) {
            self.hueco_de(ui, l, dueno, hueco);
        }
        let como = t("Click on a weapon, or drag it to a slot");
        l.escribe(ui, (290.0, 352.0), 13.0, SUAVE, como);
        for pieza in dueno.piezas(&self.config).collect::<Vec<_>>() {
            self.de_la_bandeja(ui, l, dueno, pieza);
        }
        self.soltar(ui, l, dueno);

        // De la elegida, su nombre: debajo van sus números.
        let elegida = dueno.puesta(&self.config, self.hueco);
        let titulo = match elegida {
            Some(pieza) => {
                let color = pieza.color(dueno.ficha(&self.config));
                pieza.dibujar(ui, l.punto(305.0, 441.0), color, l.escala);
                t(pieza.nombre())
            }
            None => t("Empty slot"),
        };
        ui.painter().text(
            l.punto(330.0, 441.0),
            Align2::LEFT_CENTER,
            titulo,
            titular(18.0 * l.escala),
            Color32::WHITE,
        );
        let nota = match elegida {
            None => t("Choose a weapon above to fill it."),
            _ => return,
        };
        l.escribe(ui, (298.0, 476.0), 15.0, SUAVE, nota);
    }

    fn hueco_de(&mut self, ui: &egui::Ui, l: Lienzo, dueno: Dueno, hueco: usize) {
        let [x, y, ancho, alto] = sitio(dueno, hueco);
        let zona = trozo(l, sitio(dueno, hueco));
        let pieza = dueno.puesta(&self.config, hueco);
        let auxiliar = hueco.checked_sub(dueno.principales());
        let tecla = match (dueno, auxiliar) {
            // El orden en el que se van pasando.
            (Dueno::Nave(_), auxiliar) => (auxiliar.unwrap_or(hueco) + 1).to_string(),
            (_, None) if dueno.principales() == 1 => String::new(),
            (_, None) => t(["Main", "Burst"][hueco]).to_owned(),
            (_, Some(i)) => t(["First", "Second"][i]).to_owned(),
        };
        let nombre = pieza.map_or(t("Empty slot"), |p| t(p.nombre()));
        let r = l.toca(ui, zona, ("hueco", hueco), &format!("{tecla}: {nombre}"));
        if r.clicked() {
            (self.hueco, self.mirado) = (hueco, None);
            self.mensaje.clear();
        }
        if r.drag_started() {
            self.arrastrada = pieza;
        }
        if r.hovered() {
            self.apuntada = pieza;
        }
        let encima = ui.rect_contains_pointer(zona);
        let destino = (self.arrastrada).is_some_and(|p| dueno.cabe(p, hueco) && encima);
        let elegido = self.hueco == hueco;
        // Los de las auxiliares, del color de la que llevan: no son como los otros.
        let color = match (auxiliar, pieza) {
            (Some(_), Some(pieza)) => pieza.color(dueno.ficha(&self.config)),
            (Some(_), None) => {
                Pieza::Auxiliar(Auxiliar::Ralentizador).color(dueno.ficha(&self.config))
            }
            _ => l.verde,
        };
        let (fondo, borde) = match (destino || elegido, encima || r.has_focus()) {
            (true, _) => (
                color.gamma_multiply(0.18),
                Stroke::new(3.0 * l.escala, color),
            ),
            (_, true) => (
                color.gamma_multiply(0.07),
                Stroke::new(2.0 * l.escala, color),
            ),
            _ => {
                let raya = if auxiliar.is_some() && pieza.is_some() {
                    color
                } else {
                    APAGADO
                };
                (
                    Color32::from_black_alpha(160),
                    Stroke::new(2.0 * l.escala, raya),
                )
            }
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, fondo);
        pintor.rect_stroke(zona, 0.0, borde, StrokeKind::Inside);
        l.escribe(ui, (x + 8.0, y + 14.0), 12.5, SUAVE, &tecla);
        let medio = x + ancho / 2.0;
        let antes = dueno.puesta(&self.guardada, hueco);
        let letras = match (pieza == antes, pieza) {
            (false, _) => AMARILLO,
            (_, Some(_)) => Color32::WHITE,
            _ => SUAVE,
        };
        let pie = l.punto(medio, y + alto - 12.0);
        pintor.text(pie, Align2::CENTER_CENTER, nombre, l.letra(13.0), letras);
        let centro = l.punto(medio, y + 44.0);
        let Some(pieza) = pieza else {
            let raya = Stroke::new(2.5 * l.escala, APAGADO);
            for hacia in [egui::vec2(9.0, 0.0), egui::vec2(0.0, 9.0)] {
                let hacia = hacia * l.escala;
                pintor.line_segment([centro - hacia, centro + hacia], raya);
            }
            return;
        };
        pieza.dibujar(
            ui,
            centro,
            pieza.color(dueno.ficha(&self.config)),
            1.35 * l.escala,
        );
        // La cruz que lo vacía.
        let cruz = l.rect(x + ancho - 23.0, y + 3.0, 20.0, 20.0);
        let r = l.toca(
            ui,
            cruz,
            ("vaciar", hueco),
            &format!("{} {nombre}", t("Remove")),
        );
        let tinta = match r.hovered() || r.has_focus() {
            true => Color32::WHITE,
            false => Color32::from_gray(130),
        };
        let (c, d) = (cruz.center(), 5.0 * l.escala);
        for lado in [-d, d] {
            let hacia = egui::vec2(d, lado);
            ui.painter()
                .line_segment([c - hacia, c + hacia], Stroke::new(2.0 * l.escala, tinta));
        }
        if r.clicked() {
            self.vaciar(dueno, hueco);
        }
    }

    fn de_la_bandeja(&mut self, ui: &egui::Ui, l: Lienzo, dueno: Dueno, pieza: Pieza) {
        let [x, y, ancho, alto] = en_bandeja(pieza);
        let zona = trozo(l, en_bandeja(pieza));
        let r = l.toca(ui, zona, ("pieza", pieza.nombre()), t(pieza.nombre()));
        let donde =
            (0..dueno.huecos(&self.config)).find(|h| dueno.puesta(&self.config, *h) == Some(pieza));
        let encendida = r.hovered() || r.has_focus();
        if r.hovered() {
            self.apuntada = Some(pieza);
        }
        let color = pieza.color(dueno.ficha(&self.config));
        // Las que ya están puestas, apagadas y con el número de su hueco.
        let (tinta, letras) = match donde {
            Some(_) => (color.gamma_multiply(0.38), Color32::from_gray(120)),
            None => (color, Color32::WHITE),
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, Color32::from_black_alpha(190));
        let borde = Stroke::new(1.5 * l.escala, if encendida { l.verde } else { APAGADO });
        pintor.rect_stroke(zona, 0.0, borde, StrokeKind::Inside);
        let medio = x + ancho / 2.0;
        pieza.dibujar(ui, l.punto(medio, y + 25.0), tinta, 0.9 * l.escala);
        let pie = l.punto(medio, y + alto - 11.0);
        let nombre = t(pieza.nombre());
        pintor.text(pie, Align2::CENTER_CENTER, nombre, l.letra(11.0), letras);
        if let Some(hueco) = donde {
            let marca = l.rect(x + ancho - 21.0, y + 4.0, 17.0, 16.0);
            pintor.rect_filled(marca, 0.0, l.verde);
            let principales = dueno.principales();
            let letra = l.letra(12.5);
            let c = marca.center();
            if hueco < principales && principales == 1 {
                let puntos = [(-4.0, 0.0), (-1.0, 3.5), (4.5, -3.5)];
                let puntos = puntos.map(|(x, y)| c + egui::vec2(x, y) * l.escala);
                let raya = Stroke::new(2.0 * l.escala, Color32::BLACK);
                pintor.add(egui::Shape::line(puntos.to_vec(), raya));
            } else {
                // Las auxiliares se cuentan aparte.
                let numero = hueco.checked_sub(principales).unwrap_or(hueco) + 1;
                pintor.text(c, Align2::CENTER_CENTER, numero, letra, Color32::BLACK);
            }
        }
        if r.drag_started() {
            self.arrastrada = Some(pieza);
        }
        if r.clicked() {
            match donde {
                Some(hueco) => (self.hueco, self.mirado) = (hueco, None),
                None => {
                    // Al elegido o, si es de las otras, al primero vacío.
                    let suyos =
                        || (0..dueno.huecos(&self.config)).filter(|h| dueno.cabe(pieza, *h));
                    let vacio = || suyos().find(|h| dueno.puesta(&self.config, *h).is_none());
                    let hueco = (Some(self.hueco).filter(|h| dueno.cabe(pieza, *h)))
                        .or_else(vacio)
                        .or_else(|| suyos().next_back());
                    if let Some(hueco) = hueco {
                        self.colocar(dueno, hueco, pieza);
                    }
                }
            }
        }
    }

    /// La que se arrastra va con el ratón, y al soltarla cae en el hueco que tenga debajo.
    fn soltar(&mut self, ui: &egui::Ui, l: Lienzo, dueno: Dueno) {
        let Some(pieza) = self.arrastrada else {
            return;
        };
        self.apuntada = Some(pieza);
        let (raton, apretado) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        if !apretado {
            self.arrastrada = None;
            let debajo = (0..dueno.huecos(&self.config))
                .find(|h| raton.is_some_and(|p| trozo(l, sitio(dueno, *h)).contains(p)))
                .filter(|h| dueno.cabe(pieza, *h));
            if let Some(hueco) = debajo {
                self.colocar(dueno, hueco, pieza);
            }
            ui.ctx().request_repaint();
            return;
        }
        let Some(raton) = raton else {
            return;
        };
        ui.set_cursor_icon(egui::CursorIcon::Grabbing);
        let id = ui.scope_id().with("arrastrada");
        let encima = (ui.ctx()).layer_painter(egui::LayerId::new(Order::Tooltip, id));
        let zona = Rect::from_center_size(raton, egui::vec2(74.0, 52.0) * l.escala);
        let color = pieza.color(dueno.ficha(&self.config));
        encima.rect_filled(zona, 0.0, Color32::from_black_alpha(225));
        let borde = Stroke::new(2.0 * l.escala, color);
        encima.rect_stroke(zona, 0.0, borde, StrokeKind::Inside);
        match pieza {
            Pieza::Principal(arma) => {
                icono_de(&encima, raton, Premio::Arma(arma), color, 1.1 * l.escala);
            }
            Pieza::Auxiliar(cual) => {
                icono_auxiliar(&encima, raton, cual, color, 1.1 * l.escala);
            }
        }
    }

    fn colocar(&mut self, dueno: Dueno, hueco: usize, pieza: Pieza) {
        match (pieza, dueno) {
            (Pieza::Auxiliar(cual), _) => {
                let huecos = dueno.auxiliares(&self.config);
                let i = hueco - dueno.principales();
                self.poner_auxiliares(dueno, hueco, fichas::colocar(huecos, i, cual));
            }
            (Pieza::Principal(arma), Dueno::Nave(nave)) => {
                let huecos = self.config.fichas[nave as usize].principales;
                self.poner_armas(nave, hueco, fichas::colocar(huecos, hueco, arma));
            }
            (Pieza::Principal(arma), _) => self.poner_principal(dueno, hueco, Some(arma)),
        }
    }

    fn vaciar(&mut self, dueno: Dueno, hueco: usize) {
        if let Some(i) = hueco.checked_sub(dueno.principales()) {
            let mut huecos = dueno.auxiliares(&self.config);
            huecos[i] = None;
            self.poner_auxiliares(dueno, hueco, huecos);
            return;
        }
        match dueno {
            Dueno::Nave(nave) => {
                let mut huecos = self.config.fichas[nave as usize].principales;
                huecos[hueco] = None;
                self.poner_armas(nave, hueco, huecos);
            }
            _ => self.poner_principal(dueno, hueco, None),
        }
    }

    fn poner_auxiliares(&mut self, dueno: Dueno, hueco: usize, huecos: Auxiliares) {
        if let Dueno::Nave(nave) = dueno {
            self.config.fichas[nave as usize].auxiliares = huecos;
        } else if let Some(clase) = dueno.clase(&mut self.config) {
            clase.auxiliares = huecos;
        }
        self.elegir_hueco(hueco);
    }

    fn poner_principal(&mut self, dueno: Dueno, hueco: usize, arma: Option<Arma>) {
        if let Some(clase) = dueno.clase(&mut self.config) {
            // La misma no va en los dos.
            let suyas = fichas::colocar_o_quitar([clase.principal, clase.segunda], hueco, arma);
            [clase.principal, clase.segunda] = suyas;
        }
        self.elegir_hueco(hueco);
    }

    fn elegir_hueco(&mut self, hueco: usize) {
        (self.hueco, self.mirado) = (hueco, None);
        self.mensaje.clear();
    }

    /// Cambia los huecos, si le queda alguna arma.
    fn poner_armas(&mut self, nave: Modelo, hueco: usize, huecos: [Option<Arma>; HUECOS]) {
        if huecos != [None; HUECOS] {
            self.config.fichas[nave as usize].principales = huecos;
            self.elegir_hueco(hueco);
        } else {
            self.mensaje = t("Leave at least one weapon").into();
        }
    }

    /// Lo que se explica a la derecha: la pieza que se señala o, si no se señala nada más, la del hueco.
    pub(super) fn de_la_armeria(&self, pagina: &'static Pagina) -> Option<(String, Vec<String>)> {
        let dueno = self.dueno(pagina)?;
        if self.mirado.is_some() && self.apuntada.is_none() {
            return None;
        }
        let como = t("Click on it or drag it to a slot. Each weapon, only once.").to_owned();
        let serie = Config::default();
        let suyas = (0..dueno.huecos(&self.config))
            .filter_map(|h| dueno.puesta(&serie, h))
            .map(|p| t(p.nombre()))
            .collect::<Vec<_>>();
        let de_serie = con("Default: {}.", &[&suyas.join(", ")]);
        let pieza = self
            .apuntada
            .or_else(|| dueno.puesta(&self.config, self.hueco));
        let titulo = pieza.map_or(t("Empty slot"), |p| t(p.nombre())).to_owned();
        let mut lineas = Vec::new();
        match dueno {
            Dueno::Nave(_) => {
                lineas.extend(pieza.map(|p| t(p.para_que()).to_owned()));
                lineas.push(como);
            }
            _ => {
                let para_que = match dueno {
                    Dueno::Caza(_) => Pieza::para_que_un_caza,
                    Dueno::Enemigo(tipo) if tipo.con_rafaga() => Pieza::para_que_un_caza,
                    _ => Pieza::para_que_un_enemigo,
                };
                lineas.extend(pieza.map(|p| t(para_que(p)).to_owned()));
                lineas.push(
                    t("Each shot is from a single weapon: having more doesn't make them shoot more.")
                        .to_owned(),
                );
            }
        }
        lineas.push(de_serie);
        Some((titulo, lineas))
    }

    /// Enseña una de las pestañas de los enemigos.
    #[cfg(test)]
    pub fn ver_pestana(&mut self, pestana: usize) {
        self.pestana = pestana;
    }

    /// Las auxiliares de una nave y las armas de un enemigo, como van en el fichero.
    #[cfg(test)]
    pub fn valor(&self, nombre: &str) -> String {
        ajustes::valor(&self.config, nombre)
    }

    /// Enseña un hueco, con la pieza de la bandeja que haya en ese puesto como si se señalara.
    #[cfg(test)]
    pub fn ver_hueco(&mut self, hueco: usize) {
        (self.hueco, self.mirado) = (hueco, None);
    }

    /// Los huecos de una nave, como van en el fichero.
    #[cfg(test)]
    pub fn huecos(&self, nave: Modelo) -> String {
        crate::fichas::escribir_armas(&self.config.fichas[nave as usize].principales)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todas_las_piezas_tienen_su_explicacion_en_espanol() {
        let config = Config {
            armas_avanzadas: true,
            ..Default::default()
        };
        for dueno in [Dueno::Nave(Modelo::Arrow), Dueno::Enemigo(Tipo::Mecha)] {
            for pieza in dueno.piezas(&config) {
                for texto in [
                    pieza.para_que(),
                    pieza.para_que_un_enemigo(),
                    pieza.para_que_un_caza(),
                ] {
                    assert!(crate::idioma::es_igual(texto).is_some(), "{texto}");
                }
            }
        }
    }

    #[test]
    fn sin_las_armas_avanzadas_solo_los_enemigos_llevan_auxiliares() {
        let config = Config::default();
        assert!(!config.armas_avanzadas);
        for (dueno, huecos, auxiliares) in [
            (Dueno::Nave(Modelo::Arrow), HUECOS, 0),
            (Dueno::Enemigo(Tipo::Mecha), 1 + HUECOS_AUXILIARES, 2),
        ] {
            assert_eq!(dueno.huecos(&config), huecos);
            let suyas = (dueno.piezas(&config)).filter(|p| matches!(p, Pieza::Auxiliar(_)));
            assert_eq!(suyas.count(), auxiliares);
        }
    }

    #[test]
    fn los_huecos_y_la_bandeja_no_se_pisan() {
        let config = Config {
            armas_avanzadas: true,
            ..Default::default()
        };
        for dueno in [Dueno::Nave(Modelo::Arrow), Dueno::Enemigo(Tipo::Mecha)] {
            let huecos = (0..dueno.huecos(&config)).map(|h| sitio(dueno, h));
            let sitios: Vec<_> = huecos
                .chain(dueno.piezas(&config).map(en_bandeja))
                .collect();
            for (i, [x, y, ancho, alto]) in sitios.iter().enumerate() {
                assert!(*x >= 290.0 && x + ancho <= 900.0 && *y > fila(5) && y + alto < 430.0);
                for [x2, y2, ancho2, alto2] in &sitios[..i] {
                    let aparte = x2 + ancho2 <= *x
                        || x + ancho <= *x2
                        || y2 + alto2 <= *y
                        || y + alto <= *y2;
                    assert!(aparte, "{i}");
                }
            }
        }
    }

    #[test]
    fn las_filas_de_cada_pagina_caben_encima_y_debajo_de_los_huecos() {
        let mut c = Configurador::new(std::env::temp_dir(), String::new()).unwrap();
        c.config.armas_avanzadas = true;
        let paginas = (ajustes::SECCIONES.iter()).flat_map(|s| s.paginas);
        for pagina in paginas {
            let Some(dueno) = dueno_de(pagina) else {
                continue;
            };
            for pestana in 0..pestanas_de(pagina).len() {
                c.pestana = pestana;
                if c.dueno(pagina).is_none() {
                    // Encima de los modelos o, en las naves, del botón de los colores.
                    let hasta = if dueno.es_enemigo() { 499.0 } else { 600.0 };
                    let filas = c.filas(pagina);
                    assert!(filas.iter().all(|(y, _)| y + super::super::ALTO <= hasta));
                    assert!(filas.len() > 3);
                    continue;
                }
                for hueco in 0..dueno.huecos(&c.config) {
                    c.hueco = hueco;
                    let filas = c.filas(pagina);
                    let [arriba, abajo]: [Vec<f32>; 2] = [true, false].map(|a| {
                        let suyas = filas.iter().map(|(y, _)| *y);
                        suyas.filter(|y| (*y < DEL_ARMA) == a).collect()
                    });
                    let menos = if dueno.es_enemigo() { 4 } else { 2 };
                    assert!(arriba.len() >= menos, "{}", pagina.nombre);
                    assert!(arriba.iter().all(|y| y + super::super::ALTO <= 233.0));
                    assert!(abajo.iter().all(|y| y + super::super::ALTO <= 612.0));
                }
            }
        }
    }
}
