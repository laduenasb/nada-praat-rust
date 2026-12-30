# Objetos de Praat en Rust

Generado por `genera.py`; no editar.

- Clases de datos: 235 (de ellas, 131 con `_def.h` propio) y 48 estructuras; 99 enumeraciones.
- Clases que Praat reconoce al abrir un archivo: 163; aquí 161.

## Falta

| Clase | Motivo |
|---|---|
| AntiResonator | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| CommandHistory | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| ConstantGainResonator | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| DoublyLinkedNode | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| Filter | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| HMMBaumWelch | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| HyperLink | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| InterpreterVariable | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| LongSound | tiene datos propios fuera de su `_def.h`; se traduce con su módulo (Praat la lee por su nombre) |
| ManPages | lectura de texto por nombre mediante praat-manual, también dentro de Collection antigua y moderna. Se probó ManPages al final de la colección, ya que su cuerpo llega hasta el final del texto. Escritura y lectura binaria sin acreditar. |
| Notebook | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| Resonator | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| Script | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| StoredData | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| Trajectory | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| TrajectoryPoint | tiene datos propios fuera de su `_def.h`; se traduce con su módulo |
| SpeechSynthesizer | falta traducir `SpeechSynthesizer_checkAndRepairLanguageAndVoiceNames`, que se usa al leer |
| FormantPath | falta traducir `FormantPath_to_TextGrid_version0`, que se usa al leer |

## Métodos escritos a mano en Praat y traducidos a mano

- Autosegment: copy, equal
- Categories: write_text, read_text
- FormantModelerList: write_binary, read_binary
- FormantModelerListDrawingSpecification: write_binary, read_binary
- Matrix: read_text
- OTGrammar: write_text, read_text
- OTMulti: write_text, read_text
- ParamCurve: write_text, read_text, write_binary, read_binary
- Permutation: read_text
- Polygon: write_text, read_text
- TableOfReal: write_text, read_text
- Transition: write_text
- WordList: read_binary

## Rarezas conservadas

- `dwtools/Categories_def.h` no lo usa ningún archivo de Praat.
- `dwtools/MultiSampled_def.h` no lo usa ningún archivo de Praat.
