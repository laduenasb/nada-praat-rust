// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, Praat};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Info(RefCell<String>);

impl Anfitrion for Info {
    fn escribe_info(&self, texto: &str) {
        self.0.borrow_mut().push_str(texto);
    }
    fn aviso(&self, _: &str) {}
}

#[test]
fn matrices_sin_celdas_no_escriben_separadores() {
    let info = Rc::new(Info::default());
    let mut praat = Praat::new(info.clone());
    praat.praat_executeScriptFromText(r#"
sinColumnas## = zero## (3, 0)
sinFilas## = zero## (0, 3)
assert fixed$ (sinColumnas##, 2) = ""
assert fixed$ (sinFilas##, 2) = ""
writeInfoLine: "[", fixed$ (sinColumnas##, 2), "|", fixed$ (sinFilas##, 2), "]"
appendInfoLine: "La escritura directa separa filas [", sinColumnas##, "]"
"#).unwrap();
    assert_eq!(&*info.0.borrow(), "[|]\nLa escritura directa separa filas [\n\n]\n");
}

#[test]
fn matrices_con_celdas_conservan_separadores_y_precision() {
    let info = Rc::new(Info::default());
    let mut praat = Praat::new(info.clone());
    praat.praat_executeScriptFromText(r#"
m## = {{1, 2.5}, {3, 4}}
writeInfoLine: m##, "|", fixed$ (m##, 2)
"#).unwrap();
    assert_eq!(&*info.0.borrow(), "1 2.5\n3 4|1.00 2.50\n3.00 4.00\n");
}
