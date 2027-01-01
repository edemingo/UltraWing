---
name: ultrawing-danos
description: UltraWing v1.54.0, daños con chispas y humo en lugar de placas negras y grietas; eligió la propuesta 3 con colores configurables
metadata:
  type: project
---

**v1.54.0 PUBLICADA (2027-01-01), tarea cerrada.** Un solo sistema de daños para naves, mechas, torres y corbetas: nadie pierde polígonos ni se agrieta. Chispas donde dan los disparos (como mucho el 40 % de la superficie) y humo gris claro (como mucho el 20 %), poco a poco.

Eligió la **propuesta 3, «fogonazos y brasas»**, «y necesito que el color sea configurable». Rechazadas: 1 cortocircuito (arcos azules), 2 lluvia de chispas doradas.

- `src/danos.rs`: `Heridas` (puntos pegados a los huesos, cerca del último impacto, según el daño), `Cuadro`, `Superficie`. Se ponen en `Mundo::poner_heridas`; se dibujan en `malla_danos` de `src/escena.rs`.
- Parámetros `color-chispas`, `color-humo`, `cantidad-chispas`, `cantidad-humo`; SETUP › GENERAL › Damage effects.
- Las placas siguen contando la vida por dentro; solo han dejado de verse.
- Decisiones mías, contadas al usuario: lo mismo en su nave y sus mechas; los cañones y la caja rotos se quedan en su sitio, apagados y humeando (los disparos les siguen dando); las torretas averiadas de las corbetas siguen a la vista sin disparar.
- Medido con todo el daño: chispas hasta el 15 %, humo hasta el 17 %. 60 fps con 90 enemigos dañados.
- Herramientas en `herramientas/danos/`: `escena_danos.py` (env `DANO=0..1`, `YOTB=1`), `fotos2.sh`, `mide2.sh`, `manual.sh`. Con el equipo cargado el juego tarda 4-5 s en abrirse y las capturas de menús pierden los clics del segundo 3: retrasarlos.
- GENERAL tiene una página más: abierto, ENEMIES está en y=449 (antes 417).

Relacionado: [[ultrawing]], [[ultrawing-disenos-sin-aprobacion]], [[ultrawing-torres-calcadas]].
