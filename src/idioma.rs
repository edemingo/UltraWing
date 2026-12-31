//! El idioma de lo que se lee en el juego. Los textos están en inglés en el código, y aquí, su traducción.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Idioma {
    #[default]
    Ingles,
    Espanol,
}

pub const IDIOMAS: [Idioma; 2] = [Idioma::Ingles, Idioma::Espanol];

impl Idioma {
    /// Como se escribe en el fichero.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Ingles => "Inglés",
            Self::Espanol => "Español",
        }
    }
}

thread_local! {
    // Todo se pinta en el mismo hilo, y así cada prueba tiene el suyo.
    static ACTUAL: Cell<Idioma> = const { Cell::new(Idioma::Ingles) };
}

/// Desde ahora, todo sale en ese idioma.
pub fn poner(idioma: Idioma) {
    ACTUAL.set(idioma);
}

/// Un texto en el idioma elegido. Lo que no esté en la lista se queda como está: nombres propios, ficheros...
pub fn t(texto: &str) -> &str {
    static ESPANOL: LazyLock<HashMap<&str, &str>> =
        LazyLock::new(|| TEXTOS.iter().copied().collect());
    match ACTUAL.get() {
        Idioma::Ingles => texto,
        Idioma::Espanol => ESPANOL.get(texto).copied().unwrap_or(texto),
    }
}

/// Un texto con huecos: cada `{}` se cambia por un valor, por orden.
pub fn con(texto: &str, valores: &[&dyn Display]) -> String {
    let mut trozos = t(texto).split("{}");
    let mut todo = trozos.next().unwrap_or_default().to_owned();
    for (trozo, valor) in trozos.zip(valores) {
        todo += &valor.to_string();
        todo += trozo;
    }
    todo
}

/// Si un texto se escribe igual en los dos idiomas. Nada, si no está en la lista.
#[cfg(test)]
pub fn es_igual(texto: &str) -> Option<bool> {
    let suyo = TEXTOS.iter().find(|(ingles, _)| *ingles == texto)?;
    Some(suyo.0 == suyo.1)
}

/// Cada texto y su traducción. Una prueba comprueba que no falte ninguno.
#[rustfmt::skip]
const TEXTOS: &[(&str, &str)] = &[
    // La portada y los menús.
    ("START", "EMPEZAR"),
    ("LEVELS", "NIVELES"),
    ("LOAD", "CARGAR"),
    ("SETUP", "AJUSTES"),
    ("EXIT", "SALIR"),
    ("RESUME", "SEGUIR"),
    ("RESTART", "REPETIR"),
    ("SAVE", "GUARDAR"),
    ("MENU", "MENÚ"),
    ("PLAY AGAIN", "OTRA VEZ"),
    ("BACK", "VOLVER"),
    ("MORE", "MÁS"),
    ("CANCEL", "CANCELAR"),
    ("Objective: destroy all the enemies on the deck", "Objetivo: destruye a todos los enemigos de la cubierta"),
    ("Objective: destroy the strategic points, and then the lights of the bridge", "Objetivo: destruye los puntos estratégicos y, después, las luces del puente"),
    ("Mouse: steer and aim      Left button: shoot      Right button: shoot at shields\nArrows or W A S D: speed up, slow down or slide sideways\nQ: next weapon      Wheel: zoom      Esc: pause", "Ratón: girar y apuntar      Botón izquierdo: disparar      Botón derecho: disparar a los escudos\nFlechas o W A S D: acelerar, frenar o ir de lado\nQ: siguiente arma      Rueda: zoom      Esc: pausa"),
    ("Mouse: steer and aim      Left button: shoot      Right button: auxiliary weapon\nArrows or W A S D: speed up, slow down or slide sideways\nQ: next weapon      E: next auxiliary      Wheel: zoom      Esc: pause", "Ratón: girar y apuntar      Botón izquierdo: disparar      Botón derecho: arma auxiliar\nFlechas o W A S D: acelerar, frenar o ir de lado\nQ: siguiente arma      E: siguiente auxiliar      Rueda: zoom      Esc: pausa"),
    ("Victory!", "¡Victoria!"),
    ("Game over", "Fin de la partida"),
    ("Paused", "Pausa"),
    ("You completed all {} levels", "Has superado los {} niveles"),
    ("You destroyed the command ship", "Has destruido la nave capital"),
    ("You destroyed all the enemies on the deck", "Has destruido a todos los enemigos de la cubierta"),
    ("Strategic points left: {}      Bridge lights left: {}", "Puntos estratégicos que quedaban: {}      Luces del puente que quedaban: {}"),
    ("Enemies left: {}", "Enemigos que quedaban: {}"),
    // Las partidas guardadas y los niveles.
    ("Save game", "Guardar partida"),
    ("Load game", "Cargar partida"),
    ("Each game keeps its level, from the start, and your weapons", "De cada partida se guarda el nivel, desde el principio, y tus armas"),
    ("Empty", "Vacía"),
    ("Unreadable", "No se puede leer"),
    ("Overwrite?", "¿Guardar encima?"),
    ("Click again to confirm", "Pulsa otra vez para confirmarlo"),
    ("Game saved in slot {}", "Partida guardada en el hueco {}"),
    ("The game could not be saved", "No se ha podido guardar la partida"),
    ("Level {} of {}  ·  {}", "Nivel {} de {}  ·  {}"),
    ("{} is not in this game", "{} no está en este juego"),
    ("just now", "ahora mismo"),
    ("{} min ago", "hace {} min"),
    ("{} h ago", "hace {} h"),
    ("1 day ago", "hace 1 día"),
    ("{} days ago", "hace {} días"),
    ("Choose levels", "Elige los niveles"),
    ("The folders inside levels, and a random maze", "Las carpetas de levels, y un laberinto al azar"),
    ("1 level", "1 nivel"),
    ("{} levels", "{} niveles"),
    ("selected", "elegida"),
    ("These levels have a mistake: see the terminal", "Estos niveles tienen un error: mira la terminal"),
    ("Default levels", "Niveles de serie"),
    ("Custom levels", "Otros niveles"),
    ("Random maze", "Laberinto al azar"),
    // Durante la partida.
    ("Protected: {}", "Protección: {}"),
    ("Level: {} of {}", "Nivel: {} de {}"),
    ("Lives: {}", "Vidas: {}"),
    ("Strategic points: {} of {}", "Puntos estratégicos: {} de {}"),
    ("Bridge: shielded", "Puente: con escudo"),
    ("Bridge lights: {} of {}", "Luces del puente: {} de {}"),
    ("Enemies: {} of {}", "Enemigos: {} de {}"),
    ("Targets: {}", "Dianas: {}"),
    ("Cheats: {}", "Trucos: {}"),
    ("god mode", "modo dios"),
    ("no reload", "sin recarga"),
    ("Bridge shield down", "El puente se ha quedado sin escudo"),
    ("Destroy the lights of the bridge", "Destruye las luces del puente"),
    ("Blaster", "Blaster"),
    ("Rapid fire", "Fuego rápido"),
    ("triGun", "triGun"),
    ("Cannon", "Cañón"),
    ("Next target: {}, level {}", "Siguiente objetivo: {}, nivel {}"),
    ("Level {} complete!", "¡Nivel {} superado!"),
    ("Target destroyed!", "¡Objetivo destruido!"),
    ("Click to skip", "Pulsa para saltarla"),
    ("Level {} starts in", "El nivel {} empieza en"),
    // La pantalla SETUP.
    ("The game can't use this: see the terminal", "El juego no puede usar esto: mira la terminal"),
    ("OPEN", "ABRIR"),
    ("SAVE AS", "GUARDAR COMO"),
    ("IMPORT", "IMPORTAR"),
    ("EXPORT", "EXPORTAR"),
    ("DEFAULTS", "RESTAURAR"),
    ("{} is loaded", "Se ha leído {}"),
    ("This file is damaged: nothing has changed", "Este fichero está estropeado: no ha cambiado nada"),
    ("This file can't be read: nothing has changed", "Este fichero no se puede leer: no ha cambiado nada"),
    ("Nothing has changed. There is a mistake in line {}: {}", "No ha cambiado nada. Hay un error en la línea {}: {}"),
    ("{} is imported: SAVE keeps it", "{} importado: GUARDAR lo conserva"),
    ("Exported to {}", "Exportado a {}"),
    ("There are no .conf files next to the game", "No hay ningún fichero .conf junto al juego"),
    ("The settings file was damaged or missing: the last good copy is back", "El fichero de ajustes estaba estropeado o no estaba: ha vuelto la última copia buena"),
    ("The settings file was damaged: these are the default settings", "El fichero de ajustes estaba estropeado: estos son los ajustes de fábrica"),
    ("Your settings are now in ultrawing.dat: change them in SETUP", "Tus ajustes están ahora en ultrawing.dat: cámbialos en AJUSTES"),
    ("Some settings had mistakes: their default values are used instead", "Algunos ajustes tenían errores: se usan sus valores de fábrica"),
    ("The levels in your settings can't be opened: these are the usual ones", "Los niveles de tus ajustes no se pueden abrir: estos son los de siempre"),
    ("Saved in {}", "Guardado en {}"),
    ("It could not be saved: see the terminal", "No se ha podido guardar: mira la terminal"),
    ("Write a name first", "Escribe antes un nombre"),
    ("{} already exists: press SAVE again to replace it", "{} ya existe: pulsa GUARDAR otra vez para sustituirlo"),
    ("{} is back to its defaults", "{}: puestos los valores de serie"),
    ("set by the levels", "lo dicen los niveles"),
    ("Level", "Nivel"),
    ("On", "Sí"),
    ("Off", "No"),
    ("Now: {} normal shots to destroy one.", "Ahora: {} disparos normales para destruir uno."),
    ("From {} to {}, or Level. Default: Level.", "De {} a {}, o Nivel. De serie: Nivel."),
    ("From {} to {}. Default: {}.", "De {} a {}. De serie: {}."),
    ("Only for random mazes: choose one in Levels, on the Board page.", "Solo para los laberintos al azar: elige uno en Niveles, en la página Tablero."),
    ("The levels you are playing set their own, so this changes nothing in them.", "Los niveles que juegas dicen el suyo: esto no cambia nada en ellos."),
    ("File: {}", "Fichero: {}"),
    ("1 change not saved", "1 cambio sin guardar"),
    ("{} changes not saved", "{} cambios sin guardar"),
    ("Save as", "Guardar como"),
    ("Open", "Abrir"),
    ("Import", "Importar"),
    ("Export", "Exportar"),
    ("Write a name, or choose a file to replace it", "Escribe un nombre, o elige un fichero para sustituirlo"),
    ("It is only loaded: no file changes until you save", "Solo se lee: ningún fichero cambia hasta que guardes"),
    ("The changes you haven't saved will be lost", "Se perderán los cambios que no has guardado"),
    ("open now", "abierto ahora"),
    ("used at the start", "el que se usa al abrir"),
    ("Click a colour. The file also takes any RRGGBB code.", "Pulsa un color. En el fichero vale también cualquier código RRGGBB."),
    // Las secciones y las páginas.
    ("GENERAL", "GENERAL"),
    ("CHEATS", "TRUCOS"),
    ("ENEMIES", "ENEMIGOS"),
    ("CAPITAL SHIPS", "NAVES CAPITALES"),
    ("Language · Idioma", "Idioma · Language"),
    ("Board", "Tablero"),
    ("Game", "Partida"),
    ("Controls", "Controles"),
    ("Colours", "Colores"),
    ("Space", "Espacio"),
    ("Cheats", "Trucos"),
    ("Attack", "Ataque"),
    ("Defence", "Defensa"),
    ("Weapons", "Armas"),
    ("Bombs", "Bombas"),
    ("Slowdown", "Ralentizador"),
    ("Hovercraft", "Aerodeslizadores"),
    ("Mechas", "Mechas"),
    ("Light mechas", "Mechas ligeros"),
    ("Sparks", "Chispas"),
    ("How many sparks fly off your ship where it touches the hull, the floor or a wall. At 0 there are none.", "Cuántas chispas saltan de tu nave por donde toca el casco, el suelo o una pared. Con 0 no salta ninguna."),
    ("Trail", "Estela"),
    ("How long the trail your wings leave in the air lasts. At 0 there is none.", "Lo que tarda en apagarse la estela que dejan tus alas en el aire. Con 0 no hay."),
    ("Fighters", "Cazas"),
    ("Towers", "Torres"),
    ("Daga", "Daga"),
    ("Martillo", "Martillo"),
    ("Tridente", "Tridente"),
    ("Manta", "Manta"),
    ("Lanza", "Lanza"),
    // GENERAL.
    ("Language", "Idioma"),
    ("The language of everything you read in the game. It changes right away; save it to start like this.", "El idioma de todo lo que se lee en el juego. Cambia en el momento; guárdalo para que se abra así."),
    ("Levels", "Niveles"),
    ("The levels to play. A random maze is different every time and uses the size, buildings and walls of this page.", "Los niveles que se juegan. Un laberinto al azar es distinto cada vez, y usa el tamaño, los edificios y los muros de esta página."),
    ("Width", "Ancho"),
    ("cells", "huecos"),
    ("Cells of the deck, from side to side.", "Huecos de la cubierta, de lado a lado."),
    ("Length", "Largo"),
    ("Cells of the deck, from the bow to the stern. In the game's levels it is four times the width.", "Huecos de la cubierta, de proa a popa. En los niveles del juego es cuatro veces el ancho."),
    ("Buildings", "Edificios"),
    ("random maze", "laberinto al azar"),
    ("Buildings in a random maze, each one with a tunnel. If they don't all fit, there are fewer.", "Edificios de un laberinto al azar, cada uno con un túnel. Si no caben todos, hay menos."),
    ("Walls", "Muros"),
    ("Cells with a wall in a random maze. They never close off any area.", "Huecos con muro en un laberinto al azar. Nunca dejan una zona cerrada."),
    ("Building height", "Altura de edificios"),
    ("How tall the buildings are, in every level.", "Lo altos que son los edificios, en todos los niveles."),
    ("Wall height", "Altura de muros"),
    ("How tall the walls are, in every level.", "Lo altos que son los muros, en todos los niveles."),
    ("Tunnel height", "Altura de túneles"),
    ("How tall the tunnels are inside. Low tunnels are harder to fly through.", "Lo altos que son los túneles por dentro. Los bajos son más difíciles de atravesar."),
    ("Low obstacles", "Obstáculos bajos"),
    ("Puts the low fences of the levels, and those of the random maze.", "Pone las vallas bajas de los niveles, y las del laberinto al azar."),
    ("Obstacles", "Obstáculos"),
    ("Low fences in a random maze. They need low obstacles switched on.", "Vallas bajas de un laberinto al azar. Hacen falta los obstáculos bajos encendidos."),
    ("Obstacle height", "Altura de obstáculos"),
    ("How tall the low obstacles are.", "Lo altos que son los obstáculos bajos."),
    ("Around the ship", "Alrededor de la nave"),
    ("Fly around the ship", "Volar alrededor"),
    ("On, you can leave the deck and fly around the whole command ship, underneath too. Off, you stay above the deck.", "Encendido, se puede salir de la cubierta y volar alrededor de toda la nave capital, también por debajo. Apagado, solo por encima de la cubierta."),
    ("Space around it", "Espacio alrededor"),
    ("How far from the ship you can go, on every side.", "Lo que se puede alejar uno de la nave, por todos los lados."),
    ("The hull is always down", "El casco siempre abajo"),
    ("On, outside the deck down is always the nearest part of the ship, for you and for everybody else. Off, down is always the same.", "Encendido, por fuera de la cubierta abajo es siempre el trozo de nave más cercano, para ti y para todos los demás. Apagado, abajo es siempre el mismo sitio."),
    ("Turn around the edges", "Giro en los bordes"),
    ("How fast you turn, at most, when you go from one side of the ship to another.", "Lo rápido que se gira, como mucho, al pasar de un lado de la nave a otro."),
    ("Points on the hull", "Puntos en el casco"),
    ("Strategic points on the sides and the belly of the ship, besides the four on the deck. At 0 there are none.", "Puntos estratégicos en los costados y la panza de la nave, además de los cuatro de la cubierta. Con 0 no hay."),
    ("Towers on the hull", "Torres en el casco"),
    ("Towers standing on the sides and the belly, besides those of the deck. Where the deck has none, there are none here either.", "Torres de pie sobre los costados y la panza, además de las de la cubierta. Si la cubierta no lleva ninguna, aquí tampoco hay."),
    ("Fighters outside", "Cazas por fuera"),
    ("% of the fighters", "% de los cazas"),
    ("How many of the fighters of the level fly around the hull instead of over the deck.", "Cuántos de los cazas del nivel vuelan alrededor del casco y no por encima de la cubierta."),
    ("Hovercraft outside", "Aerodeslizadores por fuera"),
    ("% of the hovercraft", "% de los aerodeslizadores"),
    ("How many of the hovercraft of the level fly around the hull instead of over the deck.", "Cuántos de los aerodeslizadores del nivel vuelan alrededor del casco y no por encima de la cubierta."),
    ("Mechas on the hull", "Mechas por el casco"),
    ("% of the mechas", "% de los mechas"),
    ("Light mechas on the hull", "Mechas ligeros por el casco"),
    ("% of the light mechas", "% de los mechas ligeros"),
    ("How many of the light mechas of the level walk on the sides and the belly of the ship.", "Cuántos de los mechas ligeros del nivel andan por los costados y la panza de la nave."),
    ("Damage strength", "Fuerza del daño"),
    ("How much of the damage of its weapons it really does, to your life and to your shield. At 60, each shot does 40 % less than the same one of a mecha.", "Cuánto del daño de sus armas hace de verdad, a tu vida y a tu escudo. Con 60, cada disparo hace un 40 % menos que el mismo de un mecha."),
    ("How many of the mechas of the level walk on the sides and the belly of the ship.", "Cuántos de los mechas del nivel andan por los costados y la panza de la nave."),
    ("Maze on the deck", "Laberinto en la cubierta"),
    ("On, the deck has the walls and buildings of the maps. Off, only a few constructions of the ship itself.", "Encendido, la cubierta lleva los muros y los edificios de los mapas. Apagado, solo unas cuantas construcciones de la propia nave."),
    ("Constructions on the deck", "Construcciones en la cubierta"),
    ("Small groups plated like the ship. They need the maze switched off.", "Grupos pequeños de la misma chapa que la nave. Hace falta el laberinto apagado."),
    ("Constructions on the hull", "Construcciones en el casco"),
    ("Small groups plated like the ship, all over the sides and the belly.", "Grupos pequeños de la misma chapa que la nave, por todos los costados y la panza."),
    ("Edge of the zone: turn back to the ship", "Límite de la zona: vuelve hacia la nave"),
    ("Attack the ship", "Atacar la nave"),
    ("Win by destroying the strategic points and the bridge. Switched off, by destroying all the enemies.", "Se gana al destruir los puntos estratégicos y el puente. Apagado, al destruir a todos los enemigos."),
    ("Ending sequence", "Escena final"),
    ("Beating a level shows the ship blow up, and you set course for the next one. Off, a countdown.", "Al superar un nivel se ve reventar la nave y pones rumbo a la siguiente. Apagado, una cuenta atrás."),
    ("Which ending sequence", "Cuál de ellas"),
    ("Random: a different one from the last. Overtake: the camera looks back. Flyby: camera cuts, like in a film. Dive: seen from above. Keel: seen from below.", "Al azar: distinta de la última. Adelanto: la cámara mira atrás. Cruce: con cortes, como en el cine. Picado: desde arriba. Quilla: desde abajo."),
    ("Overtake", "Adelanto"),
    ("Flyby", "Cruce"),
    ("Dive", "Picado"),
    ("Keel", "Quilla"),
    ("Strategic point life", "Vida de los puntos"),
    ("points", "puntos"),
    ("Damage each strategic point takes. They feed the shield of the bridge.", "El daño que aguanta cada punto estratégico. Dan energía al escudo del puente."),
    ("Bridge light life", "Vida de las luces"),
    ("Damage each light of the bridge takes, once its shield is down.", "El daño que aguanta cada luz del puente, cuando ya no tiene escudo."),
    ("Strategic point blast", "Explosión de puntos"),
    ("times a mecha", "veces un mecha"),
    ("How much bigger the explosion of a strategic point is than the one of a mecha.", "Cuánto mayor es la explosión de un punto estratégico que la de un mecha."),
    ("Blast damage", "Rotura"),
    ("% of the point", "% del punto"),
    ("How much of the strategic point is blown up, from the top. At 0 it stays standing.", "Qué parte del punto estratégico salta por los aires, desde arriba. Con 0 se queda en pie."),
    ("Blast debris", "Trozos"),
    ("pieces", "trozos"),
    ("Pieces of the strategic point that fly off when it explodes. The fewer there are, the bigger they get.", "Los trozos del punto estratégico que salen volando al explotar. Cuantos menos son, más grandes."),
    ("Radar range", "Alcance del radar"),
    ("Enemies further away are shown on its edge. With 0 there is no radar.", "Los enemigos que están más lejos se ven en el borde. Con 0 no hay radar."),
    ("Power-ups", "Ayudas"),
    ("per level", "por nivel"),
    ("Targets with health or a weapon inside that appear in each level.", "Las dianas con salud o un arma dentro que salen en cada nivel."),
    ("Power-ups at once", "Ayudas a la vez"),
    ("How many can be waiting at the same time.", "Cuántas puede haber esperando al mismo tiempo."),
    ("Time between power-ups", "Tiempo entre ayudas"),
    ("seconds", "segundos"),
    ("More or less, from one to the next.", "Más o menos, de una a la siguiente."),
    ("Health power-up", "Ayuda de salud"),
    ("plates", "placas"),
    ("Practice targets", "Dianas de práctica"),
    ("Targets spread around the board. They only count to win when there are no enemies.", "Dianas repartidas por el tablero. Solo cuentan para ganar si no hay enemigos."),
    ("Mouse speed", "Velocidad del ratón"),
    ("How fast the sight moves with the mouse.", "Lo rápido que se mueve la mira con el ratón."),
    ("Volume", "Volumen"),
    ("With 0 there is no sound.", "Con 0 no hay sonido."),
    ("Camera angle", "Ángulo de la cámara"),
    ("degrees", "grados"),
    ("degrees/s", "grados/s"),
    ("How wide the view starts. The mouse wheel changes it while you play.", "Lo abierta que empieza la vista. Se cambia con la rueda del ratón mientras juegas."),
    ("Full Screen", "Pantalla completa"),
    ("The game takes up the whole screen. Off, it plays in a maximized window. It changes right away; save it to start like this.", "El juego ocupa toda la pantalla. Apagado, una ventana maximizada. Cambia en el momento; guárdalo para que se abra así."),
    ("Window width", "Ancho de la ventana"),
    ("pixels", "píxeles"),
    ("Size of the game window when it is not maximized or in full screen.", "El tamaño de la ventana cuando no está maximizada ni a pantalla completa."),
    ("Window height", "Alto de la ventana"),
    ("Floor light detail", "Detalle de la luz"),
    ("The higher, the smoother the light on the floor. Lower it if the game runs slowly.", "Cuanto más alto, más suave es la luz del suelo. Bájalo si el juego va lento."),
    ("Floor", "Suelo"),
    ("Sky", "Cielo"),
    ("Wall and building edges", "Aristas de muros y edificios"),
    ("Edge intensity", "Intensidad de aristas"),
    ("How strong the colour of the edges is. At 0 they are not drawn.", "Lo fuerte que es el color de las aristas. Con 0 no se dibujan."),
    ("Edge width", "Ancho de aristas"),
    ("Radar and status size", "Tamaño del radar y del estado"),
    ("The size of the two circles at the bottom: the radar, and the one with the life, the shield and the weapons.", "Lo que miden los dos círculos de abajo: el radar, y el de la vida, el escudo y las armas."),
    ("Life bar", "Barra de la vida"),
    ("Shield bar", "Barra del escudo"),
    ("Shot length", "Largo de los disparos"),
    ("How long the shots look, yours and the enemies'. The Cannon ones are longer.", "Lo largos que se ven los disparos, los tuyos y los de los enemigos. Los del Cañón, más."),
    ("Shot width", "Ancho de los disparos"),
    ("How wide the shots look. It doesn't change what they hit.", "Lo anchos que se ven los disparos. No cambia a qué le dan."),
    ("% of a cell", "% de un hueco"),
    ("How wide the edges are. From far away they never get too thin to see.", "Lo anchas que son las aristas. De lejos nunca son tan finas que no se vean."),
    ("Your engines", "Tus motores"),
    ("Enemy engines", "Motores enemigos"),
    ("Engines of red enemies", "Motores de los rojos"),
    ("Strategic points and bridge", "Puntos estratégicos y puente"),
    ("Targets", "Dianas"),
    ("Ship under the deck", "Nave bajo la cubierta"),
    ("Ship turbine speed", "Giro de la turbina"),
    ("turns per minute", "vueltas por minuto"),
    ("How fast the intakes of the Daga and the Tridente spin. At 0 they stand still.", "Lo rápido que giran las turbinas de la Daga y del Tridente. Con 0 están paradas."),
    ("Ship turbine fire", "Fuego de la turbina"),
    ("Turbine fire intensity", "Intensidad del fuego"),
    ("How bright the fire inside the turbine is. At 0 it is out.", "Lo que brilla el fuego dentro de la turbina. Con 0 está apagado."),
    ("Stars", "Estrellas"),
    ("How many there are in the sky. At 0 there are none.", "Cuántas hay en el cielo. Con 0 no hay ninguna."),
    ("Distant fleet", "Flota lejana"),
    ("The ships of the other levels, far away. Those you have beaten are wrecked. Only for show.", "Las naves de los demás niveles, a lo lejos. Las que has vencido están rotas. Solo son de adorno."),
    ("Fleet distance", "Distancia de la flota"),
    ("metres", "metros"),
    ("From your target to each of them. A cell is 5 metres.", "De tu objetivo a cada una. Un hueco son 5 metros."),
    // CHEATS.
    ("God mode", "Modo dios"),
    ("Nothing takes plates or lives away. Hovercraft still slow you down.", "Nada te quita placas ni vidas. Los aerodeslizadores te siguen frenando."),
    ("No reload", "Sin recarga"),
    ("Shooting doesn't use up the bar of any weapon.", "Disparar no gasta la barra de ningún arma."),
    // SHIP.
    ("Speed", "Velocidad"),
    ("cells per second", "huecos por segundo"),
    ("Damage per shot", "Daño por disparo"),
    ("Blaster: capacity", "Blaster: capacidad"),
    ("shots", "disparos"),
    ("Shots in a full bar.", "Los disparos de una barra llena."),
    ("Fire rate", "Cadencia"),
    ("shots per second", "disparos por segundo"),
    ("With the normal weapon, while its bar lasts.", "Con el arma normal, mientras le queda barra."),
    ("Recharge speed", "Recarga"),
    ("Blaster: recharge", "Blaster: recarga"),
    ("How fast the bars of all the weapons but the Blaster fill up again.", "Lo rápido que se vuelven a llenar las barras de todas las armas, menos la del Blaster."),
    ("Menus", "Menús"),
    ("{}: full bar", "{}: barra llena"),
    ("{} shots", "{} disparos"),
    ("{} bombs", "{} bombas"),
    ("% of the fire rate", "% de la cadencia"),
    ("How fast its bar fills up again.", "Lo rápido que se vuelve a llenar su barra."),
    ("Colour", "Color"),
    ("Model", "Modelo"),
    ("Lives", "Vidas"),
    ("Lives in each level.", "Las vidas de cada nivel."),
    ("Armour", "Blindaje"),
    ("Shield", "Escudo"),
    ("When you appear, nobody sees you or hurts you for this long.", "Al aparecer, nadie te ve ni te hace daño durante este tiempo."),
    ("Crash damage", "Daño por choque"),
    ("Crash push", "Empuje al chocar"),
    ("How hard hitting an enemy pushes you away.", "La fuerza con la que sales despedida al chocar con un enemigo."),
    ("Time to start healing", "Espera para curarse"),
    ("Rapid: fire rate", "Rápido: cadencia"),
    ("per second", "por segundo"),
    ("How fast it shoots.", "Lo rápido que dispara."),
    ("triGun: fire rate", "triGun: cadencia"),
    ("Cannon: fire rate", "Cañón: cadencia"),
    ("Full damage per cannon", "Daño entero por cañón"),
    ("Advanced weapons", "Armas Avanzado"),
    ("Off, the left button shoots and the right one shoots at shields, with the same weapon. On, the ships also carry auxiliary weapons, which are chosen apart.", "Apagado, el botón izquierdo dispara y el derecho dispara a los escudos, con la misma arma. Encendido, las naves llevan además armas auxiliares, que se eligen aparte."),
    ("Every cannon of the ship fires at once. Off, they share the damage of the shot. On, each projectile does all of it: a ship with four cannons hits four times as hard.", "Todos los cañones de la nave disparan a la vez. Apagado, se reparten el daño del disparo. Encendido, cada proyectil lo hace entero: una nave con cuatro cañones pega cuatro veces más."),
    ("Capacity", "Capacidad"),
    ("bombs", "bombas"),
    ("Drop rate", "Cadencia"),
    ("How fast you can drop them.", "Lo rápido que puedes soltarlas."),
    ("Damage", "Daño"),
    ("Taken from every enemy the blast reaches.", "El que recibe cada enemigo al que alcanza la explosión."),
    ("Blast reach", "Alcance"),
    ("mecha widths", "anchos de mecha"),
    ("How far the blast goes from where the bomb lands.", "Hasta dónde llega la explosión desde donde cae la bomba."),
    ("Shots that do no damage, but slow enemies down.", "Disparos que no hacen daño, pero frenan a los enemigos."),
    ("How fast you can fire them.", "Lo rápido que puedes dispararlos."),
    ("Slowdown per shot", "Freno por disparo"),
    ("How much slower the enemy moves, turns and shoots. Several add up, to 70 % at most.", "Lo que se frena el enemigo al moverse, girar y disparar. Varios se suman, hasta el 70 %."),
    ("Slowdown time", "Tiempo de freno"),
    ("How long each slowdown lasts.", "Lo que dura cada freno."),
    // ENEMIES.
    ("Alert time", "Tiempo de alerta"),
    ("seconds, all enemies", "segundos, todos"),
    ("%, all enemies", "%, todos"),
    ("per projectile", "por proyectil"),
    ("How long they stay under cover after being hit by someone they can't see. With 0 they never hide.", "Cuánto siguen a cubierto después de que les dé alguien a quien no ven. Con 0 nunca se esconden."),
    ("Shooting at once", "Disparan a la vez"),
    ("mechas and fighters", "mechas y cazas"),
    ("How many mechas and fighters, together, can shoot at you at the same time. The others wait for their turn.", "Cuántos mechas y cazas, juntos, te pueden disparar al mismo tiempo. Los demás esperan su turno."),
    ("Your front", "Tu frente"),
    ("Enemies only shoot at you when they are inside this angle in front of your ship. At 360 they shoot from anywhere.", "Los enemigos solo te disparan si están dentro de este ángulo delante de tu nave. Con 360, desde cualquier sitio."),
    ("Their front", "Su frente"),
    ("Enemies only shoot at you when you are inside this angle in front of them. At 360 it doesn't matter where they face.", "Los enemigos solo te disparan si estás dentro de este ángulo delante de ellos. Con 360 da igual hacia dónde miren."),
    ("Multiplier", "Multiplicador"),
    ("Multiplies the number of them in every level: at 200 % there are twice as many. The levels keep getting harder.", "Multiplica los que hay en cada nivel: con 200 % hay el doble. Los niveles siguen siendo cada vez más difíciles."),
    ("How many", "Cuántos"),
    ("How many there are when the level doesn't say. To change the game's levels, use the multiplier.", "Los que hay cuando el nivel no lo dice. Para cambiar los niveles del juego, usa el multiplicador."),
    ("Toughness", "Dureza"),
    ("How much each plate resists: at 3, it takes three times as much damage to destroy them.", "Lo que resiste cada placa: con 3, hace falta el triple de daño para destruirlos."),
    ("Escape speed", "Velocidad de huida"),
    ("How fast they run away to hide when you shoot at them.", "Lo rápido que huyen a esconderse cuando les disparas."),
    ("Their shots slow you down. Several add up, to 70 % at most.", "Sus disparos te frenan. Varios se suman, hasta el 70 %."),
    ("Sight", "Vista"),
    ("How far they can see you.", "Desde lo lejos que te pueden ver."),
    ("Firing range", "Alcance"),
    ("How far they can shoot at you. They need to see you too.", "Desde lo lejos que te pueden disparar. Además te tienen que ver."),
    ("Parting shots", "Al dejarlas atrás"),
    ("How long they can still shoot at you once you leave them behind.", "Lo que aún te pueden disparar cuando las dejas atrás."),
    ("Time between shots", "Tiempo entre disparos"),
    ("The time each one needs between two shots.", "Lo que cada uno necesita entre dos disparos."),
    ("hovercraft", "aerodeslizadores"),
    ("How many hovercraft can shoot at you at the same time. The others wait for their turn.", "Cuántos aerodeslizadores te pueden disparar al mismo tiempo. Los demás esperan su turno."),
    ("Both behave the same.", "Los dos se comportan igual."),
    ("The three behave the same.", "Los tres se comportan igual."),
    ("Distance", "Separación"),
    ("ship lengths", "largos de nave"),
    ("The gap enemies of any kind keep between each other and with you, in lengths of the bigger ship. At 0 they only try not to touch.", "El hueco que dejan los enemigos de cualquier tipo entre ellos y contigo, en largos de la nave mayor. Con 0 solo procuran no tocarse."),
    ("Patrol area", "Zona de patrulla"),
    ("Time between moves", "Tiempo entre maniobras"),
    ("How often it climbs a wall or jumps, more or less.", "Cada cuánto trepa por una pared o salta, más o menos."),
    ("Climbing speed", "Velocidad al trepar"),
    ("How fast it climbs the buildings. While it climbs, it cannot shoot. With 0 it does not climb.", "Lo rápido que trepa por los edificios. Mientras trepa no puede disparar. Con 0 no trepa."),
    ("Jump length", "Largo del salto"),
    ("How far its jumps reach. With less than 2 it does not jump.", "Hasta dónde llegan sus saltos. Con menos de 2 no salta."),
    ("Jump height", "Alto del salto"),
    ("How much higher than where it stands it can land.", "Cuánto más arriba de donde está puede caer."),
    ("Each mecha patrols this far around the place where it starts.", "Hasta dónde patrulla cada mecha alrededor de donde empieza."),
    ("Chase speed", "Velocidad al perseguir"),
    ("How fast they come after you once they have seen you.", "Lo rápido que van a por ti cuando te han visto."),
    ("in every level", "en cada nivel"),
    ("They stand still, spread evenly along both sides of the ship.", "Están quietas, repartidas por igual a los dos lados de la nave."),
    ("hits per plate", "impactos por placa"),
    ("Hits it takes to break each plate, however strong your shots are.", "Los impactos que cuesta romper cada placa, por fuertes que sean tus disparos."),
    ("Cannon life", "Vida del cañón"),
    ("Damage their cannon takes before breaking. Without it, the Tower can't do anything.", "El daño que aguanta su cañón antes de romperse. Sin él, la Torre no puede hacer nada."),
    ("Tower blast", "Explosión de la Torre"),
    ("How much bigger the explosion of a Tower is than the one of a mecha.", "Cuánto mayor es la explosión de una Torre que la de un mecha."),
    ("Tower debris", "Trozos de la Torre"),
    ("Pieces that fly off when a Tower explodes. The fewer there are, the bigger they get.", "Los trozos que salen volando al explotar una Torre. Cuantos menos son, más grandes."),
    ("Cannon blast", "Explosión del cañón"),
    ("How much bigger the explosion of the cannon of a Tower is than the one of a mecha.", "Cuánto mayor es la explosión del cañón de una Torre que la de un mecha."),
    ("Cannon debris", "Trozos del cañón"),
    ("Pieces that fly off when the cannon of a Tower breaks. The fewer there are, the bigger they get.", "Los trozos que salen volando al romperse el cañón de una Torre. Cuantos menos son, más grandes."),
    ("Rocket towers", "Torres de cohetes"),
    ("Hangars", "Hangares"),
    ("Hangars on the deck", "Hangares en la cubierta"),
    ("Two on every deck: fighters and hovercraft come out of one, mechas out of the other. They need the maze switched off.", "Dos en cada cubierta: de uno salen cazas y aerodeslizadores, y del otro mechas. Hace falta que el laberinto esté apagado."),
    ("Time per enemy", "Tiempo por enemigo"),
    ("Every this many seconds, one of the enemies you have shot down comes back.", "Cada tantos segundos vuelve uno de los enemigos que has eliminado."),
    ("Reinforce below", "Reponer por debajo de"),
    ("% of the enemies", "% de los enemigos"),
    ("They start when fewer than these are left on the deck, and go on until all of them are back. At 0 they never come.", "Empiezan cuando en la cubierta quedan menos de estos, y siguen hasta que vuelven a estar todos. Con 0 no vienen nunca."),
    ("Only your shield breaker wears it down. Until it falls, nothing else hurts them.", "Solo lo gasta tu rompescudos. Hasta que cae, nada más les hace daño."),
    ("Damage they take once the shield is down. A destroyed hangar brings nobody back.", "El daño que aguantan sin el escudo. Un hangar destruido ya no repone a nadie."),
    ("Hangar blast", "Explosión del hangar"),
    ("How much bigger the explosion of a hangar is than the one of a mecha.", "Las veces que la explosión de un hangar es mayor que la de un mecha."),
    ("Hangar debris", "Trozos del hangar"),
    ("Pieces that fly off when a hangar explodes. The fewer there are, the bigger they get.", "Los trozos que saltan cuando revienta un hangar. Cuantos menos hay, más grandes son."),
    ("Door colour", "Color de la puerta"),
    ("Dagger armour", "Blindaje del Dagger"),
    ("Aguijon hull", "Casco del Aguijón"),
    ("Cobra hull", "Casco de la Cobra"),
    ("Libelula hull", "Casco de la Libélula"),
    ("Launcher life", "Vida de las lanzaderas"),
    ("points, each", "puntos, cada una"),
    ("Damage each of its two launchers takes before breaking. With one broken, it goes on with the other.", "El daño que aguanta cada una de sus dos lanzaderas antes de romperse. Con una rota, sigue con la otra."),
    ("Rockets per salvo", "Cohetes por salva"),
    ("each launcher", "cada lanzadera"),
    ("How many a launcher fires in a row before it reloads. Then it is the turn of the other one.", "Los que lanza seguidos una lanzadera antes de recargarse. Después le toca a la otra."),
    ("Time between rockets", "Tiempo entre cohetes"),
    ("The time between two rockets of the same salvo.", "El tiempo entre dos cohetes de la misma salva."),
    ("Reload time", "Tiempo de recarga"),
    ("How long each launcher needs to reload once it is empty.", "Lo que tarda cada lanzadera en recargarse cuando se queda vacía."),
    ("Rocket speed", "Velocidad de los cohetes"),
    ("They fly straight and don't follow you. Laser shots fly at 18.", "Van rectos y no te siguen. Los disparos láser van a 18."),
    ("Aim correction", "Corrección de tiro"),
    ("How well they aim where you are going to be, turns included. At 0 % they aim where you are.", "Lo bien que apuntan adonde vas a estar, contando tus giros. Con 0 % apuntan adonde estás."),
    ("per rocket", "por cohete"),
    ("Life each rocket takes from your ship when your shield is down.", "La vida que cada cohete le quita a tu nave cuando no tienes escudo."),
    ("What each rocket takes from your shield while it is up.", "Lo que cada cohete le quita a tu escudo mientras está en pie."),
    ("They stand still on both sides of the ship, between the Towers.", "Están quietas a los dos lados de la nave, entre las Torres."),
    ("How many on the hull", "Cuántas en el casco"),
    ("Rocket towers on the sides and the belly, besides those of the deck. Where the deck has none, there are none here either.", "Torres de cohetes por los costados y la panza, además de las de la cubierta. Si la cubierta no lleva ninguna, aquí tampoco hay."),
    ("How much bigger the explosion of a rocket tower is than the one of a mecha.", "Cuánto mayor es la explosión de una torre de cohetes que la de un mecha."),
    ("Pieces that fly off when a rocket tower explodes. The fewer there are, the bigger they get.", "Los trozos que salen volando al explotar una torre de cohetes. Cuantos menos son, más grandes."),
    ("Launcher blast", "Explosión de las lanzaderas"),
    ("How much bigger the explosion of one of its launchers is than the one of a mecha.", "Cuánto mayor es la explosión de una de sus lanzaderas que la de un mecha."),
    ("Launcher debris", "Trozos de las lanzaderas"),
    ("Pieces that fly off when a launcher breaks. The fewer there are, the bigger they get.", "Los trozos que salen volando al romperse una lanzadera. Cuantos menos son, más grandes."),
    // CAPITAL SHIPS.
    ("Ships in the levels", "Naves de los niveles"),
    ("One of each: every level has a different ship, in this order: Daga, Martillo, Tridente, Manta and Lanza. Or the same one in all of them. Random: drawn in each game, without repeating any until all five are out.", "Una de cada: cada nivel tiene una nave distinta, por este orden: Daga, Martillo, Tridente, Manta y Lanza. O la misma en todos. Al azar: se sortean en cada partida, sin repetir ninguna hasta que salen las cinco."),
    ("One of each", "Una de cada"),
    ("Always Daga", "Siempre la Daga"),
    ("Always Martillo", "Siempre el Martillo"),
    ("Always Tridente", "Siempre el Tridente"),
    ("Always Manta", "Siempre la Manta"),
    ("Always Lanza", "Siempre la Lanza"),
    ("How many of them defend this ship, in every level where it appears. At \"Level\", as many as the level says.", "Los que defienden esta nave, en todos los niveles en los que sale. Con «Nivel», los que diga el nivel."),
    ("Random", "Al azar"),
    // LEVELS.
    ("The capital ship of each level, and its enemies before the multipliers. SAVE writes them in the file of each map.", "La nave capital de cada nivel, y sus enemigos antes de los multiplicadores. GUARDAR los escribe en el fichero de cada mapa."),
    ("Capital ship", "Nave capital"),
    ("General", "General"),
    ("General ({})", "General ({})"),
    ("General: what the other pages say. In grey, without buttons: what that ship sets in CAPITAL SHIPS.", "General: lo que digan las otras páginas. En gris, sin botones: lo que pone esa nave en NAVES CAPITALES."),
    ("The random maze has no files: change it in ENEMIES and CAPITAL SHIPS.", "El laberinto al azar no tiene ficheros: se cambia en ENEMIGOS y NAVES CAPITALES."),
    ("The levels are back to what their files say", "Los niveles están otra vez como en sus ficheros"),
    ("Files: {}", "Ficheros: {}"),
    ("Strategic point toughness", "Dureza de los puntos"),
    ("The damage each strategic point of this ship can take. At \"Level\", the same as in GENERAL › Game.", "El daño que aguanta cada punto estratégico de esta nave. Con «Nivel», el de GENERAL › Partida."),
    ("Bridge toughness", "Dureza del puente"),
    ("each light", "cada luz"),
    ("The damage each light of its bridge can take. At \"Level\", the same as in GENERAL › Game.", "El daño que aguanta cada luz de su puente. Con «Nivel», el de GENERAL › Partida."),
    // La nave de cada partida, y la ficha de cada una.
    ("Arrow", "Arrow"),
    ("Claw", "Claw"),
    ("Gunner", "Gunner"),
    ("Harpoon", "Harpoon"),
    ("Falcon", "Falcon"),
    ("Kross", "Kross"),
    ("FlatWing", "FlatWing"),
    ("+{} life", "+{} de vida"),
    ("SHIPS", "NAVES"),
    ("ALL SHIPS", "TODAS LAS NAVES"),
    ("Ship already picked", "Nave ya elegida"),
    ("The one picked when you press START. There you can choose another one for each game.", "La que sale elegida al pulsar EMPEZAR. Ahí se puede coger otra para cada partida."),
    ("Damage of each projectile. A triGun shot fires three.", "El daño de cada proyectil. El triGun lanza tres en cada disparo."),
    ("Without speeding up or slowing down. The speed of the enemies doesn't depend on it.", "Sin acelerar ni frenar. La de los enemigos no depende de ella."),
    ("The damage it can take before losing all its plates. The next hit destroys it.", "El daño que aguanta antes de quedarse sin placas. El siguiente golpe la destruye."),
    ("% of each hit", "% de cada golpe"),
    ("The part of the damage of each hit that it stops. At 50, your ship lasts twice as long.", "La parte del daño de cada golpe que para. Con 50, tu nave aguanta el doble."),
    ("per shot", "por disparo"),
    ("Damage of each shot of the normal weapon, the Blaster.", "El daño de cada disparo del arma normal, el Blaster."),
    ("each of the three", "cada uno de los tres"),
    ("How many it carries. They come back on their own.", "Las que lleva. Vuelven solas."),
    ("each bomb", "cada bomba"),
    ("Enemy base speed", "Velocidad base enemiga"),
    ("The speed of each enemy is a percentage of this one: it is the Arrow's, whatever ship you fly.", "La de cada enemigo es un tanto por ciento de esta: es la de la Arrow, lleves la nave que lleves."),
    ("% of the base", "% de la base"),
    ("How fast they move, compared to the enemy base speed of GENERAL › Game.", "Lo que corren, comparado con la velocidad base enemiga de GENERAL › Partida."),
    ("Life each of their shots takes from your ship, before its armour.", "La vida que quita a tu nave cada disparo suyo, antes del blindaje."),
    ("Life each of their shots takes from your ship, before its armour, besides slowing it down.", "La vida que quita a tu nave cada disparo suyo, antes del blindaje, además de frenarla."),
    ("What hitting a wall or an enemy costs you, before the armour.", "Lo que te cuesta darte contra una pared o un enemigo, antes del blindaje."),
    ("Life that health gives back to your ship.", "La vida que devuelve la salud a tu nave."),
    ("Without being hurt, before life comes back.", "Sin recibir daño, antes de que empiece a volver la vida."),
    ("Time per point", "Tiempo por punto"),
    ("How long each point of life takes to come back.", "Lo que tarda en volver cada punto de vida."),
    ("Choose your ship", "Elige tu nave"),
    ("TAKE OFF", "DESPEGAR"),
    ("The fastest guns, and some armour to get close.", "Los cañones más rápidos, y algo de blindaje para acercarse."),
    ("The fastest and most fragile. Every shot hits hard.", "La más rápida y la más frágil. Cada disparo pega fuerte."),
    ("Heavy armour: made to take a beating.", "Muy blindada: hecha para aguantar golpes."),
    ("Agile, and with the most powerful triGun.", "Ágil, y con el triGun más potente."),
    ("A bomber: light, fast and loaded with bombs.", "Un bombardero: ligero, rápido y cargado de bombas."),
    ("Life", "Vida"),
    ("Firepower", "Potencia de fuego"),
    ("{} per second", "{} por segundo"),
    ("Weapon", "Arma"),
    ("Shots per second", "Disparos por segundo"),
    ("Full bar", "Barra llena"),
    ("{} of {}", "{} de {}"),
    ("Main weapons", "Armas principales"),
    ("Empty slot", "Hueco vacío"),
    ("Remove", "Quitar"),
    ("Click on a weapon, or drag it to a slot", "Haz clic en un arma, o arrástrala a un hueco"),
    ("Click on it or drag it to a slot. Each weapon, only once.", "Haz clic en ella o arrástrala a un hueco. Cada arma, una sola vez."),
    ("Its numbers are the same for every ship: ALL SHIPS › Slowdown.", "Sus números son los mismos en todas: TODAS LAS NAVES › Ralentizador."),
    ("Choose a weapon above to fill it.", "Elige un arma de arriba para llenarlo."),
    ("Leave at least one weapon", "Deja al menos un arma"),
    ("Default: {}.", "De serie: {}."),
    ("Slows down", "Frena"),
    ("The all-round weapon. Its bar refills much faster than the others.", "El arma de siempre. Su barra se recarga mucho antes que las demás."),
    ("It shoots very fast. The power-ups of each level fill its bar.", "Dispara muy rápido. Las ayudas de cada nivel le llenan la barra."),
    ("Three shots at once, in a triangle. The power-ups fill its bar.", "Tres disparos a la vez, en triángulo. Las ayudas le llenan la barra."),
    ("Slow, but every shot hits very hard. The power-ups fill its bar.", "Lento, pero cada disparo pega muy fuerte. Las ayudas le llenan la barra."),
    ("They fall to the ground and hurt every enemy near. They come back on their own.", "Caen al suelo y dañan a todos los enemigos cercanos. Vuelven solas."),
    ("Shield breaker", "Rompescudos"),
    ("Main weapon", "Arma principal"),
    ("Auxiliaries", "Auxiliares"),
    ("First", "Primera"),
    ("Second", "Segunda"),
    ("Behaviour", "Conducta"),
    ("Shield and weapons", "Escudo y armas"),
    ("{} to shields", "{} a escudos"),
    (", +{} per second", ", +{} por segundo"),
    ("Pick one with E, and fire it with the right button, without putting the main weapon away.", "Se elige una con la E, y se dispara con el botón derecho, sin dejar la principal."),
    ("The only weapon that wears shields down. It takes no life. It reloads on its own.", "La única arma que gasta los escudos. No quita vida. Se recarga sola."),
    ("It slows down the enemies it hits. It reloads on its own.", "Frena a los enemigos a los que da. Se recarga solo."),
    ("It shoots three times faster than the Blaster.", "Dispara tres veces más deprisa que el Blaster."),
    ("Three shots at once, in a triangle.", "Tres disparos a la vez, en triángulo."),
    ("Half as fast as the Blaster, but it hits harder.", "La mitad de rápido que el Blaster, pero pega más fuerte."),
    ("One shot each time.", "Un disparo cada vez."),
    ("It only wears your shield down, and it is the one they use while it is up.", "Solo gasta tu escudo, y es la que usan mientras está en pie."),
    ("It slows you down and takes no life. They use it when your shield is down and, once you are slow, they change to the main weapon.", "Te frena y no quita vida. La usan cuando ya no tienes escudo y, una vez frenado, cambian al arma principal."),
    ("Each shot is from a single weapon: having more doesn't make them shoot more.", "Cada disparo es de una sola arma: con más armas no disparan más."),
    ("The one that does damage.", "La que hace daño."),
    ("While it is up you lose no life. With 0, the ship has none.", "Mientras está en pie no pierdes vida. Con 0, la nave no lleva."),
    ("While it is up they lose no plates. It doesn't come back. With 0, they have none.", "Mientras está en pie no pierden placas. No se regenera. Con 0, no llevan."),
    ("Regeneration", "Regeneración"),
    ("points per second", "puntos por segundo"),
    ("points per hit", "puntos por impacto"),
    ("How fast the shield comes back on its own. With 0, not until your next life.", "Lo deprisa que vuelve solo el escudo. Con 0, no vuelve hasta la vida siguiente."),
    ("Shield damage", "Daño al escudo"),
    ("What each hit takes from the shield of an enemy. It never takes life.", "Lo que quita cada impacto al escudo de un enemigo. Nunca quita vida."),
    ("What each hit takes from your shield. It never takes life.", "Lo que quita cada impacto a tu escudo. Nunca quita vida."),
    ("Start protection", "Protección inicial"),
    ("Shields", "Escudos"),
    ("Shield breaker colour", "Color del rompescudos"),
    ("The classic: balanced, with rapid fire and a cannon.", "La de siempre: equilibrada, con fuego rápido y cañón."),
    ("Slow and tough: missiles in its pods, and a well loaded triGun.", "Lenta y dura: misiles en sus cajas y un triGun bien cargado."),
    ("Arrows or a click to look at another one, and Enter to take off", "Flechas o un clic para ver otra, e Intro para despegar"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ajustes::{Control, SECCIONES};
    use std::collections::HashSet;

    /// Lo que va entre comillas al llamar a `t` o a `con` en el código.
    fn usados(codigo: &str) -> Vec<String> {
        let codigo = codigo.split("\nmod tests {").next().unwrap();
        let mut textos = Vec::new();
        for (i, _) in codigo
            .match_indices("t(")
            .chain(codigo.match_indices("con("))
        {
            let antes = codigo[..i].chars().next_back().unwrap();
            let resto = codigo[i..].split_once('(').unwrap().1.trim_start();
            if antes.is_alphanumeric() || "_.".contains(antes) || !resto.starts_with('"') {
                continue;
            }
            textos.push(resto[1..].split('"').next().unwrap().to_owned());
        }
        textos
    }

    #[test]
    fn todo_lo_que_se_lee_esta_traducido() {
        let textos: HashMap<_, _> = TEXTOS.iter().copied().collect();
        assert_eq!(textos.len(), TEXTOS.len(), "hay textos repetidos");
        for (ingles, espanol) in TEXTOS {
            let huecos = |t: &str| t.matches("{}").count();
            assert_eq!(huecos(ingles), huecos(espanol), "{ingles}");
            assert_eq!(ingles.lines().count(), espanol.lines().count(), "{ingles}");
        }
        let mut hacen_falta = HashSet::new();
        for codigo in [
            include_str!("juego.rs"),
            include_str!("configurador.rs"),
            include_str!("partidas.rs"),
            include_str!("hangar.rs"),
            include_str!("configurador/armeria.rs"),
        ] {
            let suyos = usados(codigo);
            assert!(suyos.len() > 4);
            hacen_falta.extend(suyos);
        }
        for seccion in SECCIONES {
            hacen_falta.insert(seccion.nombre.to_owned());
            for pagina in seccion.paginas {
                hacen_falta.insert(pagina.nombre.to_owned());
                for a in pagina.ajustes {
                    hacen_falta.extend([a.titulo, a.unidad, a.ayuda].map(str::to_owned));
                    if let Control::Lista(nombres) = a.control
                        && !["idioma", "nave"].contains(&a.nombre)
                    {
                        hacen_falta.extend(nombres.iter().map(|n| n.1.to_owned()));
                    }
                }
            }
        }
        let faltan: Vec<_> = (hacen_falta.iter())
            .filter(|t| !["", "%"].contains(&t.as_str()) && !textos.contains_key(t.as_str()))
            .collect();
        assert!(faltan.is_empty(), "{faltan:#?}");
    }

    #[test]
    fn cambia_de_idioma_y_rellena_los_huecos() {
        assert_eq!(con("Level: {} of {}", &[&2, &11]), "Level: 2 of 11");
        poner(Idioma::Espanol);
        assert_eq!(con("Level: {} of {}", &[&2, &11]), "Nivel: 2 de 11");
        assert_eq!(t("Paused"), "Pausa");
        assert_eq!(t("theHunt"), "theHunt");
        // Lo que se mete en un hueco no se vuelve a mirar.
        assert_eq!(con("Saved in {}", &[&"{}.conf"]), "Guardado en {}.conf");
        poner(Idioma::Ingles);
        assert_eq!(t("Paused"), "Paused");
    }
}
