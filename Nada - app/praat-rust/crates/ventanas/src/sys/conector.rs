// SPDX-License-Identifier: GPL-3.0-or-later
//! Une las ventanas con praat-ordenes y praat-interprete. En C++ no hace falta, porque todo es un solo programa (praat.cpp, praat_script.cpp;
//! la pregunta de askForTrust es de sys/Formula.cpp). Copyright (C) 1992-2026 Paul Boersma.
use crate::*;
use praat_interprete::anfitrion::{Anfitrion, Argumentos, ObjetoEnLista};
use praat_interprete::pausa::{Campo, Pausa, VentanaDePausa};
use praat_interprete::{ejecucion::Stackel, formula::*, IntRef, Praat};
use praat_ordenes::{anfitrion::Ventana, registro::registro, ui};
use std::cell::RefCell;
use std::rc::Rc;

/// La ventana Info. La de Praat es un editor de texto (InfoEditor), que no es de este crate.
type Info = Rc<dyn Fn(Option<&str>)>;
thread_local! {
    /// El texto de la ventana Info, que es uno solo para los guiones, las órdenes y los editores.
    static ENTERO: RefCell<String> = RefCell::default();
    static ENSEÑA: RefCell<Option<Rc<dyn Fn(&str)>>> = RefCell::default();
}
pub fn info_entera() -> String { ENTERO.with(|e| e.borrow().clone()) }
/// Quien pone la ventana Info la recibe entera cada vez que hay que enseñarla.
pub fn pon_ventana_info(f: impl Fn(&str) + 'static) { ENSEÑA.with(|e| *e.borrow_mut() = Some(Rc::new(f))) }
/// Cambia el texto de Info y, con `enseña`, lo muestra.
pub fn pon_info_entera(texto: String, enseña: bool) {
    ENTERO.with(|e| *e.borrow_mut() = texto.clone());
    let f = ENSEÑA.with(|e| e.borrow().clone());
    if let (true, Some(f)) = (enseña, f) { f(&texto) }
}
/// El programa de órdenes, con los avisos, la confianza y las órdenes de menú hechos por las ventanas.
pub struct AnfitrionConVentanas { pub ventana: Rc<Ventana>, info: Info, callado: std::cell::Cell<bool> }
impl AnfitrionConVentanas {
    /// praat_actions_show: ¿vale la orden para lo que está seleccionado?
    fn ejecutable(&self, o: &praat_ordenes::registro::Orden) -> bool {
        let l: Vec<String> = self.ventana.objetos().into_iter().filter(|x| x.seleccionado).map(|x| x.objeto.borrow().class_info().name.to_string()).collect();
        let cuantos = |c: &str| if c == "Daata" { l.len() as i64 } else { l.iter().filter(|x| *x == c).count() as i64 };
        o.clases.iter().all(|(c, n)| { let k = cuantos(c); k > 0 && (*n == 0 || k == *n) }) && o.clases.iter().map(|(c, _)| cuantos(c)).sum::<i64>() == l.len() as i64
    }
    fn propia(&self, p: &mut Praat, orden: Option<&str>, args: Argumentos) -> Option<R<bool>> {
        let f = registro().funciones.get(orden?)?;
        // «Read from file...» solo es de las ventanas si el archivo abre una (sys/praat_objectMenus.cpp, readFromFile).
        if f.nombre == "READMANY_Data_readFromFile" {
            let Argumentos::Lista(l) = &args else { return None };
            let [Stackel::Texto(s)] = &l[..] else { return None };
            let s = p.relativePathToFile(s).ok()?;
            return praat_orden_propia(&f.nombre, &[("file".into(), ui::Valor::Texto(s))]).map(|r| r.map(|_| true));
        }
        let pelicula = matches!(f.nombre.as_str(), "MOVIE_Matrix_playMovie" |
            "MOVIE_Cochleagram_playMovie" | "MOVIE_Spectrogram_playMovie" |
            "MOVIE_Artword_Speaker_playMovie" | "MOVIE_Artword_Speaker_Sound_playMovie");
        if (f.nombre.starts_with("HELP_") || f.nombre.starts_with("PLAY_") || pelicula) && f.tipo == "DIRECT" {
            return praat_orden_propia(&f.nombre, &[]).map(|r| r.map(|_| true));
        }
        if f.nombre == "INFO_NONE__reportGraphicalProperties" {
            p.interprete().borrow_mut().returnType = praat_interprete::interprete::ReturnType::STRING_;
            p.Melder_information(&praat_reportGraphicalProperties());
            return Some(Ok(true));
        }
        let ajustes = matches!(f.nombre.as_str(), "SETTINGS__CjkFontStyleSettings" | "GRAPHICS_PostScript_settings" |
            "RECORD_ONE__Sound_record_fixedTime" |
            "PREFS__PowerCepstrum_CPPcompatibilitySettings" | "SETTINGS__SoundPlayingSettings" |
            "SETTINGS__SoundRecordingSettings" | "SETTINGS__LongSoundSettings");
        if !ajustes && !praat_es_de_editor(&f.nombre) && !matches!(f.nombre.as_str(), "PLAY_EACH__SpeechSynthesizer_playText" | "PLAY_KlattGrid_playSpecial" | "PLAY_EACH__Sound_playOneChannel" | "PLAY_EACH__Sound_playAsFrequencyShifted" | "PLAY_LongSound_playPart" | "PRAAT__newNotebook" | "PRAAT__openNotebook" | "PRAAT__newScript" | "PRAAT__openScript" | "PRAAT__editButtons" | "PRAAT__SearchManual" | "PRAAT__GoToManualPage" | "PRAAT__addMenuCommand" | "PRAAT__hideMenuCommand" | "PRAAT__showMenuCommand" | "PRAAT__addAction" | "PRAAT__hideAction" | "PRAAT__showAction") { return None; }
        let i = p.interprete();
        let a = match args { Argumentos::Lista(l) => ui::UiForm_call(f, l), Argumentos::Texto(s) => ui::UiForm_parseString(p, &i, f, s) };
        match a {
            Ok(a) => praat_orden_propia(&f.nombre, &a.v.into_iter().map(|(n, v)| (n.to_string(), v)).collect::<Vec<_>>()).map(|r| r.map(|_| true)),
            Err(e) => Some(Err(e)),
        }
    }
}
impl Anfitrion for AnfitrionConVentanas {
    fn praat_doAction(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        let f = self.ventana.acciones.borrow().iter().find(|o| o.titulo.as_deref() == Some(command) && self.ejecutable(o)).and_then(|o| o.funcion.as_deref());
        match self.propia(p, f, args) { Some(r) => r, None => self.ventana.praat_doAction(p, command, args) }
    }
    fn praat_doMenuCommand(&self, p: &mut Praat, command: &str, args: Argumentos) -> R<bool> {
        // Tras praat_sortMenuCommands, «Search Praat manual...» de Objects precede al de Picture.
        let menu = busca_orden_de_menu(command);
        let f = menu.as_ref().and_then(|o| o.callback.as_deref()).or_else(|| {
            registro().menus.iter().find(|o| o.titulo.as_deref() == Some(command) && o.funcion.is_some()).and_then(|o| o.funcion.as_deref())
        });
        match self.propia(p, f, args) { Some(r) => r, None => self.ventana.praat_doMenuCommand(p, command, args) }
    }
    fn objetos(&self) -> Vec<ObjetoEnLista> { self.ventana.objetos() }
    fn selecciona(&self, id: i64, si: bool) { self.ventana.selecciona(id, si) }
    fn elimina(&self, id: i64) { self.ventana.elimina(id) }
    fn escribe_info(&self, texto: &str) { if self.ventana.efectos_permitidos() && !self.callado.get() { ENTERO.with(|e| e.borrow_mut().push_str(texto)); (self.info)(Some(texto)) } }
    fn vacia_info(&self) {
        if self.callado.get() { return }
        // Mientras corre un guion no se sabe si ha vaciado Info: el texto exacto se pone al acabar (con_praat).
        pon_info_entera(info_entera(), true);
        (self.info)(None)
    }
    fn aviso(&self, texto: &str) { Melder_warning(texto) }
    fn efectos_permitidos(&self) -> bool { self.ventana.efectos_permitidos() }
    fn abre_cuaderno(&self, _: &mut Praat, _: praat_interprete::IntRef, texto: &[char], archivo: &str) -> R<()> {
        let Some(f) = CUADERNO.with(|c| c.borrow().clone()) else { return throw("Cannot view a notebook from batch.") };
        con_fondo(|| f(&texto.iter().collect::<String>(), std::path::Path::new(archivo)))
    }
    fn pausas(&self) -> Rc<dyn VentanaDePausa> { Rc::new(Pausas) }
    fn editor_de_inicio(&self) -> Option<usize> { EDITOR_DE_INICIO.get() }
    fn busca_editor_por_nombre(&self, nombre: &str) -> Option<usize> { praat_findEditorFromString(nombre) }
    fn busca_editor_por_id(&self, id: i64) -> Option<usize> { praat_findEditorById(id) }
    fn editor_vigente(&self, editor: usize) -> bool { ventana_del_editor(editor).is_some() }
    fn ejecuta_orden_de_editor(&self, p: &mut Praat, i: &IntRef, editor: usize, orden: &str, args: Argumentos) -> R<()> {
        let Some(editores) = VENTANAS_DE_EDITOR.get() else { return throw("The editor has been closed."); };
        (editores.orden)(p, i, editor, orden, args)
    }
    fn con_demo(&self, f: &mut dyn FnMut() -> R<bool>) -> R<bool> { demo().map_or_else(sin_demo, |d| (d.dibuja)(f)) }
    fn demo_titulo(&self, titulo: &str) -> R<()> { demo().map_or_else(sin_demo, |d| (d.titulo)(titulo)) }
    fn demo_muestra(&self) -> R<()> { demo().map_or(Ok(()), |d| (d.muestra)()) }
    fn demo_espera(&self, i: &Pausa) -> R<()> {
        let Some(d) = demo() else { return throw("Cannot do demoWaitForInput() if the Demo window isn’t visible."); };
        (d.espera)(&detenido(i))
    }
    fn demo_sondea(&self, i: &Pausa) -> R<()> { demo().map_or(Ok(()), |d| (d.sondea)(&detenido(i))) }
    fn demo_entrada(&self, teclas: &str) -> R<bool> { Ok(demo().is_some_and(|d| (d.entrada)(teclas))) }
    fn demo_clic_en(&self, izq: f64, der: f64, abajo: f64, arriba: f64) -> R<bool> { Ok(demo().is_some_and(|d| (d.clic_en)(izq, der, abajo, arriba))) }
    fn demo_clic(&self) -> R<bool> { Ok(demo().is_some_and(|d| (d.clic)())) }
    fn demo_x(&self) -> R<f64> { Ok(demo().map_or(f64::NAN, |d| (d.x)())) }
    fn demo_y(&self) -> R<f64> { Ok(demo().map_or(f64::NAN, |d| (d.y)())) }
    fn demo_tecla_pulsada(&self) -> R<bool> { Ok(demo().is_some_and(|d| (d.tecla_pulsada)())) }
    fn demo_tecla(&self) -> R<char> { Ok(demo().map_or('\0', |d| (d.tecla)())) }
    fn demo_mayusculas(&self) -> R<bool> { Ok(demo().is_some_and(|d| (d.mayusculas)())) }
    fn demo_comando(&self) -> R<bool> { Ok(demo().is_some_and(|d| (d.comando)())) }
    fn demo_opcion(&self) -> R<bool> { Ok(demo().is_some_and(|d| (d.opcion)())) }
    fn elige_lectura(&self, titulo: &str) -> String {
        GuiFileSelect_getInfileNames(nulo(), titulo, false).into_iter().next().unwrap_or_default()
    }
    fn elige_escritura(&self, titulo: &str, nombre: &str) -> String {
        GuiFileSelect_getOutfileName(nulo(), titulo, nombre).unwrap_or_default()
    }
    fn elige_carpeta(&self, titulo: &str) -> String { GuiFileSelect_getFolderName(nulo(), titulo) }
    /// gui_trust: solo vale lo que conteste la persona. El intérprete no dice si `guion` es un cuaderno.
    fn pide_permiso(&self, guion: Option<&str>, accion: &str) -> R<Option<bool>> {
        let que = guion.map(|g| format!("“{g}”"));
        let message = if let Some(q) = que.as_deref() { [Some("The script"), Some(q), Some("requests permission to:"), Some(accion), None] }
            else { [Some("Your untitled script or notebook"), None, Some("requests permission to:"), Some(accion), None] };
        let si = format!("Yes, I allow this script{} to perform the action that it requests\n(and ask me again next time)", if guion.is_some() { "" } else { " or notebook" });
        let siempre = if guion.is_some() { "Yes, and I even allow this script to CONTROL MY COMPUTER from now on (i.e. to perform any action,\nincluding saving, deleting, calling system commands, and internetting), because I FULLY TRUST\nthe skills and intentions of the authors of the script AND of all the scripts called by it." }
            else { "(The option to allow this script or notebook to control your computer will be available\nafter you save the script or notebook. Until then, clicking here will allow only this one action.)" };
        GuiTrust_get(nulo(), message, [Some("CANCEL\n(because I don’t want the requested action to happen)"), Some(&si), Some(siempre), None, None]).map(|b| Some(b == 3))
    }
    /// do_askForTrust
    fn pide_confianza(&self, guion: Option<&str>) -> R<bool> {
        let que = guion.map(|g| format!("“{g}”"));
        let pide = "requests permission to control your computer (e.g. it may want to overwrite files,\ndelete folders, run system commands, and/or access the internet).";
        let solo = "Allow this only if you fully trust the intentions and skills of the author(s),\nAND the intentions and skills of the author(s) of the script(s) called by this script directly or indirectly.";
        let si = format!("Yes, I allow this script{} to CONTROL MY COMPUTER, because I fully trust the skills and\nintentions of its authors AND of those of the authors of any scripts called by it directly or indirectly.", if guion.is_some() { "" } else { " or notebook" });
        let message = [Some(if guion.is_some() { "The script" } else { "Your untitled script or notebook" }), que.as_deref(), Some(pide), Some(solo), None];
        GuiTrust_get(topShell(), message, [Some("CANCEL\n(because I don’t completely trust the authors’ skills and/or intentions)"), Some(&si), None, None, None]).map(|_| true)
    }
}
type AbreCuaderno = Rc<dyn Fn(&str, &std::path::Path) -> R<()>>;
thread_local!(static CUADERNO: RefCell<Option<AbreCuaderno>> = RefCell::default());
/// La ventana en que corre un cuaderno; la pone ../editores.
pub fn pon_abre_cuaderno(f: impl Fn(&str, &std::path::Path) -> R<()> + 'static) { CUADERNO.with(|c| *c.borrow_mut() = Some(Rc::new(f))) }
/// Las funciones de sys/DemoEditor, que instala praat-editores.
pub struct VentanaDemo {
    pub dibuja: fn(&mut dyn FnMut() -> R<bool>) -> R<bool>,
    pub titulo: fn(&str) -> R<()>,
    pub muestra: fn() -> R<()>,
    pub espera: fn(&Rc<dyn Pausable>) -> R<()>,
    pub sondea: fn(&Rc<dyn Pausable>) -> R<()>,
    pub entrada: fn(&str) -> bool,
    pub clic_en: fn(f64, f64, f64, f64) -> bool,
    pub clic: fn() -> bool,
    pub x: fn() -> f64,
    pub y: fn() -> f64,
    pub tecla_pulsada: fn() -> bool,
    pub tecla: fn() -> char,
    pub mayusculas: fn() -> bool,
    pub comando: fn() -> bool,
    pub opcion: fn() -> bool,
}
thread_local!(static DEMO: std::cell::Cell<Option<&'static VentanaDemo>> = const { std::cell::Cell::new(None) });
fn demo() -> Option<&'static VentanaDemo> { DEMO.get() }
fn sin_demo<T>() -> R<T> { throw("Demo window not created.") }
pub fn pon_ventana_demo(demo: &'static VentanaDemo) { DEMO.set(Some(demo)) }
/// Las ventanas de editor que pueden recibir órdenes de un intérprete.
pub struct VentanasDeEditor {
    pub ventana: fn(usize) -> Option<(GuiWindow, String)>,
    pub orden: fn(&mut Praat, &IntRef, usize, &str, Argumentos) -> R<()>,
}
thread_local! {
    static VENTANAS_DE_EDITOR: std::cell::Cell<Option<&'static VentanasDeEditor>> = const { std::cell::Cell::new(None) };
    static EDITOR_DE_INICIO: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}
pub fn pon_ventanas_de_editor(editores: &'static VentanasDeEditor) { VENTANAS_DE_EDITOR.set(Some(editores)) }
fn ventana_del_editor(editor: usize) -> Option<(GuiWindow, String)> { (VENTANAS_DE_EDITOR.get()?.ventana)(editor) }
/// El editor dueño de los intérpretes que se crean al abrir o ejecutar un guion desde una ventana.
pub fn con_editor_de_inicio<T>(editor: Option<usize>, f: impl FnOnce() -> T) -> T {
    let antes = EDITOR_DE_INICIO.replace(editor);
    let r = f();
    EDITOR_DE_INICIO.set(antes);
    r
}
/// El intérprete detenido, para UiPause.
struct Detenido(Pausa, String);
impl Pausable for Detenido {
    fn contiene_interprete(&self, i: &IntRef) -> bool { self.0.contiene_interprete(i) }
    fn isInSecondPass(&self) -> bool { self.0.isInSecondPass() }
    fn pon_isInSecondPass(&self, si: bool) { self.0.pon_isInSecondPass(si) }
    fn lineNumber(&self) -> i64 { self.0.lineNumber() }
    fn haltAll(&self) { self.0.haltAll() }
    fn resumeFromTop(&self) -> R<()> { con_fondo(|| conector().con_praat(|p| p.resumeFromTop(&self.0))) }
    fn optionalDynamicEnvironmentEditor(&self) -> Option<usize> { self.0.editor_dinamico().filter(|editor| ventana_del_editor(*editor).is_some()) }
    fn optionalDynamicEditorEnvironmentClassName(&self) -> String { self.1.clone() }
    fn Interpreter_stop(&self) { self.0.Interpreter_stop() }
    fn addVariables(&self, v: Vec<(String, Stackel)>) { let _ = self.0.addVariables(v); }
}
fn detenido(i: &Pausa) -> Rc<dyn Pausable> { Rc::new(Detenido(i.clone(), i.editor_dinamico().and_then(ventana_del_editor).map_or_else(String::new, |(_, clase)| clase))) }
fn ventana_de_pausa(i: &Pausa) -> GuiWindow { i.editor_dinamico().and_then(ventana_del_editor).map_or_else(topShell, |(ventana, _)| ventana) }
/// Los formularios de pausa de un guion.
struct Pausas;
impl VentanaDePausa for Pausas {
    fn empieza(&self, i: &Pausa, titulo: &str) -> R<()> { UiPause_begin(ventana_de_pausa(i), titulo, &detenido(i)) }
    fn campo(&self, campo: Campo) -> R<()> {
        match &campo {
            Campo::Texto { tipo, etiqueta: e, valor: v, lineas: n } => match *tipo {
                "real" => UiPause_real(e, v), "positive" => UiPause_positive(e, v), "integer" => UiPause_integer(e, v), "natural" => UiPause_natural(e, v), "word" => UiPause_word(e, v), "sentence" => UiPause_sentence(e, v),
                "text" => UiPause_text(e, v, *n), "infile" => UiPause_infile(e, v, *n), "outfile" => UiPause_outfile(e, v, *n), "folder" => UiPause_folder(e, v, *n), t => throw(format!("campo {t}")),
            },
            Campo::Vector { tipo, etiqueta: e, formato: f, valor: v, lineas: n } => match *tipo {
                "realvector" => UiPause_realvector(e, *f, v, *n), "positivevector" => UiPause_positivevector(e, *f, v, *n), "integervector" => UiPause_integervector(e, *f, v, *n), _ => UiPause_naturalvector(e, *f, v, *n),
            },
            Campo::Booleano { etiqueta, valor } => UiPause_boolean(etiqueta, *valor),
            Campo::Opciones { tipo, etiqueta, valor } => if *tipo == "choice" { UiPause_choice(etiqueta, *valor) } else { UiPause_optionmenu(etiqueta, *valor) },
            Campo::Opcion(o) => UiPause_option(o),
            Campo::Comentario { tipo, texto } => if *tipo == "heading" { UiPause_heading(texto) } else { UiPause_comment(texto) },
        }
    }
    fn fin(&self, i: &Pausa, omision: i64, cancela: i64, botones: &[String]) -> R<i64> {
        UiPause_end(omision as i32, cancela as i32, &botones.iter().map(|b| b.as_str()).collect::<Vec<_>>(), &detenido(i)).map(|x| x as i64)
    }
    fn pauseScript(&self, i: &Pausa, texto: &str) -> R<()> { UiPause_pauseScript(ventana_de_pausa(i), &detenido(i), texto) }
}
/// autoPraatBackground
pub fn con_fondo<T>(f: impl FnOnce() -> T) -> T { praat_background(); let r = f(); praat_foreground(); r }
thread_local!(static CONECTOR: RefCell<Option<Rc<Conector>>> = RefCell::default());
/// El conector instalado: por él corren los guiones de las ventanas.
pub fn conector() -> Rc<Conector> { CONECTOR.with(|c| c.borrow().clone()).expect("falta Conector::instala") }
/// `Programa` sobre praat-ordenes, que busca cada orden por su título.
pub struct Conector { pub anfitrion: Rc<AnfitrionConVentanas>, praat: RefCell<Praat> }
impl Conector {
    /// `info` recibe lo que se escribe en la ventana Info, y `None` cuando toca enseñarlo.
    pub fn new(info: impl Fn(Option<&str>) + 'static) -> Rc<Self> {
        let anfitrion = Rc::new(AnfitrionConVentanas { ventana: Rc::new(Ventana::new()), info: Rc::new(info), callado: Default::default() });
        Rc::new(Self { praat: RefCell::new(Praat::new(anfitrion.clone())), anfitrion })
    }
    /// Se pone como el programa de las ventanas y calcula las fórmulas de sus formularios.
    pub fn instala(self: &Rc<Self>) {
        self.anfitrion.ventana.datos_cambiados.set(Some(praat_dataChanged));
        self.anfitrion.ventana.cuenta_widgets.set(Some(Gui_getNumberOfMotifWidgets));
        pon_programa(Some(self.clone()));
        CONECTOR.with(|c| *c.borrow_mut() = Some(self.clone()));
        let yo = self.clone();
        pon_evaluador(move |s, que| yo.con_praat(|p| {
            let i = p.Interpreter_createFromEnvironment(None)?;
            let tipo = match que { Que::Numero => EXPRESSION_TYPE_NUMERIC, Que::Vector => EXPRESSION_TYPE_NUMERIC_VECTOR, Que::Matriz => EXPRESSION_TYPE_NUMERIC_MATRIX, Que::Textos => EXPRESSION_TYPE_STRING_ARRAY };
            Ok(match p.expresion(&i, s, tipo)? {
                Resultado::Numero(x) => Stackel::Numero(x), Resultado::Vector(v) => Stackel::Vector(v), Resultado::Matriz(m) => Stackel::Matriz(m), Resultado::Textos(t) => Stackel::Textos(t), Resultado::Texto(s) => Stackel::Texto(s),
            })
        }))
    }
    /// El estado del lenguaje. Si una orden se pide mientras corre otra, tiene uno propio, con la misma lista de objetos.
    pub fn con_praat<T>(&self, f: impl FnOnce(&mut Praat) -> T) -> T {
        let a = &self.anfitrion;
        let corre = |p: &mut Praat| {
            a.callado.set(true); p.Melder_clearInfo(); p.MelderInfo_write(&info_entera()); a.callado.set(false);
            let r = f(p);
            let t = p.Melder_getInfo().to_string();
            if t != info_entera() { pon_info_entera(t, true) }
            r
        };
        match self.praat.try_borrow_mut() { Ok(mut p) => corre(&mut p), Err(_) => corre(&mut Praat::new(self.anfitrion.clone())) }
    }
}
impl Programa for Conector {
    fn objetos(&self) -> Vec<Objeto> {
        self.anfitrion.objetos().into_iter().map(|o| { let clase = o.objeto.borrow().class_info().name.to_string(); Objeto { id: o.id, clase, nombre: o.nombre, seleccionado: o.seleccionado } }).collect()
    }
    fn selecciona(&self, id: i64, si: bool) { self.anfitrion.selecciona(id, si) }
    fn objeto(&self, id: i64) -> Option<praat_interprete::Obj> { self.anfitrion.objetos().into_iter().find(|o| o.id == id).map(|o| o.objeto) }
    fn publica(&self, x: Box<dyn praat_objetos::thing::Data>) -> R<()> {
        self.anfitrion.ventana.nuevo(x, None, "")?;
        // praat_updateSelection: solo queda seleccionado lo que se acaba de crear.
        for o in self.anfitrion.ventana.lista.borrow_mut().iter_mut() { o.seleccionado = o.creandose; o.creandose = false }
        Ok(())
    }
    /// Sin intérprete, como en C++: guardar desde una ventana no pide permiso.
    fn ejecuta(&self, accion: bool, titulo: &str, funcion: &str, args: &[Stackel]) -> R<()> {
        self.con_praat(|p| self.anfitrion.ventana.ejecuta_de_ventana(p, accion, funcion, titulo, args))
    }
    /// DO_RunTheScriptFromAnyAddedMenuCommand: con autoPraatBackground.
    fn guion(&self, ruta: &str) -> R<()> {
        con_fondo(|| con_editor_de_inicio(None, || self.con_praat(|p| p.praat_executeScriptFromFileNameWithArguments(&format!("\"{ruta}\"")))))
    }
    fn clase(&self, nombre: &str) -> R<()> { praat_interprete::ejecucion_objetos::clase(nombre).map(|_| ()) }
    fn con_dibujo(&self, f: &mut dyn FnMut(&mut praat_graficos::Picture)) { f(&mut self.anfitrion.ventana.dibujo.borrow_mut().picture) }
}
