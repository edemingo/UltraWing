//! La pantalla para elegir nave o mecha al empezar una partida: los siete y los cuatro, y lo que hace la que se está mirando.

use crate::armas::{Arma, Auxiliar, Premio};
use crate::config::Config;
use crate::configurador::{Configurador, Lienzo, pintar};
use crate::fichas::Ficha;
use crate::idioma::{con, t};
use crate::juego::{icono, icono_auxiliar, opaco, titular};
use crate::nave::{MECHAS, MODELOS, Modelo, TODOS};
use eframe::egui::{self, Align2, Color32, Key, Rect, Stroke, StrokeKind};

const SUAVE: Color32 = Color32::from_rgb(0xAA, 0xB5, 0xB0);
const APAGADO: Color32 = Color32::from_rgb(0x33, 0x40, 0x3A);

pub struct Hangar {
    pub mirada: Modelo,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Salida {
    Volver,
    Despegar(Modelo),
}

/// Cómo es cada una, en una línea.
fn lema(nave: Modelo) -> &'static str {
    match nave {
        Modelo::Arrow => "hangar.la-de-siempre-equilibrada",
        Modelo::Claw => "hangar.los-canones-mas-rapidos",
        Modelo::Gunner => "hangar.lenta-y-dura-misiles",
        Modelo::Harpoon => "hangar.la-mas-rapida",
        Modelo::Falcon => "hangar.muy-blindada-hecha-para-aguantar",
        Modelo::Kross => "hangar.agil-y-con-el-trigun",
        Modelo::FlatWing => "hangar.un-bombardero-ligero-rapido",
        Modelo::Bullhorn => "hangar.una-ametralladora-giratoria",
        Modelo::Bruiser => "hangar.dispara-con-los-dos-antebrazos",
        Modelo::Rampart => "hangar.el-mas-duro",
        Modelo::Warden => "hangar.el-mas-agil-un-fusil",
    }
}

/// Un número sin los decimales que sobran.
fn corto(n: f32) -> String {
    ((n * 100.0).round() / 100.0).to_string()
}

/// El daño por segundo del Blaster, si lo lleva.
fn potencia(ficha: &Ficha) -> f32 {
    match ficha.lleva(Arma::Normal) {
        true => ficha.dano as f32 * ficha.cadencia,
        false => 0.0,
    }
}

/// El sitio de cada una en la fila de arriba, de las que haya en ella.
fn hueco(i: usize, cuantas: usize) -> [f32; 4] {
    let ancho = cuantas as f32 * 174.0 - 10.0;
    [640.0 - ancho / 2.0 + i as f32 * 174.0, 84.0, 164.0, 150.0]
}

/// Las que se ven con una: las naves, o los mechas.
fn las_de(nave: Modelo) -> &'static [Modelo] {
    match nave.mecha() {
        Some(_) => &MECHAS,
        None => &MODELOS,
    }
}

impl Hangar {
    pub fn mostrar(
        &mut self,
        ui: &egui::Ui,
        zona: Rect,
        config: &Config,
        fotos: &Configurador,
    ) -> Option<Salida> {
        let l = Lienzo::new(zona, opaco(config.color_menus));
        ui.painter()
            .rect_filled(zona, 0.0, Color32::from_black_alpha(242));
        ui.painter().text(
            l.punto(640.0, 44.0),
            Align2::CENTER_CENTER,
            t(match self.mirada.mecha() {
                Some(_) => "hangar.elige-tu-mecha",
                None => "hangar.elige-tu-nave",
            }),
            titular(34.0 * l.escala),
            Color32::WHITE,
        );
        self.teclas(ui);
        for (i, (nombre, suyas)) in [
            ("hangar.naves", &MODELOS[..]),
            ("hangar.mechas", &MECHAS[..]),
        ]
        .into_iter()
        .enumerate()
        {
            let sitio = l.rect(36.0 + 146.0 * i as f32, 26.0, 138.0, 38.0);
            let puesta = las_de(self.mirada) == suyas;
            if l.boton(ui, sitio, nombre, puesta) && !puesta {
                self.mirada = suyas[0];
                ui.ctx().request_repaint();
            }
        }
        let fila = las_de(self.mirada);
        for (i, nave) in fila.iter().copied().enumerate() {
            if self.casilla(ui, l, hueco(i, fila.len()), nave, fotos) {
                // Otro clic en la que ya se está mirando.
                if self.mirada == nave {
                    return Some(Salida::Despegar(nave));
                }
                self.mirada = nave;
                ui.ctx().request_repaint();
            }
        }
        self.ficha(ui, l, config, fotos);
        let entra = ui.input(|i| i.key_pressed(Key::Enter));
        if l.boton(
            ui,
            l.rect(36.0, 654.0, 150.0, 42.0),
            "portada.volver",
            false,
        ) {
            Some(Salida::Volver)
        } else if l.boton(
            ui,
            l.rect(1064.0, 654.0, 170.0, 42.0),
            "hangar.despegar",
            false,
        ) || entra
        {
            Some(Salida::Despegar(self.mirada))
        } else {
            None
        }
    }

    fn teclas(&mut self, ui: &egui::Ui) {
        let paso = ui.input(|i| {
            let pulsa = |teclas: [Key; 2]| teclas.iter().any(|t| i.key_pressed(*t)) as usize;
            // Hacia atrás, casi una vuelta entera hacia delante.
            pulsa([Key::ArrowRight, Key::D]) + (TODOS.len() - 1) * pulsa([Key::ArrowLeft, Key::A])
        });
        self.mirada = TODOS[(self.mirada as usize + paso) % TODOS.len()];
    }

    /// Una de las de arriba. Devuelve si se ha pulsado.
    fn casilla(
        &self,
        ui: &egui::Ui,
        l: Lienzo,
        [x, y, ancho, alto]: [f32; 4],
        nave: Modelo,
        fotos: &Configurador,
    ) -> bool {
        let sitio = l.rect(x, y, ancho, alto);
        let r = l.toca(ui, sitio, ("nave", nave.nombre()), t(nave.nombre()));
        let puesta = self.mirada == nave;
        let encendida = puesta || r.hovered() || r.has_focus();
        let pintor = ui.painter();
        pintor.rect_filled(sitio, 0.0, Color32::from_black_alpha(200));
        if let Some(foto) = fotos.foto_de_nave(nave) {
            let tinte = Color32::from_gray(if encendida { 255 } else { 140 });
            pintar(ui, foto, l.rect(x, y, ancho, 123.0), tinte);
        }
        let borde = if puesta {
            Stroke::new(3.0 * l.escala, l.verde)
        } else {
            Stroke::new(1.5 * l.escala, if encendida { l.verde } else { APAGADO })
        };
        pintor.rect_stroke(sitio, 0.0, borde, StrokeKind::Inside);
        pintor.text(
            l.punto(x + ancho / 2.0, y + 136.0),
            Align2::CENTER_CENTER,
            t(nave.nombre()),
            l.letra(16.0),
            if puesta { Color32::WHITE } else { SUAVE },
        );
        r.clicked()
    }

    /// Lo que hace la que se está mirando, comparado con las demás.
    fn ficha(&self, ui: &egui::Ui, l: Lienzo, config: &Config, fotos: &Configurador) {
        const X: f32 = 520.0;
        let (nave, pintor) = (self.mirada, ui.painter());
        let ficha = &config.fichas[nave as usize];
        if let Some(foto) = fotos.foto_de_nave(nave) {
            let sitio = l.rect(36.0, 258.0, 448.0, 336.0);
            pintar(ui, foto, sitio, Color32::WHITE);
            let borde = Stroke::new(2.0 * l.escala, l.verde);
            pintor.rect_stroke(sitio, 0.0, borde, StrokeKind::Inside);
        }
        pintor.text(
            l.punto(X, 276.0),
            Align2::LEFT_CENTER,
            t(nave.nombre()),
            titular(30.0 * l.escala),
            Color32::WHITE,
        );
        l.escribe(ui, (X, 308.0), 16.0, SUAVE, t(lema(nave)));

        type Rasgo = (&'static str, fn(&Ficha) -> f32, &'static str);
        let salto: Option<Rasgo> =
            (nave.mecha()).map(|_| ("hangar.salto", (|f| f.salto) as fn(&Ficha) -> f32, "{}"));
        let rasgos: [Rasgo; 5] = [
            ("hangar.velocidad", |f| f.velocidad, "{}"),
            ("hangar.vida", |f| f.vida as f32, "{}"),
            ("hangar.blindaje", |f| f.blindaje, "{} %"),
            ("hangar.escudo", |f| f.escudo as f32, "{}"),
            ("hangar.potencia-de-fuego", potencia, "hangar.por-segundo"),
        ];
        let cada = if salto.is_some() { 22.5 } else { 27.0 };
        for (i, (nombre, cuanto, unidad)) in rasgos.into_iter().chain(salto).enumerate() {
            let y = 340.0 + i as f32 * cada;
            // Con el daño entero, el de todos sus cañones.
            let cuanto = |n: Modelo| {
                let veces = match nombre == "hangar.potencia-de-fuego"
                    && config.fichas[n as usize].dano_entero
                {
                    true => n.bocas_de(Arma::Normal) as f32,
                    false => 1.0,
                };
                cuanto(&config.fichas[n as usize]) * veces
            };
            let mayor = las_de(nave).iter().copied().map(cuanto).fold(0.0, f32::max);
            let parte = cuanto(nave) / mayor.max(1e-3);
            l.escribe(ui, (X, y), 16.0, Color32::WHITE, t(nombre));
            pintor.rect_filled(l.rect(660.0, y - 6.0, 400.0, 12.0), 0.0, APAGADO);
            pintor.rect_filled(l.rect(660.0, y - 6.0, 400.0 * parte, 12.0), 0.0, l.verde);
            let mut valor = con(unidad, &[&corto(cuanto(nave))]);
            if nombre == "hangar.escudo" && ficha.escudo > 0 && ficha.regeneracion > 0.0 {
                valor += &con("hangar.regeneracion", &[&corto(ficha.regeneracion)]);
            }
            l.escribe(ui, (1076.0, y), 16.0, Color32::WHITE, &valor);
        }

        // Las armas, con una columna para cada cosa.
        const COLUMNAS: [f32; 4] = [580.0, 760.0, 900.0, 1076.0];
        let titulos = [
            "hangar.arma",
            "hangar.dano",
            "hangar.disparos-por-segundo",
            "hangar.barra-llena",
        ];
        for (x, titulo) in COLUMNAS.into_iter().zip(titulos) {
            l.escribe(ui, (x, 474.0), 13.0, SUAVE, t(titulo));
        }
        pintor.rect_filled(l.rect(X, 486.0, 714.0, 1.0), 0.0, Color32::from_gray(60));
        // Los iconos se dibujan siempre del mismo tamaño.
        let con_iconos = l.escala > 0.8;
        // Con la tecla que las va pasando.
        for (i, arma) in ficha.principales.into_iter().enumerate() {
            let y = 506.0 + i as f32 * 31.0;
            l.escribe(ui, (X, y), 14.0, SUAVE, crate::juego::TECLA_ARMAS);
            let Some(arma) = arma else {
                l.escribe(ui, (COLUMNAS[0], y), 15.0, SUAVE, t("hangar.hueco-vacio"));
                continue;
            };
            if con_iconos {
                let tinta = opaco(arma.color(ficha));
                icono(pintor, l.punto(X + 32.0, y), Premio::Arma(arma), tinta);
            }
            let dano = match arma {
                Arma::Tridente => format!("3 × {}", ficha.dano_de(arma)),
                Arma::Bombas => ficha.dano_bombas.to_string(),
                _ if ficha.dano_entero => {
                    format!("{} × {}", nave.bocas_de(arma), ficha.dano_de(arma))
                }
                _ => ficha.dano_de(arma).to_string(),
            };
            let cadencia = arma.cadencia(ficha);
            let barra = match arma {
                Arma::Bombas => con("hangar.bombas", &[&ficha.bombas]),
                _ => con("hangar.disparos", &[&arma.caben_en(ficha)]),
            };
            let nombre = t(arma.nombre()).to_owned();
            for (x, valor) in COLUMNAS.iter().zip([nombre, dano, corto(cadencia), barra]) {
                l.escribe(ui, (*x, y), 16.0, Color32::WHITE, &valor);
            }
        }
        let suyas = match config.armas_avanzadas {
            true => ficha.auxiliares,
            false => Default::default(),
        };
        let auxiliares = suyas.into_iter().enumerate();
        for (i, auxiliar) in auxiliares.filter_map(|(i, a)| Some((i, a?))) {
            let y = 506.0 + (3 + i) as f32 * 31.0;
            l.escribe(ui, (X, y), 14.0, SUAVE, crate::juego::TECLA_AUXILIARES);
            if con_iconos {
                let tinta = opaco(auxiliar.color(ficha));
                icono_auxiliar(pintor, l.punto(X + 32.0, y), auxiliar, tinta, 0.9);
            }
            let suyo = match auxiliar {
                Auxiliar::Rompescudos => [
                    t(auxiliar.nombre()).to_owned(),
                    con("hangar.a-escudos", &[&ficha.rompescudos.dano]),
                    corto(ficha.rompescudos.cadencia),
                    con("hangar.disparos", &[&ficha.rompescudos.maximo]),
                ],
                Auxiliar::Ralentizador => [
                    t(auxiliar.nombre()).to_owned(),
                    t("hangar.frena").to_owned(),
                    corto(ficha.cadencia_ralentizador),
                    con("hangar.disparos", &[&ficha.ralentizadores]),
                ],
            };
            for (x, valor) in COLUMNAS.iter().zip(suyo) {
                l.escribe(ui, (*x, y), 16.0, Color32::WHITE, &valor);
            }
        }
        let ayuda = t("hangar.flechas-o-un-clic");
        pintor.text(
            l.punto(625.0, 675.0),
            Align2::CENTER_CENTER,
            ayuda,
            l.letra(14.0),
            SUAVE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todas_caben_en_la_fila() {
        for n in [MODELOS.len(), MECHAS.len()] {
            let [x, _, ancho, _] = hueco(n - 1, n);
            assert!(x + ancho <= 1280.0 - 30.0 && hueco(0, n)[0] >= 30.0);
            assert!(hueco(1, n)[0] > hueco(0, n)[0] + hueco(0, n)[2]);
        }
    }
}
