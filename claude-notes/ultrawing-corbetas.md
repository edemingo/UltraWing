---
name: ultrawing-corbetas
description: UltraWing v1.45.0 - dos corbetas de escolta por nave capital, ocho modelos calcados de corbeta_003.jpg; decisiones propias y cómo capturarlas
metadata:
  type: project
---

Pidió (2026-12-31) dos corbetas, una a cada lado de la nave capital: quietas hasta que se destruye el 60 % de los puntos débiles de la cubierta; entonces buscan al jugador por encima de la nave, al 90 % de la altura máxima de vuelo. Potencia media, cuatro cañones delanteros, lanzaderas de cohetes integradas, blindaje y vida fuertes, cinco veces más grandes que los cazas del jugador.

- Modelos: los ocho de `RecursosExternos/Modelos_enemigos/corbetas/corbeta_003.jpg` (nunca al repositorio); las otras fotos se ignoran. `src/corbetas/modelos.rs`, hechos con `src/corbetas/astillero.rs`; se dibujan como las naves del jugador (`Filo`, 20 placas).
- Vuelo, impactos y disparos en `src/corbetas.rs`; se enganchan en `mundo.rs` como los hangares (no son un `Tipo` de enemigo).
- Decisiones mías, contadas al terminar: el 60 % de 4 puntos son 3 (los del casco no cuentan); atacarlas antes despierta a la atacada (`despiertan-corbetas`); disparan aunque no estén de frente (`cara-a-cara-corbetas = 0`), al contrario que los demás; sin tren de aterrizaje desplegado; no hacen falta para ganar.
- Capturas y visor sin tarjeta gráfica: `claude-notes/herramientas/corbetas/`. Las que se ven en el manual, con `--altura-corbetas 24` para tenerlas cerca: a su altura real (60-72 huecos) se ven pequeñas.

**Why:** quiere más dificultad en cada incursión.
**How to apply:** ver [[ultrawing-disenos-sin-aprobacion]], [[ultrawing-manual-al-dia]] y [[publicar-tareas-largas]].
