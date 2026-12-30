---
name: ultrawing-torres-nuevas
description: UltraWing v1.32.0 publicada, Torres la mitad de altas con doble cañón y dos proyectiles a la vez; tarea cerrada
metadata:
  type: project
---

Pedido el 2026-12-30, tras publicar la 1.31.0: Torres un 50 % menos grandes y altas, cañón nuevo basado en `RecursosExternos/Modelos_enemigos/torres/torre_003.jpg` (no se sube) y base que sea un prisma de 20 caras.

**Estado (2026-12-30):** eligió la C (Doble cañón) y pidió que dispare dos proyectiles a la vez. v1.32.0 PUBLICADA, tarea cerrada: commit `cadb63c` = `origin/main` = etiqueta `v1.32.0`; sha256 del paquete `2001a03f…`, comprobado.

- Miden 6,28 huecos (antes 12,56), macizas, sin zócalo cuadrado. Sin placas de seis lados: los hexágonos están descartados.
- `src/torre/piezas.rs`: las piezas, fijas en la tarjeta gráfica (3 huesos: base, cabina, cañones), como los mechas. `u_modo` 3 las pinta, con las grietas y la cabina partida.
- Los dos proyectiles salen uno por cañón, van al mismo punto y se reparten el daño (`de` y `andanada`, `le_toca`).
- `TECHO` es ahora fijo, 16,56: no depende de la Torre. `HUECO_DE_TORRE` 12,56 en `construcciones.rs` deja todo lo demás del casco donde estaba.
- La explosión de la Torre sigue siendo 9 veces la de un mecha, aunque ella mida la mitad; no lo ha pedido cambiar.
- Capturas: `herramientas/torres-propuestas/capt*.sh`. El programa de capturas de la copia lo pisa `cargo test` del proyecto: guardarlo aparte y usar `BIN=` con `foto.sh`.

Relacionado: [[ultrawing]], [[ultrawing-manual-al-dia]], [[ultrawing-volar-por-toda-la-nave]].
