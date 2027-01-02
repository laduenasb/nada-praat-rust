# Encargo: traducir las funciones de Praat que faltan

Meta: todo Praat 7.0.04 en Rust **tal cual**, con su arquitectura y sin dejar nada fuera. No se mejora ni se rediseña nada: las ideas van a `MEJORAS.md`. Responde y comenta en español.

- Original: `Laboratorio/praat-fuente/` (solo lectura). Praat para comparar: `Praat.exe`, en la raíz del proyecto.
- Traducción: `Nada - app/praat-rust/crates/`. Lee `ARQUITECTURA.md` y el `PENDIENTE.md` del crate antes de tocarlo.
- Lista de tu paquete, desde `Nada - app/praat-rust`: `python -B -X utf8 cobertura/funciones.py -v <paquete>` (archivo:línea, función, líneas, estado por nombre).

## Qué hacer con cada función de la lista
1. Busca si su comportamiento ya está en el Rust con otro nombre o dentro de otra función. **Lee los dos códigos** y compáralos entero contra entero, también errores, límites y casos raros. Si es lo mismo, apunta `equivale` y dónde. Si falta una parte, tradúcela.
2. Si no está, tradúcela con el mismo nombre en el módulo que corresponde a su archivo de C++, con la misma lógica y los mismos mensajes, y conéctala a quien la llama en el original. Si en el original no la llama nadie, se traduce igual, con una prueba pequeña.
3. Solo `plataforma` si está dentro de un `#if` de macOS, Linux o PulseAudio que en Windows no se compila. Comprueba el `#if`, no lo supongas.
4. Si no puedes, `pendiente` y el motivo exacto. Es una respuesta válida. Un `equivale` que no has leído, no.

Apúntalo en `cobertura/funciones/<paquete>.tsv`, con tabuladores y esta cabecera: `archivo	función	estado	dónde	nota`. `archivo` sin número de línea; `función`, igual que la da la lista; `dónde`, `crate/src/archivo.rs::nombre`; estado: `traducida`, `equivale`, `plataforma` o `pendiente`. Las sobrecargas de un mismo nombre comparten fila: solo vale si están todas. Nada de funciones vacías, `todo!()` ni funciones que solo existan para que suba el recuento.

Las matrices y vectores de Praat cuentan desde 1. Un resultado extraño de Praat se imita y se comenta; donde Praat se cierra o lee memoria ajena, se da un error normal. Si encuentras un fallo en el Rust que ya había, corrígelo si es de tu paquete; si no, avisa.

## Comprobar
Cada función nueva necesita una prueba de verdad: el mismo guion en Praat.exe (`--run --utf8 --no-pref-files`) y en praat-rust con la misma salida y errores, o, si ningún guion llega a ella, una prueba de Rust con valores sacados a mano del C++. Al acabar, pasa también las pruebas que ya había en los crates tocados. Di qué probaste y qué no; lo que solo compila se dice así.

En Bash, en cada llamada, desde `Nada - app/praat-rust`:

    export PYTHONUTF8=1; . herramientas/rs.sh; export CARGO_TARGET_DIR=<la tuya> CARGO_BUILD_JOBS=3 NADA_SIN_AUDIO=1

- `rs.sh` pone el tope de memoria. **Obligatorio** en toda llamada que compile o lance Praat o praat-rust: una prueba sin tope llenó la RAM y cerró los programas de la persona. Si dice «SIN TOPE DE MEMORIA», para.
- Compila y prueba siempre a través de `python -B "$RAIZ/herramientas/turno.py" cargo …` (RAIZ = ruta absoluta de praat-rust): deja pasar dos tareas pesadas a la vez entre los cuatro agentes. Siempre `--release --offline`. Mientras escribes, `cargo check`.
- No hay compilador de C.

## Límites
- Otros tres agentes escriben a la vez en el mismo árbol. Toca solo los archivos de tu paquete. Si necesitas cambiar uno compartido (`lib.rs`, `mod.rs`, `Cargo.toml`), que sea una edición pequeña con Edit, sin reescribir el archivo. Si no compila por algo ajeno, espera un par de minutos y vuelve a probar; no arregles ni deshagas lo de otro.
- Git: solo leer (`status`, `diff`, `log`, `show`). Nada de commit, add, stash, checkout, restore, reset ni push. Los commits los hace quien coordina.
- No descargues nada. No abras el instalador, la biblioteca personal, el micrófono, los altavoces ni el portapapeles. No uses `--FULL-TRUST` ni `--trust` con Praat.exe. No guardes archivos con Praat.exe.
- Pruebas temporales en `D:/Nada-pruebas/<paquete>-funciones/`. Borra solo carpetas concretas que hayas creado tú, sin comodines. Cierra solo procesos que hayas lanzado tú, por su número.
- Conserva avisos GPL y LGPL y autores. Antes de terminar, `python herramientas/lf.py <archivos tocados>`.
- Órdenes de menos de dos minutos; las lentas, a trozos.

## Informe final
Corto: cuántas funciones en cada estado, las traducidas de verdad con su archivo, qué pruebas pasaron con sus cifras, qué fallos encontraste y qué queda. Si llevas mucho contexto gastado, para en un punto que compile y dilo: seguirá otro.
