---
name: ultrawing-casco-de-los-bordes
description: UltraWing v1.49.1 publicada (2027-01-01), tarea cerrada — la nave ya no se mete en el casco que asoma sobre la cubierta ni se atasca en los callejones
metadata:
  type: project
---

Fallo de vuelo que le conté al acabar la v1.49.0; pidió arreglarlo en el momento.

- **Meterse dentro:** en la Martillo, la Manta, la Lanza y la Daga el casco asoma por encima de los bordes de la cubierta (hasta 7 huecos en la Martillo de 60 × 240), y `Tablero::sale` daba por hecho que encima de la cubierta no hay casco. Ahora mira siempre, y `Nave::volar` deshace el paso si acaba en `en_el_casco`.
- **Atascarse:** si el rebote no cabe, se vuelve por donde venía.

Prueba fija: `rasante_por_los_bordes_de_la_cubierta_ni_se_mete_en_el_casco_ni_se_atasca` (semillas con `Azar::de`).

**Sin tocar, por si sale:** ahí los disparos y los mechas todavía atraviesan ese casco (`choca_a_bordo` y `alcanza_a_bordo` no lo miran); y frenando contra una esquina la nave se queda parada mientras se frena, que es a propósito (sin golpe no hay daño). Ver [[ultrawing-mecha-ligero-dos-canones]].
