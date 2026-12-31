---
name: ultrawing-red-scorpion
description: UltraWing v1.38.0 publicada (commit 481b955) — el caza Tenaza es ahora «Red Scorpion», copiado de nave_enemiga_005.jpg; diseño aprobado a la primera
metadata:
  type: project
---

Pedido y aprobado el 2026-12-31, con el mismo estilo que [[ultrawing-dagger]] (macizo, doce placas). Referencia: `RecursosExternos/Modelos_enemigos/Naves/nave_enemiga_005.jpg`; ni ella ni la lámina se suben.

- `Tenaza` en ficheros de antes es ahora el Red Scorpion, así que a él le sale sin tocar nada (su `ultrawing.dat` dice Tenaza). El de serie sigue siendo el Dagger.
- El casco lleva `color-cazas`. El Aguijón es el único de cristal que queda.
- Código: `src/caza/escorpion.rs`; lo común de los macizos, en `src/caza/piezas.rs`; `Modelo::macizo/tonos/toberas` en `src/caza.rs`.
- La prueba de salir del hangar fallaba 1 de cada muchas veces: exigía la puerta libre en un instante concreto. Corregida.

**Why:** le gustó a la primera porque la lámina llevaba la comparación con la foto al lado.
**How to apply:** igual con las siguientes naves enemigas; el Aguijón tiene una foto, `name_enemiga_new_sting.jpg`, pero no lo ha pedido.
