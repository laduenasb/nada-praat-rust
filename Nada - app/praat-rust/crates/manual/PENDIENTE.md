# praat-manual: lo que falta y lo que hay que saber

## Falta
- Las figuras PICTURE y los PNG los hace ../ordenes (`src/figuras.rs`, `src/manual.rs`).
- Un `HyperPage::Graphics` hecho con `../graficos`, y la ventana.
- Grabar y escuchar los enlaces «\FI» (`Destino::Sonido`) y ejecutar los «\SC» (`Destino::Guion`): se devuelven a quien llama.

## Para ../ordenes
- `praat_manual::ayuda::de ("HELP__AffineTransform_help")` da `Pagina ("AffineTransform")` o `Busqueda` (`Melder_search`: `HELP_SearchManual_Fon` y `HELP_SearchManual_Picture`).
- `ayuda::deFormulario` da la página del botón «Help» de una orden FORM.
- De las 131 filas de cobertura con «HELP», `HELP_SaveManualToHtmlFolder` no es de ayuda: es `ManPages_toHtml::ManPages_writeAllToHtmlDir` con el manual entero. Lo mismo, con las páginas elegidas, `PRAAT_ManPages_saveToHtmlFolder`.
- Por lotes, Praat escribe el error «Cannot view manual from batch.» en una orden HELP y el guion sigue; «Go to manual page...» y «Search manual» sí lo paran, con «Cannot view a manual from batch.».

## Fallos de Praat 7.0.04 que se conservan
- Siete órdenes HELP abren páginas que no existen: ComplexSpectrogram_help, Diagonalizer, ERPTier, IntervalTier, LineSpectralFrequencies, TextTier y Transition.
- Hay títulos repetidos (una de las dos páginas no se puede abrir por su nombre). El orden entre ellas sale de `std::sort` de libc++ (`praat_numeros::std_sort`): con él, «Table: Get median absolute deviation...» sale igual que en docs/manual.
- Un archivo .man enlazado que empieza por comillas se lee como cuaderno.
- Al imprimir, los dibujos de los trozos no salen.

## HTML frente a docs/manual (Praat 7.0.04, hecho en otra máquina)
Con los trozos ejecutados por ../ordenes, 1941 de 1953 archivos iguales (sin contar los saltos de línea, que en Windows son «\r\n»). Los otros 12 cambian en lo que escriben los trozos: reloj y fechas (7), azar, últimas cifras (energy integration continuity test, Scripting 6.2), Scripting 6.5 y blind source separation, que necesita la síntesis de espeak. 202 de los 203 PNG, todos del mismo tamaño; falta el de blind source separation.
Cuatro HTML de docs/manual no tienen página en la fuente ni en Praat.exe: son restos de versiones anteriores.

## Repetir las pruebas
`python generar/genera.py --comprueba`, `python generar/cuenta.py`, `cargo test --release`, `cargo build --release --examples`; después `examples/vuelca` (titulos, trozos, ayudas), `examples/html`, `pruebas/titulos.py`, `pruebas/trozos.py` y `pruebas/leer.py`.
