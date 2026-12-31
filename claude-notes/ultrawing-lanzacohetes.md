---
name: ultrawing-lanzacohetes
description: UltraWing, torre lanzacohetes (enemigo nuevo) — eligió la C (Escarabajo) con los valores propuestos; aplicándose en la copia de trabajo, sin commit
metadata:
  type: project
---

Pedido el 2026-12-30, con la 1.33.0 (alcance de las Torres) lista y sin su permiso todavía: otra torre, más ligera, sin peana, inspirada en `RecursosExternos/Modelos_enemigos/torres/torre_002.jpg` (no se sube).

- Lanza cohetes que NO siguen, más lentos que los rayos, y calcula la trayectoria del jugador para corregir el tiro.
- Dos cabezas; solo lanza una a la vez; 10 cohetes por salva; cada cabeza recarga en 3 segundos.
- Radio de acción un 20 % menor que el de la Torre clásica. Todo parametrizable en SETUP.
- Propuestas: A Araña, B Trípode, C Escarabajo (`herramientas/lanzacohetes/`, `python3 hojas.py`). Valores propuestos por mí, sin confirmar: 11 huecos/s, ve a 24 y dispara a 22, la mitad de aguante, 1 punto por cohete.

Relacionado: [[ultrawing-torres-alcance]], [[ultrawing-torres-nuevas]], [[ultrawing]].

**Estado (2026-12-30):** PUBLICADA en la v1.33.0 (commit dee62ec, 2026-12-30), tarea cerrada, junto con [[ultrawing-torres-alcance]]. 292 pruebas x15 bien, clippy limpio, 60 fps, manual y capturas hechos.

- Código: `src/torre/cohetes.rs` (salvas, recarga, cabezas), `src/torre/piezas_de_cohetes.rs` (modelo), `Tipo::Lanzacohetes`, `Jugador::donde_girara` (puntería con giro). En la configuración, `lanzacohetes`, `cohetes-*`, `*-cabezas`; la recarga es `espera-lanzacohetes`.
- Decidido por mí y dicho al entregar: gira entera (las Torres clásicas de la cubierta solo disparan a 50 grados a cada lado de su frente; al volar a lo largo del borde casi nunca se cumple, y puede ser parte de por qué le parecían «estáticas»); los cohetes van en paralelo y no dan todos; una salva a medias se repone al segundo.
- Para su `ultrawing.dat` (vision 25): las de cohetes salen con 30 y 28.
- Ofrecido y sin respuesta: que las Torres clásicas de la cubierta también giren enteras. No hacerlo sin que lo pida.
