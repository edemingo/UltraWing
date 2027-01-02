---
name: ultrawing-idiomas
description: UltraWing v1.56.0, los textos en ficheros de languages/ (es-ES.txt, en-US.txt), un fichero por idioma; cómo añadir o cambiar textos
metadata:
  type: project
---

Pedido el 2027-01-02: poder añadir idiomas con ficheros de texto clave-valor, uno por idioma, con el código internacional de nombre (es-ES, en-GB, en-US).

- `languages/en-US.txt` y `es-ES.txt`, 767 claves cada uno. En el código solo hay claves (`t("portada.pausa")`, `con("juego.nivel", ...)`), nunca textos. Los nombres propios de naves son su propia clave (`Arrow = Arrow`).
- `src/idioma.rs`: lee la carpeta al abrir; los dos ficheros van también dentro del ejecutable. Lo que falta: el mismo de dentro, otro de la misma lengua, inglés. Huecos `{}` o `{1}`, `{2}`.
- En el `.conf`, `idioma = es-ES`. `Inglés` y `Español` siguen valiendo y `idioma_al_dia` los pasa a código.
- Sin letra para chino, japonés, coreano ni árabe (dicho en el manual). Los avisos de la terminal siguen en español, en el código.

**Why:** traducir costaba tocar el código.
**How to apply:** texto nuevo = clave en los DOS ficheros, en el mismo orden; las pruebas fallan si falta, si sobra o si algo se pinta sin pasar por `t`. `copia2.sh` no copia `languages`: hay que copiarla a `$S/esc`. Las capturas de las notas con `--idioma Inglés` siguen valiendo. Ver [[ultrawing]] y [[ultrawing-manual-al-dia]].

**v1.57.0 PUBLICADA (2027-01-02), tarea cerrada:** francés, italiano y alemán completos (`fr-FR`, `it-IT`, `de-DE`), pedidos a partir del español. Solo van en la carpeta, no dentro del ejecutable. `src/letra.ttf` tiene ahora los acentos que le faltaban (`claude-notes/herramientas/idiomas/acentos.py`). Una prueba mira todas las pantallas en todos los ficheros de `languages`; no ve si un texto pisa un botón: mirar en captura SETUP › LEVELS (ahí «General» tiene que ser corto: `Gen.`, `Allg.`) y el título de SETUP.

**v1.58.0 PUBLICADA (2027-01-02), tarea cerrada.** Pidió los idiomas en `.dat` sellados, como la configuración, para que no se estropeen al tocarlos, con importador y exportador de `.txt`.
- En el repositorio siguen los `languages/*.txt`; `empaquetar.sh` los sella con `examples/sellar-idiomas.rs`. El juego solo lee `.dat`; los cinco van también dentro (`DE_FABRICA`), así que lo de «solo en la carpeta» de la 1.57.0 ya no vale: idioma nuevo de fábrica = `.txt` y línea en `DE_FABRICA`.
- Botones IMPORT / EXPORT LANGUAGE en SETUP › GENERAL › Language (`Configurador::importar_idioma`). Importar es estricto (`idioma::revisar`: sin igual, clave desconocida, repetida, huecos) y lo deja puesto; exportar añade al final lo que falte. Estropeado: vuelve `.dat.bak`, o el de dentro.
- Decidido por mí: marca del sello distinta de la configuración; los `.txt` de la 1.56 y 1.57 no se convierten solos, se importan; `empaquetar.sh` quita de `dist/` los `.txt` sin cambios.

**v1.59.0 PUBLICADA (2027-01-02), tarea cerrada.** Ruso (`ru-RU`), sexto idioma, traducido del español y sin revisar por un nativo. Aprobó las letras rusas de los títulos, hechas con `claude-notes/herramientas/idiomas/cirilico.py` (necesita shapely en un venv) y ya en `src/letra.ttf`. Mechas = мехи, aerodeslizadores = ховеркрафты, nave capital = флагман. Ucraniano o serbio necesitarían más letras.
