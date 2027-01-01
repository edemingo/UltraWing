---
name: ultrawing-mecha-arma-en-la-mano
description: UltraWing v1.48.0 publicada (2027-01-01), tarea cerrada — el mecha de siempre (el naranja, `tanques`) es un robot blanco y rojo con un arma pesada en la mano
metadata:
  type: project
---

Pedido el 2027-01-01: cambiar el diseño del «mecha pesado» por `RecursosExternos/Modelos_enemigos/tanques/tanque_004_new.jpg` (no se sube al repositorio); «ahora no lleva un cañón, sino un arma pesada en la mano». Preguntado cuál era, eligió **el mecha naranja**; el bípedo pesado (`acorazados`) no se toca.

**Why:** quiere las referencias calcadas, sin letras ni emblemas de otros ([[ultrawing-disenos-sin-aprobacion]]). **How to apply:** si pide retoques, partir de `src/mecha/pesado.rs`, que se dibuja con todo estirado, +z hacia delante, y mirar la foto al lado.

**Estado: v1.48.0 publicada, nada a medias.** El comportamiento, las armas y los números son los de antes. Decidido por mí, sin confirmar: sin enemigo a la vista el arma cuelga, al verte la levanta, y para trepar se la echa a la espalda; el lanzador del hombro es de adorno; `color-tanques` tiñe solo lo blanco (de serie `DCDEE4`), y lo rojo, lo dorado y lo oscuro son fijos. Ojo: su `ultrawing.dat` tiene `color-tanques = gris`, que tapa el blanco de serie; se le dijo.

Código: `src/mecha/pesado.rs` (piezas) y `sitio_del_arma` en `src/mecha.rs`; `piezas.rs` ya solo tiene lo común. El hueso ANTENA es la cabeza. Una configuración de la 1.42.0 o anterior pasa del naranja al blanco; las de después conservan el suyo. Visor sin juego y capturas: `herramientas/mecha-pesado/`. Ver [[ultrawing-tanques-bipedos]].
