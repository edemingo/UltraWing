# UltraWing

Pilotas una nave que nunca se para, o [un mecha](#los-mechas-que-manejas), por encima de una nave enorme, alrededor de ella y por debajo, entre sus
construcciones y las Torres que la vigilan. El objetivo de cada nivel es destruirla: primero sus seis puntos
estratégicos, cuatro en la cubierta y dos en el casco, y después las luces de su puente de mando. Se pierde al quedarse sin vidas.

![Un combate: un aerodeslizador, un caza y un mecha atacan a la nave](capturas/combate.jpg)

    cargo run

En la versión para repartir, se abre `UltraWing.AppImage`.

- [Controles](#controles)
- [La nave](#la-nave): las siete que hay, [sus parámetros](#los-parámetros-de-una-nave) y [sus colores](#los-colores-de-una-nave), vuelo, [el turbo](#el-turbo), choques, [su estado](#el-estado-de-la-nave), [la vida](#vida-y-vidas), y [el escudo](#el-escudo)
- [Los mechas que manejas](#los-mechas-que-manejas): cuatro que andan por las naves capitales, [con repulsores](#los-repulsores) y [su página de ajustes](#los-parámetros-de-un-mecha)
- [La Super Corbeta](#la-super-corbeta): eres su artillero, y va sola. [El puesto](#el-puesto-de-artillero), [lo que aguanta](#lo-que-aguanta) y [sus parámetros](#los-parámetros-de-la-super-corbeta)
- [La cubierta](#la-cubierta), [volar alrededor de la nave](#volar-alrededor-de-la-nave) y [las naves capitales](#las-naves-capitales)
- [El objetivo](#el-objetivo): los puntos estratégicos y el puente
- [Las construcciones de la nave](#las-construcciones-de-la-nave), [sus ventanas](#las-ventanas), [los hangares](#los-hangares), [las corbetas de escolta](#las-corbetas) y [el laberinto](#el-laberinto), que viene apagado
- [Niveles](#niveles) y [guardar la partida](#guardar-la-partida)
- [Ayudas y armas](#ayudas-y-armas), [las barras de las armas](#las-barras-de-las-armas),
  [el disparo contra los escudos](#el-disparo-contra-los-escudos) y [las armas avanzadas](#las-armas-avanzadas)
- [Enemigos](#enemigos): [cómo se ven sus daños](#cómo-se-ven-los-daños), [aerodeslizadores](#aerodeslizadores), [mechas](#mechas), [mechas ligeros](#mechas-ligeros), [tanques bípedos](#tanques-bípedos), [cazas](#cazas),
  [Torres](#torres), [torres de cohetes](#torres-de-cohetes), [cómo reaccionan](#qué-ven-y-cómo-reaccionan) y [la distancia que dejan](#la-distancia-entre-las-naves)
- [Radar](#radar), [mapas](#mapas), [sonido](#sonido), [trucos](#trucos) y
  [configuración](#configuración), con la pantalla SETUP

## Controles

| Control | Qué hace |
|---|---|
| Ratón | Dirige la nave y mueve la mira; arriba y abajo llega casi a la vertical |
| Botón izquierdo | Dispara; apretado, dispara sin parar hasta soltarlo o vaciar la [barra](#las-barras-de-las-armas) del arma |
| Botón derecho | Dispara [contra los escudos](#el-disparo-contra-los-escudos) con la misma arma. Con las [armas avanzadas](#las-armas-avanzadas), dispara la auxiliar elegida |
| Q | Pasa a la siguiente arma principal. Después de la última vuelve a la primera |
| E | Solo con las [armas avanzadas](#las-armas-avanzadas): pasa a la siguiente auxiliar |
| Rueda del ratón | Hacia abajo abre la cámara y se ve más; hacia arriba la cierra |
| ↑ o W | Acelera |
| Barra espaciadora | [Turbo](#el-turbo), mientras se aprieta |
| ↓ o S | Frena, sin llegar a pararse |
| ← → o A D | Se desliza a los lados |
| Esc | Pausa y suelta el ratón; con sus botones se sigue, se empieza de nuevo, se guarda, se carga, se vuelve a la portada (MENU) o se cierra |

Con un [mecha](#los-mechas-que-manejas), las flechas o W A S D lo hacen andar, y sin tocarlas se queda parado. La barra espaciadora
enciende sus [repulsores](#los-repulsores). En la [Super Corbeta](#el-puesto-de-artillero), Q y E pasan de una torreta a otra.

![El menú de pausa](capturas/pausa.jpg)

## La nave

![Las siete naves: Arrow, Claw, Gunner y Harpoon arriba; Falcon, Kross y FlatWing abajo](capturas/naves.jpg)

Arriba, de izquierda a derecha: Arrow, Claw, Gunner y Harpoon. Abajo: Falcon, Kross y FlatWing. Cada una vuela,
aguanta y dispara a su manera:

| Nave | Velocidad | Vida | Blindaje | Cómo es |
|---|---|---|---|---|
| **Arrow** | 5 | 20 | 0 % | La de siempre: equilibrada, con fuego rápido y cañón |
| **Claw** | 5,25 | 24 | 20 % | El Blaster más rápido, y la barra de Rapid fire más grande |
| **Gunner** | 4 | 26 | 25 % | Lenta y dura: dispara misiles, y lleva un triGun bien cargado |
| **Harpoon** | 6,25 | 14 | 0 % | La más rápida y la más frágil. Cada disparo pega el doble |
| **Falcon** | 4,5 | 30 | 40 % | La que más aguanta |
| **Kross** | 5,25 | 18 | 10 % | Ágil, y con el triGun más potente |
| **FlatWing** | 5,5 | 16 | 0 % | Bombardero: las bombas más fuertes, y las que más lleva |

Todas llevan además un [escudo](#el-escudo) de 10 puntos, que se regenera solo.

- **Arrow:** blanca y negra, de cuello largo, con las alas en curva y un abanico de aletas detrás.
- **Claw:** una cabina acristalada entre dos brazos enormes, cada uno con dos bocas, y alas verdes.
- **Gunner:** blanca y verde, con dos motores en alto y una quilla de la que asoma un cañón doble.
- **Harpoon:** color hueso y violeta, con dos brazos en arco y una aguja en medio.
- **Falcon:** un ala en delta muy ancha, gris por los bordes y azul marino por dentro, con una franja roja en cada punta, la cabina azul y dos motores redondos.
- **Kross:** un fuselaje fino y cuatro alas en cruz, con un cañón en la punta de cada una.
- **FlatWing:** un ala ancha y gris, con el lomo de placas y dos cañones en el morro.

Sus [colores](#los-colores-de-una-nave) se pueden cambiar, cada una por su lado.

Cada una lleva tres armas, que se van pasando con la Q. Con el botón izquierdo quitan vida, y con el derecho,
[escudo](#el-disparo-contra-los-escudos). Entre paréntesis, el daño de cada disparo:

| Nave | 1 | 2 | 3 |
|---|---|---|---|
| **Arrow** | Blaster (2), 3 por segundo | Rapid fire (2): caben 200 | Cannon (20): caben 20 |
| **Claw** | Blaster (2), 5 por segundo | Rapid fire (2): caben 300 | Bombs (5): caben 3 |
| **Gunner** | Blaster (2), 2,5 por segundo | triGun (3 × 2): caben 120 | Cannon (30): caben 40 |
| **Harpoon** | Blaster (4), 2,5 por segundo | Cannon (25): caben 25 | Bombs (5): caben 2 |
| **Falcon** | Blaster (2), 3 por segundo | triGun (3 × 2): caben 80 | Bombs (5): caben 6 |
| **Kross** | Blaster (2), 3,5 por segundo | Rapid fire (2): caben 200 | triGun (3 × 3): caben 150 |
| **FlatWing** | Blaster (2), 3 por segundo | Cannon (20): caben 10 | Bombs (7): caben 12 |

- Todas las armas empiezan con su [barra](#las-barras-de-las-armas) llena y se recargan solas.
- Los disparos son láseres finos y largos, del color de su arma. El del Blaster es verde, y se cambia [en cada nave](#los-colores-de-una-nave). Los del Cannon son más
  gruesos y más largos, y los de Rapid fire, más cortos. En los enemigos, la principal va de su color.
- Lo que miden se cambia en [SETUP](#la-pantalla-setup), en GENERAL › Colours, o con `largo-disparos` y
  `ancho-disparos`. Es solo la vista: no cambia a qué le dan.
- El fuego de los motores de todas es blanco. El de los enemigos es rojo, y azul en los que son rojos, como los cazas, y en los aerodeslizadores:
  así se ve quién es quién también de lejos. Los tres colores se cambian en SETUP, en GENERAL › Space, o con
  `color-motores`, `color-motores-enemigos` y `color-motores-rojos`.
- El Cannon de la Gunner son misiles: uno de cada cañón, cuatro en cada disparo.

![Blaster, Rapid fire, triGun y Cannon y, de las armas avanzadas, el rompescudos y el ralentizador](capturas/disparos.jpg)

![La Gunner lanza cuatro misiles](capturas/misiles.jpg)

### Los cañones de cada nave

![Las siete naves disparan el Blaster: Arrow, Claw, Gunner y Harpoon arriba; Falcon, Kross y FlatWing abajo](capturas/canones.jpg)

En cada disparo sale un proyectil por cada cañón de la nave, todos a la vez:

| Nave | Cañones | Dónde los lleva |
|---|---|---|
| **Arrow** | 2 | Uno debajo de cada ala |
| **Claw** | 4 | Dos en cada brazo |
| **Gunner** | 4 | Uno debajo de cada motor, y el doble de la quilla |
| **Harpoon** | 3 | En la punta de los dos brazos y en la de la aguja |
| **Falcon** | 2 | Uno debajo de cada ala |
| **Kross** | 4 | En la punta de cada una de sus alas |
| **FlatWing** | 2 | Juntos, en el morro |

- Vale para el Blaster, Rapid fire y el Cannon. El triGun son siempre tres, y las bombas y las auxiliares, una cada vez.
- **Los proyectiles se reparten el daño del disparo.** Con el Blaster de la Arrow, que hace 2, cada uno hace 1. Si solo da
  una parte, hace su parte. Tener más cañones no pega más, pero abre más el disparo.
- Para que cada proyectil haga el daño entero, enciende **Full damage per cannon** en la página de esa nave en
  [SETUP](#la-pantalla-setup), o pon `dano-entero-claw = 1`, con su nombre. Una nave con cuatro cañones pega entonces cuatro veces más.
- Un disparo gasta uno de la barra, salgan los que salgan.
- Se juntan alrededor de la mira y siguen en paralelo. Si un cañón queda metido en una construcción, su proyectil sale del centro.

### Elegir nave

![La pantalla para elegir nave, con la Gunner](capturas/hangar.jpg)

Arriba a la izquierda, SHIPS, MECHAS y SUPER CORVETTE pasan de las naves a [los mechas](#los-mechas-que-manejas) y a la [Super Corbeta](#la-super-corbeta).
Con las flechas van en ese orden.

Al pulsar START se elige con cuál se juega. Un clic, o las flechas, enseña otra; TAKE OFF, Enter o un segundo clic
en ella despega. BACK o Esc vuelve a la portada.

- Se juega con ella toda la partida, y se guarda con ella. RESTART y PLAY AGAIN no la cambian: para coger otra, MENU
  en la pausa y START.
- El juego recuerda la última y la deja señalada. Si después se cambia **Ship already picked** en
  [SETUP](#la-pantalla-setup), manda esa: está en GENERAL › Game. En el fichero es `nave`.
- También vale al arrancar: `cargo run -- --nave Kross`. La Kross era antes XWing, y la FlatWing, Ala: esos nombres
  siguen valiendo.

### Los huecos de las armas

![La página de la Claw, en SETUP › SHIPS, con sus tres armas y los números del Blaster](capturas/setup-nave.jpg)

En SETUP › SHIPS cada nave tiene su página, con todo lo suyo en tres pestañas: **Weapons**, **Defence** y **Flight and colours**. Lo que
se cambia en una no toca a las demás. En **Weapons** están los tres huecos para las armas.
La Q las va pasando en ese orden, sin parar en los vacíos. Se rellenan con los iconos de debajo:

- **Con clics:** se elige un hueco y después el arma. Entra en él, y la que hubiera sale.
- **Arrastrando** el icono hasta un hueco. También de un hueco a otro: las dos armas se cambian de sitio, y de orden.
- **La ×** de un hueco lo vacía. Se puede jugar con menos de tres armas.
- Cada arma se pone una sola vez. Las que ya están puestas salen apagadas, con el número de su hueco.
- Siempre tiene que quedar al menos una.

![El triGun, arrastrado al tercer hueco](capturas/huecos.jpg)

Debajo salen los números del arma del hueco elegido: el daño, la cadencia y los disparos que caben en su barra. Con SAVE se guarda todo, y con
DEFAULTS vuelve lo de serie de esa nave. Con las [armas avanzadas](#las-armas-avanzadas) hay dos huecos más, para las auxiliares.

### Los parámetros de una nave

Todo lo de esa página está también en el fichero. Cada parámetro lleva detrás el nombre de la nave, en minúsculas y sin
acentos: `-arrow`, `-claw`, `-gunner`, `-harpoon`, `-falcon`, `-kross` o `-flatwing`. Los de la Claw:

| Parámetro | Qué es | Límites |
|---|---|---|
| `velocidad-claw` | Los huecos por segundo que avanza | 1 a 15 |
| `vida-claw` | El daño que aguanta antes de quedarse sin vida | 1 a 200 |
| `blindaje-claw` | Lo que para de cada golpe, en tanto por ciento | 0 a 90 |
| `escudo-claw` | Los puntos que aguanta su [escudo](#el-escudo). Con 0 no lleva | 0 a 200 |
| `regeneracion-claw` | Los puntos de escudo que recupera por segundo. Con 0, no vuelve hasta la vida siguiente | 0 a 50 |
| `armas-claw` | Las de los tres huecos, por orden: `Blaster`, `Rapida`, `Tridente`, `Canon`, `Bombas` o `Ninguna`. Por ejemplo, `Blaster, Rapida, Bombas` | Tres, sin repetir, y al menos una |
| `auxiliares-claw` | Las de los dos huecos, por orden: `Rompescudos`, `Ralentizador` o `Ninguna`. Por ejemplo, `Rompescudos, Ralentizador` | Dos, sin repetir |
| `dano-rompescudos-claw` | Los puntos de escudo que quita cada impacto del rompescudos | 1 a 50 |
| `cadencia-rompescudos-claw` | Los que dispara por segundo | 0,2 a 20 |
| `maximo-rompescudos-claw` | Los que caben en su barra | 1 a 99 |
| `dano-claw` y `cadencia-claw` | El daño de cada disparo del Blaster, y los que hace por segundo | 1 a 20, y 0,5 a 20 |
| `dano-rapida-claw`, `dano-tridente-claw` | El daño de cada proyectil de Rapid fire y del triGun | 1 a 20 |
| `dano-canon-claw` | El de cada disparo del Cannon | 1 a 200 |
| `maximo-rapida-claw`... | Los disparos que caben en su barra. Igual con `-tridente` y `-canon` | 1 a 999 |
| `bombas-claw` y `dano-bombas-claw` | Las bombas que caben, y el daño de cada una | 1 a 99, y 1 a 100 |
| `disparos-claw` y `recarga-lenta-claw` | Los que caben en la barra del Blaster, y cuánto más despacio [se recarga](#las-barras-de-las-armas) que se gasta, en tanto por ciento | 1 a 20, y 0 a 95 |
| `recarga-lenta-armas-claw` | Lo mismo, con todas las demás armas y las auxiliares | 0 a 99 |
| `cadencia-rapida-claw`, `cadencia-tridente-claw` y `cadencia-canon-claw` | Los disparos por segundo de cada una | 0,5 a 20, y el Cannon, 0,2 a 20 |
| `dano-entero-claw` | Si cada proyectil hace el daño entero del disparo. Si no, se lo [reparten](#los-cañones-de-cada-nave) los de todos los cañones | 0 o 1 |
| `cadencia-bombas-claw` y `alcance-bombas-claw` | Las [bombas](#bombas) que tira por segundo, y hasta dónde llegan, en veces lo que mide un mecha | 0,2 a 20, y 0,5 a 10 |
| `ralentizadores-claw` y `cadencia-ralentizador-claw` | Los disparos del [ralentizador](#ralentizador) que caben, y los que hace por segundo | 1 a 99, y 0,2 a 20 |
| `freno-enemigos-claw` y `tiempo-freno-enemigos-claw` | Lo que frena cada uno, en tanto por ciento, y los segundos que dura | 0 a 100, y 0,1 a 60 |
| `vidas-claw` | Las vidas de cada nivel | 1 a 99 |
| `proteccion-claw` | Los segundos de [protección](#la-protección-de-la-salida) al aparecer | 0 a 30 |
| `dano-choque-claw` | La vida que pierde al [chocar](#choques) | 0 a 20 |
| `chispas-choque-claw` | Las chispas que saltan al tocar algo, en tanto por ciento | 0 a 300 |
| `empuje-claw` | La fuerza con la que la aparta el choque con un enemigo | 0 a 5 |
| `espera-curacion-claw` y `ritmo-curacion-claw` | Los segundos sin daño para empezar a recuperar vida, y los que tarda cada punto | 0 a 600, y 0,1 a 600 |
| `estela-claw` | Los segundos que tarda en apagarse [la estela](#la-estela) | 0 a 3 |
| `turbo-claw`, `velocidad-turbo-claw` y `recarga-turbo-claw` | [El turbo](#el-turbo) | |

Sus colores están en el [apartado siguiente](#los-colores-de-una-nave).

Hasta la versión 1.42 casi todo esto era común a todas las naves, y su nombre no llevaba el de ninguna: `vidas`, `turbo`, `recarga-lenta`...
Una configuración de antes se pone al día sola, y lo que tuviera cambiado pasa a las siete. En un mapa, en un `serie.conf` o al
arrancar esos nombres siguen valiendo, para todas a la vez. Solo dos han cambiado: `escudo` es ahora `proteccion-claw`, y `color`,
`color-disparos-claw`.

### Los colores de una nave

![La pestaña Flight and colours de la Claw, con otros colores](capturas/setup-colores.jpg)

Cada nave tiene su perfil de color, en la pestaña **Flight and colours** de su página:

| Fila | Parámetro | Qué es | Límites |
|---|---|---|---|
| **Ship colour** | `color-claw` | El general de la nave, el de su casco. Los detalles, como la cabina o las franjas, tienen el suyo | Un color |
| **Edge colour** | `color-aristas-claw` | El de las líneas que marcan sus aristas | Un color |
| **Edge width** | `ancho-aristas-claw` | Lo gruesas que son, en milésimas de media nave. Con 0 no hay | 0 a 12 |
| **Edge brightness** | `brillo-aristas-claw` | Lo que brillan, en tanto por ciento. Por encima de 100 relucen | 0 a 200 |
| **Shots colour** | `color-disparos-claw` | El de los disparos del Blaster y el de su flecha en el radar | Un color |
| **Boost bar colour** | `color-turbo-claw` | El de la barra BOOST | Un color |
| **Shield breaker colour** | `color-rompescudos-claw` | El de los disparos [contra los escudos](#el-disparo-contra-los-escudos), los suyos y los de los enemigos mientras vuelas con ella | Un color |
| **Slowdown colour** | `color-ralentizador-claw` | El del ralentizador. Solo sale con las [armas avanzadas](#las-armas-avanzadas) | Un color |

![La Arrow, la Gunner, la Kross y la FlatWing con otros colores y otras aristas](capturas/colores.jpg)

De serie, cada una trae los de su diseño:

| | Arrow | Claw | Gunner | Harpoon | Falcon | Kross | FlatWing |
|---|---|---|---|---|---|---|---|
| Nave | `BDBEC6` | `B9BBC6` | `E4E5EE` | `D6D0C6` | `C9C7CA` | `B4B5BC` | `7E808B` |
| Aristas | `E6E9F0` | `E9ECF4` | `0E1220` | `8E7A6C` | `F4F4F6` | `EDEFF5` | `C2C4CE` |
| Ancho | 1.5 | 1.8 | 3.5 | 1.6 | 1.6 | 1.5 | 2 |
| Luz | 45 | 60 | 100 | 80 | 55 | 55 | 70 |

**Default colours**, debajo de las filas, devuelve ese perfil a la nave de la página: los colores, y también el ancho y la luz de las aristas.
A las otras naves y a lo demás no les hace nada.

### Volar

Avanza siempre hacia la mira. No hay forma de pararse: solo de ir más o menos deprisa.

| | Huecos por segundo |
|---|---|
| Frenando | 2,5: la mitad |
| Sin tocar nada | 5: la velocidad de la nave |
| Acelerando | 8: un 60 % más |
| Con el [turbo](#el-turbo) | 16: el doble que acelerando |
| Deslizándose a un lado | 3, además de lo que avanza |

Son los de la Arrow. Las demás van en proporción a su velocidad.

- Se puede ir en cualquier dirección, también por encima de las construcciones, y salir de la cubierta para
  [volar alrededor de la nave capital](#volar-alrededor-de-la-nave).
- En el límite de la zona la nave se queda pegada, sin hacerse daño. Al acercarse, un aviso dice que hay que volver.
- Lejos de la nave estás a la vista de todos. Pegado a ella te tapan sus construcciones.

### El turbo

![La nave con el turbo: las llamas se alargan y la barra BOOST se gasta](capturas/turbo.jpg)

Mientras se aprieta la barra espaciadora, la nave corre el doble de lo más que corre al acelerar. Cada una, según su
[velocidad](#la-nave): la Arrow llega a 16 huecos por segundo, y la Harpoon, a 20. Al soltarla vuelve a su velocidad y deja de gastar.

- **Dura 4 segundos** seguidos con la barra **BOOST** llena. Está en medio del [círculo del estado](#el-estado-de-la-nave).
- **Se recarga solo** en cuanto lo sueltas: cada segundo gastado tarda 1,4 en volver. Vacío del todo, 5,6 segundos.
- Si lo vacías sin soltar la tecla, se va recargando, pero no vuelve a empujar hasta que la sueltes y la aprietes otra vez.
- Con el turbo se gira y se dispara igual, y no hace falta acelerar a la vez. Los disparos salen más deprisa, para que la nave no los alcance.
- Un [disparo que te frena](#los-escudos-y-las-armas-de-los-enemigos) también frena el turbo. Chocar con él hace el mismo daño que sin él.
- Al perder una vida y al empezar cada nivel, está lleno.

Se cambia en cada nave, en la pestaña **Flight and colours** de su página en SETUP › SHIPS. Los de la Claw:

| Fila | Parámetro | Qué es | Límites | De serie |
|---|---|---|---|---|
| **Boost time** | `turbo-claw` | Los segundos que dura lleno. Con 0 no hay turbo ni barra | 0 a 30 | 4 |
| **Boost speed** | `velocidad-turbo-claw` | Lo que corre, en tanto por ciento de lo más que corre al acelerar | 100 a 300 | 200 |
| **Boost recharge** | `recarga-turbo-claw` | Los segundos que tarda en volver cada segundo gastado | 0 a 20 | 1.4 |
| **Boost bar colour** | `color-turbo-claw` | El color de la barra | Un color | `189E4E` |

### Choques

- Darse de frente contra una pared, el suelo, un techo o un enemigo quita 1 punto de vida (`dano-choque-claw`...), o uno de
  [escudo](#el-escudo) si está en pie, y hace rebotar la nave.
- De refilón no quita nada: resbala a lo largo de la pared.
- Al tocar el casco de la nave capital, la cubierta o una pared se oye un golpe apagado y, mientras se resbala, un
  raspado. De la parte de la nave que toca saltan chispas: más o menos según `chispas-choque-claw`..., y con 0 ninguna.
- Después de un golpe hay 0,8 segundos en los que otro choque no hace daño.

![La nave roza la cubierta y saltan chispas; de las alas sale la estela](capturas/chispas.jpg)

### La estela

De las puntas de las alas salen dos hilos de luz del color de la nave, que se quedan en el aire y se apagan en 0,65
segundos (`estela-claw`...; con 0 no hay). Dibujan el camino que has hecho al girar. Es solo un adorno: los enemigos no la ven.

### El estado de la nave

![El círculo del estado: con todo entero, y con el turbo a medio gastar](capturas/estado.jpg)

Abajo a la izquierda, un círculo enseña cómo va la nave:

| Parte | Qué enseña |
|---|---|
| Arriba a la izquierda | La [vida](#vida-y-vidas), en azul, con su tanto por ciento |
| Arriba a la derecha | El [escudo](#el-escudo), en celeste, con el suyo. Brilla en blanco al recibir un impacto, y se ve apagado mientras no protege |
| En medio | El [turbo](#el-turbo) que queda, en verde, con la palabra BOOST: en blanco sobre lo que queda, y en verde sobre lo gastado |
| Abajo | La energía del arma elegida, de su color y por los dos lados, y su símbolo |

- Las barras se gastan hacia la línea de en medio: lo último que queda está junto a ella.
- El símbolo de un arma se pone gris cuando no le queda energía para disparar.
- Si la nave no lleva escudo, su parte está vacía.
- Con las [armas avanzadas](#las-armas-avanzadas), abajo a la izquierda va el arma, y a la derecha, la auxiliar elegida.
- El tamaño de este círculo y el del [radar](#radar) se cambia en [SETUP](#la-pantalla-setup), en GENERAL › Controls, y los colores de
  la vida y del escudo, en GENERAL › Colours. En el fichero son `tamano-circulos`, `color-vida` y `color-escudo`.

### Vida y vidas

- La que queda se ve abajo a la izquierda, en el [círculo del estado](#el-estado-de-la-nave), en tanto por ciento.
- También se nota en la nave: suelta [chispas y humo](#cómo-se-ven-los-daños) donde le han dado, y más cuanta menos vida le queda.
- El blindaje para una parte de cada golpe: con un 25 %, de 4 puntos de daño llegan 3. Lo que no llega a un punto
  se acumula para el siguiente golpe.
- Sin vida todavía se aguanta: hace falta un impacto más para eliminarla. Un impacto fuerte nunca elimina si
  quedaba algo.
- Hay tres vidas (`vidas-claw`...). Al perder una se vuelve al punto de partida con la nave entera, y los enemigos
  siguen como estaban.
- Tras 5 segundos sin recibir daño se empieza a recuperar un punto cada 2 segundos, aunque se siga volando
  y disparando (`espera-curacion-claw` y `ritmo-curacion-claw`...). Los enemigos no se curan.

### La salida

Se sale desde la proa, mirando hacia el puente de mando, a la altura de las Torres: desde ahí se ve la
cubierta entera, con la luz de los cuatro puntos estratégicos. En un tablero propio que no sea alargado se sale del centro.

### El escudo

![El Blaster, con el botón derecho, gasta el escudo de un aerodeslizador: encima, sus barras de escudo y de vida](capturas/escudos.jpg)

La nave lleva un escudo de energía. Mientras está en pie, nada le quita vida: ni los disparos ni los choques. Y solo lo gasta
el rompescudos de un enemigo:

- **Cuánto aguanta:** 10 puntos en todas las naves (`escudo-claw`...). Cada impacto del rompescudos de un
  enemigo quita 2 (`dano-rompescudos-tanques`...). Sus armas principales y los choques no le quitan nada.
- **Se regenera solo,** medio punto por segundo (`regeneracion-claw`...), también mientras te disparan. Si se gasta del
  todo no protege hasta que recupera un punto entero. Entero tarda 20 segundos. Al empezar otra vida vuelve completo.
- **Cómo se ve:** la barra celeste del [círculo del estado](#el-estado-de-la-nave) enseña lo que le queda, y brilla en blanco con
  cada impacto. Alrededor de la nave no se dibuja nada.
- Los disparos del [ralentizador](#ralentizador) de un enemigo no lo gastan: frenan igual.

Los enemigos llevan [el suyo](#los-escudos-y-las-armas-de-los-enemigos), que no se regenera.

### La protección de la salida

![La protección de la salida, con los segundos que le quedan](capturas/escudo.jpg)

Al aparecer, nada le hace daño a la nave durante 3 segundos (`proteccion-claw`...). Mientras dura, los enemigos no la ven, y
ni los disparos ni los choques le gastan el escudo. Se puede disparar.

## Los mechas que manejas

![Los cuatro mechas: Bullhorn, Bruiser, Rampart y Warden](capturas/tus-mechas.jpg)

En vez de una nave se puede llevar un mecha. Son cuatro, de izquierda a derecha: Bullhorn, Bruiser, Rampart y Warden. Andan por la
cubierta, por los tejados y por el casco, y se meten donde una nave no cabe. A cambio, van más despacio y vuelan poco.

![La pantalla para elegir, con los mechas](capturas/hangar-mechas.jpg)

Se eligen al pulsar START, con el botón **MECHAS** de arriba. El nivel, el objetivo, las vidas, las ayudas y el radar son los mismos que con una nave.

| Mecha | Velocidad | Vida | Blindaje | Salto | Cómo es |
|---|---|---|---|---|---|
| **Bullhorn** | 3,5 | 32 | 30 % | 9 | Ametralladora giratoria en el brazo, y dos cañones que se despliegan sobre los hombros |
| **Bruiser** | 4 | 28 | 20 % | 10 | Dispara con los dos antebrazos y con los cañones de los hombros |
| **Rampart** | 3 | 40 | 45 % | 8,5 | El más duro y el más lento, con un fusil pesado: pocos disparos, y muy fuertes |
| **Warden** | 4,5 | 24 | 10 % | 11 | El más ágil y el que más sube, con un fusil y dos lanzadores |

La velocidad va en huecos por segundo, y el salto, en huecos de alto. Todos llevan el mismo [escudo](#el-escudo) que las naves, y se
[curan](#vida-y-vidas) igual.

### Andar

- Van hacia donde se pulse, con la mira siempre al frente: también de lado, y hacia atrás algo más despacio. Parados, giran sobre los pies.
- Suben solos los escalones y los obstáculos bajos. Contra una pared, resbalan a lo largo de ella. Chocar no les hace daño, y caer tampoco.
- Salen del aire, encima del punto de partida, y caen de pie.
- **También andan por el casco.** Al pasar del borde de la cubierta, sus pies se pegan al costado, y por ahí se llega a los
  [puntos del casco](#los-puntos-del-casco), boca abajo si hace falta. Es [la misma gravedad](#volar-alrededor-de-la-nave) que tienen las naves.

![Un mecha anda boca abajo por la panza de la nave capital](capturas/mecha-casco.jpg)

### Los repulsores

![A la izquierda, un mecha se desliza con los repulsores; a la derecha, otro despega](capturas/repulsores.jpg)

Llevan dos en la espalda, sin llamas: dos discos de luz azul. Se encienden con la barra espaciadora, mientras se aprieta:

- **Andando**, se desliza por el suelo el doble de deprisa. Si se encuentra un edificio, sube por él.
- **Parado**, despega en vertical hasta su altura de salto y se queda ahí mientras dure. Por el aire se mueve con las mismas teclas. Los
  edificios bajos miden 7,2 huecos: los cuatro llegan a esos tejados.
- Al soltar, cae. Se frena solo antes de llegar al suelo.
- Gastan la barra **BOOST**, que es [la del turbo](#el-turbo): cuatro segundos seguidos, y se recarga sola.

### Las armas de los mechas

![Arriba, los cuatro disparan con las armas de los brazos; abajo, con los cañones de los hombros](capturas/mechas-armas.jpg)

Son [las mismas](#ayudas-y-armas) que las de las naves y se pasan con la Q, pero cada una sale por su sitio:

| Arma | Por dónde sale |
|---|---|
| Blaster y Rapid fire | Por el arma del brazo. En el Bruiser, por los dos antebrazos |
| Cannon | Por los dos cañones de los hombros. Los del Bullhorn se despliegan al elegirlo |
| triGun | Uno por el brazo y dos por los hombros |
| Bombs | Desde los hombros, hacia delante y por alto: caen a unos pasos, no debajo |

De serie, cada uno trae estas. Entre paréntesis, el daño de cada disparo:

| Mecha | Primera | Segunda | Tercera |
|---|---|---|---|
| **Bullhorn** | Blaster (3), 4 por segundo | Rapid fire (2): caben 400 | Cannon (25): caben 20 |
| **Bruiser** | Blaster (3), 4 por segundo | triGun (3 × 3): caben 140 | Cannon (22): caben 25 |
| **Rampart** | Blaster (6), 2 por segundo | Cannon (32): caben 30 | Bombs (8): caben 8 |
| **Warden** | Blaster (3), 3,5 por segundo | Rapid fire (2): caben 250 | Cannon (20): caben 30 |

El botón derecho dispara [contra los escudos](#el-disparo-contra-los-escudos), como en las naves.

### Los parámetros de un mecha

![La página del Bullhorn en SETUP](capturas/setup-mechas.jpg)

Cada uno tiene su página en la sección **MECHAS** de [SETUP](#la-pantalla-setup), detrás de la de las naves, con tres pestañas: **Weapons**,
**Defence** y **Movement and colours**.

![La pestaña Movement and colours del Warden](capturas/setup-mechas-vuelo.jpg)

Son [los de una nave](#los-parámetros-de-una-nave) con el nombre del mecha detrás: `-bullhorn`, `-bruiser`, `-rampart` o `-warden`. Cambia lo que
significan estos, y hay uno más:

| Fila | Parámetro | Qué es | Límites | De serie |
|---|---|---|---|---|
| **Speed** | `velocidad-warden` | Los huecos por segundo que anda | 1 a 15 | 4.5 |
| **Jump height** | `salto-warden` | Los huecos que sube como mucho desde donde despega | 1 a 20 | 11 |
| **Boost time** | `turbo-warden` | Los segundos que duran los repulsores con la barra llena. Con 0 no puede volar | 0 a 30 | 4 |
| **Boost speed** | `velocidad-turbo-warden` | Lo que corre deslizándose, en tanto por ciento de lo que anda | 100 a 300 | 200 |
| **Boost recharge** | `recarga-turbo-warden` | Los segundos que tarda en volver cada segundo gastado | 0 a 20 | 1.4 |
| **Mecha colour** | `color-warden` | El de su blindaje. Las armas, las luces y las articulaciones tienen el suyo | Un color | `459C52` |

Los colores que trae cada uno, y que devuelve **Default colours**: el Bullhorn, `444C58`; el Bruiser, `9E2A35`; el Rampart, `D8B41C`; y el
Warden, `459C52`. Las aristas de los cuatro, `24272C`.

## La Super Corbeta

![La Super Corbeta, con sus dos motores y las torretas en el costado](capturas/super-corbeta.jpg)

Es la nave más grande de nuestra flota: 64 veces tu nave. No se pilota. Da vueltas sola alrededor de la nave capital, y tú eres
el artillero: miras desde dentro de una de sus seis torretas y disparas con ella.

### Elegirla

![La pestaña SUPER CORVETTE, al pulsar START](capturas/super-elegir.jpg)

Al pulsar START, arriba a la izquierda, **SUPER CORVETTE**, y TAKE OFF. Con las flechas está detrás del último mecha. El juego la
recuerda, y se guarda con la partida. Para que salga ya elegida está **Play with it**, en SETUP › SUPER CORVETTES; en el fichero,
`super-corbeta = 1`.

### El puesto de artillero

![Dos de los cuatro cañones disparan hacia la cubierta](capturas/super-artillero.jpg)

| Control | Qué hace |
|---|---|
| Ratón | Apunta la torreta, hasta donde le deja girar su sitio en el casco |
| Botón izquierdo | Dispara; apretado, sigue disparando |
| Botón derecho | Dispara contra los escudos |
| Q | Pasa a la torreta siguiente |
| E | Pasa a la anterior |
| Rueda del ratón | Hacia arriba acerca la mira, mucho más que en una nave, y el ratón va más despacio |
| Esc | Pausa |

- Cada torreta tiene cuatro cañones, que disparan de dos en dos: los de arriba y, la vez siguiente, los de abajo. Hay un disparo
  cada 1,3 segundos. El aro de la mira se cierra según se recargan.
- Solo dispara la torreta que llevas. Cada una recuerda hacia dónde apuntaba.
- Hay dos en cada costado, una arriba y otra abajo. La nave capital queda siempre a la derecha: las de la izquierda sirven para los
  cazas y las corbetas que vienen por fuera.
- En cada vuelta, la corbeta sube sobre la cubierta y baja por debajo de ella dos veces. Así se ven también los
  [puntos del casco](#los-puntos-del-casco).

El [objetivo](#el-objetivo) es el de siempre: los puntos estratégicos y, después, las luces del puente.

### Lo que aguanta

![Las seis torretas, al pie: la que se lleva, con el borde verde; una, destruida](capturas/super-torretas.jpg)

La nave y cada torreta tienen su escudo y su vida, y el daño de una no lo nota otra:

| | Escudo | Vida |
|---|---|---|
| La nave | 300, y se recupera solo | 400 |
| Cada torreta | 150, y no se recupera | 200 |

- El círculo de la izquierda es el de la nave. Las seis casillas de abajo son las torretas, cada una con su escudo, en azul, y su
  vida, en amarillo. El punto dice dónde está; el de la de abajo es hueco.
- Como en las demás naves, al escudo solo lo gastan los disparos contra escudos.
- Si destruyen tu torreta, pasas a la siguiente. Una destruida sale con una cruz roja, y no vuelve hasta el nivel siguiente.
- Se pierde si cae la nave o si no queda ninguna torreta. Solo hay una vida.
- Los cazas, los aerodeslizadores y las torres la ven desde más lejos que a una nave, y te atacan más a la vez.

![La Super Corbeta se rompe en pedazos](capturas/super-derrota.jpg)

Al ganar, se aleja sola mientras la otra revienta, y sigue hacia la del nivel siguiente:

| La explosión | El rumbo |
|---|---|
| ![La nave capital revienta detrás de la Super Corbeta](capturas/super-final.jpg) | ![La Super Corbeta, de camino a la siguiente](capturas/super-rumbo.jpg) |

### Los parámetros de la Super Corbeta

![La página The ship de SETUP › SUPER CORVETTES](capturas/setup-super.jpg)

Están en [SETUP](#la-pantalla-setup) › **SUPER CORVETTES**, en tres páginas. **The ship**:

| En SETUP | En el fichero | Qué es | Límites | De serie |
|---|---|---|---|---|
| **Play with it** | `super-corbeta` | Si se juega con ella en lugar de con una nave | 0 o 1 | 0 |
| **Size** | `tamano-super` | Las veces que es mayor que tus naves | 20 a 100 | 64 |
| **Speed** | `velocidad-super` | Los huecos por segundo a los que da la vuelta | 1 a 20 | 6 |
| **Orbit distance** | `distancia-super` | Los huecos que deja entre su costado y la nave capital | 15 a 100 | 22 |
| **Orbit height** | `altura-super` | Los huecos que sube sobre la cubierta. Por debajo baja una tercera parte | 10 a 100 | 45 |
| **Life** | `vida-super` | El daño que aguanta la nave | 1 a 5000 | 400 |
| **Shield** | `escudo-super` | Los puntos de su escudo | 0 a 5000 | 300 |
| **Shield regeneration** | `regeneracion-super` | Los puntos que recupera por segundo | 0 a 50 | 2 |
| **Attack range on you** | `vision-super` | Desde cuántos huecos la ven y le disparan. Con más, es más difícil | 20 a 300 | 80 |

![La página Turrets](capturas/setup-super-torretas.jpg)

**Turrets**, lo de cada torreta:

| En SETUP | En el fichero | Qué es | Límites | De serie |
|---|---|---|---|---|
| **Life** | `vida-torretas-super` | El daño que aguanta | 1 a 5000 | 200 |
| **Shield** | `escudo-torretas-super` | Los puntos de su escudo | 0 a 5000 | 150 |
| **Time between shots** | `espera-torretas-super` | Los segundos entre dos disparos | 0.1 a 10 | 1.3 |
| **Damage** | `dano-torretas-super` | El de los dos proyectiles juntos | 1 a 500 | 30 |
| **Damage to shields** | `rompescudos-torretas-super` | Lo que quitan los dos a un escudo, con el botón derecho | 0 a 500 | 30 |
| **Shot speed** | `velocidad-disparos-super` | Los huecos por segundo de sus disparos | 18 a 150 | 60 |

![La página Colours](capturas/setup-super-colores.jpg)

**Colours**: el casco, `color-super`; las luces, `color-luces-super`; los motores, `color-motores-super`; los disparos,
`color-disparos-super`; y los que van contra escudos, `color-rompescudos-super`. **Default colours** devuelve los de serie.

## La cubierta

![La nave que lleva el tablero, con la turbina a proa y el puente a popa](capturas/cubierta.jpg)

Se juega sobre la cubierta de una nave capital enorme, con el puente de mando detrás. Hay cinco, y cada nivel tiene
la suya: están en [Las naves capitales](#las-naves-capitales).

La primera es la Daga, que se ensancha hacia popa y tiene dos antenas junto al puente y cinco motores. La proa está cortada, y en el corte lleva la turbina por la que tragan. La
cubierta es cuatro veces más larga que ancha, y va de la misma chapa que el resto de la nave.

![La turbina de proa, con las tomas de aire a los lados](capturas/turbina.jpg)

El Tridente también lleva turbinas, una en cada casco lateral, metidas en el corte sin asomar.

Las turbinas giran a 20 vueltas por minuto. Lo cambia `giro-turbinas`, de 0, paradas, a 120. Dentro arde en rojo:
`color-turbinas` cambia el color, y `fuego-turbinas`, lo que brilla, de 0, apagado, a 100. Al reventar la nave se van
frenando, y en las destruidas están quietas.

El color de la nave, el de [sus luces](#las-ventanas) y las estrellas se cambian en [SETUP](#la-pantalla-setup), en GENERAL › Space, o con
`color-casco` y `estrellas`. La velocidad y el fuego de las turbinas, también ahí.

### Volar alrededor de la nave

![La nave vuela por la panza de la Daga, hacia un punto estratégico](capturas/fuera-panza.jpg)

La cubierta no tiene borde: se sale por cualquier lado y se vuela alrededor de toda la nave capital, por los costados,
por detrás de los motores y por debajo. No hay un lado vacío: en todos hay construcciones, Torres y enemigos.

**El casco siempre queda abajo.** Al salir de la cubierta, la nave y la cámara giran poco a poco hasta tener debajo el
trozo de casco más cercano: por el costado se vuela como si fuera el suelo, y por la panza también. Si sigues recto,
das la vuelta a la nave.

- **También para los demás:** los cazas y los aerodeslizadores de fuera vuelan con el casco abajo, y las Torres y los
  mechas están de pie sobre él.
- **La gravedad tira hacia el casco:** las bombas, las chispas y los trozos caen hacia él, estés donde estés.
- **Al doblar un borde deprisa y desde lo alto,** unos segundos solo se ve cielo, hasta que el casco vuelve a quedar
  debajo. Más despacio o más cerca, menos.
- **Para volar como antes,** apaga **The hull is always down**.

| | |
|---|---|
| ![Por el costado de la Daga, con sus luces debajo](capturas/fuera-costado.jpg) | ![Por dentro de un casco lateral del Tridente, bajo los brazos que lo unen](capturas/fuera-tridente.jpg) |
| ![Por dentro del cañón de la Lanza, con uno de sus puntos](capturas/fuera-lanza.jpg) | ![Un punto estratégico de la panza, de cerca](capturas/fuera-punto.jpg) |

- **El casco es macizo:** la nave resbala por él, y de frente choca como contra una pared. También para los disparos y
  las bombas, y tapa a los enemigos y a ti. Lo mismo donde asoma por encima de los
  bordes de la cubierta, como en la Martillo: los mechas y los tanques bípedos lo rodean.
- **Por los huecos se pasa:** entre los cascos del Tridente, por debajo de sus brazos, o por dentro de los aros del
  cañón de la Lanza.
- **Hasta dónde:** 40 huecos más allá de la nave, por todos los lados (`margen-vuelo`, de 10 a 100). Cerca del límite
  sale **Edge of the zone: turn back to the ship**.
- **Lo que hay fuera:** [dos puntos estratégicos](#los-puntos-del-casco), cuarenta
  [construcciones](#las-construcciones-de-la-nave), doce [Torres](#torres), seis [de cohetes](#torres-de-cohetes) y la mitad de los enemigos del nivel, de
  todos los tipos. Los mechas, los mechas ligeros y los tanques bípedos andan por los costados y la panza, de pie sobre el casco.

![Un mecha, de pie en la panza de la Daga, apunta a la nave](capturas/fuera-mecha.jpg)

Todo se cambia en [SETUP](#la-pantalla-setup), en GENERAL › Around the ship:

![La página Around the ship de SETUP](capturas/setup-alrededor.jpg)

| En SETUP | En el fichero | Qué hace | De serie |
|---|---|---|---|
| **Fly around the ship** | `vuelo-libre` | Con 0 no se sale de la cubierta, y fuera no hay enemigos. Una línea azul marca el borde, y por arriba el límite son 16,56 huecos | 1 |
| **Space around it** | `margen-vuelo` | Los huecos que hay desde la nave hasta el límite, de 10 a 100 | 40 |
| **The hull is always down** | `gravedad-casco` | Con 1, por fuera de la cubierta abajo es siempre el casco, para todos. Con 0, abajo es siempre el mismo sitio, y por debajo de la nave el casco queda encima | 1 |
| **Turn around the edges** | `giro-gravedad` | Los grados por segundo que se gira como mucho al pasar de un lado a otro de la nave, de 30 a 360 | 110 |
| **Points on the hull** | `puntos-fuera` | Los puntos estratégicos del casco, de 0 a 4. Con 0 se gana como si no los hubiera | 2 |
| **Towers on the hull** | `torres-fuera` | Las Torres de los costados y la panza, de 0 a 20. En una cubierta sin Torres tampoco salen. Las de cohetes, en su propia página | 12 |
| **Fighters outside** | `cazas-fuera` | De cada cien cazas del nivel, los que van por fuera de la cubierta | 50 |
| **Hovercraft outside** | `helicopteros-fuera` | Lo mismo, con los aerodeslizadores | 50 |
| **Mechas on the hull** | `tanques-fuera` | De cada cien mechas del nivel, los que andan por los costados y la panza | 50 |
| **Light mechas on the hull** | `ligeros-fuera` | Lo mismo, con los mechas ligeros | 50 |
| **Biped tanks on the hull**, **Heavy bipeds on the hull** | `bipedos-fuera`, `acorazados-fuera` | Lo mismo, con los tanques bípedos y los pesados | 50 |
| **Maze on the deck** | `laberinto` | Con 1, la cubierta lleva [el laberinto](#el-laberinto) de cada mapa en vez de construcciones | 0 |
| **Constructions on the deck** | `construcciones` | Los grupos de construcciones de la cubierta, de 0 a 24 | 10 |
| **Constructions on the hull** | `construcciones-casco` | Los de los costados y la panza, de 0 a 60 | 40 |

### Las naves capitales

![De izquierda a derecha y de arriba abajo: Daga, Martillo, Tridente, Manta y Lanza](capturas/capitales.jpg)

| Nave | Niveles | Cómo es |
|---|---|---|
| **Daga** | 1, 6 y 11 | Ancha a popa, con la proa cortada y una turbina en ella |
| **Martillo** | 2 y 7 | Cabeza corta con una ranura roja, pegada al cuerpo, hangares a los lados y ocho motores |
| **Tridente** | 3 y 8 | Dos cascos largos a los lados, con aletas y una turbina embutida en la proa de cada uno |
| **Manta** | 4 y 9 | Un ala alienígena con venas de luz |
| **Lanza** | 5 y 10 | Un cañón gigante a lo largo, con anillos de blindaje y baterías a los costados |

Salen por ese orden, y después de la quinta se vuelve a empezar. El tablero no cambia con la nave.

En SETUP › CAPITAL SHIPS, cada una tiene su página, con lo que la defiende:

- **Hovercraft**, **Mechas**, **Light mechas**, **Fighters**, **Towers** y **Rocket towers**: cuántos hay en ella, en todos los niveles en los que sale.
- **Strategic point toughness** y **Bridge toughness**: el daño que aguantan cada punto estratégico y cada luz del
  puente.

Vienen todos en «Level»: los que diga el nivel, y para la dureza, la de GENERAL › Game. Al poner un número, manda
sobre el nivel, y los enemigos son justo esos, sin el multiplicador.

«Ships in the levels», en cualquiera de esas páginas, elige qué nave sale. En el fichero es `nave-capital`:

| En SETUP | En el fichero | Qué sale |
|---|---|---|
| **One of each** | `Variadas` | Una en cada nivel, por el orden de la tabla |
| **Always Daga**... | `Daga`, `Martillo`, `Tridente`, `Manta` o `Lanza` | La misma en todos |
| **Random** | `Aleatoria` | Se sortean en cada partida, sin repetir ninguna hasta que salen las cinco |

El sorteo se hace al abrir el juego, al volver a la portada con MENU y al jugar otra vez después de ganar. Dura toda
la partida, y al cargar una guardada salen las mismas que tenía.

Para elegir la nave de un nivel concreto está [la página de los niveles](#cambiar-cada-nivel).

Por ejemplo, para que la Manta tenga 12 cazas y un puente el doble de duro:

```
cazas-manta = 12
vida-luces-manta = 40
```

### La flota

![Las naves de los demás niveles: enteras las que quedan, y rotas las que ya han caído](capturas/flota.jpg)

Alrededor, a 2.000 metros, se ven las naves de los demás niveles de la serie, con sus construcciones. Las que quedan por atacar tienen el puente iluminado, los motores encendidos y las turbinas en marcha. Las que ya has
destruido están partidas en dos, a oscuras, con el puente caído y ardiendo.

- La siguiente queda delante a la derecha al empezar, y la que acabas de destruir, delante a la izquierda.
- Solo son decorado: no disparan, no se llega a ellas y no salen en el radar.
- Si la serie tiene más de 17 niveles, se ven las 16 más cercanas a la que atacas. En un nivel suelto no hay
  ninguna.
- Se quitan con `flota`, y `distancia-flota` cambia los metros de casco a casco. Un hueco son 5 metros: la nave
  de un nivel mide unos 1.800, y la tuya, unos 6.

## El objetivo

Para superar un nivel hay que destruir seis puntos estratégicos, cuatro en la cubierta y dos en el casco, y, después,
las once luces del puente. Al caer el tercero de la cubierta se activan [las corbetas](#las-corbetas) de escolta. No hace falta eliminar a los enemigos: al romperse la última luz se gana, queden los que queden.

### Los puntos estratégicos

![Un punto estratégico entero, dañado y destruido](capturas/puntos.jpg)

Los de la cubierta son cuatro condensadores, columnas blindadas con un núcleo dorado a la vista. Hay uno en cada cuarto de la nave, a
un lado y a otro. Un haz de luz dorada sube desde cada uno hasta el cielo: se ven desde cualquier sitio.

- **Dónde se les da:** en el núcleo, a media altura, entre 6 y 10 huecos. La columna de debajo no sufre daño.
- **Cuánto aguantan:** 25 puntos (`vida-puntos`). Con la Arrow, un disparo del Blaster quita 2: son 13 disparos. Uno del
  Cannon quita 20. Una bomba de la Claw que estalle cerca, 5. Cada nave tiene [su daño](#la-nave).
- **Cómo se ve su daño:** el núcleo y el haz se van poniendo rojos, y al final parpadean.
- **Al destruirlo** revienta con una explosión doce veces mayor que la de un mecha (`explosion-puntos`). Se rompe
  el 60 % de la columna, desde arriba (`rotura-puntos`), y salen volando 40 trozos (`trozos-puntos`). Por encima de
  lo que queda ya se puede pasar. La explosión no te hace daño. Todo se cambia también en SETUP, en GENERAL › Game.
- Encima del más cercano se ve lo lejos que está y la vida que le queda. Si queda fuera de la imagen, una flecha
  dorada dice hacia dónde está.

### Los puntos del casco

Hay otros dos por fuera de la cubierta, pegados al casco: un núcleo dorado que gira, sujeto por cuatro garras. Su haz de
luz sale hacia fuera, así que se ve al asomarse por ese lado.

| Nave | Dónde están los dos |
|---|---|
| **Daga** | En la panza y en un costado, hacia popa |
| **Martillo** | Debajo de los motores y en un hangar |
| **Tridente** | Debajo de un casco lateral y en el costado del otro |
| **Manta** | En la panza y encima de un ala |
| **Lanza** | Encima del cañón y en la panza |

- Aguantan lo mismo que los de la cubierta, y revientan igual. Se les puede dar por cualquier lado del núcleo.
- Los defienden los cazas de fuera. Al caer uno, los suyos pasan al otro, y sin ninguno, a la cubierta.
- Con `puntos-fuera` hay de 0 a 4: los dos siguientes van en otros sitios del casco.

### El puente de mando

![El puente con el escudo, y sin él con algunas luces rotas](capturas/puente.jpg)

Los puntos estratégicos alimentan el escudo azul del puente: mientras quede uno, los disparos a sus luces no hacen
nada. Al caer el último, también los del casco, el escudo se apaga y sale **Bridge shield down**.

Entonces hay que romper las once luces de lo alto, que juntas forman una sola línea. Cada una aguanta 20 puntos (`vida-luces`): 10 disparos del Blaster
de la Arrow, o uno de su Cannon. Al romperse se quedan a oscuras. Están muy por encima de la cubierta: apunta hacia arriba, o sube hasta ellas.

Con **Attack the ship** apagado en [SETUP](#la-pantalla-setup), en GENERAL › Game (`objetivos = 0`), el objetivo es
eliminar a todos los enemigos. También lo es en un tablero propio que no sea alargado.

## Las construcciones de la nave

![La cubierta del nivel 6, con sus construcciones y las Torres en los bordes](capturas/construcciones.jpg)

La nave lleva por todos sus lados grupos pequeños de construcciones: una casamata con [ventanas](#las-ventanas) encendidas, algo encima y
unos bultos alrededor. Son de su misma chapa y del mismo color, y siempre están en los mismos sitios.

- Hay diez grupos en la cubierta (`construcciones`) y cuarenta entre los costados y la panza (`construcciones-casco`). En
  una nave pequeña salen los que quepan.
- Son macizas: paran los disparos, los tuyos y los de los enemigos, y sirven para esconderse.
- Dejan libres la salida, los alrededores de los puntos estratégicos y los de [los hangares](#los-hangares).
- El color es el de la nave: `color-casco`, en SETUP › GENERAL › Space.

### Las ventanas

![Los tres estilos: línea, ventanal y línea con corte](capturas/ventanas.jpg)

Las ventanas de los edificios son líneas de luz, igual que las luces de los costados de las naves capitales. Las hay de tres estilos:

- **Line:** una línea fina que da la vuelta entera.
- **Glass:** una banda ancha de cristal con el filo encendido.
- **Broken line:** una línea larga que dobla la esquina, un corte y un trazo corto.

De serie van mezclados: los edificios se turnan, y cada nave, uno en sus costados: línea la Daga,
ventanal el Martillo y la Lanza, y línea con corte el Tridente. La Manta solo tiene las de sus edificios. Se cambian en
[SETUP](#la-pantalla-setup), en GENERAL › Space:

| Fila | Parámetro | Qué es | De serie |
|---|---|---|---|
| **Windows** | `ventanas` | `Mezcladas`, o un estilo para todas: `Continua`, `Ventanal` o `Corte` | `Mezcladas` |
| **Window line width** | `grosor-ventanas` | Lo gruesa que es la línea, en tanto por ciento, de 25 a 200 | 100 |
| **Lower windows** | `color-ventanas` | El color de las del cuerpo de abajo de los edificios, y el de las luces del Martillo | `FFB84D` |
| **Upper windows** | `color-ventanas-altas` | El de las del cuerpo de arriba, y el de las luces de la Daga y del Tridente | `59D9FF` |

![La página GENERAL › Space de SETUP](capturas/setup-espacio.jpg)

### Los hangares

![A la izquierda, el hangar de las naves; a la derecha, un mecha que sale del suyo](capturas/hangares.jpg)

En la cubierta de cada nave capital hay dos hangares, uno hacia proa y otro hacia popa. De ellos salen los enemigos que
reponen a los que vas eliminando, por una puerta que es un campo de energía rojo y ocupa el 80 % de la pared. Mira a proa: al
salir la tienes de frente.

- **El de las naves** es bajo y alargado. De él salen cazas y aerodeslizadores.
- **El de los mechas** es algo más estrecho, un 40 % menos de largo y un 30 % más alto. De él salen los mechas de
  todas las clases.
- **Cuándo salen:** al principio hay en la cubierta todos los enemigos que caben. Cuando quedan menos del 70 % (`reponer-desde`)
  empiezan a salir, uno cada 8 segundos (`reponer-cada`), y no paran hasta que vuelven a estar todos. El primero sale 8 segundos
  después de que falten. Mientras queden más, no viene nadie.
- Cada vez sale uno del tipo del que más faltan, y va a defender el punto estratégico con menos defensores. Los mechas van
  a una de las zonas que han quedado vacías.
- Solo cuentan los de la cubierta. Las [torres](#torres) no se reponen, ni los que andan o vuelan por los costados y la panza.
- **Se pueden destruir.** Tienen un escudo de 100 puntos (`escudo-hangares`), que solo gasta el
  [rompescudos](#el-disparo-contra-los-escudos), y 100 de vida (`vida-hangares`): sin el escudo, 50 disparos del Blaster de la
  Arrow. También les hacen daño las bombas. Encima llevan una barra azul y otra del color de la puerta.
- Destruido uno, sus enemigos ya no vuelven, y tampoco cuentan para ese 70 %. Quedan los escombros, y los mechas que tenga
  encima caen con él.
- No hace falta destruirlos para superar el nivel.
- Por la puerta no se entra: por dentro son macizos para ti y para los disparos.

Con [el laberinto](#el-laberinto) no los hay. Se ajustan en [SETUP](#la-pantalla-setup) › ENEMIES › Hangars, y se quitan con
**Hangars on the deck** o con `hangares = 0`:

![La página de los hangares en SETUP](capturas/setup-hangares.jpg)

### Las corbetas

![Los ocho modelos de corbeta](capturas/corbetas.jpg)

A cada lado de la nave capital vuela una corbeta de escolta, pegada al borde y dieciséis veces más grande que tus naves. Hay ocho modelos: Anvil,
Cyclops, Moray, Sentinel, Mastiff, Javelin, Barracuda y Nautilus, de izquierda a derecha y de arriba abajo. En cada nivel salen
dos distintos, al azar. Cada modelo tiene [su propia configuración](#cada-corbeta-a-tu-gusto); lo que sigue es lo que traen de serie.

![Una corbeta, quieta en su sitio de escolta](capturas/corbetas-escolta.jpg)

- **Al principio no se mueven** ni disparan: acompañan a la nave, a la altura de la mitad de la cubierta.
- **Se activan** cuando destruyes el 60 % de los puntos estratégicos de la cubierta (`activar-corbetas`): como hay cuatro, al caer
  el tercero. Los del casco no cuentan. Suena una alarma y se avisa en pantalla. También va a por ti, ella sola, la que
  ataques antes; se quita con **Wake up if attacked** (`despiertan-corbetas = 0`).
- **Te buscan por encima de la nave capital:** se ponen delante de ti, a unos 32 huecos (`distancia-corbetas`), cada una hacia un lado, y 10 por
  encima (`encima-corbetas`), con el morro hacia ti. Si subes, suben contigo, pero nunca pasan del 90 % de la mayor altura a la que se
  puede volar (`altura-corbetas`). Si vuelas muy bajo, se quedan algo más arriba para no tocar los edificios.
- **Atacan por turnos, de frente y de perfil:** 8 segundos con el morro hacia ti y luego 9 pasando despacio por delante, con un
  costado vuelto hacia ti (`tiempo-frente-corbetas` y `tiempo-costado-corbetas`). Mientras una ataca de frente, la otra suele ir de perfil.
- **Nunca se echan una encima de la otra:** cuando se van a cruzar, se ven venir y se esquivan, cada una hacia su derecha y una
  por encima de la otra.
- **Cuatro cañones delanteros,** que disparan a la vez a donde vas a estar. Si llevas escudo, le quitan 3 puntos entre los cuatro,
  con disparos rosas. Si no, 3 de vida, con disparos naranjas.
- **Dos lanzaderas de cohetes** en el lomo, de cuatro cohetes cada una. Lanza una y luego la otra, y tardan 5 segundos en recargarse.
  Van rectos, como los de las [torres de cohetes](#torres-de-cohetes), y cada uno quita 1. También se derriban de un disparo.
- **Seis torretas** que giran y te siguen por su cuenta: dos en cada costado, con dos cañones cada una, y dos cúpulas de tres
  cañones en el centro, una en el lomo y otra en la panza. Las de los costados no llegan a apuntar hacia delante: son las que usan de
  perfil. Cada una dispara una vez cada 2 segundos y quita 1 entre todos sus cañones, de escudo o de vida. Según pierde
  vida, algunas se averían: siguen en su sitio, pero ya no disparan.
- **Disparan desde arriba aunque no las tengas de frente,** al contrario que los demás enemigos. Con **Only face to face**
  (`cara-a-cara-corbetas = 1`) hacen como ellos.
- **Aguantan mucho:** 50 puntos de escudo, que solo gasta el [rompescudos](#el-disparo-contra-los-escudos); un blindaje que para la mitad de
  cada impacto; y 100 de vida. Sin el escudo son 100 disparos del Blaster de la Arrow o 10 del Cannon. Según pierden vida sueltan más
  [chispas y humo](#cómo-se-ven-los-daños). También les hacen efecto las bombas y el ralentizador.
- Si chocas con una, te hace daño.
- No hace falta derribarlas para superar el nivel.

![Una torreta del costado y una cúpula](capturas/corbetas-torretas.jpg)

![Una corbeta ataca de frente y la otra de perfil](capturas/corbetas-ataque.jpg)

![Al cruzarse, una pasa por encima de la otra](capturas/corbetas-cruce.jpg)

Una vez activas, arriba a la izquierda se ve cuántas quedan, y encima de cada una, su escudo y su vida. Solo las hay si se puede
[volar alrededor de la nave](#volar-alrededor-de-la-nave).

#### Cada corbeta a tu gusto

En [SETUP](#la-pantalla-setup) tienen su sección, **ENEMY CORVETTES**. La primera página, **All corvettes**, es lo que vale para todas: cuándo
atacan, qué modelo sale a cada lado, a qué distancia y altura se ponen, y cuánto tiempo van de frente y de perfil. Se quitan
con **Escort corvettes** o con `corbetas = 0`:

![La página de todas las corbetas en SETUP](capturas/setup-corbetas.jpg)

Debajo hay una página para cada modelo, y lo que se cambia en una no toca a las demás. Tiene tres pestañas. En **Defence and
colours** van su vida, su blindaje, su escudo, su tamaño, su velocidad, su explosión y sus cuatro colores:

![La página de la Moray, con su defensa y sus colores](capturas/setup-corbeta.jpg)

En **Weapons**, el alcance, la puntería, los cañones y los cohetes. **Nose guns** son los cañones que lleva en el morro, de 0 a 4, y
**Rocket launchers**, las lanzaderas, de 0 a 2:

![Las armas de la Moray](capturas/setup-corbeta-armas.jpg)

Y en **Turrets**, las torretas: **Side turrets** son las de los costados, de 0 a 4, y **Domes**, las cúpulas, de 0 a 2:

![Las torretas de la Moray](capturas/setup-corbetas-torretas.jpg)

Las armas que le quites tampoco se ven en la nave. Con dos cañones o dos torretas, queda una a cada lado:

![La misma Nautilus con todas sus armas y con dos cañones, una lanzadera, dos torretas y sin cúpulas](capturas/corbeta-menos-armas.jpg)

El daño de los cañones del morro (**Cannon damage**) es el de los cuatro juntos: con dos, hacen la mitad.

En el [fichero de configuración](#configuración), los de cada una acaban en su nombre: `vida-anvil`, `canones-moray`, `escudo-nautilus`… Los de las
versiones anteriores, como `vida-corbetas`, siguen valiendo y cambian las ocho a la vez.

### El laberinto

Los mapas llevan también muros y edificios con túneles, que hacen un laberinto en la cubierta. Viene apagado. Se enciende con
**Maze on the deck**, en [SETUP](#la-pantalla-setup) › GENERAL › Around the ship, o con `laberinto = 1`, y entonces salen en
lugar de las construcciones de la cubierta. Vale también en el [`serie.conf`](#configuración-de-cada-serie) de una serie, para
que solo lo lleven sus niveles. [Random maze](#niveles) lo lleva siempre.

| | |
|---|---|
| ![El nivel 6 con el laberinto](capturas/laberinto.jpg) | ![La entrada del túnel de un edificio](capturas/tunel.jpg) |

Sus aristas van en rojo, para que se distingan unos de otros. El color, la intensidad y el ancho se cambian en SETUP, en
GENERAL › Colours, o con `color-aristas`, `intensidad-aristas` y `ancho-aristas`. Las alturas, en GENERAL › Board:

| | Alto, en huecos | Se cambia con |
|---|---|---|
| Túneles | 3, y 3 de ancho | `altura-tuneles` |
| Muros | 7,2 | `altura-muros` |
| Edificios | 12,8 | `altura-bloques` |

- En los niveles del juego, cada edificio tiene un túnel que lo atraviesa. Si al otro lado está el borde del tablero, dobla
  y sale por un lado. Dentro no te alcanza lo que vuela por encima. Los enemigos también pueden pasar.
- Un túnel nunca es más alto que el 80 % de lo que atraviesa.
- Hay además obstáculos bajos, desactivados: solo aparecen con `con-obstaculos = 1`.

### La luz del suelo

Los enemigos encienden con su color el suelo que tienen cerca cuando van por él o vuelan bajo, y dejan un rastro que
se apaga en menos de dos segundos: por él se sabe quién acaba de pasar. Tu nave no: la suya es
[la estela](#la-estela), que va por el aire.

## Niveles

Hay once, con cada vez más enemigos: de 66 en el primero a 110 en el último. Al superar uno se ve
[reventar la nave](#la-destrucción-y-el-rumbo-a-la-siguiente), y se pone rumbo al siguiente, con todas las vidas y
la nave entera. Las armas recogidas se conservan. Al perder, o con RESTART en la pausa, se repite el nivel con las
armas que se tenían al entrar en él. Después del último se gana la partida, y PLAY AGAIN vuelve al primero,
con las armas del principio.

Están en `levels/default`, y su ficha, con los enemigos y las características de cada uno, en
[levels/default/README.md](levels/default/README.md).

Hay otra serie, **theHunt**: seis niveles más duros, del estilo de los 6 a 11. Su ficha está en
[levels/theHunt/README.md](levels/theHunt/README.md).

### La destrucción y el rumbo a la siguiente

![La nave capital revienta a la espalda de la del jugador](capturas/destruccion.jpg)

Al destruir la nave de un nivel empieza una escena de unos 12 segundos en la que ya no se maneja la propia. Hay
cuatro, y cada vez sale una al azar, distinta de la última:

| Escena | Cómo se escapa | Cómo se llega a la siguiente |
|---|---|---|
| **Adelanto** | La cámara adelanta a tu nave y mira atrás | Detrás de ella, de frente |
| **Cruce** | Con cortes, como en el cine: viene hacia la cámara con la explosión detrás, y luego se la ve de costado | La cámara espera, y la nave le pasa al lado |
| **Picado** | Sube girando sobre sí misma, y todo se ve desde arriba | Da otro giro y cae en picado |
| **Quilla** | Se tira por la borda, y todo se ve desde abajo | Se acerca por debajo, y remonta delante de ella |

La [Super Corbeta](#lo-que-aguanta) tiene la suya. Con un [mecha](#los-mechas-que-manejas) hay otras cuatro. Se agacha, da a los repulsores mucha más fuerza de la que tienen jugando, y con ellos
llega hasta la nave siguiente:

![Las escenas de los mechas: Despegue y Onda arriba; Barrena y Borda abajo](capturas/escenas-mechas.jpg)

| Escena | Cómo se escapa | Cómo se llega a la siguiente |
|---|---|---|
| **Despegue** | Despega de pie, se da la vuelta y la ve reventar de frente | Se vuelve, se tiende y acelera |
| **Onda** | La explosión lo alcanza, y da dos volteretas antes de rehacerse | La cámara espera, y el mecha le pasa al lado |
| **Barrena** | Sube de pie, girando sobre sí mismo | Cae de cabeza, y se pone de pie al llegar |
| **Borda** | Salta por la borda con una voltereta | Pasa de espaldas por debajo, mirando el casco, y remonta |

Para ver siempre la misma, elígela en [SETUP](#la-pantalla-setup), en GENERAL › Ending, o con `escena-final` y, la de los mechas, `escena-final-mechas`. En todas:

1. Escapa sola: sube por encima del puente y se aleja, mientras las explosiones se encadenan por la cubierta.
2. La nave capital revienta y se parte, como se la verá después desde los demás niveles.
3. La nave acelera hacia la siguiente que queda por destruir. No llega: la imagen se oscurece cuando ya la tiene
   encima, y empieza el nivel siguiente.

| Cruce | Picado | Quilla |
|---|---|---|
| ![La nave pasa junto a la cámara, con la explosión detrás](capturas/escena-cruce.jpg) | ![La explosión, vista desde arriba](capturas/escena-picado.jpg) | ![La nave cae por debajo del casco que revienta](capturas/escena-quilla.jpg) |

![Rumbo a la nave del nivel siguiente](capturas/rumbo.jpg)

- Un clic, Espacio o Enter se la saltan. Si ganas con el turbo apretado, no: hay que volver a apretar. Escape la pausa.
- Después de la última no hay adónde ir: se la ve arder, también en una de las cuatro escenas, y se gana la
  partida.
- Con `flota = 0` no se ve la nave a la que va. Con `secuencia = 0` no hay escena, sino una cuenta atrás de 5
  segundos.

### Elegir los niveles

![La portada, con START, LEVELS, LOAD, SETUP y EXIT](capturas/portada.jpg)

En la portada, LEVELS enseña las series que hay: una por cada carpeta de `levels` que tenga mapas,
con el título de su fichero `.md` (la primera línea que empieza por `# `). Se pulsa una y luego
START. Para cambiar a mitad de partida, MENU en la pausa vuelve a la portada; lo que no se haya
guardado se pierde.

![La pantalla de LEVELS, con las dos series y el laberinto al azar](capturas/series.jpg)

La última, **Random maze**, es un laberinto al azar, distinto cada vez que se elige, aunque `laberinto` esté apagado. Su tamaño, sus muros, sus
edificios y sus enemigos son los de la configuración: `horizontales`, `verticales`, `bloqueados`, `edificios`,
`helicopteros`, `tanques` y `cazas`.

Cada edificio mide de 4 a 6 huecos por lado y tiene un túnel de 2 o 3 de ancho. En una cubierta de 20 por 80 caben
unos veinte: si se piden más, salen los que quepan.

El juego recuerda la última que se eligió, en LEVELS o al cargar una partida, y la deja puesta al
abrirlo de nuevo. La primera vez, o si después se cambia `plantilla` en la configuración, está la que
diga `plantilla`. Lo que se pida con `--plantilla` al arrancar va siempre antes.

### Cambiar cada nivel

![La página LEVELS de SETUP, con todos los niveles de la serie](capturas/niveles.jpg)

En SETUP › LEVELS están todos los niveles de la serie elegida, uno en cada fila, con su nave capital y cuántos
aerodeslizadores, mechas, mechas ligeros, tanques bípedos y cazas la defienden.

- La nave se cambia con < y >, y los números, con − y + o con la rueda del ratón encima.
- **General** es lo que digan las otras páginas: el mapa no dice nada de eso. Con la nave se ve cuál sale. Un número
  llega a General bajando de 0.
- En gris y sin botones, los enemigos que pone la nave de ese nivel en CAPITAL SHIPS, que mandan sobre el nivel.
- Los números son los del nivel, antes de aplicar el **Multiplier** de cada enemigo.
- SAVE los escribe en el fichero de cada mapa, y lo demás del mapa se queda igual. Con BACK se juega con lo que haya,
  guardado o no.
- DEFAULTS, en esta página, deshace lo que no se ha guardado.

El laberinto al azar no tiene fichero, y no se puede cambiar aquí.

### Añadir niveles propios

1. Se hace una carpeta dentro de `levels`, por ejemplo `levels/mios`.
2. Se ponen en ella los mapas, uno por fichero `.txt`. Se juegan por orden de número.
3. Si se quiere un título, se añade un fichero `.md` que empiece por `# ` y el nombre.

Al abrir el juego, la serie ya sale en LEVELS. Si uno de sus mapas está mal, se avisa al elegirla, y
en la terminal se dice qué línea falla. Cómo se escribe un mapa está en [Mapas](#mapas).

`plantilla` admite carpetas y mapas sueltos, separados por comas y en el orden en que se juegan:

    cargo run -- --plantilla levels/default,levels/mios
    cargo run -- --plantilla levels/default/mapa7.txt

### Configuración de cada serie

El fichero `serie.conf` de la carpeta de una serie manda sobre la [configuración](#configuración), pero solo en sus
niveles. Se escribe igual, y basta con poner lo que cambia:

    # En todas las naves, las armas se recargan el doble de rápido que de serie
    recarga-lenta-armas = 80

- Vale cualquier parámetro menos `plantilla`, `bloqueados`, `obstaculos`, `edificios`, `ancho`,
  `alto`, `pantalla-completa`, `idioma` y `volumen`, que solo van en la configuración.
- `velocidad`, `dano`, `cadencia`, `blindaje`, `potencia-canon`, `bombas` y `dano-bombas`, sin el nombre de una nave,
  valen para todas.
  `velocidad` cambia además la de los enemigos. Aquí `blindaje` se escribe como antes: el daño que hace falta para
  quitar cada placa. Con 2 para la mitad, y con 4, el 75 %.

## Guardar la partida

Hay diez huecos. En la pausa, o al perder, SAVE los enseña: se pulsa uno y ahí queda. Si ya tenía
una partida, hay que pulsar otra vez para pisarla. LOAD, que también está en la portada, sigue la
que se elija.

- Se guarda la nave, el nivel y las armas con las que se entró en él. Al cargarla, el nivel empieza desde el
  principio, con todas las vidas: no se guarda por dónde iba.
- Durante la escena del final de un nivel, o la cuenta atrás, se guarda ya el nivel siguiente.
- Las partidas están en `partidas.txt`, en la carpeta del juego. No se suben al repositorio.
- Se puede cargar una partida de cualquier serie, aunque no sea la elegida. Si se ha borrado su
  mapa, no.

## Ayudas y armas

Durante cada nivel van apareciendo dianas en sitios al azar, cerca del suelo y del color de lo que llevan
dentro. Se rompen de un disparo, y lo que daban queda flotando: se recoge al pasar a menos de 1,4 huecos.
También vale volar hasta la diana sin romperla. En el radar son rombos.

![De izquierda a derecha: salud, Rapid fire, triGun y una diana con el Cannon sin romper](capturas/ayudas.jpg)

De izquierda a derecha: salud, Rapid fire, triGun y una diana sin romper, la del Cannon.

- Salen cuatro por nivel (`ayudas`), repartidas entre las clases y en orden al azar, y nunca hay más de dos
  a la vez (`ayudas-a-la-vez`), contando las que están sin recoger. Entre una y otra pasan unos
  15 segundos (`espera-ayudas`).
- Solo salen de salud y de las armas que lleva la nave: con la Harpoon, salud y Cannon. Con el Blaster y las Bombs nada más, solo salud.
- La salud, rosa, devuelve 5 puntos de vida (`caras-salud`). Con la vida entera no se recoge: se queda ahí para
  cuando haga falta.

| Arma | Color | Por segundo | Qué hace |
|---|---|---|---|
| Blaster | Verde | Según la nave | La de siempre: su barra es la que antes se recarga |
| Rapid fire | Turquesa | 10 | Dispara muy rápido mientras se aprieta |
| triGun | Lima | 3 | Tres proyectiles juntos, en triángulo alrededor de la mira |
| Cannon | Blanco | 1 | De uno o dos disparos cae casi cualquiera |
| Bombs | Amarillo | 1 | Caen al suelo y dañan a todos los enemigos que tienen cerca |

- Cada nave lleva [tres](#los-huecos-de-las-armas), y el daño y los disparos que caben dependen de ella.
- Abajo se ven las que lleva, con su barra. El del borde grueso, con la Q, es la que está en uso: al pulsarla se pasa a la de su derecha.
- La ayuda de un arma le llena la barra de golpe, y no cambia a ella. Si ya está llena, se queda donde está.
- Un disparo de triGun gasta uno, aunque salgan tres, y bien apuntados aciertan los tres.
- El cañón elimina de un disparo a cualquier enemigo sin escudo menos a la Torre, a la que la Arrow le quita 3 caras. Si le da en los cañones, se los rompe.
- Cada arma tiene su punto de mira, de su color. El del Blaster es blanco, y todos se ponen rojos cuando en la barra no queda
  para un disparo.

![Los puntos de mira de Blaster, Rapid fire, triGun, Cannon y Bombs](capturas/miras.jpg)

### Las barras de las armas

![Rapid fire se recarga en su hueco mientras se dispara con el Blaster](capturas/barras.jpg)

Las armas no se acaban: cada una tiene su barra, que se gasta al disparar y se recarga sola. Todas empiezan llenas en cada
nivel y en cada vida.

- La del arma que se lleva se ve grande en el [círculo del estado](#el-estado-de-la-nave). Abajo en el centro, cada
  hueco enseña la de la suya, también la de las que no se están usando.
- **Se recargan todas a la vez,** también mientras se dispara con otra. La que se está disparando no se recarga hasta que
  se suelta el botón o se vacía.
- **La recarga va un 90 % más despacio que el gasto** (`recarga-lenta-armas-claw`..., de 0 a 99), con todas menos el Blaster:
  una barra vacía tarda en llenarse diez veces lo que se tarda en gastarla.
- **La del Blaster, solo un 20 %** (`recarga-lenta-claw`...), para tener siempre con qué disparar. Caben cinco disparos
  (`disparos-claw`...), y vuelve a estar llena en unos 2 segundos.
- Si se vacía con el botón apretado, hay que soltarlo y volver a apretar. No se cambia sola a otra arma.
- Los dos botones del ratón gastan la misma barra: la del arma que se lleva.
- La nave se ve más o menos clara según la barra del Blaster: con la mitad, algo más oscura.

Lo que tarda cada una, de serie:

| Arma | Se vacía en | Se llena en |
|---|---|---|
| Blaster de la Arrow, 5 disparos | 1,7 s | 2,1 s |
| Rapid fire de la Arrow, 200 | 20 s | 200 s |
| triGun de la Gunner, 120 | 40 s | 400 s |
| Cannon de la Arrow, 20 | 20 s | 200 s |
| Bombs de la Claw, 3 | 3 s | 30 s |
| Rompescudos, 10 (armas avanzadas) | 3,3 s | 33 s |
| Ralentizador, 5 (armas avanzadas) | 1,7 s | 17 s |

Las dos últimas columnas se cambian con la cadencia y la recarga, en la página de [cada nave](#los-parámetros-de-una-nave), en
SETUP › SHIPS. Los disparos que caben, también.

### Bombas

![El visor sobre los mechas, y la explosión](capturas/bombas.jpg)

- No salen ayudas de bombas. En la Falcon caben seis y se tira una por segundo
  (`cadencia-bombas-falcon`).
- Tienen su [barra](#las-barras-de-las-armas), como las demás, y vuelve una cada 10 segundos.
- A un enemigo con el escudo en pie, una bomba no le hace nada, como los disparos normales. Con el botón derecho se suelta una rosa,
  que hace lo contrario: gasta el [escudo](#el-disparo-contra-los-escudos) a todos los que alcanza, y nada más.
- Su visor no está en el centro: marca el sitio del suelo, del tejado o del casco, en el que caería la bomba si se
  soltara en ese momento. La cámara se inclina hacia abajo y sube la nave en la pantalla, para que el visor se vea separado de ella. Se pone rojo cuando no quedan.
- La bomba sale hacia delante y con la velocidad de la nave: cuanto más alto y más deprisa se va, más lejos
  cae. También estalla si le da a un enemigo por el camino.
- La explosión llega a 1,5 veces lo que mide de ancho un mecha con los brazos (`alcance-bombas-claw`...): 1,86 huecos en todas las
  direcciones con el modelo Cuña. La de la Claw le quita 5 puntos a cada enemigo que alcance, y todas rompen
  las dianas. Las construcciones protegen de ella, y a tu nave no le hace nada.
- Con las de 5 de daño, y ya sin escudo, una bomba elimina a un aerodeslizador o a un mecha ligero; dos, a un mecha o a un tanque bípedo; tres, a un caza; y seis, a un bípedo pesado. En una Torre cuenta como 5 impactos,
  y a sus cañones, a un punto estratégico o a una luz del puente les quita 5 puntos. A una Torre le da en la base si cae al lado, y en los cañones si estalla junto a ellos.

### El disparo contra los escudos

![Blaster, Rapid fire, triGun y Cannon, con el botón derecho](capturas/disparos-escudos.jpg)

Todas las armas tienen dos disparos, y no hay que cambiar de una a otra: **el botón izquierdo** quita vida, y **el derecho**
gasta los escudos. A un enemigo se le tira primero el escudo con el derecho y, cuando cae, se le elimina con el izquierdo.

- Es rosa (`color-rompescudos-claw`...) y sale igual que el normal: de los mismos cañones, al mismo ritmo y de la misma
  [barra](#las-barras-de-las-armas).
- **Le quita al escudo lo que el otro a la vida.** Con uno de 10 puntos, el Blaster de la Arrow necesita cinco disparos; el triGun,
  dos; el Cannon, uno, y las bombas, dos.
- No quita vida: a un enemigo sin escudo, a los puntos estratégicos y a las luces no les hace nada.
- El normal, al revés: mientras el escudo está en pie, lo para todo.
- Con los dos botones apretados sale el del derecho.
- En el hueco del arma que se lleva, un ratón pequeño con el botón derecho en rosa lo recuerda.

### Las armas avanzadas

![La página Game de SETUP, con Advanced weapons arriba del todo](capturas/setup-juego.jpg)

Para quien quiera más control está **Advanced weapons**, en [SETUP](#la-pantalla-setup), en GENERAL › Game. En el fichero es
`armas-avanzadas`. De serie está apagado:

| | Apagado | Encendido |
|---|---|---|
| Botón derecho | Dispara a los escudos, con el arma que se lleva | Dispara la auxiliar elegida, que lleva su propia barra |
| Tecla E | Nada | Pasa a la otra auxiliar |
| Con qué se gastan los escudos | Con cualquier arma | Solo con el rompescudos |
| Ralentizador | No lo hay | Es una de las auxiliares |
| Abajo en la pantalla | Los huecos de las armas | Los de las armas y los de las auxiliares |

Apagado, las auxiliares tampoco salen al elegir nave ni en SETUP, pero no se pierde lo que se les hubiera cambiado. Los enemigos
disparan igual con uno que con otro. Lo que sigue, hasta el final de este apartado, es solo con las armas avanzadas encendidas.

### Las armas auxiliares

![La página de la Claw con las armas avanzadas: a la derecha, los dos huecos de las auxiliares](capturas/setup-avanzadas.jpg)

Cada nave lleva dos, además de las principales, y no hay que recogerlas:

- **Con la E** se pasa de una a otra, y **el botón derecho** dispara la elegida. No hace falta dejar el arma principal:
  se puede disparar con los dos botones a la vez.
- Sus huecos están a la derecha de los de las armas, cada uno con su [barra](#las-barras-de-las-armas). La elegida
  lleva el borde grueso, la E y un ratón pequeño. La otra se sigue recargando.
- Al empezar está elegida la primera. Se conserva al perder una vida y al pasar de nivel.
- Van a donde señala la mira. Con las bombas, que llevan la suya en el suelo, sale otra pequeña al frente, del color
  de la auxiliar elegida.
- Cuáles lleva, y en qué orden, se cambia en [los huecos](#los-huecos-de-las-armas) de la nave: solo van en los dos suyos, y
  se puede jugar sin ninguna. Los números de las dos son de cada nave: salen al elegir su hueco.

### Rompescudos

Es una de las auxiliares, rosa (`color-rompescudos-claw`...). De serie es la primera.

- **Con las armas avanzadas, es la única que gasta los escudos.** Las principales y las bombas no les hacen nada: mientras el de un enemigo está en
  pie, los para todos. Una nave que no la lleve no puede eliminar a los que tengan escudo.
- Cada impacto quita 2 puntos del escudo de un enemigo. Con el suyo de 10, hacen falta cinco.
- No quita vida: a un enemigo sin escudo, a los puntos estratégicos, a las luces y a las dianas no les hace nada.
- En su [barra](#las-barras-de-las-armas) caben diez disparos, y vuelve uno cada 3,3 segundos. Con el botón apretado salen
  tres por segundo.
- Lo que quita, el ritmo y los que caben son [de cada nave](#los-parámetros-de-una-nave).
- **Lo más rápido** es usarlo a la vez que el Blaster, apretando los dos botones: uno gasta el escudo y,
  en cuanto cae, el otro ya le está quitando vida.

### Ralentizador

![Dos enemigos ralentizados, rodeados de rayos](capturas/ralentizador.jpg)

Es la otra auxiliar, violeta. De serie es la segunda.
Todas las naves la llevan de serie, y se quita en [su hueco](#los-huecos-de-las-armas). Hace a los enemigos lo que los aerodeslizadores a tu nave, lleven escudo o no.

- En su [barra](#las-barras-de-las-armas) caben cinco disparos (`ralentizadores-claw`...), y vuelve uno cada 3,3 segundos. Con el
  botón apretado salen tres por segundo (`cadencia-ralentizador-claw`...).
- El enemigo se mueve, gira y dispara un 30 % más despacio (`freno-enemigos-claw`...) durante 3,5 segundos
  (`tiempo-freno-enemigos-claw`...). Varios seguidos frenan más, hasta un 70 %, y se pasan de uno en uno. Mientras dura,
  lo rodean unos rayos violetas (`color-ralentizador-claw`...).
- No quita vida, y pone en alerta al enemigo como cualquier disparo. Las Torres no se mueven, pero apuntan y
  disparan más despacio. A los puntos estratégicos, a las luces y a las dianas no les hace nada.

## Enemigos

![Un aerodeslizador y un caza por el aire, y debajo, los cuatro mechas](capturas/enemigos.jpg)

Por el aire, un aerodeslizador y un caza. Debajo, de izquierda a derecha: mecha, mecha ligero, tanque bípedo y bípedo pesado. Los otros dos son la Torre y
la torre de cohetes, y se ven más abajo: [Torres](#torres) y [torres de cohetes](#torres-de-cohetes). Las [corbetas](#las-corbetas) que escoltan a la nave capital van aparte.

| Enemigo | Color | Por dónde va | Escudo | Placas | Disparos para eliminarlo | Velocidad | Daño |
|---|---|---|---|---|---|---|---|
| Aerodeslizador | Amarillo, la Cobra; rojo, la Libélula | Por el aire, a cualquier altura | 10 | 4 | 3 | −55 %; al huir, −25 % | 1, y frena |
| Mecha | Blanco y rojo | Por la cubierta y sus construcciones, los costados y la panza | 10 | 6 | 4 | −52 % | 1, y frena |
| Mecha ligero | Blanco y rojo | Como el mecha | 5 | 4 | 3 | −10 % | 0,6, y frena |
| Tanque bípedo | Gris claro | Como el mecha | 12 | 4 | 5 | −50 % | 4 el cañón, y 1 cada disparo de la ráfaga |
| Bípedo pesado | Gris azulado | Como el mecha, sin trepar ni saltar | 25 | 6 | 13 | −68 % | 6 el cañón, y 1 cada disparo de la ráfaga |
| Caza | Blanco y naranja, rojo o amarillo, según el modelo | Por el aire | 10 | 12 | 7 | −52 %; al perseguir, −10 % | 2 |
| Torre | Blanco | Por toda la nave, de pie sobre el casco | 10 | 14 | 43, y sus cañones, 5 | No se mueve | 2 |
| Torre de cohetes | Blanco | Por toda la nave, de pie sobre el casco | 5 | 10 | 21, y su lanzadera, 5 | No se mueve | 1 cada cohete |

- La velocidad es respecto a la de base, 5 huecos por segundo (`velocidad-enemigos`), que es lo que vuela la Arrow:
  la misma sea cual sea tu nave. El daño es la vida que quita cada disparo, sin contar el blindaje.
- Los disparos para eliminarlos son los que hacen falta cuando ya no tienen escudo, con el Blaster de la Arrow.
  Gastarlo cuesta antes otros 5 disparos, o 3 si es de 5 puntos, con el botón derecho. Después, cada uno quita 2 puntos y, como con tu nave, hace
  falta uno más cuando ya no les quedan. Las torres van aparte.
- Sin escudo, un disparo del cañón elimina a los cuatro primeros y a los cazas. El bípedo pesado necesita dos.
- Cuántos hay en cada nivel está en [su ficha](levels/default/README.md). Se cambian en el fichero de cada
  mapa: los de la configuración solo valen para los mapas que no los digan. Las Torres, las de cohetes, los mechas ligeros y los tanques bípedos, en cambio, se cambian
  en la configuración, para todos a la vez. Los ligeros y los tanques bípedos, además, se pueden poner nivel a nivel en SETUP › LEVELS.
- **Defienden la nave:** cuatro de cada cinco aerodeslizadores, mechas de cualquier clase y cazas vigilan un punto estratégico o la
  cubierta de delante del puente, a menos de 13 huecos. Los demás andan por toda la cubierta. Y la mitad de cada clase va [por fuera](#volar-alrededor-de-la-nave). Si atacas lo que
  defienden van hacia ti, y al destruirlo pasan a defender lo más cercano que quede.
- Para que haya más o menos en todos los niveles, sin tocar sus mapas: `multiplicador-helicopteros`,
  `multiplicador-tanques`, `multiplicador-ligeros`, `multiplicador-bipedos`, `multiplicador-acorazados` y `multiplicador-cazas`, de 0 a 300. Con 200 sale el doble, y con 0, ninguno.
- Para que aguanten más: `dureza-helicopteros`, `dureza-tanques`, `dureza-ligeros`, `dureza-bipedos` y `dureza-acorazados`. Con 2, hace falta el doble de
  daño para quitarles cada placa. Los [cazas](#cazas) tienen vida y blindaje, como tu nave.

### Los escudos y las armas de los enemigos

Todos llevan un escudo de 10 puntos, menos los mechas ligeros y las torres de cohetes, que lo llevan de 5, el tanque bípedo, de 12, el bípedo pesado, de 25, el Red Scorpion, de 16, y el Aguijón, de 6. Encima de cada uno hay dos barras: la celeste enseña lo que le queda de escudo, y la
amarilla, de vida. La celeste desaparece cuando el escudo cae. Mientras está en pie no pierden vida. No se regenera, salvo que se le ponga a un [caza](#cazas): lo que le quites, quitado está. Solo lo gastan
[los disparos del botón derecho](#el-disparo-contra-los-escudos).

Cada enemigo tiene un arma principal y hasta dos auxiliares, y cada disparo es de una sola. Elige según cómo vayas:

1. **Con tu escudo en pie,** el rompescudos, de color rosa, que te quita 2 puntos de escudo.
2. **Sin escudo, y si lleva el ralentizador,** te frena, con un disparo violeta que no quita vida.
3. **Ya frenado, o si no lleva el ralentizador,** la principal, de su color, que es la que hace daño. La de los mechas es roja. Cuando se te pasa el
   freno, vuelve al paso 2.

Si le quitas el rompescudos a un enemigo, dispara la principal también contra tu escudo, y no le hace nada.

| Enemigo | Principal | Auxiliares |
|---|---|---|
| Aerodeslizador | Blaster (1) | Rompescudos y ralentizador |
| Mecha | Blaster (1) | Rompescudos y ralentizador |
| Mecha ligero | Blaster (0,6) | Rompescudos y ralentizador |
| Tanque bípedo | Cannon (4) y, a ráfagas de 4, Rapid fire (1) | Rompescudos (3) |
| Bípedo pesado | Cannon (6) y, a ráfagas de 6, Rapid fire (1) | Rompescudos (4) |
| Dagger | Blaster (2) | Rompescudos |
| Red Scorpion | Cannon (5) | Rompescudos |
| Aguijón | Rapid fire (1) | Rompescudos |
| Torre | Blaster (2) | Rompescudos |
| Torre de cohetes | Cohetes (1) | Ninguna: los cohetes también gastan el escudo |

![La pestaña del escudo y las armas de los aerodeslizadores](capturas/setup-armas.jpg)

Se cambian en SETUP › ENEMIES, en la pestaña **Defence and weapons** de cada uno, con clics o arrastrando, como
[las de tu nave](#los-huecos-de-las-armas). No pueden llevar bombas. Con más armas no disparan más a menudo, salvo que se
les ponga Rapid fire, que va tres veces más deprisa; con el Cannon, la mitad. A los cazas y a los tanques bípedos eso no les cambia el ritmo: es el que dice **Time between shots**. En el fichero, cada
parámetro lleva detrás `-helicopteros`, `-tanques`, `-ligeros`, `-bipedos`, `-acorazados` u `-ortoedros`, que son las Torres, o el nombre del caza: `-dagger`,
`-red-scorpion` o `-aguijon`:

| Parámetro | Qué es | Límites | De serie |
|---|---|---|---|
| `escudo-tanques` | Los puntos que aguanta su escudo. Con 0 no lleva | 0 a 200 | 10, 5 en los mechas ligeros, 12 en los tanques bípedos, 25 en los pesados, 16 en el Red Scorpion y 6 en el Aguijón |
| `arma-tanques` | La principal: `Blaster`, `Rapida`, `Tridente`, `Canon` o `Ninguna` | Una | `Blaster`, `Canon` en los tanques bípedos y el Red Scorpion y `Rapida` en el Aguijón |
| `auxiliares-tanques` | `Rompescudos`, `Ralentizador` o `Ninguna` | Dos, sin repetir | `Rompescudos, Ralentizador` en aerodeslizadores, mechas y mechas ligeros; `Rompescudos, Ninguna` en los demás |
| `dano-rompescudos-tanques` | Los puntos de escudo que quita cada impacto | 1 a 50 | 2, 3 en los tanques bípedos y 4 en los pesados |
| `dano-tanques` | El daño de cada disparo del Blaster | 0 a 20 | 1, y 2 en cazas y Torres |
| `dano-rapida-tanques`, `dano-tridente-tanques` | El de cada proyectil de Rapid fire y del triGun | 0 a 20 | 1 |
| `dano-canon-tanques` | El del Cannon | 0 a 50 | 5, 4 en los tanques bípedos y 6 en los pesados |
| `fuerza-ligeros` | Solo de los mechas ligeros y los tanques bípedos: el tanto por ciento de todos esos daños que hacen de verdad | 0 a 300 | 60, y 100 en los tanques bípedos |

Las torres de cohetes no llevan más arma que la suya, y en su página están [sus propios parámetros](#torres-de-cohetes).

Lo que frena su ralentizador es igual para todos: `freno-helicopteros` y `tiempo-freno`.

### Cómo se ven los daños

![Un caza, un mecha, una Torre y una corbeta con la mayor parte de la vida perdida](capturas/danos.jpg)

Igual en todos: las naves, los mechas, las Torres, las torres de cohetes, las corbetas, y también tu nave o tu mecha. Nadie pierde piezas
ni se pone negro. Lo que cambia es esto:

- **Chispas** en los sitios en los que les has dado: unas brasas pegadas a la chapa y, de vez en cuando, un fogonazo con chispas hacia todos lados.
  Van pegadas a la pieza que recibió el disparo, así que se mueven con ella.
- **Humo** gris claro, que sube de unos pocos de esos sitios, los de más arriba. Si quien lo lleva corre, se va quedando atrás.
- **Poco a poco:** cuanta menos vida queda, en más sitios. Ni con todo el daño tapan el modelo: las chispas no pasan del 40 % de lo que se
  ve de él, ni el humo del 20 %.
- Lo que se cura, como tu nave, deja de soltarlos.

El color de cada cosa, y cuántas hay, se cambian en [SETUP](#la-pantalla-setup), en GENERAL › Damage effects. Es lo mismo para todos:

| Fila | Parámetro | Qué es | De serie |
|---|---|---|---|
| **Sparks** | `color-chispas` | El color de las chispas. El centro sale más claro y el borde más vivo, para que se vean también sobre el blanco | `FF7A1A` |
| **Smoke** | `color-humo` | El color del humo | `A8ADB3` |
| **Amount of sparks** | `cantidad-chispas` | Cuántas chispas hay, en tanto por ciento, de 0 a 100. Con 0, ninguna | 100 |
| **Amount of smoke** | `cantidad-humo` | Cuánto humo, igual | 100 |

![La página GENERAL › Damage effects de SETUP](capturas/setup-danos.jpg)

### Elegir los modelos

Los aerodeslizadores tienen dos modelos, que se comportan igual. Se elige uno en la configuración, o en un mapa para que ese
nivel lleve los suyos: `modelo-helicopteros` es `Cobra`, el de serie, o `Libelula`. También vale al arrancar:
`cargo run -- --modelo-helicopteros Libelula`.

Los tres [cazas](#cazas) no se eligen: salen mezclados, y se dice cuántos hay de cada uno.

### Aerodeslizadores

![De izquierda a derecha: Cobra y Libélula](capturas/aerodeslizadores.jpg)

De izquierda a derecha:

- **Cobra:** amarillo y gris, con la cabina larga en el morro, un motor grande sobre el lomo, otro a cada lado y la cola
  fina, con dos aletas hacia abajo.
- **Libélula:** rojo y blanco, con forma de ballena, un motor metido en cada costado y un alerón encima de la cola.

Se comportan igual. Los dos disparan por turnos con los dos cañones que llevan pegados al casco, y el fuego de sus motores es azul.

En SETUP, en ENEMIES › **Hovercraft**, se elige el modelo y se cambian sus colores. En los ficheros se siguen llamando
`helicopteros`, como en las versiones de antes, para que tus mapas y tus configuraciones sigan valiendo:

| Fila | Parámetro | Qué es | De serie |
|---|---|---|---|
| **Model** | `modelo-helicopteros` | El modelo | `Cobra` |
| **Cobra hull** | `color-cobra` | El color del casco de la Cobra | `FFE63D` |
| **Libelula hull** | `color-libelula` | El color del casco de la Libélula | `F75C3D` |
| **Colour** | `color-helicopteros` | En los dos, el de sus disparos, su luz en el suelo y su punto en el radar | `3D8BFF` |

- **Cómo se mueve:** patrulla todo el mapa a cualquier altura, desde 1,8 huecos hasta el techo del juego, el mismo
  que tiene tu nave.
- **Por fuera:** la mitad ronda los costados y la panza (`helicopteros-fuera`), en todas direcciones. Se porta igual.
- **Cómo ataca:** si te ve, te sigue e iguala tu altura, por mucho que subas. Se queda parado en
  el aire a unos 6 huecos y gira para apuntarte.
- **Qué hacen sus disparos:** cambia de arma. Primero gasta tu escudo. Cuando ya no lo tienes, te frena, y mientras vas frenado
  dispara el Blaster, que quita 1 punto (`dano-helicopteros`). El freno no quita vida: te deja un 30 % más lento durante 3,5 segundos (`freno-helicopteros`
  y `tiempo-freno`). Si te dan más antes de que se te pase, se suman, hasta un 70 %: nunca llegas a pararte. Se
  te va pasando de uno en uno, y mientras tanto te rodea una descarga eléctrica.
- **Si le disparas:** huye, aunque te esté viendo y aunque el disparo solo le pase cerca. Baja y se esconde
  detrás de lo que haya, y no sale hasta 20 segundos después del último disparo. Si lo encuentras antes, busca
  otro escondite. Mientras huye no ataca, salvo que le sigas disparando: entonces responde una vez y sigue
  huyendo.

![La nave, frenada por un aerodeslizador, rodeada de rayos](capturas/freno.jpg)

![Un aerodeslizador huye, con la señal amarilla](capturas/huida.jpg)

**Cómo vencerlo:** hace poco daño, pero te deja a merced de los demás. Elimínalo primero, y si puedes de una
ráfaga: cinco disparos al escudo y tres a la nave. Al que escapa hay que ir a buscarlo, pero su escudo no se le recupera.

### Mechas

![Un mecha por un lado, por detrás y por el otro lado](capturas/mechas.jpg)

Un robot de combate de 1,6 huecos de alto, blanco, con el casco, el pecho, los hombros y las tobilleras rojos. En la mano izquierda lleva
un arma pesada casi tan larga como él, que es con la que dispara, y sobre el hombro derecho, un lanzador que va de adorno. Es macizo,
como los demás enemigos y tus naves.

- **Cómo lleva el arma:** si no ve a nadie, le cuelga con la boca hacia el suelo. Cuando te ve, la levanta y te apunta: así se sabe
  desde lejos si te ha visto. Para trepar se la echa a la espalda.

- **Cómo se mueve:** anda sin descanso por una zona de 6 huecos a la redonda (`zona-tanques`). Si te alejas de él o se
  aleja de ti, no te da la espalda: anda hacia atrás.
- **Por el casco:** la mitad anda por los costados y la panza (`tanques-fuera`), con los pies en el casco. Cada uno tiene su trozo, y si te ve se acerca sin salir de él. Ahí ni trepan ni saltan.
- **Trepa** por las construcciones de la cubierta hasta lo alto, agarrándose con las dos manos. Lo hace sobre todo si vuelas por encima de él.
- **Salta** con los propulsores de la espalda: por la cubierta, a una construcción baja, de una a otra o de vuelta
  abajo. Hasta 7 huecos de lejos y 3 hacia arriba. Antes se agacha un momento.
- **Cómo ataca:** gira el torso hacia ti sin dejar de andar, y también dispara desde las construcciones y en pleno salto. Trepando,
  no: tiene las manos ocupadas. Solo dispara si te tiene delante.

![Salta con los propulsores, trepa, llega a lo alto y anda por allí](capturas/mecha-trepa.jpg)

**Su arma usa tres municiones,** la que más le conviene en cada momento. La boca se enciende un poco antes de
disparar, con el color de la que va a salir:

| Boca | Cuándo la usa | Qué te hace |
|---|---|---|
| Rosa | Con tu escudo en pie | Te quita 2 puntos de escudo (`dano-rompescudos-tanques`) |
| Violeta | Sin escudo, si no vas frenado | Te frena 3,5 segundos (`tiempo-freno`) |
| Roja | Sin escudo y ya frenado | Te quita 1 punto de vida (`dano-tanques`) |

![Un mecha a punto de disparar a tu escudo: la boca, en rosa](capturas/mecha.jpg)

- **Sus puntos débiles:** mientras trepa no puede defenderse, y por detrás y por los lados no puede dispararte. El arma
  no sube hasta la vertical, así que no alcanza a quien tiene justo encima.
- **Si le disparas:** no se esconde ni te persigue, pero queda en alerta y te ve desde más lejos.

**Cómo vencerlo:** atácalo cuando trepa. Si no, en picado o por detrás, y con cuidado con los que están subidos a algo. Si se pone difícil,
aléjate: no sale de su zona. Es el más numeroso en casi todos los niveles.

Lo ágiles que son se cambia en SETUP › ENEMIES › Mechas, o en el fichero. Sus parámetros acaban en `-tanques`, que es lo
que eran antes: así siguen valiendo los mapas y las configuraciones que ya tenías.

| Parámetro | Qué es | Límites | De serie |
|---|---|---|---|
| `color-tanques` | El de la coraza. Lo rojo, lo dorado y lo oscuro no cambian | Un nombre o seis cifras | `DCDEE4` |
| `zona-tanques` | Los huecos a la redonda de su zona | 1 a 20 | 6 |
| `trepa-tanques` | Los huecos por segundo a los que trepa. Con 0 no trepa | 0 a 8 | 2,4 |
| `salto-tanques` | Hasta dónde llegan sus saltos, en huecos. Con menos de 2 no salta | 0 a 15 | 7 |
| `alto-salto-tanques` | Lo que puede subir de un salto, en huecos | 0 a 10 | 3 |
| `maniobra-tanques` | Los segundos, más o menos, entre una maniobra y la siguiente | 1 a 60 | 4 |

### Mechas ligeros

![Un mecha ligero por un lado, por detrás y por el otro lado](capturas/mechas-ligeros.jpg)

Un andador de dos patas, con las rodillas hacia atrás y sin brazos: la cabina en cuña, un cañón largo a cada lado, dos cajas de visores
en el techo, un disco detrás y un depósito en cada costado. Dispara por turnos, una vez con cada cañón. Lleva los mismos colores que el otro:
blanco, con planchas rojas, lo mecánico oscuro y algo dorado por dentro. Son 6 en cada nivel, además de los otros mechas, y la mitad anda por el casco.

Hace lo mismo que [el mecha](#mechas), con estas diferencias:

| | Mecha | Mecha ligero |
|---|---|---|
| Velocidad | 2,4 huecos por segundo | 4,5; frena al doblar las esquinas |
| Hasta dónde te ve y te dispara | 12 huecos | 15,6: un 30 % más |
| Daño de cada disparo | 1 de vida, o 2 de escudo | Un 40 % menos: 0,6 de vida, o 1,2 de escudo |
| Lo que aguanta | 10 de escudo y 4 disparos | 5 de escudo y 3 disparos |
| Trepa a | 2,4 huecos por segundo | 3,6, con las patas y los propulsores |
| Salta | 7 huecos de lejos y 3 hacia arriba | 9 y 4, y más a menudo |
| Zona por la que anda | 6 huecos a la redonda | 9 |

![Corre, salta, trepa y llega a lo alto](capturas/mecha-ligero-trepa.jpg)

- **Los decimales cuentan:** lo que quita de menos no se pierde. Cinco disparos suyos quitan 3 puntos de vida.
- **Cómo vencerlo:** te ve antes que nadie y no se está quieto, pero aguanta poco. Un disparo del cañón o una bomba, ya sin escudo, lo eliminan.

Se cambia en SETUP › ENEMIES › Light mechas, con las mismas filas que el otro y una más, **Damage strength**. En el fichero, sus parámetros
acaban en `-ligeros`:

![La página de los mechas ligeros, en la pestaña del escudo y las armas](capturas/setup-ligeros.jpg)

| Parámetro | Qué es | Límites | De serie |
|---|---|---|---|
| `ligeros` | Cuántos hay en cada nivel, si no lo dice su mapa | 0 a 50 | 6 |
| `ligeros-fuera` | De cada cien, los que andan por los costados y la panza | 0 a 100 | 50 |
| `lentitud-ligeros` | Cuánto más lentos son que la velocidad de base, en tanto por ciento | 0 a 90 | 10 |
| `vision-ligeros` | Los huecos a los que ve y dispara | 1 a 50 | 15,6 |
| `fuerza-ligeros` | El tanto por ciento del daño de sus armas que hace de verdad, a la vida y al escudo | 0 a 300 | 60 |
| `espera-ligeros` | Los segundos entre dos disparos | 0,2 a 60 | 3 |
| `escudo-ligeros` y `dureza-ligeros` | Los puntos de su escudo, y los impactos que aguanta cada placa | 0 a 200, y 1 a 50 | 5 y 1 |
| `zona-ligeros` | Los huecos a la redonda de su zona | 1 a 20 | 9 |
| `trepa-ligeros` | Los huecos por segundo a los que trepa. Con 0 no trepa | 0 a 8 | 3,6 |
| `salto-ligeros` y `alto-salto-ligeros` | Hasta dónde llegan sus saltos y lo que puede subir, en huecos | 0 a 15, y 0 a 10 | 9 y 4 |
| `maniobra-ligeros` | Los segundos, más o menos, entre una maniobra y la siguiente | 1 a 60 | 3 |
| `color-ligeros` | El color de sus planchas. Las rojas, lo mecánico y lo dorado no cambian | Un color | `DCDEE4` |

### Tanques bípedos

Dos tanques que andan sobre dos patas. Son mechas como los otros, pero llevan tres clases de disparo.

![El tanque bípedo por detrás, de lado y por delante](capturas/tanques-bipedos.jpg)

**El tanque bípedo** es una torreta larga con un cañón cuadrado enorme, sobre dos patas de pájaro con losas de blindaje. Hay 4 en cada nivel.

![El bípedo pesado por detrás, de lado y por delante](capturas/bipedos-pesados.jpg)

**El bípedo pesado** lleva un ojo rojo entre dos escudos largos, un cañón corto y grueso a un lado y un brazo con lentes rojas al otro, y anda
muy abierto, sobre garras. Hay 2 en cada nivel. Es el que más aguanta y más daño hace de los que andan, y el más lento.

| | Tanque bípedo | Bípedo pesado |
|---|---|---|
| Velocidad | 2,5 huecos por segundo | 1,6 |
| Hasta dónde te ve y te dispara | 16 huecos | 18 |
| Lo que aguanta | 12 de escudo y 5 disparos | 25 de escudo y 13 disparos |
| El cañón | 4 de daño | 6 de daño |
| La ráfaga | 4 disparos de 1 | 6 disparos de 1 |
| El rompescudos | 3 puntos de escudo | 4 puntos de escudo |
| Entre el cañón y la ráfaga | 3 segundos | 4 segundos |
| Trepa y salta | A 2 huecos por segundo, y 6 huecos de lejos | No: pesa demasiado |

![A la izquierda, un disparo del cañón del tanque bípedo; a la derecha, su ráfaga, que sale del tubo de encima](capturas/bipedos-disparos.jpg)

- **Con tu escudo en pie** disparan el rompescudos, rosa, por el cañón.
- **Sin escudo, alternan:** un disparo del cañón, y a los 3 o 4 segundos, una ráfaga. El cañón avisa: la boca se enciende de rojo un poco antes.
  La ráfaga no avisa, y sale por otra boca: el tubo de encima de la torreta en el bípedo, y el brazo de las lentes en el pesado.
- **Cómo vencerlos:** giran despacio. Rodéalos entre el cañón y la ráfaga, y no te quedes delante. Si te apartas a mitad de una ráfaga, la siguen en cuanto te vuelven a tener a tiro.

Se cambian como los otros mechas, en SETUP › ENEMIES › Biped tanks y Heavy bipeds: cuántos, vida, escudo, color, velocidad, vista, saltos y armas.

![La página de los tanques bípedos](capturas/setup-bipedos.jpg)

En **Defence and weapons** tienen dos huecos de armas: **Main**, la del cañón, y **Burst**, la de la ráfaga. Al hacer clic en cada uno, debajo salen sus
números. Con el hueco de la ráfaga vacío solo disparan el cañón; con el del cañón vacío, solo ráfagas. La misma arma no va en los dos.

![El hueco de la ráfaga del tanque bípedo, con sus disparos, su ritmo y su daño](capturas/setup-bipedos-armas.jpg)

En el fichero acaban en `-bipedos` y en `-acorazados`:

| Parámetro | Qué es | Límites | De serie, el bípedo y el pesado |
|---|---|---|---|
| `bipedos`, `acorazados` | Cuántos hay en cada nivel, si no lo dice su mapa | 0 a 50 | 4 y 2 |
| `bipedos-fuera`, `acorazados-fuera` | De cada cien, los que andan por los costados y la panza | 0 a 100 | 50 |
| `arma-bipedos` | La del cañón | Una | `Canon` |
| `arma-rafaga-bipedos` | La de la ráfaga | Una, o `Ninguna` | `Rapida` |
| `rafaga-bipedos` | Los disparos de cada ráfaga | 1 a 12 | 4 y 6 |
| `ritmo-rafaga-bipedos` | Los segundos entre dos de ellos | 0,05 a 2 | 0,15 |
| `espera-bipedos` | Los segundos que pasan del cañón a la ráfaga, y de la ráfaga al cañón | 0,2 a 60 | 3 y 4 |
| `fuerza-bipedos` | El tanto por ciento del daño de sus armas que hace de verdad | 0 a 300 | 100 |
| `escudo-bipedos` y `dureza-bipedos` | Los puntos de su escudo, y los impactos que aguanta cada placa | 0 a 200, y 1 a 50 | 12 y 2; 25 y 4 |
| `lentitud-bipedos` | Cuánto más lentos son que la velocidad de base, en tanto por ciento | 0 a 90 | 50 y 68 |
| `vision-bipedos` | Los huecos a los que ve y dispara | 1 a 50 | 16 y 18 |
| `zona-bipedos` | Los huecos a la redonda de su zona | 1 a 20 | 7 y 5 |
| `trepa-bipedos` | Los huecos por segundo a los que trepa. Con 0 no trepa | 0 a 8 | 2 y 0 |
| `salto-bipedos` y `alto-salto-bipedos` | Hasta dónde llegan sus saltos y lo que puede subir, en huecos | 0 a 15, y 0 a 10 | 6 y 3; 0 y 0 |
| `maniobra-bipedos` | Los segundos, más o menos, entre una maniobra y la siguiente | 1 a 60 | 6 |
| `color-bipedos` | Su color. Las franjas, las lentes y los pilotos no cambian | Un color | `A9ADB1` y `9CA6B5` |

Los daños de cada arma están en [la tabla de todos](#los-escudos-y-las-armas-de-los-enemigos).

### Cazas

![De izquierda a derecha: Dagger, Red Scorpion y Aguijón](capturas/cazas.jpg)

De izquierda a derecha:

- **Dagger:** el equilibrado. Una cabina de cristal pequeña con su piloto, entre dos hojas verticales y dos
  motores con el blindaje encima. Lleva un cañón largo a un solo lado.
- **Red Scorpion:** lento, duro y con un cañón que pega fuerte. Es rojo, con el morro largo y la cubierta negra. Lleva una pinza en la
  punta de cada ala, corta por arriba y larga por abajo, y un motor cuadrado bajo cada una.
- **Aguijón:** rápido y frágil, y no para de disparar. Es amarillo, con el morro largo como una aguja, dos motores inclinados que
  abren en V y las alas finas.

Salen mezclados en todos los niveles, y cada uno tiene su página en SETUP › ENEMIES, con lo suyo:

| | Dagger | Red Scorpion | Aguijón |
|---|---|---|---|
| Velocidad, y al perseguirte | 48 % y 90 % | 42 % y 80 % | 56 % y 100 % |
| Vida | 12 | 18 | 8 |
| Blindaje | 0 % | 20 % | 0 % |
| Escudo | 10 | 16 | 6 |
| Arma, y su daño | Blaster, 2 | Cannon, 5 | Rapid fire, 1 |
| Tiempo entre disparos | 3 s | 4,5 s | 1,5 s |

Según la vida que les queda, sueltan más [chispas y humo](#cómo-se-ven-los-daños). Cuando ya no les queda ninguna, el siguiente
impacto los destruye.

![La página del Red Scorpion, con su conducta y sus colores](capturas/setup-cazas.jpg)

La pestaña **Behaviour and colour** dice cómo vuela. En el fichero, cada parámetro lleva detrás el nombre del caza: `-dagger`,
`-red-scorpion` o `-aguijon`. Los de esta tabla son los del Dagger:

| Fila | Parámetro | Qué es | Límites | De serie |
|---|---|---|---|---|
| **Multiplier** y **How many** | `multiplicador-cazas` y `cazas` | Cuántos hay entre los tres. Son los mismos en las tres páginas | 0 a 300, y 0 a 50 | 100 y 4 |
| **Share** | `proporcion-dagger` | Los que salen de este por cada uno de los otros. Con 2 aquí y 1 en los otros, hay el doble de Dagger. Con 0 no sale. Con 0 en los tres no hay cazas | 0 a 10 | 1 |
| **Speed** | `lentitud-dagger` | Cuánto más lento es que la velocidad de base, en tanto por ciento | 0 a 90 | 52 |
| **Chase speed** | `lentitud-persecucion-dagger` | Lo mismo, cuando va a por ti | 0 a 90 | 10 |
| **Sight** | `vision-dagger` | Los huecos a los que te ve | 1 a 50 | 12 |
| **Hull colour** | `color-dagger` | El de su casco. El Dagger lo lleva en el blindaje de los motores y en la punta de su cañón | Un color | `FF750D`, `FF3B30` y `FFB317` |
| **Shots colour** | `color-disparos-dagger` | El de sus disparos, su luz en el suelo y su punto en el radar | Un color | `FF3B30` |

Y la pestaña **Defence and weapons**, lo que aguanta y con qué dispara:

![La defensa y las armas del Red Scorpion](capturas/setup-cazas-armas.jpg)

| Fila | Parámetro | Qué es | Límites |
|---|---|---|---|
| **Life** | `vida-dagger` | El daño que aguanta antes de quedarse sin vida | 1 a 600 |
| **Armour** | `blindaje-dagger` | Lo que para de cada golpe, en tanto por ciento | 0 a 90 |
| **Shield** | `escudo-dagger` | Los puntos que aguanta su escudo. Con 0 no lleva | 0 a 200 |
| **Regeneration** | `regeneracion-dagger` | Los puntos de escudo que recupera por segundo. De serie, 0: no vuelve | 0 a 50 |
| Los huecos | `arma-dagger` y `auxiliares-dagger` | [Sus armas](#los-escudos-y-las-armas-de-los-enemigos), con el daño de cada una debajo | |
| **Time between shots** | `espera-dagger` | Los segundos entre dos disparos, sea cual sea el arma | 0,2 a 60 |

Los parámetros de antes, que eran de todos los cazas, siguen valiendo y cambian los tres a la vez: `vision-cazas`,
`lentitud-cazas`, `lentitud-persecucion`, `escudo-cazas`, `arma-cazas`, `dano-cazas`, `espera-cazas`, `color-cazas`... Con `dureza-cazas = 2`
tienen todos 24 de vida, y con `modelo-cazas` sale solo ese. Al abrir una configuración de antes, lo que habías cambiado en los
cazas pasa a los tres, y lo que seguía de fábrica es ya lo de cada uno.

- **Cómo se mueve:** vuela como tu nave, alrededor de lo que defiende y sin pararse nunca, entre 1,5 y 11 huecos de alto
  cuando patrulla la cubierta. Esquiva las construcciones.
- **Por fuera:** la mitad defiende los [puntos del casco](#los-puntos-del-casco) (`cazas-fuera`). Todos pueden seguirte
  alrededor de la nave: si la tienen en medio, la rodean.
- **Cómo ataca:** si te ve te persigue, casi tan rápido como la Arrow, y el Aguijón, igual de rápido. Te dispara cuando te
  tiene delante del morro.
- **Al llegar cerca,** a menos de 6,7 huecos, se aparta, se aleja 1,6 segundos y vuelve a la carga. Mientras se
  aleja no dispara.
- **Si te pierde,** vuela hacia donde te vio por última vez.
- **Si le disparas sin que te vea,** no se esconde: va a buscarte al sitio desde el que has disparado.

![Un caza ataca a la nave, sobre la cubierta](capturas/persecucion.jpg)

**Cómo vencerlo:** gira más despacio que tú, y acelerando lo dejas atrás. La Gunner no lo deja atrás sin acelerar. Pasa al otro lado de una construcción o del casco, o da media vuelta, y
dispárale cuando se aparte para alejarse.

### Torres

![Una Torre apunta a la nave desde el borde de la cubierta](capturas/torre.jpg)

Son blancas, bajas y anchas: poco más de 3 huecos de alto y 5 de ancho. Del centro de un plato pegado a la chapa sale una
cabina que gira, con un ojo lleno de lentes y dos aletas detrás, y a cada lado lleva un cañón largo de raíles, con sus dientes a la vista. Salen siempre, en todos los
niveles y mapas: diez en la cubierta, cinco en cada borde, a la misma distancia unas de otras (`ortoedros`, de 0 a 10). En la configuración se llaman `ortoedros`.

Hay otras doce en los costados y la panza (`torres-fuera`, de 0 a 20), que salen derechas del casco hacia fuera. Son iguales en todo lo demás.

- **Cómo se mueve:** está quieta. Solo gira la cabina, y suben y bajan los cañones. No bajan tanto como para dar en el plato, pero si estás pegado al
  suelo te dispara igual.
- **Cómo ataca:** con los dos cañones a la vez, que te apuntan: se ve a quién mira, y las bocas se encienden según se acerca el
  disparo. Dispara cada 1,2 segundos (`espera-ortoedros`) dos proyectiles, que salen uno por cada cañón y se juntan en
  ti. Sin tu escudo, entre los dos quitan 2 puntos (`dano-ortoedros`): uno cada uno. Lo que le quitan a tu escudo
  también se reparte. No espera turno.
- **Su frente**, en las de la cubierta, es el lado que da al centro: solo te dispara si estás delante de él y tú vas hacia ella.
- **Hasta dónde ve:** 30 huecos (`vision-ortoedros`). Desde ahí te sigue con los cañones, y dispara cuando estás a 28
  (`alcance-ortoedros`). Te pueden ver y disparar varias a la vez, y también desde más lejos de lo que enseña el radar.
- **Cuando la dejas atrás** aún te puede disparar durante medio segundo (`atras-ortoedros`, de 0 a 5; con 0, deja de
  hacerlo en cuanto dejas de tenerla de frente).
- **Si le das sin que te vea,** se pone en alerta y ve mucho más lejos.
- **Cuánto aguanta:** además del escudo, que protege también los cañones, hacen falta 3 disparos normales para quitarle cada cara (`dureza-ortoedros`). Con
  sus 14 caras aguanta 42, y cae con uno más. Cuenta uno por cada 2 puntos de daño: el Blaster de la Harpoon vale por dos,
  y el Cannon de la Arrow, por 10.
- **Sus cañones** tienen su propia vida, la misma para los dos, cuando ya no hay escudo: 10 puntos (`vida-canones`), 5 disparos del Blaster de la Arrow o uno del Cannon. Cuenta
  también la cabina en la que giran. Rotos, se quedan en su sitio, apagados y echando humo: la Torre sigue en pie, pero ya no te ve ni dispara, y en el radar se
  queda gris oscuro.
- **Sin los cañones cuenta como enemigo abatido.** No hace falta derribar lo demás: tirarlo es solo por gusto. Tampoco la de cohetes, con
  la lanzadera rota.
- **Al romperse** revientan según lo que miden: los cañones, con una explosión 4 veces mayor que la de un mecha y 12
  trozos (`explosion-canones` y `trozos-canones`); la Torre entera, 9 veces mayor y con 30 trozos más grandes
  (`explosion-torres` y `trozos-torres`). No te hacen daño.
- **Cómo se ve su daño:** con [chispas y humo](#cómo-se-ven-los-daños), como el de todos. Cuantos más sitios los sueltan, menos le queda.

![Una Torre entera, con un cuarto del daño, a la mitad y a punto de caer](capturas/torre-danos.jpg)

| Los dos proyectiles, camino de la nave | Una Torre a la que le han roto los cañones |
| --- | --- |
| ![Una Torre dispara a la vez por sus dos cañones](capturas/torre-disparo.jpg) | ![Una Torre sin cañones, apagados y echando humo](capturas/torre-rota.jpg) |

**Cómo vencerla:** gástale el escudo con el botón derecho y dispárale a los cañones: es mucho más rápido que derribarla, y no hace falta más. Acércate por detrás de
una construcción, y rómpeselos a las que vigilan el punto estratégico que vas a atacar.

### Torres de cohetes

![Una torre de cohetes vacía la mitad de arriba de sus tubos](capturas/cohetes.jpg)

Son blancas, como las otras, y de su misma altura. Encima de una plataforma de ocho lados giran dos pilares, y entre ellos sube y baja la
lanzadera: una caja con 21 tubos. Hay seis en la cubierta, en los bordes y entre las Torres, y otras seis por los costados y la panza.

- **Cómo ataca:** suelta diez cohetes seguidos con la mitad de arriba de los tubos, y después otros diez con la de abajo. Cada mitad
  tarda 3 segundos en recargarse, y mientras tanto se le ven los tubos vacíos. Si te pierde con una salva a medias, al segundo la
  repone.
- **Los cohetes no te siguen:** van rectos, y más despacio que los rayos: 11 huecos por segundo en vez de 18. Pero la torre
  calcula por dónde vas a pasar, contando tu velocidad y también cómo estás girando, y los lanza ahí. Salen en paralelo,
  cada uno de su tubo, así que de una salva te dan unos cuantos y no todos.
- **Cómo son:** un tubo blanco, largo y estrecho, con la cabeza redonda, un aro naranja y detrás la misma llama que los cazas. Se les ven
  las cabezas en los tubos mientras no salen.
- **Se pueden derribar:** un disparo cualquiera, también el más flojo, acaba con un cohete: revienta en el aire, sin hacerte nada, y el
  disparo se gasta. Basta con que pase a menos de 0,3 huecos de él (`derribo-cohetes`).
- **Qué quitan:** cada cohete, 1 punto. Del escudo, si lo tienes en pie; si no, de la vida.
- **Hasta dónde ve:** 24 huecos, y lanza a 22: un 20 % menos que las Torres. Cuando la dejas atrás aún te lanza durante medio segundo.
- **Gira entera:** no tiene frente. Le basta con que tú la tengas delante, vengas por donde vengas.
- **Cuánto aguanta:** la mitad que una Torre. Sin el escudo, que es de 5 puntos, cae con 21 disparos normales.
- **Su lanzadera** se rompe entera, con 10 puntos de daño: 5 disparos del Blaster de la Arrow o uno del Cannon. Rota, se queda entre los dos pilares, echando humo, y
  ya no hace nada.

| Los cohetes, camino de la nave | Una con la lanzadera rota |
| --- | --- |
| ![Una salva de cohetes sale hacia la nave](capturas/cohetes-salva.jpg) | ![Una torre de cohetes con la lanzadera rota, que echa chispas y humo](capturas/cohetes-rota.jpg) |

**Cómo vencerla:** cambia de rumbo cuando veas salir la salva, porque los cohetes van adonde ibas, o derriba los que vengan hacia ti. Y dispárale a la
lanzadera: una vez rota, no hace falta derribar lo demás.

Todo se cambia en SETUP › ENEMIES › **Rocket towers**:

![La página de las torres de cohetes, en la pestaña del escudo y las armas](capturas/setup-cohetes.jpg)

| En SETUP | En el fichero | Qué hace | Límites | De serie |
|---|---|---|---|---|
| **How many** | `lanzacohetes` | Las de la cubierta | 0 a 10 | 6 |
| **How many on the hull** | `lanzacohetes-fuera` | Las de los costados y la panza. Si la cubierta no lleva ninguna, aquí tampoco hay | 0 a 20 | 6 |
| **Sight** | `vision-lanzacohetes` | Los huecos a los que te ve | 1 a 100 | 24 |
| **Firing range** | `alcance-lanzacohetes` | Los huecos a los que lanza | 1 a 100 | 22 |
| **Parting shots** | `atras-lanzacohetes` | Los segundos que aún te lanza cuando la dejas atrás | 0 a 5 | 0,5 |
| **Rockets per salvo** | `cohetes-salva` | Los cohetes que suelta cada mitad de los tubos antes de recargarse | 1 a 10 | 10 |
| **Time between rockets** | `ritmo-cohetes` | Los segundos entre dos cohetes de una salva | 0,05 a 2 | 0,12 |
| **Reload time** | `espera-lanzacohetes` | Los segundos que tarda en recargarse cada mitad | 0,2 a 60 | 3 |
| **Rocket speed** | `velocidad-cohetes` | Los huecos por segundo de un cohete | 3 a 30 | 11 |
| **Aim correction** | `correccion-cohetes` | Lo que corrige el tiro, de cada cien. Con 0 apunta adonde estás | 0 a 100 | 100 |
| **Shooting them down** | `derribo-cohetes` | A cuántos huecos de un cohete tiene que pasar un disparo tuyo para derribarlo. También los de las corbetas. Con 0 no se pueden derribar | 0 a 1 | 0,3 |
| **Damage** | `dano-lanzacohetes` | La vida que quita cada cohete, sin tu escudo | 0 a 20 | 1 |
| **Shield damage** | `dano-rompescudos-lanzacohetes` | Lo que le quita a tu escudo | 1 a 50 | 1 |
| **Shield** | `escudo-lanzacohetes` | Los puntos de su escudo | 0 a 200 | 5 |
| **Toughness** | `dureza-lanzacohetes` | Los impactos que aguanta cada placa | 1 a 50 | 2 |
| **Launcher life** | `vida-caja` | El daño que aguanta la lanzadera | 1 a 500 | 10 |
| **Tower blast** y **Tower debris** | `explosion-lanzacohetes` y `trozos-lanzacohetes` | Su explosión, en veces la de un mecha, y los trozos que saltan | 1 a 30, y 0 a 200 | 6 y 20 |
| **Launcher blast** y **Launcher debris** | `explosion-caja` y `trozos-caja` | Lo mismo, de la lanzadera | 1 a 30, y 0 a 200 | 3 y 10 |
| **Colour** | `color-lanzacohetes` | Su color | | `F2F5F7` |

### Qué ven y cómo reaccionan

- Ven a 12 huecos si no hay nada en medio (`vision-helicopteros`, `vision-tanques` y `vision-dagger`, y los de los otros cazas), las
  Torres, a 30, y las de cohetes, a 24. En la cubierta cuenta la distancia
  sobre el mapa: subir no te aleja de ellos. En los de fuera cuenta la distancia en todas direcciones.
- Disparan una vez cada 3 segundos (`espera-helicopteros` y `espera-tanques`), los [cazas](#cazas), cada uno a su ritmo, y las Torres, cada 1,2. Las de cohetes van por salvas. Cuanto más brillan, menos les
  falta para el siguiente disparo.
- **Solo te disparan cara a cara:** si los tienes delante de tu nave y ellos te tienen delante a ti. Las Torres, además,
  durante el medio segundo siguiente a que las dejes atrás, y a las de cohetes les da igual hacia dónde miran ellas. El frente
  de cada uno abarca 100 grados de lado a lado (`frente-nave` y `frente-enemigos`), más o menos lo que se ve en
  la pantalla. Los que te quedan detrás te ven y te siguen, pero no disparan, y los que atacas de lado o por
  la espalda no responden hasta que se giran.
- Al quedar cara a cara tardan 0,6 segundos en disparar, y mientras no lo están se ven casi apagados.
- **Apuntan a donde estarás** si sigues recto y a la misma velocidad. Las de cohetes cuentan además con tu giro. Para esquivarlos hay que cambiar de rumbo,
  acelerar o frenar.
- De los que tienes cara a cara, solo dos entre mechas de cualquier clase y cazas pueden dispararte a la vez (`atacantes`). Los
  demás esperan su turno casi apagados. Los aerodeslizadores van aparte: otros dos (`atacantes-helicopteros`). Las Torres no esperan.
- Quien acaba de recibir un disparo tiene preferencia para responder, y otro le cede el turno.
- Un disparo que le pasa cerca, a menos de 1,3 huecos y sin nada en medio, cuenta como si le diera.
- En alerta, durante 20 segundos (`alerta-enemigos`), ven dos veces y media más lejos.

### La distancia entre las naves

Los enemigos dejan entre ellos, y también contigo, un hueco de al menos tres cuerpos de nave, contados con el largo de la
mayor de las dos. De centro a centro son unos 6 huecos entre dos cazas o dos aerodeslizadores, y 4,5 entre dos mechas.

- Empiezan ya separados, y al moverse se rodean unos a otros, también por arriba y por abajo.
- **Si te acercas tú,** se apartan. Aun así puedes alcanzarlos y chocar: si vas más deprisa, o si algo no los deja retroceder.
- Las Torres no se mueven, así que con ellas no cuenta.
- Se cambia en SETUP › ENEMIES, en la fila **Distance** de los aerodeslizadores, los mechas de cualquier clase o los cazas: es la misma para todos. En el
  fichero es `separacion-enemigos`, de 0 a 6 cuerpos. Con 0 solo procuran no tocarse.

### Las señales

Llevan encima una señal que dice lo que saben de ti:

![Las cuatro señales: te descubre, te ataca, te busca y está en alerta](capturas/senales.jpg)

| Señal | Qué significa |
|---|---|
| Exclamación blanca | Te acaba de descubrir: suena una alarma corta, más grave cuanto mayor es |
| Exclamación roja | Te ve y te ataca |
| Dos interrogaciones azules, ¿? | Te ha perdido de vista. Durante 5 segundos va adonde te vio por última vez; el mecha sigue en su zona |
| Exclamación amarilla | Está en alerta porque le has disparado y no te ve. El aerodeslizador la lleva también si te ve, mientras huye |
| Ninguna | No sabe nada de ti |

Tarda 0,6 segundos en dispararte desde que te descubre. Si te encuentra mientras te busca, vuelve a la roja sin
dar la alarma.

### Más fácil o más difícil

En la pantalla [SETUP](#la-pantalla-setup), o con un [fichero de texto](#los-ficheros) que se importa. Por ejemplo, para empezar con calma:

    # Dispara uno cada vez, los cazas son más lentos y solo hay dos Torres, más blandas
    atacantes = 1
    atacantes-helicopteros = 1
    lentitud-persecucion = 30
    ortoedros = 2
    dureza-ortoedros = 1

Con los escudos se afina mucho. Así los enemigos caen antes y el tuyo vuelve más deprisa:

    escudo-helicopteros = 4
    escudo-tanques = 4
    escudo-cazas = 6
    regeneracion-arrow = 1.5

Y para que cueste más, que te disparen también desde los lados, o desde cualquier parte con 360:

    frente-nave = 180
    frente-enemigos = 180

## Radar

Abajo a la derecha se ven los enemigos alrededor de la nave, cada uno de su color. Lo que queda arriba en el
radar es lo que hay delante, hacia la mira. Alcanza 20 huecos (`radar`): los que están más lejos salen más
pequeños en el borde, en la dirección en la que están. No enseña las construcciones. Lo que está más de 12 huecos por
encima o por debajo de ti lleva al lado una punta hacia arriba o hacia abajo. Por fuera de la cubierta, abajo es el casco. Las Torres y las de cohetes son
cuadrados, cada una de su color, y las ayudas, rombos. Los [hangares](#los-hangares), mientras siguen en pie, son un portón rojo. Las [corbetas](#las-corbetas) son un huso que señala hacia donde miran: blanco mientras escoltan y naranja cuando atacan. Los puntos estratégicos son aros dorados, y el puente, uno azul mientras tiene el
escudo.

## Mapas

Un mapa es un fichero de texto con un nivel: su tamaño, sus enemigos y sus muros, que solo se ven con
[`laberinto = 1`](#el-laberinto). Se añade a una serie, o a la lista de `plantilla` en la [configuración](#los-ficheros):

```text
# Un comentario
horizontales = 40
verticales = 160
nave-capital = Manta
helicopteros = 4
tanques = 6
cazas = 2
proporcion-aguijon = 0
3-8,2 5,3-6
b10-16,10-15 v12-14,4-9
```

Se pueden poner dentro los parámetros de la configuración, menos `plantilla`, `bloqueados`, `obstaculos` y `edificios`. Las
coordenadas son `columna,fila`, empezando en 1,1 arriba a la izquierda, separadas por espacios o en líneas
distintas:

| Se escribe | Qué pone |
|---|---|
| `5,2` | Un muro en el hueco entero |
| `3-8,2` o `5,1-4` | Un tramo de muro |
| `5.3,2` | Muro solo en el tercer cuadro, a lo ancho, del hueco 5 |
| `5.2-6.1,2.4` | Muro del segundo cuadro del hueco 5 al primero del 6 |
| `b10-16,10-15` | Con una `b`, un edificio |
| `v12-14,4-9` | El acceso a un túnel que entra hacia abajo en el mapa. También `<`, `>` y `^` |
| `o5,2.3` | Con una `o`, un obstáculo bajo, si están activados |

El acceso es un tramo libre pegado a un edificio. El túnel lo cruza entero, tan ancho como el acceso.

El tablero puede medir de 3 a 100 huecos de ancho y de 3 a 400 de largo. La fila 1 es la proa.

Si es al menos el doble de largo que de ancho, la nave sale junto a la proa, en la cuarta fila y la
columna del medio: en un mapa de 60 x 240, el 31,4. Si no, del hueco central: en uno de 60 x 60, el 31,31. Ese hueco
tiene que quedar libre. La nave ocupa algo menos de un hueco. Si a algún sitio no se puede llegar por el suelo, el juego avisa al empezar.

En esos tableros alargados el juego pone solo los puntos estratégicos: uno en cada cuarto, cerca del centro y donde
menos muros haya que quitar. Necesitan un círculo de 6 huecos de ancho sin edificios; si no lo hay, avisa y no lo pone.

Sin mapa, con `plantilla = ninguna`, el laberinto sale al azar:

    cargo run -- --plantilla ninguna --bloqueados 60 --dianas 12

## Sonido

Suenan los disparos, los impactos, las explosiones y la alarma de los enemigos al descubrirte. El motor de la
nave se oye más agudo cuanto más corre, y el disparo de un aerodeslizador, al acertarte, como algo que se queda sin
fuerza. Al tocar el casco o una pared se oye un golpe apagado, y un raspado mientras se resbala.

Los enemigos también se oyen a menos de 9 huecos, por el lado en el que están. Con varios cerca suenan los dos
más próximos de cada tipo:

| Enemigo | Cómo suena |
|---|---|
| Aerodeslizador | Un zumbido suave |
| Mecha | Sus pasos, el golpe de las manos al trepar, los propulsores al saltar y el porrazo al caer |
| Mecha ligero | Lo mismo, más agudo y con los pasos más seguidos |
| Tanques bípedos | Lo mismo, más grave, y el pesado, aún más. La ráfaga, en cambio, es aguda |
| Caza | Un silbido de reactor |
| Torre | Un zumbido grave, como las máquinas de un barco |
| Torre de cohetes | No zumba: solo se oye el soplido de cada cohete al salir |

También suenan las ayudas al recogerlas, el nivel superado, la nave capital que revienta, los motores
al acelerar hacia la siguiente y la victoria.

Los disparos suenan a láser, y nunca dos veces exactamente igual. Los tuyos son limpios:

| Arma | Cómo suena |
|---|---|
| Rapid fire | Un láser muy corto y agudo |
| Blaster | Un láser que cae de agudo a grave |
| triGun | Tres láseres casi a la vez |
| Cannon | Un láser pesado y largo |
| Bombas | Un silbido que tiembla al caer; sus rayos chisporrotean tras el estallido |
| Rompescudos | Un láser eléctrico, que tiembla |
| Ralentizador | El mismo silbido repetido, cada vez más flojo |

Con el botón derecho, contra los escudos, el Blaster, el triGun y el Cannon suenan como el rompescudos, y Rapid fire y las bombas,
como siempre pero más agudos.

Los de los enemigos son más sucios y con más eco, también cuando usan el rompescudos o el ralentizador: así se distingue quién
dispara. El del aerodeslizador es el más ligero; el caza dispara dos seguidos con un rugido debajo; el del mecha es más grave, y el del ligero, el mismo más agudo; y el de la
Torre, el más largo y pesado.

Un impacto en un escudo suena más agudo que en una pared, y cuando cae se oye romperse.

El volumen se cambia con `volumen` en la configuración, de 0 (mudo) a 100. Si el equipo no tiene salida de audio,
el juego avisa en la terminal y se juega en silencio.

## Trucos

Se activan en CHEATS, dentro de [SETUP](#la-pantalla-setup). Los que estén activos se ven arriba a la izquierda.

| Truco | Qué hace |
|---|---|
| `godMode` | Nada te quita escudo, vida ni vidas. Los aerodeslizadores sí te frenan y los choques te apartan |
| `noReload` | Disparar no gasta la barra de ningún arma, tampoco la de las auxiliares |

También valen al arrancar: `cargo run -- --godMode 1 --noReload 1`.

## Configuración

### La pantalla SETUP

![La pantalla SETUP, con los parámetros de los mechas](capturas/setup.jpg)

Con SETUP, en la portada, se cambia la configuración sin salir del juego. Tiene nueve secciones:

| Sección | Qué se cambia |
|---|---|
| GENERAL | **Board**: niveles, tamaño del tablero, edificios, muros, alturas, túneles y dianas. **Game**: la nave que sale ya elegida, las [armas avanzadas](#las-armas-avanzadas), la velocidad de base de los enemigos, el objetivo y la vida de los puntos y las luces, la explosión de los puntos, el frente desde el que te atacan, radar y ayudas. **Controls**: ratón, volumen, cámara, pantalla completa, ventana, y el tamaño del radar y del estado. **Colours**: el de los menús, los de la vida y el escudo, los del laberinto, y el largo y el ancho de los disparos. **Space**: el color de los motores, el color y la turbina de las naves grandes, las [ventanas](#las-ventanas), la flota y las estrellas. **Ending**: la [escena final](#la-destrucción-y-el-rumbo-a-la-siguiente), la de las naves y la de los mechas. **Language · Idioma**: el [idioma](#el-idioma). **Around the ship**: [volar alrededor de la nave capital](#volar-alrededor-de-la-nave) y lo que hay por fuera. **Damage effects**: el color y la cantidad de [las chispas y el humo](#cómo-se-ven-los-daños) |
| CHEATS | Los dos [trucos](#trucos) |
| SHIPS | Una página para [cada nave](#los-huecos-de-las-armas), con todo lo suyo en tres pestañas. **Weapons**: las armas de sus huecos, los números de cada una, la recarga, y si cada cañón hace el daño entero. **Defence**: vida, blindaje, escudo y su regeneración, vidas, protección de la salida, choques y curación. **Flight and colours**: velocidad, [turbo](#el-turbo), estela y [sus colores](#los-colores-de-una-nave) |
| MECHAS | Una página para [cada mecha de los que manejas](#los-parámetros-de-un-mecha), con las mismas tres pestañas, y su altura de salto |
| SUPER CORVETTES | La [Super Corbeta](#los-parámetros-de-la-super-corbeta): si se juega con ella, su órbita, su defensa, sus torretas y sus colores |
| ENEMIES | Aerodeslizadores, mechas, mechas ligeros, tanques bípedos, bípedos pesados, los tres [cazas](#cazas), Torres y torres de cohetes, cada uno en su página, con dos pestañas. **Behaviour and colour**: cuántos, velocidad, vista, [distancia](#la-distancia-entre-las-naves), color y modelo. **Defence and weapons**: escudo, dureza, ritmo de disparo y [sus armas](#los-escudos-y-las-armas-de-los-enemigos). Y [los hangares](#los-hangares) que los reponen |
| ENEMY CORVETTES | Las [corbetas](#las-corbetas): una página para lo de todas y [una para cada modelo](#cada-corbeta-a-tu-gusto), con tres pestañas. **Defence and colours**: vida, blindaje, escudo, tamaño, velocidad, explosión y colores. **Weapons**: alcance, puntería, cañones del morro y cohetes. **Turrets**: cuántas lleva, su daño y su ritmo |
| CAPITAL SHIPS | Una página para cada nave capital: qué nave sale en los niveles, los enemigos que la defienden y la dureza de sus puntos y de su puente |
| LEVELS | La nave capital y los enemigos de [cada nivel](#cambiar-cada-nivel) |

- El juego se abre siempre maximizado. Para que ocupe toda la pantalla está **Full Screen**, en GENERAL › Controls:
  cambia en el momento, y para que se abra así las próximas veces hay que guardarlo con SAVE.
- Los números se cambian con la barra, con − y +, o con la rueda del ratón encima de la fila. A la derecha se
  explica lo que hace el que se señala, con sus límites y su valor de serie.
- En amarillo, lo que se ha cambiado y no se ha guardado.
- **Default colours**, debajo de las filas en las páginas que tienen colores, devuelve los de esa página a los de fábrica, y no toca nada
  más. En las naves y en tus mechas, también el ancho y la luz de sus aristas. Está apagado cuando ya lo son.
- **set by the levels**: ese valor lo dicen los niveles que se juegan, y cambiarlo aquí no les afecta. Pasa con el
  tamaño y el número de enemigos; para cambiar estos en todos los niveles está **Multiplier**.
- Las velocidades de los enemigos se ven como parte de la de base: un 48 % es una lentitud de 52 en el fichero.

| Botón | Qué hace |
|---|---|
| OPEN | Lee otra configuración guardada, un `.dat` de la carpeta del juego. Solo la carga: no cambia ningún fichero |
| SAVE | Guarda en el fichero que está abierto, el que pone en `File` |
| SAVE AS | Guarda con otro nombre. Si ya existe, hay que pulsar SAVE otra vez para sustituirlo |
| DEFAULTS | Devuelve los valores de serie a la página que se ve |
| IMPORT | Pone lo que dice un fichero de texto, un `.conf` de la carpeta del juego. No se guarda hasta pulsar SAVE |
| EXPORT | Escribe en un `.conf` todo lo que hay en ese momento, con la explicación de cada parámetro |
| BACK o Esc | Vuelve a la portada y se juega con lo que haya, guardado o no, desde el primer nivel |

Lo que no se guarda dura hasta cerrar el juego. Al abrirlo se lee siempre `ultrawing.dat`: para que otra
configuración sea la de siempre, se abre con OPEN y se guarda con SAVE AS como `ultrawing`.

![La ventana para guardar con otro nombre](capturas/guardar-como.jpg)

### El idioma

![Los ajustes en español, con la página del idioma](capturas/idioma.jpg)

El juego trae seis idiomas: inglés de Estados Unidos, español de España, francés, italiano, alemán y ruso. Se le pueden [añadir más](#añadir-un-idioma). Se cambia en SETUP › GENERAL › **Language · Idioma**, con < y >, y todo pasa al
otro idioma en el momento: menús, ajustes con sus explicaciones, marcadores y avisos. Para que se abra así las
próximas veces hay que guardarlo con SAVE. En el fichero es `idioma`, con el código del idioma: `es-ES`.

Este manual usa los nombres en inglés. En español, SETUP es AJUSTES; SAVE, GUARDAR; LOAD, CARGAR; LEVELS, NIVELES;
BACK, VOLVER; y DEFAULTS, RESTAURAR. Shield breaker es Rompescudos, y Slowdown, Ralentizador. De las armas cambian Rapid fire, que es Fuego rápido, y Cannon, que es Cañón.

![Elegir la nave, en ruso](capturas/ruso.jpg)

Lo que no se traduce son los nombres de las series propias y los avisos de la terminal, que siempre salen en español.

#### Añadir un idioma

Los idiomas están en la carpeta `languages`, al lado del ejecutable, en un fichero por idioma que se llama como su código
internacional: `es-ES.dat` es el español de España; `en-US.dat`, el inglés de Estados Unidos; `fr-FR.dat`, el francés de
Francia; `it-IT.dat`, el italiano; `de-DE.dat`, el alemán, y `ru-RU.dat`, el ruso. El inglés de Inglaterra sería `en-GB.dat`.

Están sellados, como la configuración: con un editor de texto no se ven ni se pueden cambiar sin querer. Para traducir se usa
un fichero de texto, que el juego escribe y vuelve a leer con los dos botones de SETUP › GENERAL › **Language · Idioma**:

1. Elige con < y > el idioma del que vas a partir y pulsa **EXPORT LANGUAGE**. Escribe el código del idioma nuevo, `pt-BR` por
   ejemplo, y pulsa SAVE. En `languages` aparece `pt-BR.txt`, con todos los textos.
2. Ábrelo con cualquier editor de texto y traduce lo que va detrás de cada `=`. La primera línea, `idioma.nombre`, es
   el nombre con el que sale en la lista. Guárdalo en UTF-8.
3. Pulsa **IMPORT LANGUAGE** y elige el fichero. El juego lo revisa, lo guarda sellado en `pt-BR.dat` y se pone en ese idioma en el
   momento. Con SAVE se abre así las próximas veces.

![IMPORT LANGUAGE avisa de la línea que está mal, y no cambia nada](capturas/importar-idioma.jpg)

**Para mejorar uno de los que ya hay** es lo mismo, pero dejando su código al exportar. Al importarlo hay que pulsar el fichero dos
veces, porque sustituye al que estaba.

```
# Una nota: el juego se la salta
idioma.nombre = Português
portada.empezar = COMEÇAR
juego.nivel = Nível: {} de {}
```

- Lo que va delante del `=` es la clave, y no se cambia.
- En cada `{}` pone el juego un número o un nombre, y tiene que haber los mismos que en el original. Si en ese idioma van
  en otro orden, se numeran: `{2}` es el segundo.
- `\n` es un salto de línea.
- No hace falta traducirlo todo de una vez: lo que se deje vacío detrás del `=` sale en otro idioma de la misma lengua, si lo hay, o en
  inglés. Al importar se dice cuántos textos faltan, y al exportarlo otra vez salen juntos al final, con el original encima.
- Si falta un `=`, una clave no existe o está repetida, o los `{}` no son los mismos, IMPORT LANGUAGE dice en qué línea está y no cambia
  nada. En la terminal salen todas las líneas que están mal.
- El juego solo usa los `.dat`. Los `.txt` se pueden borrar cuando se han importado, o guardar para seguir con ellos.
- **Si un `.dat` se estropea**, vuelve la copia que se hizo al importarlo, `pt-BR.dat.bak`, o el que trae el juego dentro, y la portada
  lo avisa. El estropeado queda como `pt-BR.dat.damaged`.
- **Para volver a los textos de fábrica** de uno de los seis, se borra su `.dat` con el juego cerrado: van también dentro del juego. Si es un
  idioma añadido, borrarlo lo quita de la lista.
- **Si vienes de la 1.56.0 o la 1.57.0**, donde los idiomas eran `.txt`, los que hubieras hecho o cambiado se traen con IMPORT LANGUAGE.

Las letras del juego valen para los idiomas que se escriben con el alfabeto latino, el griego o el cirílico. Los títulos y los botones tienen su propia
letra para el latino y el ruso; lo que le falte sale con la de los demás textos. Para el
chino, el japonés, el coreano o el árabe habría que añadirle otra letra.

### Los ficheros

La configuración está en `ultrawing.dat`, junto al juego. Está sellado: solo lo lee UltraWing, y con un editor de texto
no se ve ni se puede cambiar nada sin que se note. Así no se estropea sin querer.

- **Si se estropea o se borra**, vuelve la última copia buena, `ultrawing.dat.bak`, y la portada lo avisa. Sin copia,
  vuelven los ajustes de fábrica. El juego se abre siempre. El estropeado queda como `ultrawing.dat.damaged`.
- **Para volver a los ajustes de fábrica**, con el juego cerrado, se borran `ultrawing.dat` y `ultrawing.dat.bak`.
- **Para cambiarla como texto**, EXPORT la escribe en un `.conf` con la explicación de cada parámetro. Se edita, IMPORT
  la vuelve a leer y SAVE la guarda. Si hay un error, IMPORT dice en qué línea está y no cambia nada.
- **Si vienes de una versión anterior**, la primera vez se pasa sola: tu `ultrawing.conf` se queda como
  `ultrawing.original.conf`, con todo lo que tenía, y a partir de ahí cuenta `ultrawing.dat`. Tus otros `.conf` se abren
  con IMPORT, y con SAVE AS se guardan sellados.
- **Si es anterior a que cada nave tuviera lo suyo**, lo que hubieras cambiado de la velocidad, el blindaje, el daño,
  la cadencia o las bombas pasa a la nave que tenías elegida. Las demás empiezan con lo suyo, de serie.
- **Si es de la 1.17.0 o anterior**, las naves reciben su escudo y el rompescudos como primera auxiliar, y el ralentizador
  pasa a la segunda, salvo en las que se lo hubieras quitado. Los enemigos reciben su escudo y sus armas de serie, y los
  aerodeslizadores, 1 de daño si tenían 0. Lo demás que hubieras cambiado sigue igual.
- **Si es de la 1.32.0 o anterior**, las Torres pasan a ver un 50 % más lejos de lo que tuvieras puesto, y a disparar a un
  40 % más. Quien tenía 20 huecos se queda con 30 y 28, y quien tenía 25, con 38 y 35. Las torres de cohetes,
  que son nuevas, salen con un 20 % menos que ellas: 24 y 22, o 30 y 28.
- **Si es de la 1.52.0 o anterior**, la lanzadera de las torres de cohetes, que ahora es una sola, aguanta lo que tuvieras puesto para las dos juntas.
  Las Torres y las de cohetes pasan a ser blancas si seguían con su color de serie; si les habías puesto otro, se queda.
- **Si es de la 1.33.0 o anterior**, los mechas ligeros, que son nuevos, ven un 30 % más lejos que los mechas que tuvieras puestos:
  si los tuyos veían 14 huecos, 18,2. Sus armas empiezan con el mismo daño que las de ellos, y de ahí hacen el 60 %.
- **Si es de la 1.23.0 o anterior**, cinco naves cambian de nombre: Flecha es ahora Arrow; Garra, Claw; Bastión, Gunner; Arpón,
  Harpoon; y Halcón, Falcon. Tu nave elegida, lo que hubieras cambiado de cada una y tus partidas pasan solos al nombre nuevo.
  En los mapas y en `serie.conf` siguen valiendo los nombres de antes.
- **De la 1.23.0 también** desaparece `desgaste-escudo`: ya solo gasta los escudos el rompescudos.
- **De la 1.27.0 o anterior,** las armas avanzadas quedan apagadas. Para seguir jugando como antes, con la E y las auxiliares que
  tuvieras, enciende **Advanced weapons** en SETUP › GENERAL › Game.
- **Si es de la 1.16.0**, cuando las naves llevaban hasta cinco armas, cada una pasa a tener las tres de serie. Los números que
  hubieras cambiado se quedan.
- **Si es de la 1.47.0 o anterior**, los mechas, que eran naranjas, tienen diseño nuevo, pero con el color que tuvieras guardado. Para verlos
  blancos, pulsa **Default colours** en SETUP › ENEMIES › Mechas.
- **Si es de la 1.48.0 o anterior**, lo mismo con los mechas ligeros, que eran de color arena: **Default colours**, en SETUP › ENEMIES › Light mechas.
- Los [idiomas](#añadir-un-idioma) están sellados igual, y se traen y se sacan con sus propios botones.
- El sello evita accidentes, no trampas: no es una contraseña. Los mapas y `serie.conf` siguen siendo texto, para que
  cualquiera pueda hacer niveles.

![IMPORT avisa de la línea que está mal, y no cambia nada](capturas/importar.jpg)

Los parámetros valen también en la línea de comandos, con dos guiones delante. Los que más se suelen cambiar:

| Parámetro | Qué cambia | De serie |
|---|---|---|
| `nave` | La nave o el mecha que sale ya elegido al pulsar START. Lo de cada una está en [Los parámetros de una nave](#los-parámetros-de-una-nave) | `Arrow` |
| `velocidad-enemigos` | Los huecos por segundo de los que parte la velocidad de los enemigos | 5 |
| `sensibilidad` | Lo rápido que va la mira con el ratón | 1 |
| `apertura` | Lo abierta que empieza la cámara, en grados. Luego se cambia con la rueda | 75 |
| `frente-nave` y `frente-enemigos` | Los grados que abarca el frente de tu nave y el de los enemigos: solo disparan cara a cara | 100 |
| `separacion-enemigos` | Los cuerpos de nave que dejan los enemigos [entre ellos y contigo](#la-distancia-entre-las-naves), de 0 a 6 | 3 |
| `volumen` | El volumen, de 0 a 100 | 70 |
| `idioma` | El de todo lo que se lee en el juego: el código de uno de los ficheros de [`languages`](#añadir-un-idioma) | `en-US` |
| `pantalla-completa` | Con 1, el juego ocupa toda la pantalla; con 0, una ventana maximizada | 0 |
| `ancho` y `alto` | El tamaño de la ventana cuando no está maximizada | 1280 y 720 |
| `armas-avanzadas` | Con 0, el botón derecho [dispara a los escudos](#el-disparo-contra-los-escudos) con el arma que se lleva; con 1, las naves llevan [auxiliares](#las-armas-avanzadas) | 0 |
| `color-menus` | El color de los bordes, los títulos y los botones de los menús. En SETUP, en GENERAL › Colours | verde |
| `tamano-circulos` | Lo que miden el círculo del estado y el del radar, de 50 a 150 por ciento | 100 |
| `color-vida` y `color-escudo` | Los colores de las barras de la vida y del escudo de tu nave | `2F7BFF` y `8CF4FF` |
| `color-aristas` | El color de las aristas de los muros y de los edificios | rojo |
| `color-motores` | El color del fuego de los motores de tu nave | blanco |
| `color-motores-enemigos` | El de los mechas al saltar, y el de los cazas que no tengan rojo ni el casco ni los disparos | `FF2A12` |
| `color-motores-rojos` | El de los aerodeslizadores y el de los enemigos que son de color rojo. Si le cambias el color a uno, pasa solo de este al otro | `2F7BFF` |
| `color-casco` | El color de la nave que lleva el tablero | `7C8696` |
| `ventanas`, `grosor-ventanas`, `color-ventanas` y `color-ventanas-altas` | [Las ventanas](#las-ventanas) de los edificios, y las luces de los costados | `Mezcladas`, 100, `FFB84D` y `59D9FF` |
| `color-chispas`, `color-humo`, `cantidad-chispas` y `cantidad-humo` | [Cómo se ven los daños](#cómo-se-ven-los-daños) de todos | `FF7A1A`, `A8ADB3`, 100 y 100 |
| `giro-turbinas` | Las vueltas por minuto de las turbinas de la Daga y del Tridente, de 0 a 120 | 20 |
| `color-turbinas` | El color de lo que arde dentro de ellas | `FF2A12` |
| `fuego-turbinas` | Lo que brilla ese fuego, de 0 (apagado) a 100 | 100 |
| `estrellas` | Las estrellas que hay en el cielo, de 0 a 5000 | 1500 |
| `nave-capital` | `Variadas`, una distinta en cada nivel, o la de todos: `Daga`, `Martillo`, `Tridente`, `Manta` o `Lanza`. Con `Aleatoria` se sortean en cada partida | `Variadas` |
| `helicopteros-daga`, `tanques-daga`, `ligeros-daga`, `bipedos-daga`, `acorazados-daga`, `cazas-daga` | Los que defienden a esa nave, de 0 a 50. Con -1, los del nivel. Igual con `-martillo`, `-tridente`, `-manta` y `-lanza` | -1 |
| `ortoedros-daga`... | Sus Torres, de 0 a 10. Con -1, las del nivel | -1 |
| `lanzacohetes-daga`... | Sus torres de cohetes, igual | -1 |
| `vida-puntos-daga`, `vida-luces-daga`... | El daño que aguantan cada punto estratégico y cada luz de su puente, de 1 a 500. Con 0, lo que digan `vida-puntos` y `vida-luces` | 0 |
| `vuelo-libre` | Si se puede [volar alrededor](#volar-alrededor-de-la-nave) de la nave capital | 1 |
| `margen-vuelo` | Los huecos que hay desde ella hasta el límite, de 10 a 100 | 40 |
| `gravedad-casco` | Con 1, por fuera de la cubierta abajo es siempre el casco | 1 |
| `giro-gravedad` | Los grados por segundo que se gira como mucho al pasar de un lado a otro de la nave, de 30 a 360 | 110 |
| `puntos-fuera` | Los puntos estratégicos del casco, de 0 a 4 | 2 |
| `torres-fuera` | Las Torres de los costados y la panza, de 0 a 20 | 12 |
| `helicopteros-fuera`, `tanques-fuera` | De cada cien, los que van por fuera de la cubierta | 50 |
| `laberinto` | Con 1, los muros y los edificios de los mapas | 0 |
| `construcciones` | Los grupos de construcciones de la cubierta, de 0 a 24 | 10 |
| `construcciones-casco` | Los de los costados y la panza, de 0 a 60 | 40 |
| `hangares` | Si la cubierta lleva los dos hangares que reponen enemigos | 1 |
| `reponer-cada` | Los segundos entre un enemigo repuesto y el siguiente, de 0,5 a 120 | 8 |
| `reponer-desde` | El tanto por ciento de los enemigos de la cubierta por debajo del que empiezan, de 0 (nunca) a 100 | 70 |
| `escudo-hangares`, `vida-hangares` | Los puntos de escudo de cada hangar, de 0 a 1000, y el daño que aguanta después, de 1 a 1000 | 100 |
| `explosion-hangares` | Las veces que su explosión es mayor que la de un mecha, de 1 a 30 | 14 |
| `trozos-hangares` | Los trozos que saltan de él, de 0 a 200 | 60 |
| `color-hangares` | La luz de su puerta | FF1A12 |
| `corbetas` | Si cada nave capital lleva sus dos corbetas de escolta | 1 |
| `activar-corbetas` | El tanto por ciento de los puntos de la cubierta que hay que destruir para que ataquen, de 0 a 100 | 60 |
| `despiertan-corbetas` | Con 1, también ataca la que ataques antes | 1 |
| `modelo-corbeta-izquierda`, `modelo-corbeta-derecha` | Anvil, Cyclops, Moray, Sentinel, Mastiff, Javelin, Barracuda, Nautilus o Azar | Azar |
| `altura-corbetas` | Lo más que suben al atacar, en tanto por ciento de la mayor altura a la que se puede volar, de 20 a 100 | 90 |
| `distancia-corbetas`, `encima-corbetas` | A cuántos huecos por delante de ti se ponen, de 5 a 80, y a cuántos por encima, de 2 a 80 | 32 y 10 |
| `separacion-corbetas` | Los huecos que hay de ellas al borde de la nave capital mientras escoltan, de 1 a 60 | 2 |
| `cara-a-cara-corbetas` | Con 1, solo disparan si las tienes de frente | 0 |
| `tiempo-frente-corbetas`, `tiempo-costado-corbetas` | Los segundos que atacan de frente y los que lo hacen de perfil, por turnos, de 0 a 60. Con 0 de perfil, siempre de frente | 8 y 9 |
| `vida-anvil`, `blindaje-anvil`, `escudo-anvil` | De cada corbeta, con su nombre al final: `-anvil`, `-cyclops`, `-moray`, `-sentinel`, `-mastiff`, `-javelin`, `-barracuda` o `-nautilus`. El daño que aguanta, de 1 a 1000; la parte que para su blindaje, de 0 a 90 %; y sus puntos de escudo, de 0 a 1000 | 100, 50 y 50 |
| `tamano-anvil`, `velocidad-anvil` | Las veces que es mayor que tus naves, de 2 a 20, y los huecos por segundo a los que vuela, de 1 a 20 | 16 y 9 |
| `explosion-anvil`, `trozos-anvil` | Las veces que su explosión es mayor que la de un mecha, de 1 a 30, y los trozos que saltan, de 0 a 200 | 14 y 50 |
| `alcance-anvil`, `correccion-anvil` | Desde cuántos huecos dispara, de 20 a 200, y cuánto se adelanta a lo que vas a hacer, de 0 a 100 % | 90 y 80 |
| `canones-anvil` | Los cañones que lleva en el morro, de 0 a 4 | 4 |
| `dano-anvil`, `dano-rompescudos-anvil` | Lo que hacen los cuatro juntos, y lo que quitan a tu escudo, de 0 a 50. Con menos cañones, la parte que les toca | 3 |
| `cadencia-anvil`, `velocidad-disparos-anvil` | Andanadas por segundo, de 0,1 a 10, y huecos por segundo de los disparos, también los de las torretas, de 5 a 60 | 0,6 y 24 |
| `lanzaderas-anvil`, `cohetes-anvil` | Las lanzaderas que lleva, de 0 a 2, y los cohetes de cada una, de 0 a 6 | 2 y 4 |
| `dano-cohetes-anvil`, `escudo-cohetes-anvil` | El daño de cada cohete y lo que quita a tu escudo, de 0 a 50 | 1 |
| `ritmo-cohetes-anvil`, `recarga-cohetes-anvil` | Los segundos entre dos cohetes, de 0,05 a 2, y los que tarda en recargarse una lanzadera, de 0,5 a 60 | 0,25 y 5 |
| `velocidad-cohetes-anvil` | Huecos por segundo, de 2 a 40 | 15 |
| `torretas-anvil`, `cupulas-anvil` | Las torretas de los costados, de 0 a 4, y las cúpulas del centro, de 0 a 2 | 4 y 2 |
| `dano-torretas-anvil`, `escudo-torretas-anvil` | Lo que hacen juntos los cañones de una torreta, y lo que quitan a tu escudo, de 0 a 50 | 1 |
| `cadencia-torretas-anvil`, `giro-torretas-anvil` | Andanadas por segundo de cada torreta, de 0,1 a 10, y los grados por segundo que gira, de 10 a 360 | 0,5 y 90 |
| `color-anvil`, `color-adorno-anvil` | El casco y sus franjas | F4F6F8 y F0A030 |
| `color-disparos-anvil`, `color-motores-anvil` | Sus disparos y sus motores | FF8A1E y FF9A3C |
| `cazas-fuera` | De cada cien cazas, los que van por fuera de la cubierta | 50 |
| `flota` | Si se ven a lo lejos las naves de los demás niveles | 1 |
| `distancia-flota` | A cuántos metros están, de 500 a 10000 | 2000 |
| `secuencia` | Si al destruir una nave se la ve reventar y se pone rumbo a la siguiente. Si no, una cuenta atrás | 1 |
| `escena-final` | Cuál de las escenas es: `Adelanto`, `Cruce`, `Picado` o `Quilla`. Con `Aleatoria`, cada vez una distinta de la última | `Aleatoria` |
| `escena-final-mechas` | La de los [mechas que manejas](#los-mechas-que-manejas): `Despegue`, `Onda`, `Barrena` o `Borda`. Con `Aleatoria`, cada vez una distinta | `Aleatoria` |
| `intensidad-aristas` | Lo que se ven, de 0 (nada) a 100 | 100 |
| `ancho-aristas` | Su ancho, en centésimas de hueco, de 1 a 30 | 4 |
| `largo-disparos` | Los huecos que miden los disparos, de 0,3 a 6 | 2.6 |
| `ancho-disparos` | Su ancho, en centésimas de hueco, de 1 a 20 | 5 |

Los colores se escriben por su nombre, como `verde` o `morado`, o con un código `RRGGBB`.

De menos a más prioridad: la configuración, el `serie.conf` de los niveles, el mapa y la línea de comandos. Los
niveles del juego dicen su tamaño y cuántos enemigos tienen: se cambian en su mapa o, los enemigos, con los
multiplicadores.

Hay también unas dianas de práctica, desactivadas: con `dianas = 8` aparecen ocho. No hay que romperlas para
ganar, salvo que se juegue sin enemigos ni puntos estratégicos.

## Versión para repartir

    ./empaquetar.sh

Deja en `dist/` la carpeta `UltraWing` y la misma carpeta comprimida, que es lo que se reparte:

    UltraWing.AppImage        el juego
    levels/                   las series de niveles
    languages/                los textos del juego, un fichero sellado por idioma
    MANUAL.md
    capturas/                 las imágenes del manual
    LICENSE                   la licencia del juego
    LICENCIAS-DE-TERCEROS.txt las de las bibliotecas y tipos de letra que lleva dentro

- El juego busca `levels` y `languages` junto al `.AppImage`, se abra desde donde se abra, y deja ahí `ultrawing.dat`, su copia y
  `partidas.txt`. La primera vez pone la configuración de fábrica, con los trucos apagados. Hay que mover la carpeta entera.
- Para pasar a una versión nueva, se descomprime en otra carpeta y se copian a ella `partidas.txt`, `ultrawing.dat`, las carpetas
  de niveles propios, los mapas que se hayan cambiado en SETUP › LEVELS y los idiomas añadidos en `languages`.
- `empaquetar.sh` no toca en `dist/` la configuración ni las partidas, ni pisa los mapas ni los idiomas que se hayan cambiado: deja los nuevos
  al lado, con `.nuevo` en el nombre.
- La primera vez descarga las herramientas oficiales de AppImage en `target/`.
