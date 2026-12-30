// SPDX-License-Identifier: GPL-3.0-or-later
//! Las pausas y los permisos con una ventana de mentira: lo que hace ventanas, pero pulsando el botón desde la prueba.
#![allow(non_snake_case)]
use praat_interprete::{anfitrion::Anfitrion, ejecucion::Stackel, pausa::{Campo, Pausa, VentanaDePausa}, Praat};
use praat_melder::{throw, R};
use std::{cell::{Cell, RefCell}, rc::Rc};

#[derive(Default)]
struct V { info: RefCell<String>, campos: RefCell<Vec<String>>, abierta: RefCell<Option<Pausa>>, pulsado: Cell<i64>, permiso: Cell<Option<bool>>, pedidos: RefCell<Vec<String>> }
struct A(Rc<V>);
struct F(Rc<V>);
impl Anfitrion for A {
    fn escribe_info(&self, t: &str) { self.0.info.borrow_mut().push_str(t) }
    fn aviso(&self, _: &str) {}
    fn pausas(&self) -> Rc<dyn VentanaDePausa> { Rc::new(F(self.0.clone())) }
    fn pide_permiso(&self, _: Option<&str>, accion: &str) -> R<Option<bool>> { self.0.pedidos.borrow_mut().push(accion.into()); match self.0.permiso.get() { None => throw("No."), x => Ok(x) } }
    fn sistema(&self, _: &str, _: bool) -> R<String> { Ok(String::new()) }
}
impl F {
    fn pasa(&self, i: &Pausa) -> bool { let si = i.isInSecondPass(); if si { i.pon_isInSecondPass(false) } else { i.haltAll(); *self.0.abierta.borrow_mut() = Some(i.clone()); } si }
}
impl VentanaDePausa for F {
    fn empieza(&self, i: &Pausa, t: &str) -> R<()> { if !i.isInSecondPass() { self.0.campos.borrow_mut().push(t.into()) } Ok(()) }
    fn campo(&self, c: Campo) -> R<()> { self.0.campos.borrow_mut().push(format!("{c:?}")); Ok(()) }
    fn fin(&self, i: &Pausa, o: i64, c: i64, b: &[String]) -> R<i64> { if self.pasa(i) { return Ok(self.0.pulsado.get()) } self.0.campos.borrow_mut().push(format!("{o} {c} {b:?}")); Ok(0) }
    fn pauseScript(&self, i: &Pausa, t: &str) -> R<()> { if !self.pasa(i) { self.0.campos.borrow_mut().push(t.into()) } Ok(()) }
}
fn nuevo() -> (Rc<V>, Praat) { let v = Rc::new(V::default()); (v.clone(), Praat::new(Rc::new(A(v)))) }
/// Pulsa un botón, con las variables que daría el formulario.
fn pulsa(v: &V, p: &mut Praat, n: i64, x: Vec<(String, Stackel)>) -> R<()> {
    let i = v.abierta.borrow_mut().take().expect("no hay pausa");
    v.pulsado.set(n);
    i.addVariables(x)?;
    p.resumeFromTop(&i)
}

#[test]
fn un_formulario() {
    let (v, mut p) = nuevo();
    p.praat_executeScriptFromText("a = 3\nbeginPause: \"Datos\"\nreal: \"Number of people\", 2.5\ntext: 4, \"T\", \"x\"\ntext: \"T\", \"x\", 5\nboolean: \"B\", \"yes\"\nchoice: \"C\", 2\noption: \"uno\"\nintegervector: \"I\", \"(ranges)\", { 1, 2 }\ncomment: \"c\"\nb = endPause: \"Alto\", \"Sigue\", 2, 1\nwriteInfoLine: a, \" \", b, \" \", number_of_people\n").unwrap();
    assert_eq!(*v.info.borrow(), "");
    let c = v.campos.borrow().join("\n");
    assert_eq!(c, "Datos\nTexto { tipo: \"real\", etiqueta: \"Number of people\", valor: \"2.5\", lineas: 1 }\nTexto { tipo: \"text\", etiqueta: \"T\", valor: \"x\", lineas: 4 }\nTexto { tipo: \"text\", etiqueta: \"T\", valor: \"x\", lineas: 5 }\nBooleano { etiqueta: \"B\", valor: true }\nOpciones { tipo: \"choice\", etiqueta: \"C\", valor: 2 }\nOpcion(\"uno\")\nVector { tipo: \"integervector\", etiqueta: \"I\", formato: 2, valor: \"1 2 \", lineas: 7 }\nComentario { tipo: \"comment\", texto: \"c\" }\n2 1 [\"Alto\", \"Sigue\"]");
    pulsa(&v, &mut p, 2, vec![("number_of_people".into(), Stackel::Numero(7.0))]).unwrap();
    assert_eq!(*v.info.borrow(), "3 2 7\n");
}
/// Dos niveles, un bucle, un procedimiento y dos pausas en el guion llamado: nada se repite salvo la línea detenida.
#[test]
fn guiones_anidados() {
    let d = std::env::temp_dir().join(format!("praat_pausas_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("hijo.praat"), "form: \"F\"\nnatural: \"N\", \"1\"\nendform\nfor i to 2\n@para: i\nendfor\nappendInfoLine: \"fin \", n\nprocedure para: .k\nappendInfoLine: \"antes \", .k\npauseScript: \"p\", .k\nappendInfoLine: \"tras \", .k\nendproc\n").unwrap();
    let (v, mut p) = nuevo();
    p.pon_carpeta(d.display().to_string());
    p.praat_executeScriptFromText("appendInfoLine: \"a\"\nrunScript: \"hijo.praat\", 5\nappendInfoLine: \"b\"\nrunScript: \"hijo.praat\", 6\nappendInfoLine: \"c\"\n").unwrap();
    for _ in 0..4 { pulsa(&v, &mut p, 1, vec![]).unwrap(); }
    assert!(v.abierta.borrow().is_none());
    let h = |n: i32| format!("antes 1\ntras 1\nantes 2\ntras 2\nfin {n}\n");
    assert_eq!(*v.info.borrow(), format!("a\n{}b\n{}c\n", h(5), h(6)));
    assert_eq!(*v.campos.borrow(), ["p1", "p2", "p1", "p2"]);
    p.pon_carpeta(std::env::temp_dir().display().to_string());
    std::fs::remove_file(d.join("hijo.praat")).unwrap();
    std::fs::remove_dir(&d).unwrap();
}
#[test]
fn error_despues_de_la_pausa_y_parar() {
    let (v, mut p) = nuevo();
    p.praat_executeScriptFromText("pauseScript: \"x\"\nappendInfoLine: noexiste\n").unwrap();
    let e = pulsa(&v, &mut p, 1, vec![]).unwrap_err().0;
    assert!(e.contains("Script line 2 not performed or completed:"), "{e}");
    p.praat_executeScriptFromText("pauseScript: \"x\"\nappendInfoLine: 1\n").unwrap();
    let i = v.abierta.borrow_mut().take().unwrap();
    assert_eq!(i.lineNumber(), 1);
    i.Interpreter_stop();
    assert_eq!(*v.info.borrow(), "");
}
#[test]
fn permisos() {
    let (v, mut p) = nuevo();
    // La persona dice que no.
    assert!(p.praat_executeScriptFromText("runSystem: \"x\"\n").unwrap_err().0.starts_with("No."));
    // Solo esta vez: se vuelve a preguntar.
    v.permiso.set(Some(false));
    p.praat_executeScriptFromText("runSystem: \"x\"\nrunSystem: \"x\"\n").unwrap();
    assert_eq!(v.pedidos.borrow().len(), 3);
    // Una orden de ventana no pregunta; la fórmula que lleve dentro, sí. Al acabar, el guion sigue teniendo que pedirlo.
    v.permiso.set(None);
    p.sin_interprete(|p| {
        p.Melder_checkTrust("guardar").unwrap();
        p.Formula_compile(None, None, "runSystem (\"x\")", praat_interprete::formula::EXPRESSION_TYPE_NUMERIC, false).unwrap();
        assert!(p.Formula_run(0, 0).is_err());
        assert!(p.Melder_checkTrust("guardar").is_err());
    });
    assert_eq!(v.pedidos.borrow().len(), 5);
    assert!(p.praat_executeScriptFromText("runSystem: \"x\"\n").is_err());
}
/// Un guion llamado desde una fórmula de ventana no hereda ninguna confianza.
#[test]
fn guion_desde_una_formula_de_ventana() {
    let (v, mut p) = nuevo();
    let f = std::env::temp_dir().join(format!("praat_confianza_{}.praat", std::process::id()));
    std::fs::write(&f, "runSystem: \"x\"\n").unwrap();
    let r = p.sin_interprete(|p| p.praat_runScript(&f.display().to_string(), &[]));
    std::fs::remove_file(&f).unwrap();
    assert!(r.is_err());
    assert_eq!(v.pedidos.borrow().len(), 1);
}
