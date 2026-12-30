// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/praat.cpp. Copyright (C) 1992-2026 Paul Boersma.
//! Solo la ventana de objetos. La lista de verdad es la del programa: `praat_updateSelection` pone la de la ventana al día.
use crate::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const WINDOW_WIDTH: i32 = 520;
const WINDOW_HEIGHT: i32 = 700;
thread_local! {
    static praatList_objects: Cell<GuiList> = const { Cell::new(nulo()) };
    static LISTA: RefCell<Vec<Objeto>> = const { RefCell::new(vec![]) };
    pub static QUIT: Cell<UiForm> = const { Cell::new(nulo()) };
    static SALIDA: RefCell<Option<Rc<dyn Fn(i32)>>> = const { RefCell::new(None) };
    static SIN_GUARDAR: RefCell<Option<Rc<dyn Fn() -> bool>>> = const { RefCell::new(None) };
}
pub fn praat_listaDeObjetos() -> GuiList { praatList_objects.get() }
pub fn praatP_menuBar() -> GuiWindow { topShell() }

/// Cuántos objetos hay seleccionados, en total o de una clase exacta.
pub fn praat_numberOfSelected(clase: Option<&str>) -> i64 { LISTA.with(|l| l.borrow().iter().filter(|o| o.seleccionado && clase.is_none_or(|c| c == o.clase)).count() as i64) }
/// Lo que en C++ hacen praat_new, praat_removeObject, praat_select, praat_list_renameAndSelect y praat_updateSelection cada una en su momento.
/// Si algo ha cambiado, se rehacen los botones.
pub fn praat_updateSelection() {
    let nuevos = programa().objetos();
    let viejos = LISTA.with(|l| l.borrow().clone());
    if nuevos == viejos { return; }
    // To prevent synchronization problems, kill editors before killing the data. Un editor de varios objetos se destruye una vez.
    for o in viejos.iter().filter(|o| !nuevos.iter().any(|n| n.id == o.id)) {
        for x in editores_de(o.id) { praat_Editor_destruction(&x); x.destruye() }
        EDITORES.with(|e| e.borrow_mut().remove(&o.id));
    }
    let me = praatList_objects.get();
    if me.si() {
        let mut quedan = viejos;
        for i in (0..quedan.len()).rev() { if !nuevos.iter().any(|o| o.id == quedan[i].id) { GuiList_deleteItem(me, i as i64 + 1); quedan.remove(i); } }
        for (i, o) in nuevos.iter().enumerate() {
            let p = i as i64 + 1;
            match quedan.get(i) {
                None => GuiList_insertItem(me, &o.conId(), p),
                Some(v) if v.completo() != o.completo() => GuiList_replaceItem(me, &o.conId(), p),
                _ => (),
            }
        }
        LISTA.with(|l| *l.borrow_mut() = nuevos);
        if !Melder_backgrounding() { seleccion_en_lista() }
    } else { LISTA.with(|l| *l.borrow_mut() = nuevos) }
    praat_show()
}
fn seleccion_en_lista() {
    let me = praatList_objects.get();
    let estan = GuiList_getSelectedPositions(me);
    for (i, o) in LISTA.with(|l| l.borrow().clone()).iter().enumerate() {
        let p = i as i64 + 1;
        if o.seleccionado && !estan.contains(&p) { GuiList_selectItem(me, p) } else if !o.seleccionado && estan.contains(&p) { GuiList_deselectItem(me, p) }
    }
}
/// Lo que la lista de objetos pide a la ventana que edita un objeto.
pub trait EditorDeObjeto {
    /// Editor_dataChanged. `sender` es el editor que ha cambiado los datos, que también recibe el aviso.
    fn dataChanged(&self, sender: Option<&Rc<dyn EditorDeObjeto>>);
    /// Destruye la ventana, porque el objeto se va a borrar.
    fn destruye(&self);
    /// Identificador de la ventana y su nombre para `editor` y `editor()`.
    fn referencia_para_guion(&self) -> Option<(usize, String)> { None }
}
type Editores = [Option<Rc<dyn EditorDeObjeto>>; praat_MAXNUM_EDITORS];
thread_local!(static EDITORES: RefCell<std::collections::HashMap<i64, Editores>> = RefCell::default());
fn editores_de(id: i64) -> Vec<Rc<dyn EditorDeObjeto>> { EDITORES.with(|e| e.borrow().get(&id).map_or(vec![], |x| x.iter().flatten().cloned().collect())) }
pub(crate) fn praat_findEditorFromString(nombre: &str) -> Option<usize> {
    let nombre = nombre.trim_start_matches(' ');
    let abreviado = nombre.as_bytes().first().is_some_and(u8::is_ascii_uppercase);
    for objeto in programa().objetos().into_iter().rev() {
        for editor in editores_de(objeto.id) {
            let Some((referencia, titulo)) = editor.referencia_para_guion() else { continue };
            let candidato = if abreviado { titulo.split_once(' ').map(|(_, resto)| resto) } else { Some(titulo.as_str()) };
            if candidato == Some(nombre) { return Some(referencia); }
        }
    }
    None
}
pub(crate) fn praat_findEditorById(id: i64) -> Option<usize> {
    if !programa().objetos().iter().any(|objeto| objeto.id == id) { return None; }
    editores_de(id).into_iter().find_map(|editor| editor.referencia_para_guion().map(|(referencia, _)| referencia))
}
fn mismo(a: &Rc<dyn EditorDeObjeto>, b: &Rc<dyn EditorDeObjeto>) -> bool { std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)) }
/// praat_installEditor, 2, 3 y N, según cuántos objetos sean: o cabe en todos o no se pone en ninguno.
pub fn praat_installEditor(editor: &Rc<dyn EditorDeObjeto>, ids: &[i64]) -> R<()> {
    EDITORES.with(|e| {
        let mut e = e.borrow_mut();
        if ids.iter().any(|i| e.get(i).is_some_and(|x| x.iter().all(|x| x.is_some()))) {
            if ids.len() > 3 { return throw(format!("Cannot view the same object in more than {praat_MAXNUM_EDITORS} windows.")); }
            return throw(format!("(praat_installEditor{}:) Cannot have more than {praat_MAXNUM_EDITORS} editors with one object.", if ids.len() == 1 { "".into() } else { ids.len().to_string() }));
        }
        for i in ids { if let Some(x) = e.entry(*i).or_default().iter_mut().find(|x| x.is_none()) { *x = Some(editor.clone()) } }
        Ok(())
    })
}
/// cb_Editor_destruction: lo llama el editor al cerrarse.
pub fn praat_Editor_destruction(me: &Rc<dyn EditorDeObjeto>) { EDITORES.with(|e| for x in e.borrow_mut().values_mut().flatten() { if x.as_ref().is_some_and(|x| mismo(x, me)) { *x = None } }) }
/// cb_Editor_dataChanged: avisa a todos los editores de los objetos que edita `me`, también a él.
pub fn praat_Editor_dataChanged(me: &Rc<dyn EditorDeObjeto>) {
    for o in programa().objetos() { let e = editores_de(o.id); if e.iter().any(|x| mismo(x, me)) { for x in e { x.dataChanged(Some(me)) } } }
}
pub fn praat_dataChanged(id: i64) { for x in editores_de(id) { x.dataChanged(None) } }
/// praat_background: mientras corre un guion no se tocan los botones ni la selección.
pub fn praat_background() {
    if Melder_backgrounding() { return; }
    BACKGROUNDING.set(true);
    if !batch() { GuiList_deselectAllItems(praatList_objects.get()); praat_show() }
}
pub fn praat_foreground() {
    if !Melder_backgrounding() { return; }
    BACKGROUNDING.set(false);
    if !batch() {
        praat_updateSelection();
        seleccion_en_lista();
        praat_show();
        // Al terminar el guion, la ventana Picture debe reflejar también los
        // trazos y la selección antes de abrir el siguiente diálogo de archivo.
        praat_picture_actualiza("script");
    }
}
fn gui_cb_list_selectionChanged(me: GuiList) {
    let selected = GuiList_getSelectedPositions(me);
    let mut l = LISTA.with(|l| l.borrow().clone());
    let p = programa();
    let mut first = true;
    for (i, o) in l.iter_mut().enumerate() {
        o.seleccionado = selected.contains(&(i as i64 + 1));
        p.selecciona(o.id, o.seleccionado);
        if o.seleccionado { UiHistory_write(&format!("\n{}: \"{}\"", if first { "selectObject" } else { "plusObject" }, o.completo().replace('"', "\"\""))); first = false }
    }
    LISTA.with(|x| *x.borrow_mut() = l);
    praat_show()
}
/// El nombre que se propone al guardar. Una extensión con punto es ya el nombre entero.
pub fn nombrePorOmision(extension: Option<&str>) -> String {
    if let Some(e) = extension.filter(|e| e.contains('.')) { return e.into(); }
    let l: Vec<_> = LISTA.with(|l| l.borrow().iter().filter(|o| o.seleccionado).cloned().collect());
    match (&l[..], extension) {
        ([o], e) => format!("{}.{}", o.nombre.chars().take(200).collect::<String>(), e.unwrap_or(&o.clase)),
        (_, None) => "praat.Collection".into(),
        (_, Some(e)) => format!("praat.{e}"),
    }
}
pub fn praat_write_do(dia: UiForm, extension: Option<&str>) -> R<()> { UiOutfile_do(dia, &nombrePorOmision(extension)) }

/// El texto de Buttons.txt: los botones que se han añadido, escondido o enseñado.
pub fn praat_botones() -> String {
    let mut b = String::from("# Buttons (1).\n# This file is generated automatically when you quit the Praat program.\n# It contains the buttons that you added interactively to the fixed or dynamic menus,\n# and the buttons that you hid or showed.\n\n");
    praat_saveAddedMenuCommands(&mut b);
    praat_saveToggledMenuCommands(&mut b);
    praat_saveAddedActions(&mut b);
    praat_saveToggledActions(&mut b);
    b
}
/// Qué hacer al salir, en lugar de terminar el proceso. Guardar las preferencias y los botones es cosa de quien llama.
pub fn pon_salida(f: Option<Rc<dyn Fn(i32)>>) { SALIDA.with(|s| *s.borrow_mut() = f) }
/// ScriptEditors_dirty () || NotebookEditors_dirty ()
pub fn pon_sinGuardar(f: Option<Rc<dyn Fn() -> bool>>) { SIN_GUARDAR.with(|s| *s.borrow_mut() = f) }
fn praat_exit(exit_code: i32) {
    praat_picture_exit();
    match SALIDA.with(|s| s.borrow().clone()) { Some(f) => f(exit_code), None => std::process::exit(exit_code) }
}
pub fn DO_Quit() -> R<()> {
    let mut dia = QUIT.get();
    if dia.nulo() {
        dia = UiForm_create(topShell(), "Confirm Quit", Rc::new(|_| { praat_exit(0); Ok(()) }), None, Some("Quit"));
        UiForm_addComentario(dia, Tipo::COMMENT, "label1", "You have objects in your list!")?;
        UiForm_addComentario(dia, Tipo::COMMENT, "label2", "Do you still want to quit?")?;
        UiForm_finish(dia);
        QUIT.set(dia)
    }
    let objetos = LISTA.with(|l| !l.borrow().is_empty());
    let guiones = SIN_GUARDAR.with(|s| s.borrow().clone()).is_some_and(|f| f());
    if !objetos && !guiones { praat_exit(0); return Ok(()); }
    UiForm_setString(dia, "label1", match (objetos, guiones) { (true, true) => "You have objects in your list, and unsaved scripts or notebooks!", (false, _) => "You have unsaved scripts or notebooks!", _ => "You have objects in your list!" });
    UiForm_setString(dia, "label2", "Do you still want to quit Praat?");
    UiForm_do(dia, false)
}
/// La parte de ventanas de praat_init. `GuiWin_initialize1` y `2` y `pon_programa` van antes.
pub fn praat_init(hidePicture: bool) {
    Gui_setQuitApplicationCallback(|| if let Err(e) = DO_Quit() { Melder_flushError(&e, "") });
    let mut raam: GuiWindow = nulo();
    if batch() { BACKGROUNDING.set(true) } else {
        let [x, y, ..] = Gui_getWindowPositioningBounds();
        raam = GuiWindow_create((x + 10.0) as i32, y as i32, WINDOW_WIDTH, WINDOW_HEIGHT, 450, 250, "Praat Objects", cb(|()| { Gui_runQuitApplicationCallback(); Ok(()) }), 0);
        TOP_SHELL.set(raam);
        GuiApp_setApplicationShell(raam.d_xmShell);
        GuiThing_show(raam);
        GuiWindow_addMenuBar(raam)
    }
    praat_addMenus(raam);
    if !batch() {
        let arriba = Machine_getMenuBarBottom();
        GuiLabel_createShown(raam, 3, -250, arriba + 5, arriba + 5 + Gui_LABEL_HEIGHT, "Objects:", 0);
        let l = GuiList_create(raam, 0, -250, arriba + 26, -100, true, Some(" Objects "));
        praatList_objects.set(l);
        GuiList_setSelectionChangedCallback(l, cb(|e: GuiListEvent| { gui_cb_list_selectionChanged(e.list); Ok(()) }));
        GuiThing_show(l)
    }
    praat_addFixedButtons(raam);
    if !batch() {
        praat_actions_createDynamicMenu(raam);
        GuiThing_show(raam);
        Gui_injectMessageProcs(raam)
    }
    praat_picture_init(!hidePicture)
}
/// praat_run hasta el bucle: los últimos menús y el orden. `botones`, lo que haya que ejecutar de Buttons.txt.
pub fn praat_run(botones: impl FnOnce()) {
    praat_addMenus2();
    repasa("praat_run");
    PHASE.set(praat_STARTING_UP);
    if batch() { return; }
    PHASE.set(praat_READING_BUTTONS);
    botones();
    praat_sortMenuCommands();
    praat_sortActions();
    PHASE.set(praat_HANDLING_EVENTS)
}
/// Olvida todo, para volver a empezar en el mismo hilo. Solo para pruebas.
pub fn praat_olvida() {
    olvida_ordenes(); olvida_acciones(); olvida_formularios();
    PHASE.set(0); BACKGROUNDING.set(false); TOP_SHELL.set(nulo()); praatList_objects.set(nulo()); QUIT.set(nulo());
    LISTA.with(|l| l.borrow_mut().clear());
    EDITORES.with(|e| e.borrow_mut().clear())
}
