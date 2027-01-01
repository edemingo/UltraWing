---
name: ultrawing-mecha-ligero-dos-canones
description: UltraWing v1.49.0 publicada (2027-01-01), tarea cerrada — el mecha ligero es un andador blanco y rojo con un cañón largo a cada lado
metadata:
  type: project
---

Pedido el 2027-01-01: cambiar el diseño del «Mecha ligero» por `RecursosExternos/Modelos_enemigos/tanques/tanque_ligero_002_v2.jpg` (no se sube al repositorio), «con el mismo patrón de colores que el mecha que acabamos de crear, el pesado». Sustituye al de [[ultrawing-mecha-ligero]].

**Why:** quiere las referencias calcadas y sus dos mechas a juego ([[ultrawing-disenos-sin-aprobacion]], [[ultrawing-mecha-arma-en-la-mano]]). **How to apply:** si pide retoques, partir de `src/mecha/ligero.rs`, dibujado con las patas estiradas y +z hacia delante, y mirar la foto al lado.

**Estado: v1.49.0 publicada, nada a medias.** Comportamiento, armas y números, los de antes. Decidido por mí, sin confirmar: dispara por turnos con los dos cañones (`canones_a_los_lados` y `por_cual` en `src/mecha.rs`); las cajas del techo y las ametralladoras son de adorno; los faros son amarillos, como los del grande, y no naranjas. Su `ultrawing.dat` tiene `color-ligeros = gris`, que tapa el blanco de serie; se le dijo.

Ojo: las patas se alargan un 25 % (`LARGA`) porque, más cortas, al correr le resbalaban los pies (prueba `el_mecha_anda_sin_que_le_resbalen_los_pies`). Capturas: para que un mecha pose de lado hace falta `--lentitud-ligeros 90`; `herramientas/mecha-pesado/ligero.sh`.

Fallo al azar de antes, ajeno a esto y sin arreglar: `se_vuela_alrededor_de_las_cinco_naves_sin_meterse_en_ellas_ni_atascarse` falla una de cada cien veces, más o menos, con tableros de 20 × 80: la nave del jugador se mete un instante en la Martillo (en [-0.04, 0.58, 9.84]) o se atasca en la Manta (en [7.25, 0.74, 36.25]). Las vueltas de 4 en 4 tardan ya 100 s: el tope de `todas.sh`, 110 s, se queda corto si hay capturas a la vez.
