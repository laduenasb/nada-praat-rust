// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, Praat};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Dialogos { salida: RefCell<String>, manual: bool }
impl Anfitrion for Dialogos {
    fn escribe_info(&self, s: &str) { self.salida.borrow_mut().push_str(s) }
    fn aviso(&self, _: &str) {}
    fn efectos_permitidos(&self) -> bool { !self.manual }
    fn elige_lectura(&self, titulo: &str) -> String {
        assert_eq!(titulo, "Abrir");
        "música.wav".into()
    }
    fn elige_escritura(&self, titulo: &str, nombre: &str) -> String {
        assert_eq!((titulo, nombre), ("Guardar", "prueba.txt"));
        String::new() // cancelado
    }
    fn elige_carpeta(&self, titulo: &str) -> String { format!("/{titulo}") }
}

#[test]
fn nombres_y_cancelacion() {
    let d = Rc::new(Dialogos::default());
    let mut p = Praat::new(d.clone());
    p.praat_executeScriptFromText(r#"a$ = chooseReadFile$("Abrir")
b$ = chooseWriteFile$("Guardar", "prueba.txt")
c$ = chooseFolder$("uno")
d$ = chooseDirectory$("dos")
writeInfoLine: a$, "|", b$, "|", c$, "|", d$
"#).unwrap();
    assert_eq!(&*d.salida.borrow(), "música.wav||/uno|/dos\n");
}

#[test]
fn rechaza_antes_del_dialogo() {
    for (manual, expr, aviso) in [
        (true, r#"chooseReadFile$("Prohibido")"#, "not available inside manuals"),
        (false, "chooseFolder$(3)", "should be a string"),
        (false, r#"chooseWriteFile$("Guardar")"#, "requires 2 arguments"),
    ] {
        let mut p = Praat::new(Rc::new(Dialogos { manual, ..Default::default() }));
        let r = p.praat_executeScriptFromText(&format!("a$ = {expr}\n")).unwrap_err();
        assert!(format!("{r:?}").contains(aviso), "{r:?}");
    }
}
