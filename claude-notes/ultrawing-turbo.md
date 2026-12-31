---
name: ultrawing-turbo
description: UltraWing v1.42.0 — turbo (barra espaciadora) en vez del salto, con la barra BOOST en el marcador; el salto se guarda para futuros vehículos terrestres
metadata:
  type: project
---

Pedido el 2026-12-31: la barra espaciadora es un turbo de 4 segundos como máximo, al doble de la velocidad máxima de cada nave, que se recarga a 1,4 s por segundo gastado y solo va mientras se aprieta. Barra verde «BOOST» entre los dos semicírculos del marcador, con un 20 % de su altura; letras blancas sobre verde y verdes sobre negro. Dijo que no hacía falta aprobar la barra (solo en esta tarea).

- **El salto no se borra:** quiere retomarlo más adelante para **vehículos terrestres de nuestra flota**. En UltraWing la nave ya no lo tenía; el código está en `src/cuerpo.rs` (`saltar`, `caer`), que usan los enemigos, y el del jugador, en icosaedro (`mundo.rs`, `quiere_saltar`).
- **«Velocidad máxima»** se entendió como la de acelerar (1,6 × `velocidad-*`): Arrow 16, Harpoon 20. Se cambia con `velocidad-turbo`.
- Código: `src/turbo.rs`; `Nave::turbo`; los disparos propios suman lo que corre de más (`Mundo::de_mas`). Parámetros `turbo`, `velocidad-turbo`, `recarga-turbo` y `color-turbo`, en SETUP › ALL SHIPS › Boost.
- Vaciado sin soltar, no vuelve a empujar hasta soltar y apretar. Apretado al ganar no se salta la escena final.
- Capturas: `herramientas/turbo/manual.sh 1|2|3|4` rehace TODAS las del manual en las que sale el círculo, y `guarda.sh` las copia. Con las pruebas a la vez, los clics del menú se pierden.

Ver [[ultrawing]], [[ultrawing-manual-al-dia]].
