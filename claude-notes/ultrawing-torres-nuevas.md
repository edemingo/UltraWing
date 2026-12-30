---
name: ultrawing-torres-nuevas
description: Rediseño de las Torres de UltraWing (mitad de altas, cañón nuevo, base de 20 caras); estado y decisiones
metadata:
  type: project
---

Pedido el 2026-12-30, tras publicar la 1.31.0: Torres un 50 % menos grandes y altas, cañón nuevo basado en `RecursosExternos/Modelos_enemigos/torres/torre_003.jpg` (no se sube) y base que sea un prisma de 20 caras.

**Estado (2026-12-30):** eligió la C (Doble cañón) y pidió que dispare dos proyectiles a la vez. Versión 1.32.0 lista en la copia de trabajo, con manual, capturas y pruebas (15 de 15). SIN commit: pendiente de su permiso para commit, push y publicar.

- Miden 6,28 huecos (antes 12,56), macizas, sin zócalo cuadrado. Sin placas de seis lados: los hexágonos están descartados.
- `src/torre/piezas.rs`: las piezas, fijas en la tarjeta gráfica (3 huesos: base, cabina, cañones), como los mechas. `u_modo` 3 las pinta, con las grietas y la cabina partida.
- Los dos proyectiles salen uno por cañón, van al mismo punto y se reparten el daño (`de` y `andanada`, `le_toca`).
- `TECHO` es ahora fijo, 16,56: no depende de la Torre. `HUECO_DE_TORRE` 12,56 en `construcciones.rs` deja todo lo demás del casco donde estaba.
- La explosión de la Torre sigue siendo 9 veces la de un mecha, aunque ella mida la mitad; no lo ha pedido cambiar.
- Capturas: `herramientas/torres-propuestas/capt*.sh`. El programa de capturas de la copia lo pisa `cargo test` del proyecto: guardarlo aparte y usar `BIN=` con `foto.sh`.

Relacionado: [[ultrawing]], [[ultrawing-manual-al-dia]], [[ultrawing-volar-por-toda-la-nave]].
