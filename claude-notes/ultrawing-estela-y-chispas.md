---
name: ultrawing-estela-y-chispas
description: UltraWing 1.35.0 — estela de la nave en el aire (mitad de larga), golpe y raspado al tocar el casco o una pared, y chispas
metadata:
  type: project
---

Pedido el 2026-12-31: la estela del suelo «ya no tiene sentido»; en el aire y un 50 % más corta; un sonido de choque «no demasiado pronunciado» y chispas desde la parte de la nave que toca.

- `src/estela.rs`: dos hilos desde las puntas de las alas (`Modelo::ala`), 0,65 s (antes 1,3), parámetro `estela`. La luz de la nave en el suelo se quitó entera; la de los enemigos sigue (él solo habló de «nuestras naves»).
- `Nave::toca` dice la normal de lo que toca, también de refilón; `Mundo::rozar_algo` hace sonar `Golpe` al llegar y `Raspado` cada 0,22 s, y echa chispas (`chispas-choque`, en %).
- Los límites de vuelo (techo, borde de la zona) no suenan ni echan chispas.
- Los sonidos no los he podido oír: si dice que suenan fuerte o flojo, está en `acabada(0.3)` y `acabada(0.1)` de `src/sonido.rs`.

**How to apply:** aprobó commit y push, no publicar: para publicar la 1.35.0 hay que preguntar. Ver [[ultrawing]] y [[ultrawing-manual-al-dia]].
