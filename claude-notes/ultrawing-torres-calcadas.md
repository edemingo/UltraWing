---
name: ultrawing-torres-calcadas
description: UltraWing v1.53.0, las dos torres rehechas calcadas de sus fotos (plato con cañones de raíles; caja de 21 tubos entre pilares)
metadata:
  type: project
---

Pedido el 2027-01-01: las torres se habían quedado desfasadas. Tres propuestas por torre, fieles a `RecursosExternos/Modelos_enemigos/torres/torre_001_v2.jpg` (cañones) y `torre_002_v2.jpg` (cohetes), las dos con los colores de la primera (las fotos no se suben). Eligió **«la 1 - calcada»** en las dos.

**Estado: v1.53.0 publicada, nada a medias.**

- `src/torre/piezas.rs` (cañones y herramientas: `loft`, `torno`, `bola`) y `piezas_de_cohetes.rs`; tres huesos medidos desde el eje; `u_modo` 3 con normales suaves y aristas finas (`DE_LAS_TORRES`). Sin ventanas.
- La de cohetes tiene UNA caja que se rompe entera: `vida-caja` (10, lo de las dos lanzaderas de antes), `explosion-caja`, `trozos-caja`. Lanza diez con los tubos de arriba y diez con los de abajo: el mismo ritmo de antes.
- `cajas_al_dia` en `src/config.rs`: dobla el `vida-cabezas` viejo y pasa a blanco (`F2F5F7`) los colores que seguían de fábrica.
- Son bajas: los cañones no bajan de -0,26 rad para no dar en el plato, pero los rayos salen hacia el jugador igual. `apoyo` las asienta en lo más alto del casco que tengan debajo. Una bomba al lado da en la base, no en los cañones.
- Decidido por mí, sin confirmar: todo lo del punto anterior. Ojo: su `ultrawing.dat` tiene `color-lanzacohetes = gris`, que tapa el blanco; se le dijo.
- Capturas: `herramientas/torres-calcadas/manual.sh` y `guarda.sh`.

Sustituye el aspecto de [[ultrawing-torres-nuevas]] y [[ultrawing-lanzacohetes]]. Relacionado: [[ultrawing]], [[ultrawing-cohetes-bolt]], [[ultrawing-disenos-sin-aprobacion]].
