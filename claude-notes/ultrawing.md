---
name: ultrawing
description: Tercer juego, UltraWing, una nave que nunca se para; qué pidió el usuario, qué está hecho, decisiones sin confirmar y qué falta
metadata:
  type: project
---

`lab/UltraWing` (crate `ultrawing`, v0.1.0, `ultrawing.conf`), creado el 2026-12-28 a partir de ICO Adventures 1.8.10. Git propio, con commits desde el 2026-12-28; en GitHub, público: github.com/edemingo/UltraWing.

**Lo que pidió:** el jugador es una nave, libre en todas direcciones y avanzando siempre; no sube más de lo alto de las torres. Los laberintos de siempre con paredes ×3, edificios ×4 y túneles por los que quepa. Objetivo: acabar con todos los enemigos de cada nivel. Se conservan Torres, tetraedros, hexaedros (**más adelante, tanques**) y dodecaedros (**más adelante, cazas enemigos**).

**Hecho (2026-12-28):** todo eso; 113 pruebas, 15/15 repeticiones, clippy limpio. `src/nave.rs` nuevo; los túneles salen de las antiguas rampas del mapa (`tablero.rs`, `perforar`).

**Naves:** se queda con las tres, elegidas en el `.conf`: `nave = Flecha` (por defecto), `Ala` o `XWing`. Lámina en `herramientas/ultrawing-naves.png`.

**Decidido por mí, sin confirmar:** sin jefe, octaedros ni estrellados (sus sitios los ocupan hexaedros y dodecaedros); escudo de 3 s al aparecer en vez de zona segura; chocar quita 1 placa y rebota; tetraedros frenan un 30 % y como mucho un 70; se cura sin quedarse quieta; los disparos enemigos se adelantan a la nave.

**Falta:** jugarlo y ajustar la dificultad. Cazas: quiso los tres, a elegir con `modelo-cazas = Daga|Tenaza|Aguijon` (Tenaza por defecto, sin confirmar); vuelan con `Nave` y un piloto (`src/caza.rs`), y sustituyen a los dodecaedros; `lentitud-embestida` pasa a `lentitud-persecucion`. Los tanques, igual: `modelo-tanques = Clasico|Cuña|Antiaereo` (Cuña por defecto, la que eligió; `src/tanque.rs`; el tipo y los parámetros pasan de hexaedros a tanques, y no salta ni flota); 120 pruebas, 15/15. Un tiro a bocajarro da en el mismo fotograma: las pruebas no pueden contarlo en `disparos`. Después, tanques; cazas (ahora el dodecaedro va por el suelo y solo alcanza a quien vuela bajo); logo definitivo; `LICENSE` apunta al repositorio de ICO Adventures.

**How to apply:** no tocar `icosaedro` al trabajar aquí; valen [[juego-forma-de-trabajo]] y [[icosaedro-progreso-en-vivo]]. Capturas: `GUION=fichero CAPTURAS=dir …/examples/captura`; guiones y mapas de prueba en `herramientas/ultrawing-*`.

**Trucos:** el 2026-12-28 pidió activar los tres en `UltraWing/ultrawing.conf` (a 1). Por eso falla `lo_que_trae_el_programa_es_valido`, y solo esa: es lo esperado. No quitárselos; para un commit o una publicación, subir el fichero con los tres a 0.

**Helicópteros (hecho el 2026-12-28):** sustituyen a los tetraedros, sin hélices (`src/helicoptero.rs`). Descartó la Avispa; `modelo-helicopteros = Cobra|Libelula`, Cobra por defecto. Siguen los caminos del suelo pero por el aire, hasta 6 huecos de alto, y se agachan en los túneles. 123 pruebas, falla solo la de los trucos. Parámetros `*-tetraedros` → `*-helicopteros`. Primer commit el 2026-12-28, con los trucos a 0 (en su copia siguen a 1); en GitHub, público: github.com/edemingo/UltraWing.

**GitHub:** el repositorio se creó en formato SHA-256 (los identificadores son de 64 letras); el local se convirtió el 2026-12-28 para poder subirlo. Primer commit: `198a1fa`.
