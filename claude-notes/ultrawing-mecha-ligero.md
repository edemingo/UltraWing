---
name: ultrawing-mecha-ligero
description: UltraWing, el mecha ligero (enemigo nuevo) en la v1.34.0; medidas, parámetros y lo que costó
metadata:
  type: project
---

Pedido el 2026-12-30: un mecha ligero, más rápido, que ve y ataca un 30 % más lejos y hace un 40 % menos de daño, tan parametrizable como el resto. De tres propuestas eligió **la 3, «Al acecho»** (agachado, cañón del techo más largo); el color, arena, lo puse yo (`color-ligeros`). **v1.34.0 PUBLICADA el 2026-12-31** (commit `26fd702`), tarea cerrada.

- **Código:** `Tipo::Ligero`, clave `ligeros`, el sexto de `TIPOS`. Piezas en `src/mecha/ligero.rs`; comparte esqueleto con el pesado y las medidas van en `Talle` (`PESADO`, `LIGERO`), en `src/mecha.rs`. Lo suyo de moverse, en `Config::ligeros` (`DeMecha`).
- **El 40 % menos** es `fuerza-ligeros = 60`: los daños siguen enteros y la parte se aplica al impactar (`Disparo::parte`), con las fracciones acumuladas.
- **Movimiento:** frena al doblar (`al_doblar`), porque a 4,5 huecos por segundo las patas no llegaban; trepa a 3,6 y no a 4,5 por lo mismo; al trepar abre el pie hacia fuera, porque junto a la cadera la pata no se dobla tanto y daba un tirón.
- **Su configuración:** la de antes se pone al día sola; a él, con el pesado a 14, le queda en 18,2.
- LEVELS tiene una columna más; los mapas no dicen ligeros, así que ponen «General».
- Capturas: `herramientas/capt134.sh`, `capt134b.sh`; la escena es `ligero dx pies dz rumbo [apunta] [color] [anda]`. La trepa solo se ve con `--laberinto 1`.
- La referencia de `RecursosExternos` y la lámina 1 de los prototipos no se suben.

**Why:** los diseños se aprueban en imagen antes de aplicarlos. **How to apply:** para otro mecha, otro `Talle` y otras piezas. Relacionado: [[ultrawing-lanzacohetes]].

Pruebas que fallan muy de vez en cuando por azar, sin ser un defecto: `gravedad::…abajo_es_el_casco_por_todas_partes` y `mundo::…un_punto_estalla_tantas_veces…`. Y no lanzar `todas.sh` dos veces a la vez: comparten los ficheros `sal*.txt`.
