---
name: ultrawing-tanques-bipedos
description: UltraWing v1.47.0 publicada (2027-01-01), tarea cerrada — tanque bípedo y bípedo pesado, con cañón, ráfaga y rompescudos
metadata:
  type: project
---

Pedido el 2027-01-01: dos mechas enemigos nuevos, calcados de `RecursosExternos/Modelos_enemigos/tanques/tanque_bipedo_001.jpg` y `tanque_bipedo_pesado_003.jpg` (no se suben al repositorio). «Tienen tres tipos de disparos»; vida, escudo, color y características configurables igual que los mechas actuales.

**En esta tarea los modelos SÍ requieren su aprobación:** quiere tres propuestas por cada tanque antes de aplicarlos al juego.

**Why:** lo pidió expresamente a mitad de la tarea, y eso manda sobre [[ultrawing-disenos-sin-aprobacion]]. **How to apply:** para el siguiente modelo nuevo, preguntar o mirar si vuelve a pedirlo; fue solo en esta tarea. Ver [[ultrawing-mecha-ligero]].

**Elegido el 2027-01-01:** el bípedo, la propuesta 1 (Calcado); el pesado, la 2 (Fortaleza: escudo largo a los dos lados, cañón corto y grueso). Disparos: cañón, ráfaga rápida y rompescudos.

**Estado: v1.47.0 publicada, nada a medias.** Claves `bipedos` (4 por nivel) y `acorazados` (2). Un disparo del cañón, `espera-`, una ráfaga (`arma-rafaga-`, `rafaga-`, `ritmo-rafaga-`) por otra boca, y el rompescudos mientras hay escudo. El pesado de serie ni trepa ni salta (decisión mía, se cambia en SETUP). Los números de daño, escudo y velocidad también los puse yo: sin confirmar.

Código: `src/mecha/{taller,bipedo,acorazado}.rs`; `mecha::Hechura` en vez de `ligero: bool`; `Config::otros_mechas` para los tres mechas nuevos. Las patas del bípedo son cortas: el cuerpo baja un poco para que no se le vayan los pies. Capturas: `herramientas/tb-{escenas,menus,guarda}.sh`.
