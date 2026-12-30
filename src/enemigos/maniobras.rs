//! Las maniobras del mecha: por dónde trepa, adónde salta y cómo anda por las azoteas.

use super::*;
use crate::mecha::{A_LA_PARED, CENTRO, Modo, Pared, suave};

/// Lo que ocupa al andar por una azotea, y el sitio que necesita para caer.
const PLANTA: f32 = 0.32;
const HUECO: f32 = 0.45;
/// Hasta dónde busca una pared por la que trepar, y lo menos que tiene que medir.
const PARED_CERCA: f32 = 3.0;
const PARED_BAJA: f32 = 1.5;
/// Segundos que tarda en agacharse antes de saltar, en subir a una azotea desde el borde y en rendirse si no
/// llega a la pared.
const CARGA: f32 = 0.34;
const CORONA: f32 = 0.8;
const SE_RINDE: f32 = 4.0;
/// Lo que le falta por subir cuando se apoya en el borde.
const BORDE: f32 = 0.62;
/// Los sitios al azar en los que piensa cada vez que va a saltar.
const PRUEBAS: usize = 14;
/// El salto más corto.
const CORTO: f32 = 2.0;

/// Lo que puede hacer, según la configuración.
#[derive(Clone, Copy)]
pub struct Agilidad {
    /// Huecos por segundo al trepar; con 0 no trepa.
    trepa: f32,
    /// Lo lejos que llega un salto, y lo que puede subir; con 0 no salta.
    salto: f32,
    alto: f32,
    /// Segundos entre dos maniobras, más o menos.
    cada: f32,
}

/// Si ir hasta un sitio, con el centro ahí, lo deja demasiado cerca de alguien. De quien ya lo está, se puede
/// alejar.
fn se_arrima(desde: V3, hasta: V3, otros: &Obstaculos) -> bool {
    otros.iter().any(|o| {
        let d = largo(resta(hasta, o.centro));
        d < o.margen.max(1.3) && d < largo(resta(desde, o.centro))
    })
}

#[derive(Clone, Copy)]
struct Salto {
    desde: V3,
    hasta: V3,
    /// Lo que se levanta por encima de la línea recta, y lo que dura.
    sube: f32,
    dura: f32,
}

impl Salto {
    fn new(desde: V3, hasta: V3) -> Self {
        let d = resta(hasta, desde);
        let lejos = d[0].hypot(d[2]);
        Self {
            desde,
            hasta,
            sube: 0.7 + 0.16 * lejos + 0.35 * d[1].max(0.0) + 0.2 * (-d[1]).max(0.0),
            dura: 0.7 + 0.075 * lejos + 0.05 * d[1].abs(),
        }
    }

    /// Dónde están los pies, de 0 a 1.
    fn en(&self, t: f32) -> V3 {
        let mut p = suma(self.desde, por(resta(self.hasta, self.desde), t));
        p[1] += 4.0 * self.sube * t * (1.0 - t);
        p
    }

    /// Si por el camino no da con nada.
    fn libre(&self, tablero: &Tablero) -> bool {
        (1..60).all(|i| {
            let [x, y, z] = self.en(i as f32 / 60.0);
            // Con un margen, que entre dos pruebas cae rápido.
            let pasa = tablero.tope([x, z], CUERPO + 0.1) < y + 1e-3;
            pasa && [0.45, 1.2]
                .iter()
                .all(|alto| !tablero.choca_bola([x, y + alto, z], 0.34))
        })
    }
}

#[derive(Clone, Copy)]
enum Maniobra {
    /// Va hacia la pared, y los segundos que lleva.
    Acerca(Pared, f32),
    Trepa(Pared),
    /// Sube a la azotea: los segundos que lleva, de dónde sale y adónde va.
    Corona(Pared, f32, [f32; 2], [f32; 2]),
    Carga(Salto, f32),
    Vuela(Salto, f32),
}

/// Lo que lleva entre manos un mecha.
pub struct Acrobacias {
    agilidad: Agilidad,
    ahora: Option<Maniobra>,
    /// Segundos para pensar en la siguiente.
    piensa: f32,
    /// Hacia dónde va por la azotea.
    paseo: Option<[f32; 2]>,
}

impl Acrobacias {
    pub fn new(tipo: Tipo, config: &Config, sitio: [f32; 2]) -> Self {
        let suyo = config.de_mecha(tipo);
        let cada = suyo.maniobra;
        Self {
            agilidad: Agilidad {
                trepa: suyo.trepa,
                salto: suyo.salto,
                alto: suyo.alto_salto,
                cada,
            },
            ahora: None,
            // Cada uno empieza en un momento.
            piensa: cada * (0.4 + (sitio[0] * 0.53 + sitio[1] * 0.29).fract()),
            paseo: None,
        }
    }
}

impl Enemigo {
    /// Si está saltando, el centro que tendrá al caer: ahí no puede ir otro.
    pub fn caera(&self) -> Option<V3> {
        match self.acrobacias.as_ref()?.ahora? {
            Maniobra::Carga(salto, _) | Maniobra::Vuela(salto, _) => {
                Some(suma(salto.hasta, [0.0, CENTRO, 0.0]))
            }
            _ => None,
        }
    }

    /// Si está en lo alto de un edificio.
    fn en_alto(&self) -> bool {
        self.cuerpo.pies > PARED_BAJA
    }

    /// Lo que hace un mecha en un instante. Devuelve si le ocupa del todo: entonces no anda como los demás.
    pub(super) fn acrobacias(
        &mut self,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> bool {
        let Some(mut suyas) = self.acrobacias.take() else {
            return false;
        };
        let ocupa = self.maniobrar(&mut suyas, segundos, tablero, jugador, otros, azar);
        self.acrobacias = Some(suyas);
        ocupa
    }

    fn maniobrar(
        &mut self,
        suyas: &mut Acrobacias,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> bool {
        if let Some(ahora) = suyas.ahora {
            suyas.ahora = self.seguir(ahora, segundos, &suyas.agilidad, tablero, otros);
            if suyas.ahora.is_none() {
                // Una detrás de otra, si lo está viendo.
                let prisa = if self.ve { 0.6 } else { 1.0 };
                suyas.piensa = suyas.agilidad.cada * prisa * (0.6 + 0.8 * azar.parte());
                suyas.paseo = None;
            }
            return true;
        }
        suyas.piensa -= segundos;
        if suyas.piensa <= 0.0 && !self.cuerpo.en_el_aire() {
            suyas.ahora = self.pensar(&suyas.agilidad, tablero, jugador, otros, azar);
            // Si no se le ocurre nada, lo intenta otra vez al rato: buscar sitio cuesta.
            suyas.piensa = 0.8 + 0.6 * azar.parte();
            self.ruta.clear();
            return suyas.ahora.is_some();
        }
        if !self.en_alto() {
            return false;
        }
        self.andar_por_la_azotea(suyas, segundos, tablero, jugador, otros, azar);
        true
    }

    /// Elige qué hacer: si el jugador vuela alto, sube; si está abajo, baja, y si no, cambia de sitio.
    fn pensar(
        &self,
        agilidad: &Agilidad,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<Maniobra> {
        let visto = jugador.filter(|_| self.ve).map(|j| j.centro);
        let pies = self.cuerpo.pies;
        let sube = match visto {
            Some([_, y, _]) => y > pies + 2.5,
            None => azar.parte() < 0.5,
        };
        if sube && !self.en_alto() && agilidad.trepa > 0.0 {
            let pared = self.pared(tablero, visto, azar);
            if let Some(pared) = pared {
                return Some(Maniobra::Acerca(pared, 0.0));
            }
        }
        let salto = self.salto(agilidad, tablero, visto, otros, azar)?;
        Some(Maniobra::Carga(salto, 0.0))
    }

    /// Una pared cercana con una azotea encima en la que quepa.
    fn pared(&self, tablero: &Tablero, visto: Option<V3>, azar: &mut Azar) -> Option<Pared> {
        let sitio = self.cuerpo.sitio;
        let (casa, radio) = self.zona?;
        let mut hay: Vec<(f32, Pared)> = Vec::new();
        for [nx, nz] in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
            // Desde donde está y un poco a cada lado, que justo ahí puede no caber.
            for lado in [0.0, 0.8, -0.8, 1.6, -1.6] {
                let desde = [sitio[0] + nz * lado, sitio[1] + nx * lado];
                let Some(d) =
                    tablero.alcanza([desde[0], 0.6, desde[1]], [-nx, 0.0, -nz], PARED_CERCA)
                else {
                    continue;
                };
                let punto = [desde[0] - nx * d, desde[1] - nz * d];
                let fuera = |n: f32| [punto[0] + nx * n, punto[1] + nz * n];
                let base = fuera(A_LA_PARED);
                let Some(alto) = tablero.azotea(fuera(-HUECO - 0.05), HUECO) else {
                    continue;
                };
                // La pared, lisa de lado a lado y de arriba abajo.
                let lisa = [-0.4, 0.4].iter().all(|a| {
                    let [x, z] = fuera(-0.05);
                    tablero.choca([x + nz * a, 0.2, z + nx * a])
                        && tablero.choca([x + nz * a, alto - 0.1, z + nx * a])
                });
                if alto < PARED_BAJA
                    || !lisa
                    || alto + 2.0 > tablero.techo
                    || tablero.tope(base, CUERPO) > 0.0
                    || !tablero.recto(sitio, base)
                    || separacion(base, casa) > radio
                {
                    continue;
                }
                let pared = Pared {
                    punto,
                    normal: [nx, nz],
                    alto,
                };
                // La que tenga más cerca y no lo deje muy por encima de quien ve.
                let sobra = visto.map_or(0.0, |v| (alto - v[1]).max(0.0));
                let cuesta = separacion(sitio, base) + 0.8 * sobra + 0.15 * alto + azar.parte();
                hay.push((cuesta, pared));
            }
        }
        hay.sort_by(|a, b| a.0.total_cmp(&b.0));
        hay.first().map(|(_, pared)| *pared)
    }

    /// El mejor salto de unos cuantos al azar.
    fn salto(
        &self,
        agilidad: &Agilidad,
        tablero: &Tablero,
        visto: Option<V3>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) -> Option<Salto> {
        if agilidad.salto < CORTO {
            return None;
        }
        let [x, z] = self.cuerpo.sitio;
        let desde = [x, self.cuerpo.pies, z];
        let (casa, radio) = self.zona?;
        // Desde lo alto puede volver al suelo aunque quede fuera de su zona por poco.
        let radio = radio.max(separacion(casa, [x, z]));
        let mut mejor: Option<(f32, Salto)> = None;
        for _ in 0..PRUEBAS {
            let (s, c) = (azar.parte() * std::f32::consts::TAU).sin_cos();
            let lejos = CORTO + azar.parte() * (agilidad.salto - CORTO);
            let a = [x + lejos * c, z + lejos * s];
            if separacion(a, casa) > radio {
                continue;
            }
            let alto = match tablero.azotea(a, HUECO) {
                Some(alto) => alto,
                None if tablero.tope(a, HUECO) == 0.0 => 0.0,
                None => continue,
            };
            if alto - desde[1] > agilidad.alto {
                continue;
            }
            let hasta = [a[0], alto, a[1]];
            let salto = Salto::new(desde, hasta);
            // Ni al caer ni por el camino.
            let centro = |p: V3| suma(p, [0.0, CENTRO, 0.0]);
            let arrima = [0.2, 0.4, 0.6, 0.8, 1.0]
                .iter()
                .any(|t| se_arrima(centro(desde), centro(salto.en(*t)), otros));
            if arrima || !salto.libre(tablero) {
                continue;
            }
            let gusta = match visto {
                // Ni encima de él ni lejos, y a su altura.
                Some(v) => {
                    let d = separacion(a, [v[0], v[2]]);
                    -(d - 5.0).abs() - 0.6 * (alto + CENTRO - v[1]).abs()
                }
                None => 0.0,
            } + 1.5 * azar.parte();
            if mejor.is_none_or(|(antes, _)| gusta > antes) {
                mejor = Some((gusta, salto));
            }
        }
        mejor.map(|(_, salto)| salto)
    }

    /// Un instante más de lo que está haciendo. Devuelve lo que hará en el siguiente, o nada si ha acabado.
    fn seguir(
        &mut self,
        ahora: Maniobra,
        segundos: f32,
        agilidad: &Agilidad,
        tablero: &Tablero,
        otros: &Obstaculos,
    ) -> Option<Maniobra> {
        let modo = |cuerpo: &mut Cuerpo, modo: Modo| {
            if let Some(mecha) = &mut cuerpo.mecha {
                mecha.cambiar(modo);
            }
        };
        self.se_mueve = true;
        match ahora {
            Maniobra::Acerca(pared, lleva) => {
                let [nx, nz] = pared.normal;
                let base = [0, 1].map(|i| pared.punto[i] + pared.normal[i] * A_LA_PARED);
                let suelo = tablero.tope(self.cuerpo.sitio, CUERPO);
                (self.cuerpo).caer(segundos, self.cuerpo.debajo(suelo, otros));
                let lejos = separacion(self.cuerpo.sitio, base);
                if lejos > 0.02 {
                    self.ir(base, segundos, tablero, otros);
                }
                let mecha = self.cuerpo.mecha.as_mut()?;
                if lejos < 1.4 {
                    mecha.levantar_canon(segundos);
                }
                let de_cara = lejos < 0.06 && mecha.encarar([-nx, -nz], segundos);
                if de_cara {
                    mecha.cambiar(Modo::Trepa(pared));
                    return Some(Maniobra::Trepa(pared));
                }
                // Alguien se ha puesto en medio.
                (lleva < SE_RINDE).then_some(Maniobra::Acerca(pared, lleva + segundos))
            }
            Maniobra::Trepa(pared) => {
                let hasta = pared.alto - BORDE;
                let centro = self.cuerpo.centro();
                // Espera agarrado a que se aparten.
                if se_arrima(centro, suma(centro, [0.0, 0.1, 0.0]), otros) {
                    return Some(ahora);
                }
                self.cuerpo.pies = (self.cuerpo.pies + agilidad.trepa * segundos).min(hasta);
                if self.cuerpo.pies < hasta {
                    return Some(ahora);
                }
                let dentro = [0, 1].map(|i| pared.punto[i] - pared.normal[i] * (HUECO + 0.05));
                modo(&mut self.cuerpo, Modo::Corona(pared, 0.0, dentro));
                Some(Maniobra::Corona(pared, 0.0, self.cuerpo.sitio, dentro))
            }
            Maniobra::Corona(pared, lleva, desde, hasta) => {
                let lleva = lleva + segundos;
                let t = (lleva / CORONA).min(1.0);
                // Primero sube, y después entra.
                self.cuerpo.pies = pared.alto - BORDE * (1.0 - suave(t / 0.7));
                let entra = suave((t - 0.22) / 0.78);
                self.cuerpo.sitio = [0, 1].map(|i| desde[i] + (hasta[i] - desde[i]) * entra);
                if t < 1.0 {
                    modo(&mut self.cuerpo, Modo::Corona(pared, t, hasta));
                    return Some(Maniobra::Corona(pared, lleva, desde, hasta));
                }
                self.cuerpo.pies = pared.alto;
                modo(&mut self.cuerpo, Modo::Suelo);
                None
            }
            Maniobra::Carga(salto, lleva) => {
                let lleva = lleva + segundos;
                let d = resta(salto.hasta, salto.desde);
                if let Some(mecha) = &mut self.cuerpo.mecha {
                    let de_cara = mecha.encarar([d[0], d[2]], segundos);
                    mecha.cambiar(Modo::Carga((lleva / CARGA).min(1.0)));
                    if lleva >= CARGA && de_cara {
                        mecha.cambiar(Modo::Aire(0.0));
                        return Some(Maniobra::Vuela(salto, 0.0));
                    }
                }
                Some(Maniobra::Carga(salto, lleva))
            }
            Maniobra::Vuela(salto, lleva) => {
                let lleva = lleva + segundos;
                let t = (lleva / salto.dura).min(1.0);
                let [x, y, z] = salto.en(t);
                (self.cuerpo.sitio, self.cuerpo.pies) = ([x, z], y);
                if t < 1.0 {
                    modo(&mut self.cuerpo, Modo::Aire(t));
                    return Some(Maniobra::Vuela(salto, lleva));
                }
                modo(&mut self.cuerpo, Modo::Suelo);
                None
            }
        }
    }

    /// Por la azotea anda de un sitio a otro, sin salirse. Si ve al jugador, se queda cerca de él.
    fn andar_por_la_azotea(
        &mut self,
        suyas: &mut Acrobacias,
        segundos: f32,
        tablero: &Tablero,
        jugador: Option<Jugador>,
        otros: &Obstaculos,
        azar: &mut Azar,
    ) {
        let (sitio, pies) = (self.cuerpo.sitio, self.cuerpo.pies);
        let suelo = tablero.tope(sitio, CUERPO);
        (self.cuerpo).caer(segundos, self.cuerpo.debajo(suelo, otros));
        if self.cuerpo.en_el_aire() {
            self.se_mueve = true;
            return;
        }
        let libre = |a: [f32; 2]| tablero.azotea(a, PLANTA) == Some(pies);
        let recto = |a: [f32; 2]| {
            let pasos = (separacion(sitio, a) / 0.2).ceil().max(1.0);
            (1..=pasos as usize).all(|i| {
                let t = i as f32 / pasos;
                libre([0, 1].map(|e| sitio[e] + (a[e] - sitio[e]) * t))
            })
        };
        if suyas
            .paseo
            .is_none_or(|a| separacion(a, sitio) < 0.08 || !libre(a))
        {
            let blanco = jugador.filter(|_| self.ve).map(|j| j.sitio);
            let mut mejor: Option<(f32, [f32; 2])> = None;
            for _ in 0..6 {
                let (s, c) = (azar.parte() * std::f32::consts::TAU).sin_cos();
                let lejos = 0.5 + 2.5 * azar.parte();
                let a = [sitio[0] + lejos * c, sitio[1] + lejos * s];
                let cuesta = blanco.map_or(0.0, |b| separacion(a, b)) - 1.5 * azar.parte();
                if mejor.is_none_or(|(antes, _)| cuesta < antes) && recto(a) {
                    mejor = Some((cuesta, a));
                }
            }
            suyas.paseo = mejor.map(|(_, a)| a);
        }
        let antes = self.cuerpo.sitio;
        if let Some(a) = suyas.paseo {
            // Con más calma que por la calle.
            self.ir(a, 0.55 * segundos, tablero, otros);
        }
        self.se_mueve = antes != self.cuerpo.sitio;
        if !self.se_mueve {
            suyas.paseo = None;
            if let (true, Some(j), Some(mecha)) = (self.ve, jugador, &mut self.cuerpo.mecha) {
                mecha.encarar([0, 1].map(|i| j.sitio[i] - antes[i]), segundos);
                self.cuerpo.solido.orientar(mecha.giro());
            }
        }
    }
}
