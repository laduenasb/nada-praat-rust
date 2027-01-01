# praat-audio, Praat 7.0.04

## FLAC en memoria, enero de 2027

StreamDecoder::read_metadata recorre STREAMINFO, PADDING, APPLICATION, SEEKTABLE, VORBIS_COMMENT, CUESHEET, PICTURE y bloques desconocidos. Devuelve el desplazamiento del audio. process_with_md5 verifica el PCM completo cuando la cabecera incluye una suma distinta de cero. Es una función opcional del decodificador. Las rutas de Sound y LongSound siguen sin activar la comprobación. La tabla de búsqueda se puede consultar, aunque LongSound todavía construye su índice recorriendo las cabeceras.

Pasaron cinco pruebas en tests/flac_metadata.rs, con sumas válidas, ausentes e incorrectas, 18 combinaciones de canales y bits, bloques truncados, pistas e índices. pruebas/metadatos_flac.py cotejó 160 muestras de diez archivos contra Praat por la vía normal. Las pruebas pcm, pred y rotos de compara.py dieron 13 265 muestras iguales en 243 archivos y diez errores coincidentes. Estos cotejos no comprueban los callbacks de metadatos ni la suma opcional del decodificador original. Siguen pendientes la lectura incremental y el comportamiento completo ante daños.

Comprobado con cargo build --release --offline --examples y python pruebas/compara.py PARTE (pcm, pred, rotos por separado, resultados en D:/Nada-pruebas/astra-audio/PARTE). PCM 74 archivos, 3409 muestras. Predictores 148 archivos, 9472 muestras. Rotos y extremos 21 archivos, 384 muestras, 10 errores iguales, ningún cierre. Se comparan avisos y mensajes del lector sin el contexto posterior del intérprete. El retorno Windows 0xffffffff con Error normal es -1.

read_flac_file devuelve Audio.channels por canal, info y avisos por callback. Pendiente en flac_stream_decoder.c (FLAC__stream_decoder_process_until_end_of_stream, read_metadata_, frame_sync_, read_frame_) el búfer de E/S incremental, recuperación exacta al cruzar 8192 bytes, metadatos distintos de STREAMINFO, MD5 opcional, búsqueda absoluta y callbacks de LongSound. En flac_bitreader.c, flac_fixed.c y flac_lpc.c faltan las variantes optimizadas por CPU y replicar desbordamientos de señales malformadas. flac_metadata_iterators.c y flac_metadata_object.c no portados. La ruta Sound en memoria aborta por exceso de muestras o falta de canales y limita la reserva a 2^27 valores, para evitar escritura fuera del búfer y agotar memoria. No se ha comparado esa protección.
Codificador FLAC en memoria (flac::StreamEncoder y write_float_flac) con nivel 5, bloques de 4096, predicción fija y LPC, Rice, estéreo y MD5. Partes modelos, bloques, tasas y float de compara.py, 77 archivos y 95548 muestras al releerlos en Praat, 77 MD5 contra hashlib. No comparar esto con identidad de archivos comprimidos. Falta verificar decisiones de compresión y bytes contra una exportación autorizada. En flac_stream_encoder.c faltan init_FILE, callbacks, verify, hilos, niveles ajenos al predeterminado y confirmar apply_apodization_, precisión SIMD, casos límite de process_subframe_ y parámetros Rice. En flac_bitwriter.c y flac_stream_encoder_framing.c faltan las ramas de metadatos de usuario. En MelderFile_writeFloatToAudio se devuelve el número recortado, falta emitir el aviso con nombre de archivo.
Faltan external/mp3 (decodificador), external/vorbis y external/opusfile (Sound_readFromOggVorbisFile y OggOpus), melder/melder_audiofiles.cpp (MelderFile_checkSoundFile, Melder_readAudioToFloat, escritura, Polyphone y Shorten), fon/LongSound.cpp (apertura, lectura, extracción y escritura sin reproducción ni ventana), fon/Sound_files.cpp y lectores dependientes en dwtools. Sí se usa external/lame (lame_init, lame_init_params, lame_encode_buffer_ieee_double, lame_encode_flush) en dwtools/Sound_extensions.cpp, Sound_saveAsMP3File y Sound_saveAsMP3File_VBR. Queda pendiente.

Integración para Claude. Añadir praat-audio como dependencia de ordenes. archivos.rs::sonido reconoce fLaC y llama a audio.rs::Sound_readFromSoundFile. Despachar ahí antes de interpretar PCM y copiar los canales a Sound.z desde el índice 1. Conservar allí WAV, AIFF, NeXT/Sun, NIST y tablas A/µ. lectores.rs se ocupa de tablas y matrices. No crear dependencia inversa. ../melder no contiene PENDIENTE.md en esta copia.

## MPEG
python -B pruebas/mp3.py compara sólo canales, frecuencia y número de muestras. 60 iguales (4 MP3 locales y 56 sintéticos), un error igual al cambiar canales. mp3f_analyze y mad_header_decode usan cortes en memoria. Falta reproducir mp3f_mad_input de 8192 bytes, anc_ptr para Xing tras datos de audio y recuperación de sincronía, ampliar pruebas de free_bitrate, mp3f_seek y posiciones de índice. Sin dos cuadros válidos ni Xing se devuelve error en vez de arriesgar una división por cero. compara.py capa1 y capa2 comprueban la lectura síncrona de MPEG I y II, 12 archivos y 18220 muestras de capa I, 12 y 79660 de capa II, todas iguales. Falta ampliar CRC de capas I y II, errores recuperables de mad_decoder_run, lecturas parciales de mp3f_read y conversión a short. mad_synth.c usa synth_full, no se ha traducido synth_half. mad_timer.c, mad_version.c y ejecución asíncrona sin uso en este camino.

mad_layer_III en src/mp3/mad_layer3.rs, mad_transform.rs y tablas de libMAD. cargo build --release --offline --examples y python -B pruebas/capa3.py NOMBRE. Muestras idénticas bit a bit en bhairav (599567), kamod (547727), malkauns (619151), yaman (660623). python -B pruebas/estereo.py V para V=3,2,0 da 65 archivos iguales por parte (538526, 228638 y 228638 muestras). Incluye III_stereo, LSF, bloques mixtos, CRC válido y roto, tasa libre, basura y corte. Pendiente ampliar la recuperación del depósito de bits y errores en datos malformados. Para integrar MPEG, llamar a read_mp3_file desde ordenes/src/audio.rs al reconocer MP3.

## Ogg Vorbis
cargo build --release --offline --examples y python -B pruebas/vorbis.py local e info por separado. Canales, muestras por canal y frecuencia coinciden en los seis Ogg Vorbis locales. Tras corregir corte188 y crc188, parte pcm con siete lecturas (13345 muestras) y once errores iguales, incluido el aviso de CRC. Parte ejemplo con las 538376 muestras idénticas de dwtest/Example_vorbis_audio.ogg. read_vorbis_file traduce Sound_readFromOggVorbisFile en memoria con límite de 2^27 valores. Integrar desde el reconocedor de ordenes para OggS sin OpusHead. external/vorbis/vorbisfile.cpp ov_open_callbacks y ov_pcm_total usan aquí recorrido secuencial en memoria, quedan búsqueda, encadenamiento complejo, multiplexado, huecos y búfer incremental de ogg_framing.cpp. vorbis_info.cpp _vorbis_unpack_comment valida y salta los textos. vorbis_codebook.cpp limita a 2^24 entradas y valores acumulados, usa búsqueda binaria sin tabla inicial. Parte floor0 con 18 archivos y 1728 muestras no nulas de prueba idénticas, órdenes pares e impares y residuos 0, 1 y 2. Falta ampliar floor0_map_lazy_init y vorbis_lsp_to_curve a más tasas, amplitudes y curvas.

Partes tramo0 a tramo4 de vorbis.py, 122880 muestras idénticas en los cinco Vorbis de Audios. Se comparan 4096 por canal al inicio, centro y final por tamaño de la salida de Info.

## Ogg Opus
python -B pruebas/opus.py info, 8 cabeceras con duración y frecuencia iguales y 22 errores iguales, incluye dwtest/Example_opus_audio.ogg (705496 muestras a 48000 antes del remuestreo y 235165 a 16000 después). Se imita el error de frecuencia de entrada cero al comparar 44100 con 0 en el primer enlace. check_opus_file y opusfile::OpusFile::sound_dimensions calculan las dimensiones finales. read_opus_48000 devuelve PCM antes de remuestrear. examples/opus.rs llama a algoritmos/src/fon.rs::Sound_resample(..., 50), dependencia solo de pruebas. Partes pcm y paquetes, 31867 y 9600 muestras idénticas en 7 y 5 sintéticos, tres errores iguales ya incluidos en info. 
Se han traducido en src/opusfile los caminos de lectura de opus_decode_frame para SILK, CELT e híbrido, las conversiones de canales, la ganancia de cabecera, el solapamiento y las transiciones de modo, la ocultación de pérdidas por período y ruido y la recuperación con ruido de confort. En celt/cwrs.c se calcula la tabla U con su recurrencia. El remuestreo sigue a cargo de algoritmos. Integrar recognize_ogg antes de los demás reconocedores.

Repetir con cargo build --release --offline --examples y python -B pruebas/opus.py PARTE. Cada parte independiente escribe resultados.tsv en D:/Nada-pruebas/astra-audio/opus_PARTE. El cuadro recoge las últimas comparaciones por parte, sin sumar de nuevo las regresiones. Se corrigieron los fallos de redundancia de silk y cortos y el contador de muestras distintas.

| Parte | Archivos iguales | Muestras idénticas | Errores iguales | Distintos | Cierres |
|---|---:|---:|---:|---:|---:|
| ejemplo | 1 | 235165 | 0 | 0 | 0 |
| ganancia | 16 | 84672 | 0 | 0 | 0 |
| silk | 12 | 37440 | 0 | 0 | 0 |
| cortos | 48 | 74880 | 0 | 0 | 0 |
| estereo | 48 | 224640 | 0 | 0 | 0 |
| fundido | 12 | 37440 | 0 | 0 | 0 |
| celt | 48 | 21600 | 0 | 0 | 0 |
| pulsos | 64 | 57600 | 0 | 0 | 0 |
| variados | 48 | 43200 | 0 | 0 | 0 |
| filtro | 48 | 43200 | 0 | 0 | 0 |
| transitorios | 48 | 43200 | 0 | 0 | 0 |
| hibrido | 48 | 69120 | 0 | 0 | 0 |
| dos | 48 | 86400 | 0 | 0 | 0 |
| mezcla | 48 | 43200 | 0 | 0 | 0 |
| duohibrido | 48 | 138240 | 0 | 0 | 0 |
| duplicado | 48 | 86400 | 0 | 0 | 0 |
| cambios | 60 | 259200 | 0 | 0 | 0 |
| perdidas | 48 | 162000 | 0 | 0 | 0 |
| ruido | 32 | 172800 | 0 | 0 | 0 |
| salida | 32 | 184320 | 0 | 0 | 0 |
| plc | 48 | 155520 | 0 | 0 | 0 |
| plcdos | 48 | 311040 | 0 | 0 | 0 |
| entrada | 48 | 203040 | 0 | 0 | 0 |
| plchibrido | 48 | 207360 | 0 | 0 | 0 |
| Total | 997 | 2981677 | 0 | 0 | 0 |

Pendiente en external/opusfile/opusfile.cpp, op_open_file, op_read_float y op_pcm_seek, la búsqueda y la lectura incremental mediante callbacks, los huecos, recortes intermedios, posiciones de gránulo y errores en paquetes defectuosos. En opus/opus_decoder.c opus_decode_frame quedan por contrastar la redundancia híbrida, cambios de tasa y canal y duraciones anómalas. En silk/dec_API.c falta FEC explícito, no solicitado por op_read_float. En celt/celt_decoder.c y silk/decode_core.c falta ampliar pruebas con datos malformados y verificar desbordamientos. En opus_multistream_decoder.c ampliar mapas multicanal. No se han traducido las variantes SIMD ni las funciones del codificador Opus. El límite en read_opus_48000 es de 2^27 valores.

## Polyphone (Claude, 27-12-2026)
Melder_readPolyphoneFile en src/polyphone.rs. `python -B pruebas/polyphone.py`: 50 archivos y 37531 muestras idénticas, 20 errores iguales. Los 12 desplazamientos, los 4 predictores y cambios de tamaño de bloque. Al conectarlo: encoding Melder_SHORTEN (embedded-shorten con otra database_id) da «Cannot unshorten. Write to paul.boersma@uva.nl for more information.» en fon/Sound_files.cpp:86. «Shorten» y «Polyphone» son el mismo lector: Praat no lee otros Shorten.

## LAME (external/lame)
src/lame/tipos.rs y tables.rs: solo estructuras y tablas, sin comparar. Faltan todos los .c con funciones: bitstream, encoder, fft, gain_analysis, id3tag, lame, newmdct, presets, psymodel, quantize, quantize_pvt, reservoir, set_get, takehiro, util, vbrquantize, version y VbrTag.

## LAME: estado del 28 de diciembre

`src/lame/` está completo (psymodel, quantize y vbrquantize los escribió Astra) y compila. `examples/guarda_mp3.rs` crea 240 MP3 sintéticos y `pruebas/guarda_mp3.py` hace que Praat los lea: los 240 tienen los canales, la frecuencia y la forma esperados. ABR y CBR salen con volumen 0,95, que es el de presets.c. La diferencia con el original es la de un formato con pérdida (en ruido y barridos pesa el corte de agudos), y no demuestra que los bytes sean los de Praat: eso exige que Praat escriba MP3 con --FULL-TRUST, sin autorizar.
