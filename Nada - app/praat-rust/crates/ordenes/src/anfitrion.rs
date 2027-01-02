// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/praat.cpp, praat_actions.cpp, praat_menuCommands.cpp y praat_objectMenus.cpp (Paul Boersma): la lista de objetos, la búsqueda de órdenes y su ejecución.
//! Como Praat por línea de órdenes: sin ventanas ni botones propios, y con las órdenes sin ordenar (el orden del registro).
use crate::{contexto::Ctx, registro::{registro, Funcion, Orden}, ui::{self, Args}};
use praat_interprete::{anfitrion::*, ejecucion::Stackel, interprete::ReturnType, Obj, Praat};
use praat_melder::{throw, MelderError, R};
use praat_objetos::thing::{Collection, Data};
use std::{cell::{Cell, RefCell}, collections::HashMap, io::Write, rc::Rc};

pub struct Fila { pub id: i64, pub objeto: Obj, pub clase: &'static str, pub nombre: String, pub seleccionado: bool, pub creandose: bool, pub archivo: Option<String> }
pub type Accion = fn(&mut Ctx) -> R<()>;
pub struct Ventana {
    /// En modo gráfico avisa a los editores del objeto modificado.
    pub datos_cambiados: Cell<Option<fn(i64)>>,
    pub cuenta_widgets: Cell<Option<fn() -> i64>>,
    pub lista: RefCell<Vec<Fila>>, pub ultimo: Cell<i64>, pub tabla: HashMap<&'static str, Accion>, pub dibujo: RefCell<crate::dibujo::Dibujo>,
    /// Dentro de una página del manual: ni ventana Info ni efectos fuera.
    pub en_manual: Cell<bool>,
    /// Ajustes que en Praat son variables globales.
    pub depura: Cell<i64>,
    /// Las órdenes usadas, para saber qué ha comparado cada prueba.
    pub usadas: RefCell<Vec<&'static str>>,
    /// theCommands y theActions; se les pueden añadir órdenes que llaman a un guion.
    pub menus: RefCell<Vec<&'static Orden>>, pub acciones: RefCell<Vec<&'static Orden>>,
}

/// praat_cleanUpName
pub fn praat_cleanUpName(s: &str) -> String { s.chars().map(|c| if " ,.:;\\/()[]{}~`'<>*&^%#@!?$\"|".contains(c) { '_' } else { c }).collect() }
/// Listas que solo se conocen al ejecutar.
pub fn lista_de(expresion: &str) -> R<Vec<String>> {
    match expresion {
        "Melder_audioFileTypeString ( i )" => Ok(crate::guarda::Tipo::NOMBRES[1..].iter().map(|s| s.to_string()).collect()),
        "ManPages_getTitles ( theCurrentPraatApplication -> manPages )" => crate::manual::titulos(),
        e => crate::a_mano::voz::lista(e).map_or_else(|| throw(format!("Pendiente de traducir: la lista {e}.")), Ok),
    }
}

impl Ventana {
    pub fn new() -> Self {
        praat_numeros::pon_salida_avisos(crate::comun::Melder_warning);
        praat_graficos::comun::CLASE_REAL.with(|c| c.set(crate::comun::clase_real));
        let mut tabla = HashMap::new();
        crate::apunta(&mut tabla);
        Ventana { cuenta_widgets: Cell::new(None), datos_cambiados: Cell::new(None), lista: RefCell::default(), ultimo: Cell::new(0), tabla, dibujo: RefCell::default(), en_manual: Cell::new(false), depura: Cell::new(0), usadas: RefCell::default(), menus: RefCell::new(registro().menus.iter().collect()), acciones: RefCell::new(registro().acciones.iter().collect()) }
    }
    /// praat_newWithFile
    pub fn nuevo(&self, mut me: Box<dyn Data>, archivo: Option<&str>, mi_nombre: &str) -> R<()> {
        if me.class_info().name == "Collection" {
            let c = std::mem::take(&mut me.as_any_mut().downcast_mut::<Collection>().expect("Collection").items);
            for x in c { let n = x.thing().name.clone().unwrap_or(mi_nombre.into()); self.nuevo(x, None, &n)?; }
            return Ok(());
        }
        let dado = if !mi_nombre.is_empty() { mi_nombre.rfind('.').map_or(mi_nombre, |i| &mi_nombre[..i]).to_string() }
            else { me.thing().name.clone().filter(|n| !n.is_empty()).unwrap_or("untitled".into()) };
        let nombre = praat_cleanUpName(&dado);
        if self.lista.borrow().len() >= 10000 { return throw("The Object Window cannot contain more than 10,000 objects. You could remove some objects."); }
        if let Some(k) = me.as_any_mut().downcast_mut::<praat_objetos::clases::KlattGrid>() {
            crate::a_mano::klattgrid::KlattGrid_setNames(k);
        }
        me.thing_mut().name = Some(nombre.clone());
        self.ultimo.set(self.ultimo.get() + 1);
        self.lista.borrow_mut().push(Fila { id: self.ultimo.get(), clase: me.class_info().name, objeto: Rc::new(RefCell::new(me)), nombre, seleccionado: false, creandose: true, archivo: archivo.map(Into::into) });
        Ok(())
    }
    /// praat_updateSelection
    fn actualiza(&self) {
        let mut l = self.lista.borrow_mut();
        if l.iter().any(|o| o.creandose) { for o in l.iter_mut() { o.seleccionado = o.creandose; o.creandose = false; } }
    }
    pub fn seleccion(&self) -> Vec<(usize, Obj, String)> { self.lista.borrow().iter().enumerate().filter(|x| x.1.seleccionado).map(|(i, o)| (i, o.objeto.clone(), o.nombre.clone())).collect() }
    pub fn ultimo_objeto(&self) -> Obj { self.lista.borrow().last().expect("sin objetos").objeto.clone() }
    pub fn id_y_archivo(&self, i: usize) -> (i64, Option<String>) { let l = self.lista.borrow(); (l[i].id, l[i].archivo.clone()) }
    /// praat_actions_show: ¿vale la orden para lo que está seleccionado?
    fn ejecutable(&self, o: &Orden) -> bool {
        let l = self.lista.borrow();
        let total = l.iter().filter(|x| x.seleccionado).count() as i64;
        let mut suma = 0;
        for (clase, n) in &o.clases {
            let k = if clase == "Daata" { total } else { l.iter().filter(|x| x.seleccionado && x.clase == clase).count() as i64 };
            if k == 0 || *n != 0 && k != *n { return false; }
            suma += k;
        }
        suma == total
    }
    /// La orden que la persona elige en una ventana, por el nombre de su función: hay títulos repetidos con funciones distintas.
    /// Como en C++, va sin intérprete y por eso guardar no pide permiso. Un guion no puede llegar aquí.
    pub fn ejecuta_de_ventana(&self, p: &mut Praat, accion: bool, funcion: &str, titulo: &str, args: &[Stackel]) -> R<()> {
        let vale = if accion { self.acciones.borrow().iter().any(|o| o.funcion.as_deref() == Some(funcion) && self.ejecutable(o)) } else { self.menus.borrow().iter().any(|o| o.funcion.as_deref() == Some(funcion)) };
        if !vale || funcion.starts_with(GUION) { return throw(format!("Command “{titulo}” not available for current selection.")); }
        p.sin_interprete(|p| self.hazla(p, titulo, funcion, Argumentos::Lista(args)))
    }
    fn hazla(&self, p: &mut Praat, titulo: &str, f: &str, args: Argumentos) -> R<()> {
        if let Some(guion) = f.strip_prefix(GUION) {
            let c = praat_interprete::interprete::carpeta_de_preferencias();
            let (a, g) = guion.strip_prefix(&c).map_or(("", guion), |g| ("preferencesDirectory$ + ", g));
            let resto = match args { Argumentos::Texto(s) if !s.is_empty() => format!(", {s}"), Argumentos::Lista(l) if !l.is_empty() => ", ...".into(), _ => String::new() };
            return throw(format!("From a script you cannot directly call a menu command that calls another script. Use instead: \nrunScript: {a}\"{g}\"{resto}\n"));
        }
        let f = registro().funciones.get(f).expect("función sin registrar");
        if f.campos.is_empty() && f.tipo != "FORM_READ" && f.tipo != "FORM_SAVE" { return self.ejecuta(p, titulo, f, Args::default()); }
        let r = match f.tipo.as_str() {
            // FORM_READ y FORM_SAVE: un solo argumento, el archivo.
            t @ ("FORM_READ" | "FORM_SAVE") => {
                let s = match args {
                    Argumentos::Texto(s) => s.to_string(),
                    Argumentos::Lista(l) => {
                        if l.len() != 1 { return throw(format!("Command requires exactly 1 argument, the name of the file to {}, instead of the given {} arguments.", if t == "FORM_READ" { "read" } else { "write" }, l.len())); }
                        let Stackel::Texto(s) = &l[0] else { return throw(format!("The file name argument should be a string, not {}.", l[0].whichText())) };
                        s.clone()
                    }
                };
                let s = p.relativePathToFile(&s)?;
                return self.ejecuta(p, titulo, f, Args { funcion: &f.nombre, v: vec![("file", ui::Valor::Texto(s))] });
            }
            _ => match args { Argumentos::Lista(l) => ui::UiForm_call(f, l), Argumentos::Texto(s) => { let i = p.interprete(); ui::UiForm_parseString(p, &i, f, s) } },
        }.and_then(|a| self.ejecuta(p, titulo, f, a));
        // DO_ALTERNATIVE: los argumentos de una versión anterior; si tampoco valen, cuenta el primer error.
        match (r, &f.alternativa) { (Err(e), Some(g)) if f.tipo == "FORM" => self.hazla(p, titulo, g, args).map_err(|e2| if e2.0.starts_with("Pendiente de traducir") { e2 } else { MelderError(e.0 + "\n") }), (r, _) => r }
    }
    /// Para las pruebas: las órdenes que han acabado bien, al archivo de PRAAT_ORDENES.
    pub fn apunta_usadas(&self) {
        if let Some(mut f) = std::env::var_os("PRAAT_ORDENES").and_then(|f| std::fs::OpenOptions::new().create(true).append(true).open(f).ok()) { let _ = f.write_all((self.usadas.borrow().join("\n") + "\n").as_bytes()); }
    }
    fn ejecuta(&self, p: &mut Praat, titulo: &str, f: &'static Funcion, a: Args) -> R<()> {
        let Some(accion) = self.tabla.get(f.nombre.as_str()) else {
            let ventana = if f.nombre == "CREATION_WINDOW__VowelEditor_create" { Some("a VowelEditor") } else { f.modelo.strip_prefix("SINGLETON_CREATION_WINDOW ") };
            return if let Some(x) = ventana { throw(format!("Cannot create {x} in a window from batch.")) }
                else if f.modelo.starts_with("EDITOR") { let c: Vec<&str> = f.modelo.split(' ').collect(); throw(format!("Cannot edit {} {} from batch.", c[1], c[2])) } else { throw(format!("Pendiente de traducir: {titulo}")) };
        };
        crate::comun::olvida_clases();
        crate::comun::SIN_AVISOS.set(p.sinAvisos != 0);
        let r = accion(&mut Ctx { p: &mut *p, h: self, a, f, titulo }).map_err(|e| if e.0.starts_with(crate::comun::NULO) { praat_melder::MelderError("No object was put into the list.".into()) } else { praat_melder::MelderError(crate::comun::con_clase(e.0)) });
        // Lo escrito sin MelderInfo_open (los informes de cada vuelta) se añade a lo que hubiera.
        let t = crate::comun::info_escrita(); if !t.is_empty() { p.MelderInfo_write(&t) }
        self.actualiza();
        if r.is_ok() { self.usadas.borrow_mut().push(&f.nombre); }   // Solo cuentan las que acaban bien.
        r
    }
}
impl Default for Ventana { fn default() -> Self { Self::new() } }

impl Anfitrion for Ventana {
    fn praat_doAction(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        let o = self.acciones.borrow().iter().copied().find(|o| o.titulo.as_deref() == Some(command) && o.funcion.is_some() && self.ejecutable(o));
        match o {
            Some(o) => self.hazla(p, command, o.funcion.as_ref().unwrap(), args).map(|_| true), None => Ok(false),
        }
    }
    fn praat_doMenuCommand(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        let n = self.lista.borrow().iter().filter(|o| o.seleccionado).count();
        // praat_show: los botones fijos dependen de cuántos objetos haya seleccionados.
        let vale = |o: &Orden| !o.menu.is_empty() || match command { "Remove" | "Inspect" => n != 0, _ => n == 1 };
        let o = self.menus.borrow().iter().copied().find(|o| o.titulo.as_deref() == Some(command) && o.funcion.is_some() && vale(o));
        match o {
            Some(o) => self.hazla(p, command, o.funcion.as_ref().unwrap(), args).map(|_| true), None => Ok(false),
        }
    }
    fn objetos(&self) -> Vec<ObjetoEnLista> { self.lista.borrow().iter().map(|o| ObjetoEnLista { id: o.id, objeto: o.objeto.clone(), nombre: o.nombre.clone(), seleccionado: o.seleccionado }).collect() }
    fn selecciona(&self, id: i64, si: bool) { if let Some(o) = self.lista.borrow_mut().iter_mut().find(|o| o.id == id) { o.seleccionado = si; } }
    fn elimina(&self, id: i64) { self.lista.borrow_mut().retain(|o| o.id != id); }
    fn efectos_permitidos(&self) -> bool { !self.en_manual.get() }
    fn escribe_info(&self, texto: &str) { if self.en_manual.get() { return } let _ = std::io::stdout().write_all(texto.as_bytes()); }
    fn vacia_info(&self) { let _ = std::io::stdout().flush(); }
    fn aviso(&self, texto: &str) { eprintln!("Warning: {texto}"); }
}

/// Marca de las órdenes añadidas: su función es DO_RunTheScriptFromAnyAddedMenuCommand con este guion.
const GUION: &str = "guion:";
/// Las clases de una acción, ordenadas por nombre y sin huecos (fixSelectionSpecification).
fn clases_de(c: &Ctx, con_numero: bool) -> R<Vec<(String, i64)>> {
    let mut v = vec![];
    for (k, n) in [("class1", "number1"), ("class2", "number2"), ("class3", "number3")] {
        let s = c.a.s(k);
        if !s.is_empty() { v.push((praat_interprete::ejecucion_objetos::clase(s)?.name.to_string(), if con_numero { c.a.i(n) } else { 0 })); }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(v)
}
/// lookUpMatchingAction
fn busca_accion(h: &Ventana, clases: &[(String, i64)], titulo: &str) -> Option<usize> {
    h.acciones.borrow().iter().position(|o| o.titulo.as_deref() == Some(titulo) && o.clases.len() == clases.len() && o.clases.iter().zip(clases).all(|(a, b)| a.0 == b.0))
}
/// La orden nueva. Vive hasta que acaba el programa, como en Praat.
fn propia(c: &mut Ctx, ventana: &str, menu: &str, clases: Vec<(String, i64)>) -> R<&'static Orden> {
    let guion = c.a.s("script").to_string();
    let funcion = if guion.is_empty() { None } else { Some(format!("{GUION}{}", c.p.relativePathToFile(&guion)?)) };
    let t = c.a.s("command");
    Ok(Box::leak(Box::new(Orden { ventana: ventana.into(), menu: menu.into(), clases, titulo: if t.is_empty() { None } else { Some(t.into()) }, profundidad: c.a.i("depth"), oculta: false, funcion, donde: String::new() })))
}
fn pon(l: &RefCell<Vec<&'static Orden>>, tras: Option<usize>, o: &'static Orden) { let mut l = l.borrow_mut(); let n = l.len(); l.insert(tras.map_or(n, |i| i + 1), o) }
/// praat_hideAction y praat_showAction: sin ventana solo importa si la acción existe.
fn cambia_vista(c: &Ctx, delante: &str, detras: &str) -> R<()> {
    let k = clases_de(c, false).map_err(|e| MelderError(e.0 + "\n" + detras))?;
    let t = c.a.s("command");
    if busca_accion(c.h, &k, t).is_some() { return Ok(()); }
    throw(format!("{delante}ction command \"{}: {t}\" not found.\n{detras}\n{detras}", k.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" & ")))
}

/// praat_objectMenus.cpp: los botones fijos y las órdenes que valen para cualquier objeto.
pub fn apunta(t: &mut HashMap<&'static str, Accion>) {
    t.insert("PRAAT__addMenuCommand", |c| {
        let (w, m, t, tras) = (c.a.s("window").to_string(), c.a.s("menu").to_string(), c.a.s("command").to_string(), c.a.s("afterCommand").to_string());
        if !c.a.s("script").is_empty() && t.is_empty() { return throw(format!("Command with script has no title. Window \"{w}\", menu \"{m}\".\nScript menu command not added.")); }
        let i = if tras.is_empty() { None } else { c.h.menus.borrow().iter().position(|o| o.ventana == w && o.menu == m && o.titulo.as_deref() == Some(&tras)) };
        let o = propia(c, &w, &m, vec![])?;
        pon(&c.h.menus, i, o);
        Ok(())
    });
    // Sin ventana, estas dos vuelven sin hacer nada.
    for f in ["PRAAT__hideMenuCommand", "PRAAT__showMenuCommand"] { t.insert(f, |_| Ok(())); }
    t.insert("PRAAT__addAction", |c| {
        const NO: &str = "Praat: script action not added.";
        let k = clases_de(c, true).map_err(|e| MelderError(e.0 + "\n" + NO))?;
        let (t, tras) = (c.a.s("command").to_string(), c.a.s("afterCommand").to_string());
        if !c.a.s("script").is_empty() && t.is_empty() { return throw(format!("Command with callback has no title. Classes: {} {} {}.\n{NO}", c.a.s("class1"), c.a.s("class2"), c.a.s("class3"))); }
        if c.a.s("class1").is_empty() { return throw(format!("Command \"{t}\" has no first class.\n{NO}")); }
        if let Some(i) = busca_accion(c.h, &k, &t) { c.h.acciones.borrow_mut().remove(i); }
        let i = if tras.is_empty() { None } else { busca_accion(c.h, &k, &tras) };
        let o = propia(c, "", "", k)?;
        pon(&c.h.acciones, i, o);
        Ok(())
    });
    t.insert("PRAAT__hideAction", |c| cambia_vista(c, "Praat: a", "Praat: action not hidden."));
    t.insert("PRAAT__showAction", |c| cambia_vista(c, "A", "Praat: action not shown."));
    // El orden es el de la tabla de dispersión de Praat.exe.
    t.insert("INFO_NONE__listReadableTypesOfObjects", |c| { c.informa(&include_str!("clases_legibles.tsv").replace('\r', "")); Ok(()) });
    t.insert("PRAAT_Remove", |c| { c.h.lista.borrow_mut().retain(|o| !o.seleccionado); Ok(()) });
    t.insert("MODIFY_Rename", |c| {
        uno_solo(c, "rename")?;
        let n = praat_cleanUpName(c.a.s("newName"));
        for o in c.h.lista.borrow_mut().iter_mut().filter(|o| o.seleccionado) { o.objeto.borrow_mut().thing_mut().name = Some(n.clone()); o.nombre = n.clone(); }
        Ok(())
    });
    t.insert("NEW1_Copy", |c| {
        uno_solo(c, "copy")?;
        c.p.interprete().borrow_mut().returnType = ReturnType::OBJECT_;
        let x = c.h.seleccion()[0].1.borrow().data_copy();
        if let Some(l) = x.as_any().downcast_ref() { crate::fon::aviso_de_copia(l) }
        c.h.nuevo(x, None, c.a.s("newName"))
    });
    t.insert("INFO_NONE__praat_calculator", |c| {
        let i = c.p.interprete();
        let s = Stackel::from(c.p.Interpreter_anyExpression(&i, c.a.s("expression"))?);
        c.informa(&if let Stackel::Textos(v) = &s { v.iter().map(|x| format!("{x}\n")).collect() } else { s.como_texto() });
        Ok(())
    });
    t.insert("READMANY_Data_readFromFile", |c| {
        let f = c.a.s("file").to_string();
        let r = crate::archivos::Data_readFromFile(c, &f);
        if let Some(x) = r? { c.h.nuevo(x, Some(&f), f.rsplit(['\\', '/']).next().unwrap_or(""))?; }
        c.devuelve(ReturnType::OBJECT_);
        Ok(())
    });
    // El «Quit Praat» de la ventana Picture está antes en la lista y llama a este.
    for f in ["DO_Quit", "menu_cb_quit"] { t.insert(f, |c| { let _ = std::io::stdout().flush(); c.h.usadas.borrow_mut().push(&c.f.nombre); c.h.apunta_usadas(); std::process::exit(0) }); }
}
fn uno_solo(c: &Ctx, que: &str) -> R<()> {
    match c.h.seleccion().len() { 0 => throw(format!("Selection changed!\nNo object selected. Cannot {que}.")), 1 => Ok(()), _ => throw(format!("Selection changed!\nCannot {que} more than one object at a time.")) }
}
