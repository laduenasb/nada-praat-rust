// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::{Anfitrion, Argumentos}, ejecucion::Stackel, IntRef, Praat};
use praat_melder::{throw, R};
use std::{cell::{Cell, RefCell}, rc::Rc};

#[derive(Default)]
struct Editores {
    salida: RefCell<String>,
    ordenes: RefCell<Vec<usize>>,
    cerrado: Cell<Option<usize>>,
    manual: bool,
}

impl Anfitrion for Editores {
    fn escribe_info(&self, s: &str) { self.salida.borrow_mut().push_str(s) }
    fn aviso(&self, _: &str) {}
    fn efectos_permitidos(&self) -> bool { !self.manual }
    fn busca_editor_por_nombre(&self, nombre: &str) -> Option<usize> {
        match nombre { "Sound primero" => Some(41), "Sound segundo" => Some(42), _ => None }
    }
    fn busca_editor_por_id(&self, id: i64) -> Option<usize> {
        (id == 7).then_some(42)
    }
    fn editor_vigente(&self, editor: usize) -> bool {
        self.cerrado.get() != Some(editor)
    }
    fn ejecuta_orden_de_editor(&self, p: &mut Praat, _: &IntRef, editor: usize, orden: &str, args: Argumentos) -> R<()> {
        match (orden, args) {
            ("Marca" | "Cierra" | "Informa", Argumentos::Texto("")) => {}
            ("Informa", Argumentos::Lista([])) => {}
            ("Marca...", Argumentos::Lista([Stackel::Numero(x)])) => assert_eq!(*x, 5.0),
            ("Marca...", Argumentos::Texto("tres")) => {}
            _ => return throw("Command not available in SoundEditor."),
        }
        self.ordenes.borrow_mut().push(editor);
        if orden == "Cierra" { self.cerrado.set(Some(editor)); }
        if orden == "Informa" {
            p.MelderInfo_open();
            p.MelderInfo_write("12");
        }
        Ok(())
    }
    fn praat_doMenuCommand(&self, _: &mut Praat, orden: &str, _: Argumentos) -> R<bool> {
        if orden != "Marca" { return Ok(false); }
        self.ordenes.borrow_mut().push(0);
        Ok(true)
    }
    fn lee_archivo(&self, ruta: &str) -> R<Vec<u8>> {
        assert!(ruta.ends_with("hijo.praat"));
        Ok(b"Marca\nendeditor\nMarca\nassert editor() = 1\nMarca\neditor Sound primero\nMarca\n".to_vec())
    }
}

#[test]
fn cambia_y_restaura_el_editor_del_guion() {
    let a = Rc::new(Editores::default());
    let mut p = Praat::new(a.clone());
    p.praat_executeScriptFromText_en_editor(r#"Marca
editor Sound segundo
Marca: 5
Marca... tres
assert do("Informa") = 12
assert do$("Informa") = "12"
endeditor
Marca
assert editor() = 1
Marca
assert editor(7.1) = 1
Marca
editor
Marca
endeditor
"#, 41).unwrap();
    p.praat_executeScriptFromText("Marca\n").unwrap();
    assert_eq!(*a.ordenes.borrow(), [41, 42, 42, 42, 42, 0, 41, 42, 41, 0]);
    assert!(a.salida.borrow().is_empty());
}

#[test]
fn guion_llamado_hereda_el_destino_pero_tiene_su_propio_contexto() {
    let a = Rc::new(Editores::default());
    let mut p = Praat::new(a.clone());
    p.praat_executeScriptFromText("editor Sound segundo\nrunScript: \"hijo.praat\"\nMarca\n").unwrap();
    assert_eq!(*a.ordenes.borrow(), [42, 0, 42, 41, 42]);
}

#[test]
fn al_cerrar_el_editor_el_guion_puede_volver_a_objetos() {
    let a = Rc::new(Editores::default());
    let mut p = Praat::new(a.clone());
    p.praat_executeScriptFromText_en_editor("Cierra\nMarca\neditor Sound segundo\nMarca\neditor\nMarca\n", 41).unwrap();
    assert_eq!(*a.ordenes.borrow(), [41, 0, 42, 0]);
}

#[test]
fn errores_de_busqueda_y_despacho() {
    for (guion, error) in [
        ("editor\n", "The script command “editor” requires an argument"),
        ("assert editor() = 1\n", "The function “editor” requires an argument"),
        ("assert editor(1, 2) = 1\n", "requires 0 or 1 arguments, not 2."),
        ("assert editor({1, 2}) = 1\n", "requires a numeric or string argument"),
        ("assert editor(\"  Falta\") = 1\n", "Editor \"Falta\" does not exist."),
        ("editor(8)\n", "Editor 8 does not exist."),
        ("editor Sound segundo\nNo disponible\n", "Command not available in SoundEditor."),
    ] {
        let mut p = Praat::new(Rc::new(Editores::default()));
        let e = p.praat_executeScriptFromText(guion).unwrap_err();
        assert!(e.0.contains(error), "{guion}: {e:?}");
    }

    for orden in ["editor Sound segundo", "endeditor"] {
        let mut p = Praat::new(Rc::new(Editores { manual: true, ..Default::default() }));
        let e = p.praat_executeScriptFromText(orden).unwrap_err();
        assert!(e.0.contains("not available inside manuals"), "{e:?}");
    }
}
