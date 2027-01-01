// SPDX-License-Identifier: GPL-3.0-or-later
use praat_melder::abcio::BinOut;
use praat_objetos::{
    clases::{FormantPath, IntervalTier},
    data::{read_from_binary, read_from_text},
    thing::Data,
};

fn comprueba(objeto: &dyn Data) {
    let objeto = objeto.as_any().downcast_ref::<FormantPath>().unwrap();
    assert!(objeto.dummyPath.is_empty());
    let rejilla = objeto.path.as_ref().unwrap();
    assert_eq!((rejilla.xmin, rejilla.xmax), (2.0, 3.0));
    let tiers = &rejilla.tiers.as_ref().unwrap().items;
    assert_eq!(tiers.len(), 1);
    let tier = tiers[0].as_any().downcast_ref::<IntervalTier>().unwrap();
    assert_eq!(tier.name.as_deref(), Some("path"));
    let intervalos: Vec<_> = tier.intervals.at.iter()
        .map(|i| (i.xmin, i.xmax, i.text.as_deref().unwrap()))
        .collect();
    assert_eq!(intervalos, [(2.0, 2.5, "1"), (2.5, 2.75, "2"), (2.75, 3.0, "1")]);
}

#[test]
fn lee_el_vector_antiguo_en_texto_y_binario() {
    let texto = b"File type = \"ooTextFile\"\nObject class = \"FormantPath\"\n\n2\n3\n4\n0.25\n2.125\n0\n1\n1\n2\n1\n";
    comprueba(&*read_from_text(texto).unwrap());

    let mut binario = BinOut { data: b"ooBinaryFile".to_vec() };
    binario.w8(&Some("FormantPath".into()));
    binario.r64(2.0);
    binario.r64(3.0);
    binario.integer32(4).unwrap();
    binario.r64(0.25);
    binario.r64(2.125);
    for entero in [0, 1, 1, 2, 1] {
        binario.integer32(entero).unwrap();
    }
    comprueba(&*read_from_binary(&binario.data).unwrap());
}
