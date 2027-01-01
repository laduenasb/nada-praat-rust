// SPDX-License-Identifier: GPL-3.0-or-later
use praat_objetos::{
    clases::Strings,
    data::{read_from_binary, read_from_text},
    thing::{Collection, Data},
};

fn comprueba(objeto: &dyn Data, nombres: &[Option<&str>]) {
    let coleccion = objeto.as_any().downcast_ref::<Collection>().unwrap();
    assert_eq!(coleccion.items.len(), nombres.len());
    for (elemento, nombre) in coleccion.items.iter().zip(nombres) {
        let strings = elemento.as_any().downcast_ref::<Strings>().unwrap();
        assert_eq!(strings.name.as_deref(), *nombre);
        assert_eq!(strings.strings, [Some(String::from("contenido"))]);
    }
}

#[test]
fn lee_el_nombre_de_texto_a_partir_del_campo_name() {
    let texto = "CollectionTextFile\n2\n\
                 Object 1:classStrings name  té Strings name\n1\n\"contenido\"\n\
                 Object 2: class Strings\n1\n\"contenido\"\n";
    let datos = read_from_text(texto.as_bytes()).unwrap();
    comprueba(&*datos, &[Some(" té Strings name"), None]);
}

#[test]
fn lee_el_nombre_binario_en_utf8_y_admite_un_elemento_sin_nombre() {
    let mut binario = b"CollectionBinaryFile\x00\x00\x00\x02".to_vec();
    binario.extend("Strings té東京 ".as_bytes());
    binario.extend(b"\x00\x00\x00\x01\x00\x09contenido");
    binario.extend(b"Strings ? \x00\x00\x00\x01\x00\x09contenido");
    let datos = read_from_binary(&binario).unwrap();
    comprueba(&*datos, &[Some("té東京"), None]);
}
