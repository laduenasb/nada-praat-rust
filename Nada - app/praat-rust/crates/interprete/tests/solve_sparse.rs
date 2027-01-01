// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, Praat};
use std::rc::Rc;

struct SinVentana;

impl Anfitrion for SinVentana {
    fn escribe_info(&self, _: &str) {}
    fn aviso(&self, _: &str) {}
}

#[test]
fn comprueba_las_dimensiones_antes_de_redondear_las_opciones() {
    let mut praat = Praat::new(Rc::new(SinVentana));
    praat.praat_executeScriptFromText(r#"
d## = {{1, 2, 3}, {4, 5, 6}}
asserterror The number of rows in the matrix should equal the size of the vector.
x# = solveSparse# (d##, {1}, {0, 0}, undefined, 5, 0.001, 0)
asserterror The number of columns in the matrix should equal the size of start vector.
x# = solveSparse# (d##, {1, 2}, {0, 0}, undefined, 5, 0.001, 0)
asserterror When rounding the real value --undefined--, the result cannot be represented in an integer.
x# = solveSparse# (d##, {1, 2}, {0, 0, 0}, undefined, 5, 0.001, 0)
"#).unwrap();
}
