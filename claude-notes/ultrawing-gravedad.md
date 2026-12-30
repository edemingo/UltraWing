---
name: ultrawing-gravedad
description: "UltraWing — gravedad del casco («abajo» es siempre la nave capital); estado, decisiones y lo que falta"
metadata:
  node_type: memory
  type: project
  originSessionId: cda03d5f-3d73-4b2a-8374-97687da0d5b5
  modified: 2026-12-30T20:01:29.899Z
---

Pedido el 2026-12-30: por fuera de la cubierta, la nave capital quedaba «arriba». Tiene que quedar siempre «abajo» para todos, y la gravedad tirar hacia su superficie.

**Estado (2026-12-30):** diseño aprobado; versión 1.31.0 con manual, capturas y pruebas hechas en la copia de trabajo. SIN commit: pendiente de su permiso para commit, push y publicar.

- `src/gravedad.rs`: `Gravedad` (media de las caras del casco liso) y `Base` (hacia dónde tiene lo alto cada uno). La llevan `Nave` (y los cazas), `Helicoptero` y `Camara`; los ángulos `rumbo/alza` son locales a ella.
- En la cubierta no cambia nada. Volando recto se rodea la nave.
- `ANTICIPA` 0,35 s en `src/nave.rs`: con más, la nave choca al doblar; con 0, se ve más rato solo cielo (medido).
- Parámetros `gravedad-casco` (1) y `giro-gravedad` (110 grados/s), en SETUP › Around the ship.
- Las bombas, chispas y trozos caen al casco; radar, sonido y señales, según la base. `enderezar()` al empezar la escena final.

- `COMPENSADAS`: en medio de un aro (Lanza) las paredes se compensan y no hay abajo; cada uno conserva el suyo.
- Capturas de fuera: `herramientas/ultrawing-capturas-gravedad.sh` (tomas2.sh), con `copia2.sh` y `copia3.sh` puestos al día y `junto.rs`.

Relacionado: [[ultrawing]], [[ultrawing-volar-por-toda-la-nave]], [[ultrawing-manual-al-dia]].
