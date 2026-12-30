// SPDX-License-Identifier: GPL-3.0-or-later
use praat_melder::readtext::{InputEncoding, Melder_getInputEncoding, Melder_setInputEncoding};
use praat_objetos::{clases::Strings, data::read_from_text};

#[test]
fn leer_objeto_aplica_la_codificacion_de_entrada() {
    let fixture = b"File type = \"ooTextFile\"\nObject class = \"Strings\"\n\n1\n\"\x80\"\n";
    let anterior = Melder_getInputEncoding();
    Melder_setInputEncoding(InputEncoding::Utf8);
    let estricto = read_from_text(fixture);
    Melder_setInputEncoding(InputEncoding::MacRoman);
    let macroman = read_from_text(fixture);
    Melder_setInputEncoding(anterior);

    assert!(estricto.unwrap_err().0.contains("Text is not valid UTF-8"));
    let objeto = macroman.unwrap();
    let cadenas = objeto.as_any().downcast_ref::<Strings>().unwrap();
    assert_eq!(cadenas.strings[0].as_deref(), Some("Ä"));
}
