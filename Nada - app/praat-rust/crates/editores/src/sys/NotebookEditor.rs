// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/NotebookEditor.h y sys/NotebookEditor.cpp: la ventana de un cuaderno.
//! Copyright (C) 2023,2024,2026 Paul Boersma
use crate::*;
use praat_interprete::IntRef;
use praat_melder::readtext::MelderReadText;
use praat_melder::Context;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

editor! { structNotebookEditor as NotebookEditor : structTextEditor => structTextEditor, structEditor, structDataGui ; {
    /// En C++, el primero de su pila de intérpretes.
    interpreter: Option<IntRef> = None,
    argsDialog: UiForm = nulo(),
} }
thread_local! { static theReferencesToAllOpenNotebookEditors: RefCell<Vec<NotebookEditor>> = RefCell::default(); }
pub fn cuadernos_abiertos() -> Vec<NotebookEditor> { theReferencesToAllOpenNotebookEditors.with(|t| t.borrow().clone()) }
pub fn NotebookEditors_dirty() -> bool { cuadernos_abiertos().iter().any(|e| e.dirty) }
fn corriendo(me: NotebookEditor) -> bool { me.interpreter.as_ref().is_some_and(|i| i.try_borrow().map_or(true, |i| i.running)) }
fn no_si_corre(me: NotebookEditor) -> R<()> { if corriendo(me) { throw("The notebook is already running (paused). Please close or continue the pause, trust or demo window.") } else { Ok(()) } }
fn con_inclusiones(me: NotebookEditor, text: String, soloUnaVez: bool) -> R<String> {
    let mut t: Vec<char> = text.chars().collect();
    en_el_interprete(Yo::NULO, me.file.as_deref(), |p| p.Melder_includeIncludeFiles(&mut t, soloUnaVez))?;
    Ok(t.into_iter().collect())
}
/// El cuaderno en marcha: una ventana de manual que empieza por su primera página. Los argumentos se leen y no se usan, como en Praat («BUG» en ManPage.cpp).
pub fn cuaderno_en_marcha(text: &str, file: Option<&Path>) -> R<Manual> {
    let mut readText = MelderReadText::from_text(text);
    let manPages = Rc::new(RefCell::new(praat_manual::Paginas::ManPages_createFromText(&mut readText, file.unwrap_or(Path::new("")))?));
    let titulo = manPages.borrow().pages[0].title.clone();
    Manual_create(&titulo, manPages, true)
}
fn menu_cb_run(mut me: NotebookEditor, _: EditorCommand, _: Envio) -> R<()> {
    no_si_corre(me)?;
    let file = me.file.clone();
    let i = en_el_interprete(Yo::NULO, None, |p| p.Interpreter_createFromEnvironment(file.as_ref().map(|f| f.to_string_lossy()).as_deref()))?;
    me.interpreter = Some(i.clone());
    let (text, startOfSelection, endOfSelection) = GuiText_getStringAndSelectionPosition(me.textWidget);
    if text.starts_with('"') {
        let text = con_inclusiones(me, text, true)?;
        let t: Vec<char> = text.chars().collect();
        if i.borrow_mut().Interpreter_readParameters(&t)? != 0 {
            me.argsDialog = Interpreter_createForm(&i, me.windowForm, Rc::new(move |f| {
                let text = con_inclusiones(me, GuiText_getString(me.textWidget), true)?;
                let i = me.interpreter.clone().expect("interpreter");
                en_el_interprete(Yo::NULO, None, |p| Interpreter_getArgumentsFromDialog(p, &i, f))?;
                con_fondo(|| cuaderno_en_marcha(&text, me.file.as_deref())).map(|_| ())
            }), false)?;
            return UiForm_do(me.argsDialog, false);
        }
        con_fondo(|| cuaderno_en_marcha(&text, file.as_deref())).map(|_| ())
    } else if text.contains("\n####################") {
        let mut readText = MelderReadText::from_text(&text);
        let mut you = praat_manual::Paginas::ManPages_create();
        let startingPage = you.ManPages_addPagesFromNotebookReader(&mut readText, startOfSelection, endOfSelection)?;
        let titulo = you.pages[startingPage.clamp(1, you.pages.len().max(1) as i64) as usize - 1].title.clone();
        Manual_create(&titulo, Rc::new(RefCell::new(you)), true).map(|_| ())
    } else {
        throw("A Praat notebook should either start with a title between straight double quotes (\"\"), or contain multiple such pieces separated by \"####################\" (or longer) lines on all sides.")
    }
}
fn menu_cb_runChunk(mut me: NotebookEditor, _: EditorCommand, _: Envio) -> R<()> {
    no_si_corre(me)?;
    let Some(text) = GuiText_getSelection(me.textWidget) else { return throw("No text selected.") }; // TODO: replace with chunk
    let text: Vec<char> = con_inclusiones(me, text, false)?.chars().collect();
    let file = me.file.clone();
    con_fondo(|| en_el_interprete(Yo::NULO, file.as_deref(), |p| {
        let i = p.Interpreter_createFromEnvironment(None)?;
        me.interpreter = Some(i.clone());
        p.runDown_con(i, &text, true)
    }))
}
fn menu_cb_expandIncludeFiles(me: NotebookEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_setString(me.textWidget, &con_inclusiones(me, GuiText_getString(me.textWidget), true)?); Ok(()) }

pub fn NotebookEditor_createFromText(initialText: Option<&str>) -> R<NotebookEditor> {
    let mut me = NotebookEditor::nuevo(Default::default());
    me.classInfo = &cNotebookEditor;
    TextEditor_init(me, initialText).context(|| "Notebook window not created.".into())?;
    theReferencesToAllOpenNotebookEditors.with(|t| t.borrow_mut().push(me));
    Ok(me)
}
pub fn NotebookEditor_createFromNotebook_canBeNull(notebook: &Path) -> R<Option<NotebookEditor>> {
    if let Some(editor) = cuadernos_abiertos().into_iter().find(|e| e.file.as_deref() == Some(notebook)) {
        Editor_raise(editor);
        let mut s = cat!("The notebook ", MelderFile_messageName(notebook), " is already open and has been moved to the front.");
        if editor.dirty { s += "\nChoose “Reopen from disk” if you want to revert to the old version." }
        Melder_flushError(&MelderError(s), "");
        return Ok(None);
    }
    let text = MelderFile_readText(notebook).context(|| "Notebook window not created.".into())?;
    let mut me = NotebookEditor_createFromText(Some(&text)).context(|| "Notebook window not created.".into())?;
    me.file = Some(notebook.into());
    me.v_nameChanged();
    Ok(Some(me))
}

pub struct claseNotebookEditor; pub const cNotebookEditor: claseNotebookEditor = claseNotebookEditor;
impl Clase for claseNotebookEditor {
    fn nombre(&self) -> &'static str { "NotebookEditor" }
    fn madre(&self) -> &'static dyn Clase { &cTextEditor }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_extension(&self, _: DataGui) -> &'static str { ".praatnb" }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: NotebookEditor = dg.como();
        if me.argsDialog.si() { UiForm_destroy(std::mem::replace(&mut me.argsDialog, nulo())) }
        theReferencesToAllOpenNotebookEditors.with(|t| t.borrow_mut().retain(|e| *e != me));
        cTextEditor.v9_destroy(dg)
    }
    fn v_nameChanged(&self, dg: DataGui) {
        let me: NotebookEditor = dg.como();
        let dirtinessAlreadyShown = GuiWindow_setDirty(me.windowForm, me.dirty);
        let nombre = me.file.as_ref().map_or("untitled notebook".into(), |f| cat!("Notebook ", MelderFile_messageName(f)));
        GuiShell_setTitle(me.windowForm, &cat!(nombre, if me.dirty && !dirtinessAlreadyShown { " (modified)" } else { "" }))
    }
    fn v_goAway(&self, dg: DataGui) {
        if corriendo(dg.como()) { Melder_flushError(&MelderError("Cannot close the NotebookEditor while the notebook is running or paused.\nPlease close or continue the pause, trust or demo window.".into()), "") }
        else { cTextEditor.v_goAway(dg) }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: NotebookEditor = dg.como();
        cTextEditor.v_createMenus(dg);
        let pon = |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| { Editor_addCommand(me, menu, titulo, flags, f); };
        pon("File", "-- close --", 0, None);
        pon("Convert", "-- expand --", 0, None);
        pon("Convert", "Expand include files", 0, cb!(menu_cb_expandIncludeFiles));
        Editor_addMenu(me, "Run", 0);
        pon("Run", "Run", 'R' as u32, cb!(menu_cb_run));
        pon("Run", "Run chunk", 'T' as u32, cb!(menu_cb_runChunk));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cTextEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "About NotebookEditor", '?' as u32, cb!(|_: NotebookEditor, _, _| { Melder_help("NotebookEditor"); Ok(()) }));
        EditorMenu_addCommand(menu, "Scripting tutorial", 0, cb!(|_: NotebookEditor, _, _| { Melder_help("Scripting"); Ok(()) }));
        EditorMenu_addCommand(menu, "Scripting examples", 0, cb!(|_: NotebookEditor, _, _| { Melder_help("Scripting examples"); Ok(()) }));
        EditorMenu_addCommand(menu, "Praat script", 0, cb!(|_: NotebookEditor, _, _| { Melder_help("Praat script"); Ok(()) }));
        EditorMenu_addCommand(menu, "Formulas tutorial", 0, cb!(|_: NotebookEditor, _, _| { Melder_help("Formulas"); Ok(()) }));
        EditorMenu_addCommand(menu, "Functions", 0, cb!(|_: NotebookEditor, _, _| { Melder_help("Functions"); Ok(()) }));
    }
}
