---
name: ultrawing-hangares
description: UltraWing 1.36.0 — dos hangares en la cubierta que reponen enemigos (diseño D, Proa, un 45 % más bajo); torres sin cañones cuentan como abatidas
metadata:
  type: project
---

**v1.36.0 PUBLICADA (2026-12-31, commit `1afc0a7`), tarea cerrada.** Dos hangares en la cubierta de cada nave capital, con una puerta roja del 80 % de la pared por la que salen los que reponen a los eliminados. Todo parametrizable. **Diseño aprobado: D (Proa), con la altura bajada un 45 %.**

- Uno cada 8 s (`reponer-cada`) desde que en cubierta queda menos del 70 % (`reponer-desde`) y hasta que vuelven a estar todos.
- El de los mechas: más estrecho, 40 % menos largo y 30 % más alto. 100 de escudo (solo lo gasta el rompescudos) y 100 de vida.
- Decisiones mías, contadas y sin objeción: los helicópteros salen del de las naves; las torres y los de los costados ni cuentan ni se reponen; sin un hangar, los suyos no vuelven ni cuentan para el 70 %; con el laberinto no hay hangares.
- Una torre sin cañones cuenta como enemigo abatido (`Mundo::enemigos_en_pie`); la peana es adorno.

Código: `src/hangares.rs` (forma, sitio, macizo, ruina; `src/hangar.rs` es otra cosa, la pantalla de elegir nave), `Mundo::reponer_enemigos`/`sacar`/`herir_hangar`, `Enemigo::de_un_hangar`. El dibujo está hecho alto y se aplasta con `APLASTA`.

Los mechas repuestos van a su zona por etapas (`ETAPA`): calcular el camino entero costaba 40 ms, un tirón.

**Rechazados:** A, B y C, «parecen hangares de la segunda guerra mundial»: nada de arcos ni persianas. Sus referencias están en `RecursosExternos` y no se suben.

**How to apply:** ver [[ultrawing]] y [[ultrawing-manual-al-dia]].
