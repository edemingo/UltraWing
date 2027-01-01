---
name: ultrawing-corbetas
description: UltraWing v1.51.0 - dos corbetas de escolta por nave capital, ocho modelos calcados de corbeta_003.jpg; decisiones propias y cómo capturarlas
metadata:
  type: project
---

Pidió (2026-12-31) dos corbetas, una a cada lado de la nave capital: quietas hasta que se destruye el 60 % de los puntos débiles de la cubierta; entonces buscan al jugador por encima de la nave, al 90 % de la altura máxima de vuelo. Potencia media, cuatro cañones delanteros, lanzaderas de cohetes integradas, blindaje y vida fuertes, cinco veces más grandes que los cazas del jugador (luego, 16).

- Modelos: los ocho de `RecursosExternos/Modelos_enemigos/corbetas/corbeta_003.jpg` (nunca al repositorio); las otras fotos se ignoran. `src/corbetas/modelos.rs`, hechos con `src/corbetas/astillero.rs`; se dibujan como las naves del jugador (`Filo`, 20 placas).
- Vuelo, impactos y disparos en `src/corbetas.rs`; se enganchan en `mundo.rs` como los hangares (no son un `Tipo` de enemigo).
- Decisiones mías, contadas al terminar: el 60 % de 4 puntos son 3 (los del casco no cuentan); atacarlas antes despierta a la atacada (`despiertan-corbetas`); disparan aunque no estén de frente (`cara-a-cara-corbetas = 0`), al contrario que los demás; sin tren de aterrizaje desplegado; no hacen falta para ganar.
- Capturas y visor sin tarjeta gráfica: `claude-notes/herramientas/corbetas/`.

**Why:** quiere más dificultad en cada incursión.
**How to apply:** ver [[ultrawing-disenos-sin-aprobacion]], [[ultrawing-manual-al-dia]] y [[publicar-tareas-largas]].

**v1.45.1: más grandes y más cerca.** Dijo que eran pequeñas y estaban lejos y pidió tres propuestas; eligió la 3 (2026-12-31): 16 veces la nave del jugador, a 2 huecos del borde al escoltar (`separacion-corbetas`), y al atacar a 32 por delante (`distancia-corbetas`) y 10 por encima de él (`encima-corbetas`). El 90 % de altura que pidió al principio queda como tope de subida. En SETUP, una sola página con tres pestañas.

**v1.51.0: se esquivan, atacan de perfil y llevan torretas (2027-01-01).** Pidió que no se superpusieran al cruzarse y que se pusieran de perfil para disparar con cañones laterales: dos por costado (`cannon_lateral.jpg`) y uno arriba y otro abajo, centrados (`cannon_superior_inferior.jpg`), las dos en la carpeta de referencias.

- `src/corbetas/torretas.rs`: los dos modelos, sus topes de giro y `Soporte`; dónde va cada una, en `torretas` de la ficha de cada modelo.
- `corbetas.rs`: `esquivar` (se ven venir, cada una a su derecha y una por encima) y `separar`, el tope que garantiza que nunca se tocan; `turnarse` alterna 8 s de frente y 9 de perfil, una al revés que la otra; `apuntar`, las torretas.
- Decisiones mías, contadas al terminar: las cúpulas disparan también de frente; daño 1 por andanada de torreta, cada 2 s; la torreta se pierde con la placa en la que va; pestaña Turrets en SETUP.
- Capturas: `torr/manual.sh` y `torr/hoja.sh`, copiados en `claude-notes/herramientas/corbetas/` con el visor nuevo.
