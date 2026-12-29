# Default levels

Los once niveles que trae UltraWing, con cada vez más enemigos. Se juegan por orden de número.

El objetivo es siempre el mismo: eliminar a todos los enemigos. Se pierde al quedarse sin las 3 vidas.

- Al superar un nivel hay 5 segundos de cuenta atrás y se pasa al siguiente, con todas las vidas y las
  placas, y con las armas recogidas. Al perder, se repite.
- En todos se sale del centro, con 3 segundos de escudo.
- En todos salen cuatro ayudas: salud, Rapid fire, triGun y Cannon.

## Características

El tamaño va en huecos. Los muros miden 7,2 de alto y los edificios, 12,8. Cada edificio tiene un túnel de
3 de ancho y 3 de alto que lo atraviesa.

| Nivel | Nombre | Tamaño | Edificios | Cómo es |
|---|---|---|---|---|
| 1 | [Nueve zonas](mapa1.txt) | 60 x 60 | 8 | Nueve zonas iguales de 20 x 20 alrededor del centro, con un edificio en cada una menos en la tuya. Espacios amplios para aprender |
| 2 | [Pasillos](mapa2.txt) | 51 x 51 | 4 | El más pequeño: laberinto de pasillos estrechos, con los edificios hacia los bordes |
| 3 | [Ciudad](mapa3.txt) | 59 x 59 | 10 | Manzanas separadas por calles: pilares, patios y edificios. Se ve de lejos entre ellas |
| 4 | [Avenidas](mapa4.txt) | 53 x 53 | 3 | Avenidas anchas y muros largos, con pocos sitios donde cubrirse |
| 5 | [Pasillos con plazas](mapa5.txt) | 59 x 59 | 4 | Pasillos estrechos que dan a dos plazas grandes, cada una con un edificio en medio |
| 6 | [Ciudad alta](mapa6.txt) | 59 x 59 | 15 | Como la ciudad del 3, pero con edificios en más de la mitad de las manzanas |
| 7 | [Grandes avenidas](mapa7.txt) | 65 x 65 | 5 | Avenidas anchas en un mapa mayor, con dos plazas en esquinas opuestas |
| 8 | [Laberinto profundo](mapa8.txt) | 67 x 67 | 5 | Laberinto cerrado de pasillos estrechos, con muchas esquinas |
| 9 | [Metrópolis](mapa9.txt) | 83 x 83 | 22 | La ciudad más grande: 49 manzanas y 22 edificios. Lo más difícil es encontrarlos a todos |
| 10 | [Fortalezas](mapa10.txt) | 77 x 77 | 6 | Avenidas con cuatro plazas fortificadas, cada una con su edificio y sus pilares |
| 11 | [El gran laberinto](mapa11.txt) | 83 x 83 | 7 | Un laberinto enorme con tres plazas. El que más enemigos tiene |

## Enemigos

| Nivel | Helicópteros | Tanques | Cazas | Torres | Total |
|---|---|---|---|---|---|
| 1 | 7 | 12 | 3 | 4 | 26 |
| 2 | 7 | 13 | 3 | 4 | 27 |
| 3 | 7 | 14 | 4 | 4 | 29 |
| 4 | 8 | 14 | 4 | 4 | 30 |
| 5 | 8 | 16 | 4 | 4 | 32 |
| 6 | 9 | 15 | 6 | 4 | 34 |
| 7 | 9 | 15 | 7 | 4 | 35 |
| 8 | 9 | 16 | 9 | 4 | 38 |
| 9 | 10 | 15 | 12 | 4 | 41 |
| 10 | 10 | 16 | 15 | 4 | 45 |
| 11 | 12 | 16 | 16 | 4 | 48 |

Las Torres salen siempre: son 4 en todos los niveles. No las dicen los mapas, sino `ultrawing.conf`,
con `ortoedros` y `dureza-ortoedros`.

| Enemigo | Color | Disparos para eliminarlo | Placas que quita | Qué hace |
|---|---|---|---|---|
| Helicóptero | Azul | 3 | 0 | Sin hélices: vuela a media altura, por debajo de lo alto de los muros, y se para en el aire a apuntarte. Patrulla y persigue. Sus disparos no quitan placas: frenan. Si le disparas, huye y se esconde |
| Tanque | Naranja | 4 | 1 | Va por el suelo: patrulla sin parar una zona, gira la torreta hacia la nave y le dispara si la tiene delante. No alcanza a quien tiene justo encima |
| Caza | Rojo | 7 | 2 | Vuela por todo el mapa. Si te ve te persigue y te dispara, y al llegar cerca se aparta y vuelve a empezar. Gira más despacio que tu nave. Si le disparas sin que te vea, va a buscarte |
| Torre | Gris azulado | 43 | 2 | Una torre enorme que vigila desde fuera del laberinto, una por lado. Cada 1,2 segundos dispara a quien tiene delante |

Cómo reaccionan, y todo lo demás: [MANUAL.md](../../MANUAL.md).

## Cambiarlos

El tamaño y los enemigos están al principio del fichero de cada nivel, y se pueden cambiar ahí. Si
se cambian los enemigos, hay que cambiar también la tabla de arriba: una prueba comprueba que
coinciden. Para añadir niveles propios es mejor hacer otra carpeta dentro de `levels`: el manual
explica cómo.
