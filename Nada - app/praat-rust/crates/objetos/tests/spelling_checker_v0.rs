// SPDX-License-Identifier: GPL-3.0-or-later
use praat_melder::abcio::BinOut;
use praat_objetos::{
    clases::{SimpleString, SpellingChecker},
    data::{read_from_binary, read_from_text},
    thing::Data,
};

const ANTIGUAS: &str = "zoo\ncaf\\e'\ncaf\\e'\n";

fn comprueba(objeto: &dyn Data, palabras: &str) {
    let objeto = objeto.as_any().downcast_ref::<SpellingChecker>().unwrap();
    let lista = objeto.wordList.as_ref().unwrap();
    assert_eq!(lista.string.as_deref(), Some(palabras));
    assert_eq!(lista.length, palabras.chars().count() as i64);
    let diccionario = objeto.userDictionary.as_ref().unwrap();
    assert_eq!(diccionario.items.len(), 1);
    let entrada = diccionario.items[0].as_any().downcast_ref::<SimpleString>().unwrap();
    assert_eq!(entrada.string.as_deref(), Some("extra"));
}

fn texto(clase: &str, palabras: &str) -> String {
    format!(
        "File type = \"ooTextFile\"\nObject class = \"{clase}\"\n\n\
         \"\"\n<false>\n\"\"\n<false>\n<false>\n\"\"\n<false>\n<false>\n<false>\n\
         \"\"\n\"\"\n\"\"\n<exists>\n\"{palabras}\"\n1\n\"extra\"\n"
    )
}

fn binario(clase: &str, escribe_lista: impl FnOnce(&mut BinOut)) -> Vec<u8> {
    let mut f = BinOut { data: b"ooBinaryFile".to_vec() };
    f.w8(&Some(clase.into()));
    f.w16(&None);
    f.bool8(false);
    f.w16(&None);
    f.bool8(false);
    f.bool8(false);
    f.w16(&None);
    f.bool8(false);
    f.bool8(false);
    f.bool8(false);
    for _ in 0..3 {
        f.w16(&None);
    }
    f.bool8(true);
    escribe_lista(&mut f);
    f.i32(1);
    f.w16(&Some("extra".into()));
    f.data
}

#[test]
fn convierte_los_trigrafos_al_leer_la_version_cero() {
    let txt = texto("SpellingChecker", ANTIGUAS);
    comprueba(&*read_from_text(txt.as_bytes()).unwrap(), "café\nzoo\n");

    let bin = binario("SpellingChecker", |f| {
        f.i32(ANTIGUAS.len() as i64);
        // La segunda palabra comparte cero caracteres y la tercera comparte seis.
        f.data.extend(b"zoo\x80caf\\e'\x86");
    });
    comprueba(&*read_from_binary(&bin).unwrap(), "café\nzoo\n");
}

#[test]
fn conserva_los_trigrafos_literales_en_la_version_uno() {
    let txt = texto("SpellingChecker 1", ANTIGUAS);
    comprueba(&*read_from_text(txt.as_bytes()).unwrap(), "caf\\e'\nzoo\n");

    let bin = binario("SpellingChecker 1", |f| f.w32(&Some(ANTIGUAS.into())));
    comprueba(&*read_from_binary(&bin).unwrap(), "caf\\e'\nzoo\n");
}
