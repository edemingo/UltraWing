# Default levels

Los once niveles que trae UltraWing, con cada vez más enemigos. Se juegan por orden de número.

El objetivo es siempre el mismo: destruir los puntos estratégicos de la nave, cuatro en la cubierta y dos en el casco, y, después, las luces de
su puente de mando. Se pierde al quedarse sin las 3 vidas.

- Al superar un nivel hay 5 segundos de cuenta atrás y se pasa al siguiente, con todas las vidas y las
  placas, y con las barras de las armas llenas. Al perder, se repite.
- Cada uno es la cubierta de una nave, cuatro veces más larga que ancha: cuatro tramos del mismo estilo, girados
  o en espejo.
- La nave capital cambia de un nivel a otro: Daga, Martillo, Tridente, Manta, Lanza, y vuelta a empezar.
  Se cambia, con los enemigos de cada nivel, en SETUP › LEVELS.
- En todos se sale desde la proa, mirando al puente, a lo más alto que se puede volar, con 3 segundos de protección.
- En todos salen cuatro ayudas, de salud y de las armas que lleva la nave. Con la Arrow: salud, Rapid fire
  y Cannon.

## Características

El tamaño va en huecos. Los edificios y los muros de los mapas solo salen con el laberinto encendido (`laberinto = 1`, o
**Maze on the deck** en SETUP): de serie, la cubierta lleva las construcciones de la nave. Los muros miden 7,2 de alto y los edificios, 12,8. Cada edificio tiene un túnel de
3 de ancho y 3 de alto que lo atraviesa.

| Nivel | Nombre | Tamaño | Edificios | Cómo es |
|---|---|---|---|---|
| 1 | [Nueve zonas](mapa1.txt) | 60 x 240 | 32 | Zonas iguales de 20 x 20, casi todas con un edificio. Espacios amplios para aprender |
| 2 | [Pasillos](mapa2.txt) | 51 x 204 | 16 | El más pequeño: un laberinto de pasillos estrechos, con los edificios hacia los bordes |
| 3 | [Ciudad](mapa3.txt) | 59 x 236 | 40 | Manzanas separadas por calles: pilares, patios y edificios. Se ve de lejos entre ellas |
| 4 | [Avenidas](mapa4.txt) | 53 x 212 | 12 | Avenidas anchas y muros largos, con pocos sitios donde cubrirse |
| 5 | [Pasillos con plazas](mapa5.txt) | 59 x 236 | 16 | Pasillos estrechos que dan a dos plazas grandes en cada tramo, cada una con un edificio en medio |
| 6 | [Ciudad alta](mapa6.txt) | 59 x 236 | 60 | Como la ciudad del 3, pero con edificios en más de la mitad de las manzanas |
| 7 | [Grandes avenidas](mapa7.txt) | 65 x 260 | 20 | Avenidas anchas en un mapa mayor, con dos plazas en cada tramo |
| 8 | [Laberinto profundo](mapa8.txt) | 67 x 268 | 20 | Laberinto cerrado de pasillos estrechos, con muchas esquinas |
| 9 | [Metrópolis](mapa9.txt) | 83 x 332 | 88 | La ciudad más grande: casi 200 manzanas y 88 edificios. Los edificios tapan los puntos estratégicos |
| 10 | [Fortalezas](mapa10.txt) | 77 x 308 | 24 | Avenidas con cuatro plazas por tramo fortificadas, cada una con su edificio y sus pilares |
| 11 | [El gran laberinto](mapa11.txt) | 83 x 332 | 28 | Un laberinto enorme con tres plazas por tramo. El que más enemigos tiene |

## Enemigos

| Nivel | Aerodeslizadores | Mechas | Mechas ligeros | Tanques bípedos | Bípedos pesados | Cazas | Torres | Torres de cohetes | Total |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 14 | 24 | 6 | 4 | 2 | 6 | 10 | 6 | 72 |
| 2 | 14 | 26 | 6 | 4 | 2 | 6 | 10 | 6 | 74 |
| 3 | 14 | 28 | 6 | 4 | 2 | 8 | 10 | 6 | 78 |
| 4 | 16 | 28 | 6 | 4 | 2 | 8 | 10 | 6 | 80 |
| 5 | 16 | 32 | 6 | 4 | 2 | 8 | 10 | 6 | 84 |
| 6 | 18 | 30 | 6 | 4 | 2 | 12 | 10 | 6 | 88 |
| 7 | 18 | 30 | 6 | 4 | 2 | 14 | 10 | 6 | 90 |
| 8 | 18 | 32 | 6 | 4 | 2 | 18 | 10 | 6 | 96 |
| 9 | 20 | 30 | 6 | 4 | 2 | 24 | 10 | 6 | 102 |
| 10 | 20 | 32 | 6 | 4 | 2 | 30 | 10 | 6 | 110 |
| 11 | 24 | 32 | 6 | 4 | 2 | 32 | 10 | 6 | 116 |

La mitad de los aerodeslizadores, los mechas, los mechas ligeros, los tanques bípedos y los cazas va por fuera de la cubierta, por los costados y la panza.

Los mechas ligeros son 6 en todos los niveles, los tanques bípedos, 4, y los bípedos pesados, 2: tampoco los dicen los mapas, sino la
configuración (`ligeros`, `bipedos` y `acorazados`). Un mapa puede poner los suyos en SETUP › LEVELS.

Las Torres salen siempre: son 10 en la cubierta de todos los niveles, y otras 12 por los costados y la panza que no están en
la tabla (`torres-fuera`). No las dicen los mapas, sino la
configuración, con `ortoedros` y `dureza-ortoedros`.

Las torres de cohetes también salen siempre: 6 en la cubierta y otras 6 por los costados y la panza (`lanzacohetes` y `lanzacohetes-fuera`).

Todos llevan además un escudo de 10 puntos, y las torres de cohetes de 5, que hay que gastar antes: son 5 disparos del Blaster de la Arrow con el botón derecho.

| Enemigo | Color | Disparos para eliminarlo, sin escudo | Placas que quita | Qué hace |
|---|---|---|---|---|
| Aerodeslizador | Amarillo o rojo, según el modelo | 3 | 1 | Vuela a cualquier altura, hasta el techo del juego, y se para en el aire a apuntarte. Patrulla y persigue. Primero gasta tu escudo, después te frena, y cuando ya vas lento quita placas. Si le disparas, huye y se esconde |
| Mecha | Naranja | 4 | 1 | Un robot que patrulla sin parar una zona, trepa por las construcciones y salta de una a otra, o anda por los costados y la panza. Primero gasta tu escudo, después te frena, y cuando ya vas lento quita placas: la boca del cañón lo avisa con su color. Trepando no dispara. No alcanza a quien tiene justo encima |
| Tanque bípedo | Gris claro | 5 | 2 el cañón, 1 la ráfaga | Una torreta con un cañón enorme sobre dos patas de pájaro. Dispara una vez con el cañón y después una ráfaga de 4 por otra boca, y con el rompescudos mientras tienes el escudo. Anda a la mitad de velocidad que los demás, y también trepa y salta |
| Bípedo pesado | Gris azulado | 13 | 3 el cañón, 1 la ráfaga | Lo mismo, entre dos escudos largos: más lento, aguanta y pega más, y su ráfaga es de 6. Ni trepa ni salta |
| Caza | Rojo | 7 | 2 | Vuela alrededor de lo que defiende. Si te ve te persigue y te dispara, y al llegar cerca se aparta y vuelve a empezar. Gira más despacio que tu nave. Si le disparas sin que te vea, va a buscarte |
| Torre | Gris azulado | 43 | 2 | Una torre enorme, quieta: hay cinco en cada borde de la cubierta, y otras por los costados y la panza. Cada 1,2 segundos dispara a quien tiene delante. Con 5 disparos se le rompe el cañón y deja de hacerlo |
| Torre de cohetes | Verde oliva | 21 | 1 cada cohete | Baja, con cuatro patas y dos lanzaderas de diez cohetes. Lanza con una y después con la otra, y cada una se recarga en 3 segundos. Los cohetes van rectos y despacio, pero hacia donde vas a estar. Con 3 disparos se le rompe una lanzadera |

Cómo reaccionan, y todo lo demás: [MANUAL.md](../../MANUAL.md).

## Cambiarlos

El tamaño y los enemigos están al principio del fichero de cada nivel, y se pueden cambiar ahí. Si
se cambian los enemigos, hay que cambiar también la tabla de arriba: una prueba comprueba que
coinciden. Para añadir niveles propios es mejor hacer otra carpeta dentro de `levels`: el manual
explica cómo.
