---
name: ultrawing-naves-1-43
description: UltraWing v1.43.0 - las siete naves del jugador rehechas de sus fotos, macizas, con aristas configurables y toda la configuración por nave
metadata:
  type: project
---

Pidió (2026-12-31) rehacer sus siete naves calcadas de sus fotos (Arrow, del segundo boceto; el cañón de abajo de la Gunner, doble), con color, ancho y luz de las aristas, color propio de cada una, todo lo de «TODAS LAS NAVES» en cada nave y un botón que devuelve el perfil de color de fábrica.

- Diseños en `src/disenos/*.rs` (herramientas en `taller.rs`); 20 placas repartidas solas (`Obra::acabar`). Se dibujan como los cazas, en el modo 8, con `Filo`.
- Todo va en `Ficha` (`src/fichas.rs`); `DE_LA_FLOTA` = nombres antiguos comunes, que siguen valiendo para todas en mapas, series y línea de comandos (`escudo` → `proteccion`, `color` → `color-disparos`). `flota_al_dia` pone al día los `.dat`; prueba con `src/de_antes/1.42.0.conf`.
- SETUP: ya no hay ALL SHIPS; cada nave, tres pestañas. La nave de serie, en GENERAL › Game.
- Capturas: `herramientas/naves143/` (`retratos.sh`, `manual.sh`, `hud.sh`, `guarda.sh`); visor sin tarjeta gráfica en `herramientas/visor-naves/`.
- **v1.46.0:** la Falcon no le convencía; rehecha de `RecursosExternos/modelos/Naves/falcon_new_006_v2.png` (nunca al repositorio): ala en delta ancha, sin aletas (solo salían en una de las cinco vistas) y con el emblema del triángulo en las dos alas en vez de las letras. Mismas características, armas y colores.
- Retrato de un menú: `RETRATO="207,-22,1.2"`, recortado a 400×300.

**Why:** las suyas quedaban sencillas al lado de las enemigas.
**How to apply:** ver [[ultrawing-disenos-sin-aprobacion]] y [[ultrawing-manual-al-dia]]; no tocar estos diseños sin que lo pida.
