# Créditos

| Archivo | Obra | Origen | Licencia |
|---|---|---|---|
| `ribera-sisifo-prado.jpg` | «Sísifo», copia del original de José de Ribera, Museo del Prado | [Wikimedia Commons](https://commons.wikimedia.org/wiki/File:S%C3%ADsifo,_copia_del_original_de_Jos%C3%A9_de_Ribera_(Museo_del_Prado).jpg) | Dominio público |
| `ribot-manos-cleveland.jpg` | «Study of Hands», Théodule Ribot, siglo XIX, Cleveland Museum of Art, 2009.120.a | [clevelandart.org](https://clevelandart.org/art/2009.120.a) | CC0 |
| `rijksmuseum-677-cuelga.jpg` | Lámina 4 de una serie de modelos para dibujar, Michael Snijders, Amberes, entre 1610 y 1672, Rijksmuseum, RP-P-2009-677 | [Rijksmuseum](http://hdl.handle.net/10934/RM0001.COLLECT.477176) | CC0 |
| `rijksmuseum-678-escribe.jpg` | Lámina 3 de la misma serie, Rijksmuseum, RP-P-2009-678 | [Rijksmuseum](https://hdl.handle.net/10934/RM0001.COLLECT.477178) | CC0 |
| `modern-magic-fig-1.jpg` | Figura 1 de «Modern Magic», del profesor Hoffmann (Angelo John Lewis, 1839–1919), 1876, página 12, grabador sin nombre; ejemplar de la Boston Public Library, edición de David McKay, Filadelfia, 1904 | [Internet Archive](https://archive.org/details/modernmagicpract00hoff) | Dominio público |
| `IMFELLDoublePica-Regular.ttf` | IM FELL Double Pica Roman, Igino Marini, sobre los tipos de John Fell (siglo XVII) | [Google Fonts](https://github.com/google/fonts/tree/main/ofl/imfelldoublepica) | SIL OFL 1.1 (`OFL-IMFell.txt`) |

SHA-256 de la pintura: `5bb02c8927f898156bcc2ef071d4eaec633ad42d75662fee8353aae40101ae12`

Las manos, comprimidas otra vez para que pesen menos en el repositorio. De cada lámina va solo el recorte que se usa, en píxeles del original (ancho×alto+x+y): `cuelga`, 860×1080+2180+700; `escribe`, 2300×1720+3250+2400; `modern-magic`, 780×1120+480+1300.

- `rijksmuseum-677-cuelga.jpg`: `d21bfcb9f79add8b1bba02bb57c24025bbaef446070c3ac0e53492af30544c55`
- `modern-magic-fig-1.jpg`: `742fa1c9fb3c7ef76b8e6c9431729d3b489b678c07921d95d47ab053b3d5b1f9`
- `rijksmuseum-678-escribe.jpg`: `40c46b1a41265ebd347c4950125744456e5c5ccb27a9ac7e9eaaec669793122b`
- `ribot-manos-cleveland.jpg`: `1d89c6284053ca96457b7674ca74a918c42856115204c66b00ddcb8fa570377e`

La figura sale de esa pintura, achurada por `figura.py`. La bola, la corbata, la colina y los rayos los dibujan los scripts. El símbolo de los iconos sale de la misma silueta y el logotipo, de la letra IM FELL (`marca.py`). El busto, solo de la landing, es la cabeza y el torso de esa misma figura: `busto.py` los corta como mármol y les ata la corbata sobre los ojos. Las manos de las otras preguntas, también solo de la landing, vienen de dos partes. La que señala los portales sale del dibujo de Ribot: `dedos.py` la traza dedo por dedo y la graba con el mismo buril de la figura. Las otras tres son grabados con sus líneas originales, dos de Michael Snijders y uno de «Modern Magic»: `recortes.py` les saca el papel y el fondo. A las de Snijders les alarga el brazo, y a una le quita la moneda que sostiene. La de «Modern Magic» sostiene un mazo de cartas: en su lugar va el teléfono (`equipos.py`). `manos.py` les ata la corbata y dibuja los objetos. La interfaz usa la escena como máscaras (`interfaz.py`) y la misma letra en los títulos. Ninguna imagen es generada por IA.

Referencia de estilo: el trabajo de Karborn para Hermes Agent (Nous Research). No se usa ninguna de sus piezas.
