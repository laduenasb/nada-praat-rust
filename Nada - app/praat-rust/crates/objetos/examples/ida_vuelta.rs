//! ida_vuelta [--salida CARPETA] archivo…: lee cada objeto, lo escribe en texto, texto corto y binario, lo vuelve a leer y compara.
use praat_melder::writefile::OutputEncoding::Utf8;
use praat_objetos::{data::*, thing::*};
use std::path::Path;
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let out = if args.first().is_some_and(|a| a == "--salida") { args.remove(0); Some(args.remove(0)) } else { None };
    for a in args {
        let path = Path::new(&a);
        let file = path.file_name().unwrap().to_string_lossy();
        let me = match read_from_file(path) { Ok(x) => x, Err(e) => { println!("{file}\tERROR\t{}", e.0.replace('\n', " | ")); continue; } };
        let mut result = Vec::new();
        for (i, kind) in ["text", "short", "binary"].into_iter().enumerate() {
            let r = (|| {
                let bytes = if i < 2 { write_to_text(&*me, i == 0, Utf8, true)? } else { write_to_binary(&*me)? };
                if let Some(o) = &out { std::fs::write(Path::new(o).join(format!("{file}.{kind}")), &bytes).unwrap(); }
                let again = if i < 2 { read_from_text(&bytes)? } else { read_from_binary(&bytes)? };
                let twice = if i < 2 { write_to_text(&*again, i == 0, Utf8, true)? } else { write_to_binary(&*again)? };
                Ok::<_, praat_melder::MelderError>(twice == bytes)
            })();
            result.push(match r { Ok(true) => format!("{kind}: estable"), Ok(false) => format!("{kind}: CAMBIA"), Err(e) => format!("{kind}: {}", e.0.replace('\n', " | ")) });
        }
        let notes = take_notes();
        println!("{file}\t{}\t{}{}", me.class_info().name, result.join("; "), if notes.is_empty() { String::new() } else { format!(" (pendiente: {})", notes[0]) });
    }
}
