//! Los huecos de las armas en la página de cada nave: se rellenan con los iconos, a clics o arrastrándolos.

use super::{AMARILLO, APAGADO, Configurador, Lienzo, SUAVE, fila};
use crate::ajustes::{self, Pagina};
use crate::armas::{ARMAS, AUXILIARES, Arma, Auxiliar, Premio};
use crate::config::Config;
use crate::fichas::{Ficha, HUECOS, se_recarga};
use crate::idioma::{con, t};
use crate::juego::{icono_auxiliar, icono_de, opaco, titular};
use crate::nave::{MODELOS, Modelo};
use eframe::egui::{self, Align2, Color32, Order, Rect, Stroke, StrokeKind};

/// Lo que se pone en un hueco.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    Principal(Arma),
    Auxiliar(Auxiliar),
}

/// El hueco de la auxiliar va detrás de los de las principales.
const AUXILIAR: usize = HUECOS;

impl Pieza {
    fn nombre(self) -> &'static str {
        match self {
            Self::Principal(arma) => arma.nombre(),
            Self::Auxiliar(cual) => cual.nombre(),
        }
    }

    fn color(self, config: &Config) -> Color32 {
        opaco(match self {
            Self::Principal(arma) => arma.color(config),
            Self::Auxiliar(cual) => cual.color(config),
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

    fn cabe_en(self, hueco: usize) -> bool {
        matches!(self, Self::Auxiliar(_)) == (hueco == AUXILIAR)
    }

    fn para_que(self) -> &'static str {
        match self {
            Self::Principal(Arma::Normal) => {
                "It never runs out: it uses the energy bar, which refills on its own."
            }
            Self::Principal(Arma::Rapida) => {
                "It shoots very fast. The power-ups of each level bring more ammo."
            }
            Self::Principal(Arma::Tridente) => {
                "Three shots at once, in a triangle. The power-ups bring more ammo."
            }
            Self::Principal(Arma::Canon) => {
                "Slow, but every shot hits very hard. The power-ups bring more ammo."
            }
            Self::Principal(Arma::Bombas) => {
                "They fall to the ground and hurt every enemy near. They come back on their own."
            }
            Self::Auxiliar(Auxiliar::Ralentizador) => {
                "It slows down the enemies it hits. It is fired with the right button, without putting the others away."
            }
        }
    }
}

/// Lo que hay en un hueco de una nave.
fn puesta(ficha: &Ficha, hueco: usize) -> Option<Pieza> {
    match hueco {
        AUXILIAR => ficha.auxiliar.map(Pieza::Auxiliar),
        _ => ficha.principales[hueco].map(Pieza::Principal),
    }
}

/// Dónde está cada hueco, en el lienzo.
fn sitio(hueco: usize) -> [f32; 4] {
    match hueco {
        AUXILIAR => [740.0, 196.0, 160.0, 96.0],
        _ => [290.0 + hueco as f32 * 142.0, 196.0, 132.0, 96.0],
    }
}

/// Y cada pieza en la bandeja.
fn en_bandeja(pieza: Pieza) -> [f32; 4] {
    let x = match pieza {
        Pieza::Principal(arma) => 290.0 + arma as usize as f32 * 88.0,
        Pieza::Auxiliar(cual) => 740.0 + cual as usize as f32 * 88.0,
    };
    [x, 328.0, 82.0, 62.0]
}

fn trozo(l: Lienzo, [x, y, ancho, alto]: [f32; 4]) -> Rect {
    l.rect(x, y, ancho, alto)
}

/// La nave de una página, si es de una.
fn nave_de(pagina: &Pagina) -> Option<Modelo> {
    let nombre = (pagina.ajustes.iter()).find(|a| matches!(a.control, ajustes::Control::Armas))?;
    (MODELOS.into_iter()).find(|m| nombre.nombre.ends_with(m.clave()))
}

impl Configurador {
    /// Las filas de una página: si es la de una nave, de las armas solo están las del hueco elegido.
    pub(super) fn filas(&self, pagina: &'static Pagina) -> Vec<(f32, &'static ajustes::Ajuste)> {
        use crate::ajustes::Control::{Armas, Auxiliar, Modelo};
        let elegida = nave_de(pagina).map(|n| puesta(&self.config.fichas[n as usize], self.hueco));
        let (mut arriba, mut abajo) = (0, 0);
        (pagina.ajustes.iter())
            .filter(|a| !matches!(a.control, Armas | Auxiliar | Modelo(_)))
            .filter_map(|ajuste| {
                let arma = elegida.and_then(|e| Some((e, ajustes::arma_de(ajuste.nombre)?)));
                let Some((elegida, suya)) = arma else {
                    arriba += 1;
                    return Some((fila(arriba - 1), ajuste));
                };
                (elegida == Some(Pieza::Principal(suya))).then(|| {
                    abajo += 1;
                    (438.0 + (abajo - 1) as f32 * super::ALTO, ajuste)
                })
            })
            .collect()
    }

    /// Los huecos, las armas que se pueden poner y el nombre de la que se está mirando.
    pub(super) fn armeria(&mut self, ui: &egui::Ui, l: Lienzo, pagina: &'static Pagina) {
        let Some(nave) = nave_de(pagina) else {
            return;
        };
        self.apuntada = None;
        l.escribe(ui, (290.0, 180.0), 15.0, Color32::WHITE, t("Main weapons"));
        l.escribe(ui, (740.0, 180.0), 15.0, Color32::WHITE, t("Auxiliary"));
        for hueco in 0..=AUXILIAR {
            self.hueco_de(ui, l, nave, hueco);
        }
        let como = t("Click on a weapon, or drag it to a slot");
        l.escribe(ui, (290.0, 311.0), 13.0, SUAVE, como);
        for arma in ARMAS {
            self.de_la_bandeja(ui, l, nave, Pieza::Principal(arma));
        }
        for cual in AUXILIARES {
            self.de_la_bandeja(ui, l, nave, Pieza::Auxiliar(cual));
        }
        self.soltar(ui, l, nave);

        // De la elegida, su nombre: debajo van sus números.
        let elegida = puesta(&self.config.fichas[nave as usize], self.hueco);
        let titulo = match elegida {
            Some(pieza) => {
                pieza.dibujar(
                    ui,
                    l.punto(305.0, 418.0),
                    pieza.color(&self.config),
                    l.escala,
                );
                t(pieza.nombre())
            }
            None => t("Empty slot"),
        };
        ui.painter().text(
            l.punto(330.0, 418.0),
            Align2::LEFT_CENTER,
            titulo,
            titular(18.0 * l.escala),
            Color32::WHITE,
        );
        let nota = match elegida {
            Some(Pieza::Auxiliar(_)) => {
                t("Its numbers are the same for every ship: ALL SHIPS › Slowdown.")
            }
            None => t("Choose a weapon above to fill it."),
            _ => return,
        };
        l.escribe(ui, (298.0, 454.0), 15.0, SUAVE, nota);
    }

    fn hueco_de(&mut self, ui: &egui::Ui, l: Lienzo, nave: Modelo, hueco: usize) {
        let [x, y, ancho, alto] = sitio(hueco);
        let zona = trozo(l, sitio(hueco));
        let pieza = puesta(&self.config.fichas[nave as usize], hueco);
        let tecla = match hueco {
            AUXILIAR => t("Right button").to_owned(),
            _ => (hueco + 1).to_string(),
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
        let destino = (self.arrastrada).is_some_and(|p| p.cabe_en(hueco) && encima);
        let elegido = self.hueco == hueco;
        let color = match hueco {
            AUXILIAR => Pieza::Auxiliar(AUXILIARES[0]).color(&self.config),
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
            // El de la auxiliar, siempre de su color: no es como los otros.
            _ => {
                let raya = if hueco == AUXILIAR { color } else { APAGADO };
                (
                    Color32::from_black_alpha(160),
                    Stroke::new(2.0 * l.escala, raya),
                )
            }
        };
        let pintor = ui.painter();
        pintor.rect_filled(zona, 0.0, fondo);
        pintor.rect_stroke(zona, 0.0, borde, StrokeKind::Inside);
        l.escribe(ui, (x + 10.0, y + 15.0), 14.0, SUAVE, &tecla);
        let medio = x + ancho / 2.0;
        let antes = puesta(&self.guardada.fichas[nave as usize], hueco);
        let letras = match (pieza == antes, pieza) {
            (false, _) => AMARILLO,
            (_, Some(_)) => Color32::WHITE,
            _ => SUAVE,
        };
        let pie = l.punto(medio, y + alto - 14.0);
        pintor.text(pie, Align2::CENTER_CENTER, nombre, l.letra(14.0), letras);
        let centro = l.punto(medio, y + 46.0);
        let Some(pieza) = pieza else {
            let raya = Stroke::new(2.5 * l.escala, APAGADO);
            for hacia in [egui::vec2(9.0, 0.0), egui::vec2(0.0, 9.0)] {
                let hacia = hacia * l.escala;
                pintor.line_segment([centro - hacia, centro + hacia], raya);
            }
            return;
        };
        pieza.dibujar(ui, centro, pieza.color(&self.config), 1.55 * l.escala);
        // La cruz que lo vacía.
        let cruz = l.rect(x + ancho - 26.0, y + 4.0, 22.0, 22.0);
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
            self.vaciar(nave, hueco);
        }
    }

    fn de_la_bandeja(&mut self, ui: &egui::Ui, l: Lienzo, nave: Modelo, pieza: Pieza) {
        let [x, y, ancho, alto] = en_bandeja(pieza);
        let zona = trozo(l, en_bandeja(pieza));
        let r = l.toca(ui, zona, ("pieza", pieza.nombre()), t(pieza.nombre()));
        let ficha = &self.config.fichas[nave as usize];
        let donde = (0..=AUXILIAR).find(|h| puesta(ficha, *h) == Some(pieza));
        let encendida = r.hovered() || r.has_focus();
        if r.hovered() {
            self.apuntada = Some(pieza);
        }
        let color = pieza.color(&self.config);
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
        pintor.text(pie, Align2::CENTER_CENTER, nombre, l.letra(12.0), letras);
        if let Some(hueco) = donde {
            let marca = l.rect(x + ancho - 21.0, y + 4.0, 17.0, 16.0);
            pintor.rect_filled(marca, 0.0, l.verde);
            if hueco == AUXILIAR {
                let c = marca.center();
                let puntos = [(-4.0, 0.0), (-1.0, 3.5), (4.5, -3.5)];
                let puntos = puntos.map(|(x, y)| c + egui::vec2(x, y) * l.escala);
                let raya = Stroke::new(2.0 * l.escala, Color32::BLACK);
                pintor.add(egui::Shape::line(puntos.to_vec(), raya));
            } else {
                let letra = l.letra(12.5);
                let c = marca.center();
                pintor.text(c, Align2::CENTER_CENTER, hueco + 1, letra, Color32::BLACK);
            }
        }
        if r.drag_started() {
            self.arrastrada = Some(pieza);
        }
        if r.clicked() {
            match donde {
                Some(hueco) => (self.hueco, self.mirado) = (hueco, None),
                None => {
                    let hueco = match pieza {
                        Pieza::Auxiliar(_) => AUXILIAR,
                        // Con la auxiliar elegida, al primero vacío.
                        _ if self.hueco == AUXILIAR => {
                            let vacio = ficha.principales.iter().position(Option::is_none);
                            vacio.unwrap_or(HUECOS - 1)
                        }
                        _ => self.hueco,
                    };
                    self.colocar(nave, hueco, pieza);
                }
            }
        }
    }

    /// La que se arrastra va con el ratón, y al soltarla cae en el hueco que tenga debajo.
    fn soltar(&mut self, ui: &egui::Ui, l: Lienzo, nave: Modelo) {
        let Some(pieza) = self.arrastrada else {
            return;
        };
        self.apuntada = Some(pieza);
        let (raton, apretado) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        if !apretado {
            self.arrastrada = None;
            let debajo = (0..=AUXILIAR)
                .find(|h| raton.is_some_and(|p| trozo(l, sitio(*h)).contains(p)))
                .filter(|h| pieza.cabe_en(*h));
            if let Some(hueco) = debajo {
                self.colocar(nave, hueco, pieza);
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
        let color = pieza.color(&self.config);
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

    fn colocar(&mut self, nave: Modelo, hueco: usize, pieza: Pieza) {
        let huecos = match pieza {
            Pieza::Principal(arma) => self.config.fichas[nave as usize].colocar(hueco, arma),
            Pieza::Auxiliar(cual) => {
                self.config.fichas[nave as usize].auxiliar = Some(cual);
                (self.hueco, self.mirado) = (AUXILIAR, None);
                self.mensaje.clear();
                return;
            }
        };
        self.poner_armas(nave, hueco, huecos);
    }

    fn vaciar(&mut self, nave: Modelo, hueco: usize) {
        let ficha = &mut self.config.fichas[nave as usize];
        if hueco == AUXILIAR {
            ficha.auxiliar = None;
            (self.hueco, self.mirado) = (AUXILIAR, None);
            self.mensaje.clear();
            return;
        }
        let mut huecos = ficha.principales;
        huecos[hueco] = None;
        self.poner_armas(nave, hueco, huecos);
    }

    /// Cambia los huecos, si le queda algo que se recargue solo.
    fn poner_armas(&mut self, nave: Modelo, hueco: usize, huecos: [Option<Arma>; HUECOS]) {
        if huecos.into_iter().flatten().any(se_recarga) {
            self.config.fichas[nave as usize].principales = huecos;
            (self.hueco, self.mirado) = (hueco, None);
            self.mensaje.clear();
        } else {
            self.mensaje = t("Keep the Blaster or the Bombs: they are the ones that reload").into();
        }
    }

    /// Lo que se explica a la derecha: la pieza que se señala o, si no se señala nada más, la del hueco.
    pub(super) fn de_la_armeria(&self, pagina: &'static Pagina) -> Option<(String, Vec<String>)> {
        let nave = nave_de(pagina)?;
        if self.mirado.is_some() && self.apuntada.is_none() {
            return None;
        }
        let ficha = &self.config.fichas[nave as usize];
        let serie = Ficha::de_fabrica(nave);
        let como = t("Click on it or drag it to a slot. Each weapon, only once.");
        let suyas = serie
            .llevadas()
            .iter()
            .map(|a| t(a.nombre()))
            .collect::<Vec<_>>();
        let de_serie = con("Default: {}.", &[&suyas.join(", ")]);
        Some(match self.apuntada.or_else(|| puesta(ficha, self.hueco)) {
            Some(p @ Pieza::Auxiliar(_)) => (t(p.nombre()).into(), vec![t(p.para_que()).into()]),
            Some(p) => {
                let lineas = vec![t(p.para_que()).into(), como.into(), de_serie];
                (t(p.nombre()).into(), lineas)
            }
            None => (t("Empty slot").into(), vec![como.into(), de_serie]),
        })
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
        let piezas = ARMAS.map(Pieza::Principal).into_iter();
        for pieza in piezas.chain(AUXILIARES.map(Pieza::Auxiliar)) {
            assert!(crate::idioma::es_igual(pieza.para_que()).is_some());
        }
    }

    #[test]
    fn los_huecos_y_la_bandeja_no_se_pisan() {
        let piezas =
            (ARMAS.map(Pieza::Principal).into_iter()).chain(AUXILIARES.map(Pieza::Auxiliar));
        let sitios: Vec<_> = (0..=AUXILIAR)
            .map(sitio)
            .chain(piezas.map(en_bandeja))
            .collect();
        for (i, [x, y, ancho, alto]) in sitios.iter().enumerate() {
            assert!(*x >= 290.0 && x + ancho <= 900.0 && *y > fila(3) && y + alto < 400.0);
            for [x2, y2, ancho2, alto2] in &sitios[..i] {
                let aparte =
                    x2 + ancho2 <= *x || x + ancho <= *x2 || y2 + alto2 <= *y || y + alto <= *y2;
                assert!(aparte, "{i}");
            }
        }
    }
}
