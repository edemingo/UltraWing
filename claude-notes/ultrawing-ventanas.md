---
name: ultrawing-ventanas
description: UltraWing 1.44.0 (2026-12-31) - ventanas y luces en línea, tres estilos mezclados en edificios, Torres y naves capitales
metadata:
  type: project
---

Las ventanitas le parecían de barco de la II Guerra Mundial: quería una única línea horizontal, más moderna. De tres propuestas eligió **las tres, mezcladas**, y que las Torres fueran a juego.

- `src/ventanas.rs`: `Estilo` (`Continua`, `Ventanal`, `Corte`) y `Ventanas`. Los edificios se turnan; cada Torre, el suyo según su sitio; naves: Daga continua, Martillo y Lanza ventanal, Tridente corte, Manta solo en sus edificios.
- Parámetros `ventanas` (`Mezcladas` o un estilo para todo), `grosor-ventanas`, `color-ventanas`, `color-ventanas-altas`: SETUP › GENERAL › Space, que se queda con 16 filas y no admite más.
- El puente es una sola línea, pero siguen siendo once luces que se rompen por separado. Las torres de cohetes no llevan ventanas.
- Las fotos de SETUP de las naves capitales aún tenían el laberinto rojo: rehechas.
- Capturas: `herramientas/ventanas/` (`escenas.sh 1 2 3`, `estilos.sh`, `fichas.sh`, y `guarda.sh` al final) más `naves143/manual.sh`, `hud.sh` y `guarda.sh`.

**Why:** estética más moderna.
**How to apply:** cualquier edificio o nave nueva saca sus luces de `ventanas.rs`, no con ventanas sueltas. Ver [[ultrawing-naves-1-43]].
