// SPDX-License-Identifier: GPL-3.0-or-later
//! `praat-script guion.praat argumentos…`: como `Praat --run`, sin ventanas. Con --FULL-TRUST delante, el guion puede escribir archivos y lanzar programas.
#![allow(non_snake_case)]
use praat_interprete::{anfitrion::*, ejecucion::Stackel, interprete::ReturnType, Obj, Praat};
use praat_melder::{throw, R};
use praat_objetos::{data::read_from_file, thing::{directory_being_read, set_directory_being_read, Collection, Data}};
use std::{cell::RefCell, io::Write, path::Path, rc::Rc};

/// Anfitrión de consola: información a la salida y una lista de objetos.
#[derive(Default)]
struct Consola { lista: RefCell<Vec<ObjetoEnLista>>, ultimo: RefCell<i64> }

impl Consola {
    fn nuevo(&self, mut x: Box<dyn Data>, nombre: String) {
        x.thing_mut().name = Some(nombre.clone());
        let mut n = self.ultimo.borrow_mut();
        *n += 1;
        self.lista.borrow_mut().push(ObjetoEnLista { id: *n, objeto: Rc::new(RefCell::new(x)) as Obj, nombre, seleccionado: true });
    }
    fn lee(&self, f: &str) -> R<()> {
        let ruta = Path::new(f);
        let antes = directory_being_read();
        set_directory_being_read(ruta.parent().unwrap_or(Path::new("")));
        let r = self.lee_archivo(f).and_then(|_| read_from_file(ruta));
        set_directory_being_read(&antes);
        let x = r?;
        for o in self.lista.borrow_mut().iter_mut() { o.seleccionado = false; }
        let base = ruta.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        // Una colección de objetos con nombre entra en la lista desplegada.
        if x.class_info().name == "Collection" {
            if let Some(c) = x.as_any().downcast_ref::<Collection>() {
                for y in &c.items { self.nuevo(y.data_copy(), nombre_seguro(y.thing().name.as_deref().unwrap_or("untitled"))); }
                return Ok(());
            }
        }
        self.nuevo(x, nombre_seguro(&base));
        Ok(())
    }
}
/// praat_cleanUpName: solo letras, cifras y guiones.
fn nombre_seguro(s: &str) -> String { s.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect() }
fn texto(args: &Argumentos, campo: &str) -> R<String> {
    if let Argumentos::Lista([a, ..]) = args { if !matches!(a, Stackel::Texto(_)) { return throw(format!("Argument “{campo}” should be a string, not {}.", a.whichText())); } }
    match args { Argumentos::Texto(t) => Ok(t.trim().into()), Argumentos::Lista([Stackel::Texto(t)]) => Ok(t.clone()), _ => throw("Command requires exactly 1 argument.") }
}
impl Anfitrion for Consola {
    fn praat_doAction(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        let sel: Vec<i64> = self.lista.borrow().iter().filter(|o| o.seleccionado).map(|o| o.id).collect();
        match command {
            "Remove" if !sel.is_empty() => { self.lista.borrow_mut().retain(|o| !o.seleccionado); Ok(true) }
            "Rename..." if sel.len() == 1 => {
                let n = nombre_seguro(&texto(&args, "New name")?);
                if let Some(o) = self.lista.borrow_mut().iter_mut().find(|o| o.id == sel[0]) { o.objeto.borrow_mut().thing_mut().name = Some(n.clone()); o.nombre = n; }
                Ok(true)
            }
            "Copy..." if sel.len() == 1 => {
                let n = nombre_seguro(&texto(&args, "New name")?);
                let x = self.lista.borrow().iter().find(|o| o.id == sel[0]).map(|o| o.objeto.borrow().data_copy());
                for o in self.lista.borrow_mut().iter_mut() { o.seleccionado = false; }
                if let Some(x) = x { self.nuevo(x, n); }
                p.interprete().borrow_mut().returnType = ReturnType::OBJECT_;
                Ok(true)
            }
            "Formula..." if !sel.is_empty() => {
                let formula = texto(&args, "Formula")?;
                let objetos: Vec<Obj> = self.lista.borrow().iter().filter(|o| o.seleccionado).map(|o| o.objeto.clone()).collect();
                if objetos.iter().any(|o| praat_interprete::ancestros::como_Matrix(&**o.borrow()).is_none()) { return Ok(false); }
                let i = p.interprete();
                for o in &objetos { p.Matrix_formula(o, &formula, Some(&i), None)?; }
                Ok(true)
            }
            _ => Ok(false),
        }
    }
    fn praat_doMenuCommand(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        match command {
            "Read from file..." => {
                let f = p.relativePathToFile(&texto(&args, "New name")?)?;
                self.lee(&f)?;
                p.interprete().borrow_mut().returnType = ReturnType::OBJECT_;
                Ok(true)
            }
            // Para probar las fórmulas sobre objetos (Matrix_createSimple y Matrix_formula).
            "Create simple Matrix..." => {
                let Argumentos::Lista([Stackel::Texto(nombre), Stackel::Numero(ny), Stackel::Numero(nx), Stackel::Texto(formula)]) = args else { return throw("Pendiente de traducir: Create simple Matrix con argumentos de otro tipo.") };
                let z = praat_melder::tensor::Mat::zero(*ny as usize, *nx as usize);
                let mut m = praat_objetos::clases::Matrix::default();
                (m.xmin, m.xmax, m.nx, m.dx, m.x1) = (0.5, nx + 0.5, *nx as i64, 1.0, 1.0);
                (m.ymin, m.ymax, m.ny, m.dy, m.y1, m.z) = (0.5, ny + 0.5, *ny as i64, 1.0, 1.0, z);
                let i = p.interprete();
                let m: Obj = Rc::new(RefCell::new(Box::new(m)));
                p.Matrix_formula(&m, formula, Some(&i), None)?;
                let x = m.borrow().data_copy();
                for o in self.lista.borrow_mut().iter_mut() { o.seleccionado = false; }
                self.nuevo(x, nombre_seguro(nombre));
                i.borrow_mut().returnType = ReturnType::OBJECT_;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
    fn objetos(&self) -> Vec<ObjetoEnLista> { self.lista.borrow().clone() }
    fn selecciona(&self, id: i64, si: bool) { if let Some(o) = self.lista.borrow_mut().iter_mut().find(|o| o.id == id) { o.seleccionado = si; } }
    fn elimina(&self, id: i64) { self.lista.borrow_mut().retain(|o| o.id != id); }
    fn escribe_info(&self, texto: &str) { let _ = std::io::stdout().write_all(texto.as_bytes()); }
    fn vacia_info(&self) { let _ = std::io::stdout().flush(); }
    fn aviso(&self, texto: &str) { eprintln!("Warning: {texto}"); }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut confia = false;
    while args.first().is_some_and(|a| a.starts_with("--")) {
        match args.remove(0).as_str() { "--FULL-TRUST" => confia = true, "--run" | "--utf8" | "--no-pref-files" | "--no-plugins" => {} a => { eprintln!("Unrecognized command line option {a}"); std::process::exit(2); } }
    }
    // `praat -`: órdenes por la entrada estándar.
    if args.first().is_some_and(|a| a == "-") {
        let r = Praat::new(Rc::new(Consola::default())).praat_executeCommandFromStandardInput("Praat");
        let _ = std::io::stdout().flush();
        if let Err(e) = r { eprintln!("Error: {}\nPraat: command line session interrupted.\n", e.0); std::process::exit(255); }
        return;
    }
    if args.is_empty() { eprintln!("Uso: praat-script [--FULL-TRUST] guion.praat [argumentos…] | praat-script -"); std::process::exit(2); }
    let guion = args.remove(0);
    // La recursión de runScript y evaluate gasta más pila que la del hilo principal de Windows.
    let r = std::thread::Builder::new().stack_size(256 << 20).spawn(move || {
        let r = Praat::new(Rc::new(Consola::default())).praat_executeScriptFromCommandLine(&guion, &args, confia);
        let _ = std::io::stdout().flush();
        r.map_err(|e| eprintln!("{}{}\nPraat: script command <<{guion}>> not completed.\n", if e.0.starts_with("Crashing bug") { "" } else { "Error: " }, e.0)).is_ok()
    }).expect("sin hilo").join();
    if !matches!(r, Ok(true)) { std::process::exit(255); }
}
