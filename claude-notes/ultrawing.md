---
name: ultrawing
description: Tercer juego, UltraWing, una nave que nunca se para; cómo quedó (2026-12-29), qué pidió el usuario, decisiones sin confirmar y qué falta. Leer primero al retomarlo
metadata:
  type: project
---

**Al retomar (sesión guardada el 2026-12-29).** Publicada la v1.10.0, con la escena del final de nivel y el rumbo a la siguiente nave (`main` = origin/main); nada a medias. Lo único modificado en git es `ultrawing.conf`, por los trucos del usuario: no quitarlos ni subirlos. En `dist/UltraWing` están sus partidas y su configuración (trucos y aristas a 2): no tocarlas; `empaquetar.sh` ya las respeta.
Pendiente:
- La dificultad con el objetivo nuevo, sin probar jugando de verdad: preguntarle qué tal.
- Capturas viejas del manual con mapas cuadrados (combate, túnel, Torre...).
- El logotipo definitivo, que pone el usuario.
Lo que dice más abajo del objetivo de eliminar a todos y de las Torres que patrullan es de antes de la v1.7.0. Los mapas cuadrados originales están en `herramientas/ultrawing-cuadrados/`.

`lab/UltraWing` (crate `ultrawing`, v1.10.0, `ultrawing.conf`), creado el 2026-12-28 desde ICO Adventures 1.8.10. En GitHub, público: github.com/edemingo/UltraWing, rama `main`. **Todo está subido; nada a medias.** El manual completo (`MANUAL.md`, `capturas/`, `README.md`, y `empaquetar.sh`, que ya copia las capturas) se subió el 2026-12-28. **Publicadas la v0.1.0, la v1.0.0 (SETUP), la v1.1.0 (bombas) y la v1.2.0 (aristas)** el 2026-12-28. Quitó de `LICENSE` la frase de la licencia MIT, que era de ICO Adventures: todos los derechos reservados.

**Lo que pidió:** una nave libre en todas direcciones que avanza siempre y no sube más que las Torres; los laberintos de siempre con paredes ×3, edificios ×4 y túneles; se gana al acabar con todos los enemigos. Las figuras geométricas pasan a ser vehículos.

**Enemigos y modelos,** todos elegibles por nombre en el `.conf`, en un mapa o al arrancar. Quiere poder elegir: ofrecerle siempre los modelos así.
- `nave = Flecha|Ala|XWing` (`src/nave.rs`).
- `modelo-helicopteros = Cobra|Libelula`, antes tetraedros, sin hélices (`src/helicoptero.rs`); descartó la Avispa. Van por los caminos del suelo pero por el aire, y se agachan en los túneles.
- `modelo-tanques = Clasico|Cuña|Antiaereo`, antes hexaedros (`src/tanque.rs`); eligió Cuña.
- `modelo-cazas = Daga|Tenaza|Aguijon`, antes dodecaedros (`src/caza.rs`): vuelan con `Nave` y un piloto. Tenaza por defecto, sin confirmar.
- Torres: como en ICO Adventures (en el `.conf`, `ortoedros`).

**Dónde quedó (sesión guardada el 2026-12-28):** v1.2.0 publicada. El 2026-12-29 pidió bajar la dificultad y se publicó la v1.3.0 (cara a cara, al final); luego, la v1.4.0 (helicópteros hasta el techo) y la v1.5.0 (maximizada y Full Screen): preguntarle si 100 grados se le queda fácil.

**Falta, de su parte:** que vuelva a poner en SETUP lo que se perdió de `dist/` (ver bombas); que pruebe las bombas (caída, sonido, daño) y diga si el rojo de las aristas se confunde con los cazas y las señales de ataque; que lo juegue y ajustar la dificultad (probar `atacantes` y `lentitud-persecucion`); que oiga los sonidos nuevos de tanques y cazas, que no se han podido escuchar; logo definitivo.

**Decidido por mí, sin confirmar:** sin jefe, octaedros ni estrellados; escudo de 3 s al aparecer en vez de zona segura; chocar quita 1 placa y rebota; el freno es del 30 % y como mucho del 70; se cura sin quedarse quieta; los enemigos apuntan a donde estará la nave.

**Trucos:** pidió activar los tres en su `ultrawing.conf` (a 1). No quitárselos. Por eso git lo muestra siempre modificado y falla `lo_que_trae_el_programa_es_valido`, y solo esa, de 142: es lo esperado.

**Al hacer commit:** no usar `git add -A` ni `commit -a` sin más: el `ultrawing.conf` se sube con los trucos a 0. Si cambia, meter en el índice una copia corregida con `git hash-object -w` y `git update-index --cacheinfo`, y probar lo que entra con `git checkout-index -a --prefix=`. Copiar antes estas notas a `claude-notes/`. El repositorio es SHA-256 (identificadores de 64 letras): se creó así en GitHub y el local se convirtió.

**Pruebas:** un tiro a bocajarro da en el mismo fotograma y no se ve en `disparos`; para saber quién dispara, `brillo() < 0.251`. Los fallos raros solo salen repitiendo: 15 veces todas y, si una falla, ella sola durante un minuto con `xargs -P 8` sobre el binario `--release`. Antes de la v0.1.0 salieron así dos pruebas mal hechas; el juego estaba bien.

**How to apply:** no tocar `icosaedro` al trabajar aquí; valen [[juego-forma-de-trabajo]] y [[icosaedro-progreso-en-vivo]]. Diseños: lámina antes de tocar el juego, en una copia. Capturas: `GUION=fichero CAPTURAS=dir …/examples/captura`; en `herramientas/ultrawing-*` están los guiones, los mapas de prueba, las láminas y el código de los modelos.

**Capturas del manual:** en una copia temporal, `patch -p1` -N con `herramientas/ultrawing-escenas.patch` (al día en la v1.2.0; el trozo de `config.rs` sale rechazado y no importa), compilar `captura` y usar `ultrawing-escenas.sh` y `ultrawing-foto.sh`: variables `ESCENA`, `YO`, `RETRATO`, `QUIETOS`, `PARADA`, `SINNAVE`, `SINMARCA`. Si cambia el aspecto o las reglas de un enemigo, rehacer su foto y su apartado.

**Publicar:** como [[icosaedro-publicar]], con `./empaquetar.sh`, `dist/UltraWing-X-x86_64.tar.gz`, etiqueta `vX` y `gh release create -R edemingo/UltraWing`. Probar antes el `.tar.gz` extraído. Si cambia el número, rehacer `portada.jpg` y `series.jpg`, que lo llevan.

**Hecho y subido a GitHub (2026-12-28), en la v1.0.0: pantalla SETUP** (botón en la portada; eligió el diseño B, textos en inglés). `src/ajustes.rs` es la tabla de parámetros y la escritura del fichero conservando comentarios; `src/configurador.rs`, la pantalla. OPEN solo carga en memoria, SAVE escribe el fichero abierto, SAVE AS pide confirmar al pisar; BACK juega con lo que haya aunque no se guarde. Decisiones suyas: multiplicador de enemigos por tipo para todos los niveles, y edificios con túnel solo en laberintos al azar («Random maze», también en LEVELS). Parámetros nuevos: `edificios`, `blindaje`, `multiplicador-*`, `dureza-*`, `vision-*`, `espera-*` por enemigo. Falta que lo pruebe (ojo al hacer commit: los trucos de `ultrawing.conf` están a 1).
START está ahora en centro−308 en la portada; LEVELS en 486,576, SETUP en 794,576. Los clics para recorrer SETUP en las capturas se escriben con `herramientas/ultrawing-clics.py`.

**Quinta arma, bombas (2026-12-28): publicada en la v1.1.0.** Pidió daño 5, 5 bombas, una por segundo, recarga sola de 1 cada 1,5 s, chispas y rayos, y efecto de 1,5 veces un tanque. Eligió en la lámina (`herramientas/ultrawing-bombas.png`): B, visor de bombardero; rayos azules; alcance medido desde el centro (1,86 huecos).
- Decisiones mías, sin confirmar: se tienen desde el principio; la recarga cuenta desde la última que se tira (si no, tirando sin parar saldrían más de cinco); no dañan a la nave; los muros protegen; salen con impulso hacia delante, porque si no estallaban debajo de la nave, fuera de la vista.
- «Daño 5» son 5 impactos de una placa: helicóptero 1 bomba, tanque 2, caza 3; en una Torre, 5 golpes.
- Las cuenta `Mundo` (`quedan_bombas`), no el `Arsenal`: las partidas guardadas no cambian.
- Fotos: `herramientas/ultrawing-bombas-fotos.sh`. En los guiones de captura la tecla es `5`, no `Num5`.
- Al publicar la v1.1.0 se perdió un `dist/UltraWing/ultrawing.conf` que se había cambiado desde SETUP. Desde entonces `empaquetar.sh` lo conserva si no es el de ningún paquete, y deja el nuevo en `ultrawing.nueva.conf`. Los mapas de `dist/UltraWing/levels` sí los sigue pisando: comparar antes, en una orden aparte.

**Aristas de muros y edificios (2026-12-28): publicadas en la v1.2.0.** Color (`color-aristas`, rojo «por ahora»), intensidad (`intensidad-aristas`, 0-100) y ancho (`ancho-aristas`, centésimas de hueco) configurables, también en SETUP, GENERAL > Colours, como pidió. Eligió la A, línea fina, en `herramientas/ultrawing-aristas.png`. Los obstáculos bajos no llevan. Salen de `Tablero::aristas()`.
- Para rehacer todas las capturas del manual con muros: `herramientas/ultrawing-capturas-muros.sh` y luego `ultrawing-capturas-recorta.sh`, con la copia y el parche de escenas.

**Ataque solo cara a cara (2026-12-29): publicado en la v1.3.0.** Lo pidió porque era demasiado difícil. Eligió: que él los tenga delante y además ellos a él; 100 grados; también las Torres. Parámetros `frente-nave` y `frente-enemigos` (20-360, 360 = como antes), en SETUP, GENERAL > Game (en las páginas de ENEMIES no caben). El frente del tanque es el casco; el de la Torre, el lado que da al tablero.
- Medido con un piloto automático que no dispara (`herramientas/ultrawing-simulador.patch`; variables `NIVEL`, `PILOTO` busca o pasea, `GRADOS` y `ALTO`, la altura del piloto), impactos con daño por minuto con los dos frentes iguales: 360, 15; 180, 13; 140, 7; 100, 2. Si le parece demasiado fácil, proponer 140.

**Helicópteros hasta el techo (2026-12-29): publicado en la v1.4.0.** Pidió que puedan subir hasta la altura tope del juego (`tablero.techo`, 16,56): patrullan de 1,8 al techo y siguen a la nave a cualquier altura (antes, hasta 5 y 6). Siguen yendo por los pasillos aunque vuelen por encima de los muros, y suben a 2,5 huecos por segundo, como antes: decisiones mías, sin confirmar. En el simulador la dificultad casi no cambia: son lentos y solo tiran de frente.

**Ventana maximizada y pantalla completa (2026-12-29): publicado en la v1.5.0.** Pidió abrir siempre maximizado y una opción «Full Screen» en el GENERAL de SETUP: está en GENERAL > Controls, parámetro `pantalla-completa` (0 de serie), y cambia en el momento. Con un guion de capturas no se maximiza, para que salgan del tamaño pedido. `ancho` y `alto` solo valen con la ventana sin maximizar.
- De paso se corrigieron dos pruebas del cara a cara (v1.3.0) que fallaban 1-4 de cada 100: usaban tanques, que patrullan y no se quedan enfrente. Para probar algo con un enemigo quieto delante, usar un helicóptero. El juego estaba bien.

**v1.6.0 (2026-12-29): el tablero pasa a ser la cubierta de una nave alargada,** mismo ancho y largo = 4 veces el ancho (pedido tal cual). Lámina con tres cascos en `herramientas/ultrawing-cubierta.png` (`ultrawing-cubierta-lamina.py`): A Destructor, B Portaaviones, C Crucero. Hay que subir el límite de 100 huecos por lado (los mapas mayores serían 83x332) y vigilar el rendimiento. **Hecho, probado (15 repeticiones, 153 pruebas) y publicado en la v1.6.0 (2026-12-29).** Quedan capturas del manual con los mapas cuadrados antiguos (combate, túnel, Torre…), y no se ha medido la dificultad con el doble de enemigos.
Eligió (2026-12-29): A Destructor; cuatro tramos variados por nivel (su mapa y tres más girados o en espejo, unidos); salir desde la popa hacia la proa; el doble de enemigos y 10 Torres (cuatro por costado, una en proa y otra en popa).
También pidió (2026-12-29): «la nave debería empezar lo más arriba posible» → sale pegada al techo (16 huecos), sobre la popa.
Cómo quedó: casco en `src/casco.rs`; mapas de 60x240 a 83x332 hechos con `herramientas/ultrawing-cubiertas.py carpeta_cuadrados salida` (los cuadrados originales están en la v1.5.0); parámetros nuevos `color-casco` y `estrellas`; `verticales` hasta 400; `ortoedros` hasta 10. Si el tablero mide menos del doble de largo que de ancho se sale del centro.
Rendimiento (Intel UHD P630, 1920x1080): sin arreglos iba a 48 ms por fotograma; ahora 16,7. Lo que pesaba: rutas de helicópteros en calles largas (`ATAJO`), mira y vista a pasitos (ahora `Tablero::alcanza`, exacto), dibujar todos los enemigos (`Camara::puede_ver`) y sombrear lo tapado (pasada previa de profundidad).
Trampa: las pruebas del proyecto y la copia de capturas comparten carpeta de compilación; recompilar `captura` en la copia después de cada `cargo test`.

**Publicado en la v1.7.0 (2026-12-29): objetivo nuevo del juego.** Pedido: el objetivo pasa a ser destruir el puesto de mando y cuatro puntos estratégicos a lo largo de la nave; los puntos, a media altura y rápidamente visibles, 25 de vida; los puntos débiles del puente son sus luces, 20 de vida cada una; los enemigos se centran en defender unos y otros; las Torres quedan fijas, repartidas por igual a lo largo de la nave, y su cañón se destruye aparte, con 10 de vida. Lámina con tres diseños en `herramientas/ultrawing-puntos.png` (`ultrawing-puntos-lamina.py`, prototipo en `ultrawing-puntos-prototipo.rs`). Eligió: C Condensador; salir desde la proa; el puente, con escudo hasta que caen los cuatro puntos; se gana al destruir los objetivos aunque queden enemigos.

Cómo quedó: `src/objetivos.rs` (puntos, luces); `Tablero::plantar` pone los puntos solo, sin nada en los mapas, y quita los muros que estorban; los mapas se regeneraron con la salida a proa (`ultrawing-cubiertas.py`, originales cuadrados de la v1.5.0). Cuatro de cada cinco enemigos tienen `guardia` (13 huecos). Parámetros nuevos: `objetivos`, `vida-puntos`, `vida-luces`, `vida-canones`, `color-objetivos`; `lentitud-ortoedros` ya no está en el conf. El Blaster quita 2 puntos por disparo (13 por punto, 10 por luz, 5 por cañón). 158 pruebas x15 bien; 16,7 ms por imagen a 1080p; arranque como la 1.6.0. Sin probar: la dificultad jugando de verdad, y varias capturas viejas del manual siguen con mapas cuadrados.
Trampa: en los guiones de captura, el juego tarda 1 s en abrirse: los clics, a partir del segundo 2. El parche `ultrawing-escenas.patch` (VIDAS, CAIDO, CANON, RETRATO...) es sobre este código.

**Publicado en la v1.7.1 (2026-12-29):** al destruir un punto estratégico estalla 12 veces más grande que un tanque (pidió 4 y luego «3 veces más»), se rompe el 60 % de la columna y saltan 40 trozos. Todo parametrizable, como pidió: `explosion-puntos`, `rotura-puntos`, `trozos-puntos`, también en SETUP › Game. No hace daño a la nave. En la copia de capturas, hacer siempre `touch` antes de compilar: la carpeta de compilación es compartida.
Y pidió lo mismo, a escala, para la Torre y su cañón: `explosion-torres` 9, `trozos-torres` 30, `explosion-canones` 4, `trozos-canones` 12, sacados de la raíz cúbica del volumen (punto estratégico = 12); los trozos miden según el volumen entre cuántos son. Código: `reventar_cuerpo` y `despedazar` en `mundo.rs`. Los trozos que salen de la nave caen al espacio.

**Publicado en la v1.8.0 (2026-12-29): el ralentizador,** primera de las «armas auxiliares» que pidió: botón derecho, lo que hacen los helicópteros pero a los enemigos, sin munición, 5 disparos que vuelven solos cada 1,2 s. Decidido por mí: no quita placas; frena un 30 % durante 3,5 s, hasta un 70 % (como a la nave); al frenado le pasa el tiempo más despacio (se mueve, gira y dispara más lento, también las Torres); 3 por segundo; violeta. Parámetros: `ralentizadores`, `recarga-ralentizador`, `cadencia-ralentizador`, `freno-enemigos`, `tiempo-freno-enemigos`, `color-ralentizador` (SETUP › SHIP › Slowdown). Código: `src/freno.rs`, `Ralentizador` en `mundo.rs`, `descargas` en `escena.rs`. En los guiones de captura, `derecho 1/0`; `LENTOS=1` frena a todos.

**Publicado en la v1.9.0 (2026-12-29): la flota.** Pidió ver alrededor, a «2000 metros reales», maquetas de las demás naves del set, solo de decorado y sin ralentizar; las eliminadas, semidestruidas. Decidido por mí: 1 hueco = 5 m (nave de nivel ≈ 1800 m), la distancia es de casco a casco, hasta 16 naves, la siguiente delante a la derecha y la recién caída a la izquierda. `src/flota.rs` (maqueta con el casco y los edificios reales, `romper`); se dibuja como fondo con su propia matriz (`u_modo` 7) y luego se borra la profundidad: 1,4 ms por fotograma a 1080p y 45 ms más al cargar el nivel. Parámetros `flota` y `distancia-flota` (SETUP › GENERAL › Colours). Para capturarla: gancho `NIVEL=n` en la copia (empezar(n) antes de `Escena::new`), sin `--plantilla`.

**Publicado en la v1.10.0 (2026-12-29): la escena del final de nivel.** Pidió que al destruir la nave capital la suya salga sola de su zona, que la cámara enfoque la destrucción con su nave por delante, y cambiar la cuenta atrás. Primero quiso un «tubo boom» (DC): lo vio y **lo descartó, no volver a proponerlo**. Ahora la nave pone rumbo a la siguiente sin destruir, sin llegar, y ese vuelo hace de pantalla de carga. `src/viaje.rs` lleva los tiempos, la ruta, la cámara, las explosiones y los sonidos; el camino es `flota::Camino` y los trozos, `flota::Rota`. Decidido por mí, sin confirmar: dura 12,2 s; se salta con clic, Espacio o Enter; funde a negro; en el último nivel se la ve arder y sale la victoria; `secuencia = 0` devuelve la cuenta atrás. Los sonidos `EstallaNave` y `Acelera` no se han podido escuchar: preguntarle.
Trampa: un `halo` se apaga si la cámara está a menos de 1,8 radios; para resplandores enormes, `mancha`. Para verla: `VIDAS` con quince ceros gana al empezar (`herramientas/ultrawing-tira.sh`).
