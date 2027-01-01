---
name: ultrawing-casco-de-los-bordes
description: UltraWing v1.49.1 y v1.49.2 publicadas (2027-01-01), tarea cerrada — el casco que asoma sobre la cubierta es macizo para todos, y la nave no se atasca en los callejones
metadata:
  type: project
---

Fallo de vuelo que le conté al acabar la v1.49.0; pidió arreglarlo en el momento.

- **Meterse dentro:** en la Martillo, la Manta, la Lanza y la Daga el casco asoma por encima de los bordes de la cubierta (hasta 7 huecos en la Martillo de 60 × 240), y `Tablero::sale` daba por hecho que encima de la cubierta no hay casco. Ahora mira siempre, y `Nave::volar` deshace el paso si acaba en `en_el_casco`.
- **Atascarse:** si el rebote no cabe, se vuelve por donde venía.

Prueba fija: `rasante_por_los_bordes_de_la_cubierta_ni_se_mete_en_el_casco_ni_se_atasca` (semillas con `Azar::de`).

**v1.49.2, lo pidió a continuación («sí»):** ese casco es macizo también para los disparos, las bombas, la vista y los que andan. `Tablero::cerrar_bordes` marca los cuadros con `Cuadro::Casco` (solo para rutas, saltos y sitios de salida) y `choca`/`alcanza` miran la chapa de verdad por debajo de `Fuera::asoma`. Pruebas: `el_casco_que_asoma_por_la_cubierta_para_los_disparos…` y `los_que_andan_por_la_cubierta_rodean_el_casco…`.

Sin tocar, a propósito: frenando contra una esquina la nave se queda parada mientras se frena (sin golpe no hay daño). Ver [[ultrawing-mecha-ligero-dos-canones]].
