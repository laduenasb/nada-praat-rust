# Praat completo en Rust: arquitectura

Objetivo del usuario (26 de diciembre de 2026): traducir **todo** Praat 7.0.04 a Rust tal cual, con su arquitectura. Las mejoras vienen después. No se descarta ninguna parte por parecer poco útil.

## Capas, en el orden en que Praat las enlaza

| Carpeta de Praat | Destino | Contenido |
|---|---|---|
| melder | crates/melder | texto, números, errores, archivos, audio, funciones numéricas básicas |
| sys (oo, Thing, Data, Collection) y todos los *_def.h | crates/objetos | clases, copia, comparación, lectura y escritura de texto y binario |
| sys (Formula, Interpreter) | crates/interprete | lenguaje de scripts y fórmulas |
| sys (praat, praat_actions, praat_menuCommands, praat_script) | crates/ordenes | lista de objetos, selección y registro de órdenes |
| sys (Graphics, Gui, Editor, ManPages) | por crear | dibujo, ventanas, editores, manual |
| dwsys, stat, fon, foned, dwtools, LPC, EEG, gram, FFNet, artsynth, sensors, kar | src/ hoy; un módulo por carpeta al integrarse | algoritmos y órdenes |
| external | bibliotecas de Rust equivalentes o traducción, decidido una a una y anotado | FFT, LAPACK, GLPK, GSL, FLAC, MP3, Opus, Vorbis, eSpeak, Whisper… |

Estado: `melder` tiene números, errores, texto y binario; `numeros`, las funciones numéricas, de azar y de texto; `objetos`, las clases de datos; `interprete`, fórmulas y scripts. `ordenes` (lista de objetos y órdenes) y `algoritmos` (dwsys, dwtools, LPC, gram, FFNet, artsynth) están en marcha. Lo que falta de cada caja está en su PENDIENTE.md. La primera compilación de `interprete` necesita `numeros`.

## Reglas

1. Fiel primero: mismo algoritmo, mismos valores iniciales, mismos mensajes. Las particularidades y los fallos de Praat se conservan y se anotan. Las mejoras se proponen en MEJORAS.md y no se aplican todavía.
2. Cada archivo nombra su fuente y autores, y conserva GPL-3.0-or-later.
3. Nada cuenta como traducido hasta que una prueba lo compara con Praat.exe o ejecuta un script oficial de praat-fuente/test.
4. La cobertura se genera con `python cobertura/cobertura.py`. No se escribe a mano.
5. Si algo no se puede reproducir (azar entre hilos, 80 bits), se dice y se mide.
