// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, pausa::Pausa, Praat};
use praat_melder::{throw, R};
use std::{cell::{Cell, RefCell}, rc::Rc};

#[derive(Default)]
struct Demo {
    salida: RefCell<String>,
    titulo: RefCell<String>,
    mostrado: Cell<bool>,
    pausado: RefCell<Option<Pausa>>,
    entrada: Cell<char>,
}

impl Anfitrion for Demo {
    fn lee_archivo(&self, ruta: &str) -> R<Vec<u8>> {
        assert!(ruta.ends_with("espera.praat"));
        Ok(b"demoWaitForInput()\n".to_vec())
    }
    fn escribe_info(&self, s: &str) { self.salida.borrow_mut().push_str(s) }
    fn aviso(&self, _: &str) {}
    fn demo_titulo(&self, t: &str) -> R<()> {
        self.titulo.replace(t.into());
        Ok(())
    }
    fn demo_muestra(&self) -> R<()> {
        self.mostrado.set(true);
        Ok(())
    }
    fn demo_espera(&self, i: &Pausa) -> R<()> {
        if i.isInSecondPass() {
            i.pon_isInSecondPass(false);
        } else {
            i.haltAll();
            self.pausado.replace(Some(i.clone()));
        }
        Ok(())
    }
    fn demo_sondea(&self, _: &Pausa) -> R<()> {
        self.entrada.set('ñ');
        Ok(())
    }
    fn demo_entrada(&self, teclas: &str) -> R<bool> {
        Ok(teclas.contains(self.entrada.get()))
    }
    fn demo_clic_en(&self, izq: f64, der: f64, abajo: f64, arriba: f64) -> R<bool> {
        assert_eq!((izq, der, abajo, arriba), (1.0, 2.0, 3.0, 4.0));
        Ok(true)
    }
    fn demo_clic(&self) -> R<bool> { Ok(true) }
    fn demo_x(&self) -> R<f64> { Ok(1.25) }
    fn demo_y(&self) -> R<f64> { Ok(3.5) }
    fn demo_tecla_pulsada(&self) -> R<bool> { Ok(self.entrada.get() != '\0') }
    fn demo_tecla(&self) -> R<char> { Ok(self.entrada.get()) }
    fn demo_mayusculas(&self) -> R<bool> { Ok(true) }
    fn demo_comando(&self) -> R<bool> { Ok(false) }
    fn demo_opcion(&self) -> R<bool> { Ok(true) }
}

#[test]
fn la_pausa_reconoce_al_guion_que_llamo_al_hijo() {
    let demo = Rc::new(Demo::default());
    let mut p = Praat::new(demo.clone());
    let padre = p.Interpreter_createFromEnvironment(None).unwrap();
    let otro = p.Interpreter_createFromEnvironment(None).unwrap();
    let texto: Vec<_> = "runScript: \"espera.praat\"\n".chars().collect();
    p.runDown(padre.clone(), &texto).unwrap();
    let pausa = demo.pausado.take().unwrap();
    assert!(!Rc::ptr_eq(&pausa.interprete, &padre));
    assert!(pausa.contiene_interprete(&padre));
    assert!(pausa.contiene_interprete(&pausa.interprete));
    assert!(!pausa.contiene_interprete(&otro));
}

#[test]
fn funciones_y_espera() {
    let demo = Rc::new(Demo::default());
    let mut p = Praat::new(demo.clone());
    p.praat_executeScriptFromText(r#"titulo = demoWindowTitle("Música")
muestra = demoShow()
espera = demoWaitForInput()
sondeo = demoPeekInput()
writeInfoLine: titulo, muestra, espera, sondeo, "|", demoKey$(), "|", demoKeyPressed(), demoInput("xñ"), demoInput("ab"), "|", demoClicked(), demoClickedIn(1, 2, 3, 4), "|", demoX(), ",", demoY(), "|", demoShiftKeyPressed(), demoCommandKeyPressed(), demoOptionKeyPressed()
"#).unwrap();
    assert_eq!(&*demo.titulo.borrow(), "Música");
    assert!(demo.mostrado.get());
    assert_eq!(&*demo.salida.borrow(), "");
    let pausa = demo.pausado.take().expect("demoWaitForInput detiene el guion");
    p.resumeFromTop(&pausa).unwrap();
    assert!(demo.pausado.borrow().is_none());
    assert_eq!(&*demo.salida.borrow(), "1111|ñ|110|11|1.25,3.5|101\n");
}

struct SinVentana;
impl Anfitrion for SinVentana {
    fn escribe_info(&self, _: &str) {}
    fn aviso(&self, _: &str) {}
    fn demo_titulo(&self, _: &str) -> R<()> { throw("Fallo del anfitrión") }
}

#[test]
fn argumentos_y_error_del_anfitrion() {
    for (expr, error) in [
        ("demoWindowTitle()", "requires 1 argument (a title), not 0."),
        ("demoWindowTitle(3)", "should be a string (the title), not a number."),
        ("demoShow(1)", "requires 0 arguments, not 1."),
        ("demoKey$(1)", "The function “demoKey” requires 0 arguments, not 1."),
        ("demoInput(2)", "should be a string (the keys), not a number."),
        (r#"demoClickedIn(1, "x", 3, 4)"#, "All arguments of “demoClickedIn” should be numbers (the x and y ranges)."),
        (r#"demoWindowTitle("Música")"#, "Fallo del anfitrión"),
        ("demoWaitForInput()", "Cannot do demoWaitForInput() if the Demo window isn’t visible."),
    ] {
        let mut p = Praat::new(Rc::new(SinVentana));
        let e = p.praat_executeScriptFromText(&format!("writeInfoLine: {expr}\n")).unwrap_err();
        assert!(e.0.contains(error), "{expr}: {e:?}");
    }
}

#[test]
fn consultas_sin_ventana() {
    let mut p = Praat::new(Rc::new(SinVentana));
    p.praat_executeScriptFromText(r#"assert demoShow() = 1
assert demoPeekInput() = 1
assert demoClicked() = 0
assert demoClickedIn(1, 2, 3, 4) = 0
assert demoKeyPressed() = 0
assert demoKey$() = ""
assert demoInput("") = 0
assert demoX() = undefined
assert demoY() = undefined
"#).unwrap();
}
