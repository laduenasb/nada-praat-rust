// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/ScriptEditor.h y sys/ScriptEditor.cpp: la ventana de un guion. Interpreter_createForm e Interpreter_getArgumentsFromDialog son de sys/Interpreter.cpp.
//! Copyright (C) 1997-2005,2007-2018,2020-2026 Paul Boersma
use crate::*;
use praat_interprete::interprete::{Script, Tipo as TipoDeParametro};
use praat_interprete::{anfitrion::Argumentos, IntRef, Praat};
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

editor! { structScriptEditor as ScriptEditor : structTextEditor => structTextEditor, structEditor, structDataGui ; {
    /// Se pone al crearlo y no cambia nunca.
    optionalOwningEditorClassName: Option<String> = None,
    /// Se pone al crearlo y pasa a ser nulo si se cierra el editor.
    optionalReferenceToOwningEditor: Editor = Yo::NULO,
    /// En C++, el primero de su pila de intérpretes: el que espera los argumentos o el último que corrió.
    interpreter: Option<IntRef> = None,
    argsDialog: UiForm = nulo(),
} }
impl structScriptEditor { pub fn wasCreatedInAnEditor(&self) -> bool { self.optionalOwningEditorClassName.is_some() } }
thread_local! {
    static theReferencesToAllOpenScriptEditors: RefCell<Vec<ScriptEditor>> = RefCell::default();
    /// theKnownScripts: los guiones que se han abierto o corrido, y si se confía en ellos.
    static CONOCIDOS: RefCell<Vec<Rc<Script>>> = RefCell::default();
}
pub fn guiones_abiertos() -> Vec<ScriptEditor> { theReferencesToAllOpenScriptEditors.with(|t| t.borrow().clone()) }
/// Are there any modified and unsaved scripts? Ask before quitting the program.
pub fn ScriptEditors_dirty() -> bool { guiones_abiertos().iter().any(|e| e.dirty) }
/// Script_rememberDuringThisAppSession_move y Script_find.
fn Script_recuerda(ruta: &Path) -> Rc<Script> {
    let ruta = ruta.to_string_lossy().into_owned();
    CONOCIDOS.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(s) = c.iter().find(|s| s.ruta == ruta) { return s.clone(); }
        c.push(Rc::new(Script { ruta, confiado: Cell::new(false) }));
        c.last().unwrap().clone()
    })
}
/// Interpreter_rememberScript. `fullTrust` solo es cierto si la persona ha elegido «Run with FULL TRUST».
fn Interpreter_rememberScript(me: &IntRef, scriptFile: Option<&Path>, fullTrust: bool) {
    let Some(f) = scriptFile else { return };
    let s = Script_recuerda(f);
    if fullTrust { s.confiado.set(true) }
    me.borrow_mut().script = Some(s);
}
/// La dirección distingue cada ventana: `forget` la quita de la lista sin reutilizar su memoria.
fn editor_por_referencia(referencia: usize) -> Option<Editor> {
    editores().into_iter().find(|me| me.dir() == referencia && !me.destruido)
}
pub(crate) fn instala_entorno_de_editor() {
    static EDITORES: VentanasDeEditor = VentanasDeEditor {
        ventana: |referencia| editor_por_referencia(referencia).map(|me| (me.windowForm, Thing_className(me).into())),
        orden: |p, i, referencia, command, args| {
            let Some(me) = editor_por_referencia(referencia) else { return throw("The editor has been closed."); };
            let envio = match args { Argumentos::Lista(l) => Envio::Lista(l), Argumentos::Texto(s) => Envio::Texto(s) };
            Editor_doMenuCommand(me, command, envio, p, Some(i.clone()))
        },
    };
    pon_ventanas_de_editor(&EDITORES);
}
/// Corre algo del intérprete en el editor dueño, si lo hay, y en la carpeta del archivo.
pub(crate) fn en_el_interprete<T>(editor: Editor, file: Option<&Path>, f: impl FnOnce(&mut Praat) -> R<T>) -> R<T> {
    let referencia = if editor.si() { Some(editor.dir()) } else { None };
    con_editor_de_inicio(referencia, || conector().con_praat(|p| match file.and_then(|f| f.parent()) {
        Some(c) => p.en_carpeta(c.to_string_lossy().into_owned(), f),
        None => f(p),
    }))
}
/// praat_executeScriptFromEditorCommand: el guion que se ha añadido a un menú del editor.
pub fn praat_executeScriptFromEditorCommand_en(me: Editor, script: &str) -> R<()> {
    con_fondo(|| en_el_interprete(me, None, |p| p.praat_executeScriptFromFileNameWithArguments(script)))
}
pub fn Interpreter_createForm(me: &IntRef, parent: GuiWindow, okCallback: UiCallback, selectionOnly: bool) -> R<UiForm> {
    use TipoDeParametro::*;
    let me = me.borrow();
    let form = UiForm_create(parent, &cat!(if selectionOnly { "Run script (selection only): " } else { "Run script: " }, me.dialogTitle), okCallback, None, None);
    for c in &me.parametros {
        let parameter = c.nombre.replace('_', " ");
        let (arg, lineas) = (c.argumento.as_str(), if c.lineas == 0 { 1 } else { c.lineas });
        let texto = |t: Tipo, n: i64| UiForm_addTexto(form, t, "", &parameter, arg, n).map(|_| ());
        let vector = |t: Tipo, formatos: &[&str], que: &str| match formatos.iter().position(|f| *f == c.formato) {
            Some(i) => UiForm_addVector(form, t, "", &parameter, i as i32 + 1, arg, lineas).map(|_| ()),
            None => throw(cat!("Undefined ", que, " vector format “", c.formato, "”.")),
        };
        let opciones = |t: Tipo| UiForm_addOpciones(form, t, "", &parameter, arg.trim().parse().unwrap_or(0), 1).map(|_| ());
        match c.tipo {
            WORD => texto(Tipo::WORD, 1)?, SENTENCE => texto(Tipo::SENTENCE, 1)?,
            TEXT => texto(Tipo::TEXT, lineas)?, INFILE => texto(Tipo::INFILE, lineas)?, OUTFILE => texto(Tipo::OUTFILE, lineas)?, FOLDER => texto(Tipo::FOLDER, lineas)?,
            REAL => texto(Tipo::REAL, 1)?, NONNEGATIVE => texto(Tipo::NONNEGATIVE, 1)?, POSITIVE => texto(Tipo::POSITIVE, 1)?,
            INTEGER => texto(Tipo::INTEGER, 1)?, NATURAL0 => texto(Tipo::NATURAL0, 1)?, NATURAL1 => texto(Tipo::NATURAL1, 1)?,
            BOOLEAN => {
                let v = match arg {
                    "1" | "yes" | "on" | "Yes" | "On" | "YES" | "ON" => true,
                    "0" | "no" | "off" | "No" | "Off" | "NO" | "OFF" => false,
                    _ => return throw(cat!("Unknown value “", arg, "” for boolean “", c.nombre, "”.")),
                };
                UiForm_addBoolean(form, "", &parameter, v)?;
            }
            REALVECTOR => vector(Tipo::REALVECTOR, &kUi_realVectorFormat, "real")?,
            NONNEGATIVEVECTOR => vector(Tipo::NONNEGATIVEVECTOR, &kUi_realVectorFormat, "nonnegative")?,
            POSITIVEVECTOR => vector(Tipo::POSITIVEVECTOR, &kUi_realVectorFormat, "positive")?,
            INTEGERVECTOR => vector(Tipo::INTEGERVECTOR, &kUi_integerVectorFormat, "integer")?,
            NATURAL0VECTOR => vector(Tipo::NATURAL0VECTOR, &kUi_integerVectorFormat, "natural")?,
            NATURAL1VECTOR => vector(Tipo::NATURAL1VECTOR, &kUi_integerVectorFormat, "natural")?,
            REALMATRIX => return throw("Cannot handle matrices in forms yet."),
            CHOICE => opciones(Tipo::CHOICE)?, OPTIONMENU => opciones(Tipo::OPTIONMENU)?,
            BUTTON | OPTION => { UiForm_addOption(form, arg); }
            HEADING => { UiForm_addComentario(form, Tipo::HEADING, "", arg)?; }
            COMMENT => { UiForm_addComentario(form, Tipo::COMMENT, "", arg)?; }
            CAPTION => { UiForm_addComentario(form, Tipo::CAPTION, "", arg)?; }
        }
    }
    UiForm_finish(form);
    Ok(form)
}
/// Los valores van por orden, no por nombre. El texto de cada opción lo vuelve a buscar el intérprete.
pub fn Interpreter_getArgumentsFromDialog(p: &mut Praat, me: &IntRef, dialog: UiForm) -> R<()> { p.Interpreter_getArgumentsFromArgs(me, &UiForm_stackels(dialog)) }

fn args_ok(me: ScriptEditor, sendingForm: UiForm, seleccion: bool, fullTrust: bool) -> R<()> {
    let text = if !seleccion { GuiText_getString(me.textWidget) } else {
        match GuiText_getSelection(me.textWidget) { Some(t) => t, None => return throw("No text is selected any longer.\nPlease reselect or click Cancel.") }
    };
    let i = me.interpreter.clone().expect("interpreter");
    en_el_interprete(me.optionalReferenceToOwningEditor, me.file.as_deref(), |p| {
        let mut text: Vec<char> = text.chars().collect();
        p.Melder_includeIncludeFiles(&mut text, false)?;
        Interpreter_getArgumentsFromDialog(p, &i, sendingForm)?;
        con_fondo(|| {
            Interpreter_rememberScript(&i, me.file.as_deref(), fullTrust); // right before running! (not at interpreter creation, because the name may change)
            p.runDown(i.clone(), &text)
        })
    })
}
/// A lo seleccionado se le añaden todos los procedimientos del texto: de cada línea «procedure» a su «endproc».
pub(crate) fn con_procedimientos(selectedText: &str, wholeText: &str) -> String {
    let mut s = selectedText.to_string();
    let mut procedureDepth = 0;
    let hay = |l: &str, p: &str, fin: bool| l.strip_prefix(p).is_some_and(|r| r.chars().next().map_or(fin, |c| praat_numeros::kar::Melder_isHorizontalSpace(c as _)));
    for line in wholeText.lines() {
        let startOfCode = line.trim_start_matches(|c: char| praat_numeros::kar::Melder_isHorizontalSpace(c as _));
        if hay(startOfCode, "procedure", false) { procedureDepth += 1 }
        if procedureDepth > 0 { s.push('\n'); s += line }
        if hay(startOfCode, "endproc", true) { procedureDepth -= 1 }
    }
    s
}
/// En C++ el vaciado de InterpreterStack destruye sus intérpretes y al hacerlo
/// desliga la referencia de Demo. En Rust la pausa conserva la pila por Rc.
fn vacia_pila(mut me: ScriptEditor) {
    if let Some(i) = me.interpreter.take() {
        Demo_interpreterGoesAway(|pausa| pausa.contiene_interprete(&i));
    }
}
fn corre(mut me: ScriptEditor, seleccion: bool, fullTrust: bool) -> R<()> {
    vacia_pila(me);
    let file = me.file.clone();
    let r = (|| {
        let text = if !seleccion { GuiText_getString(me.textWidget) } else { match GuiText_getSelection(me.textWidget) { Some(t) => t, None => return throw("No text selected.") } };
        en_el_interprete(me.optionalReferenceToOwningEditor, file.as_deref(), |p| {
            let i = p.Interpreter_createFromEnvironment(file.as_ref().map(|f| f.to_string_lossy()).as_deref())?;
            let mut text: Vec<char> = text.chars().collect();
            p.Melder_includeIncludeFiles(&mut text, false)?;
            let npar = i.borrow_mut().Interpreter_readParameters(&text)?;
            if seleccion { text = con_procedimientos(&text.iter().collect::<String>(), &GuiText_getString(me.textWidget)).chars().collect() }
            me.interpreter = Some(i.clone());
            if npar != 0 {
                // Pop up a dialog box for querying the arguments. Con la selección, la confianza se pierde aquí, como en el original.
                let trust = fullTrust && !seleccion;
                me.argsDialog = Interpreter_createForm(&i, me.windowForm, Rc::new(move |f| args_ok(me, f, seleccion, trust)), seleccion)?;
                UiForm_do(me.argsDialog, false)
            } else {
                con_fondo(|| {
                    Interpreter_rememberScript(&i, file.as_deref(), fullTrust);
                    p.runDown(i.clone(), &text)
                })
            }
        })
    })();
    if let Err(e) = r { Melder_flushError(&e, if seleccion { "The script selection didn’t run to its completion." } else { "The script didn’t run to its completion." }) }
    Ok(())
}
fn menu_cb_run(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { corre(me, false, false) }
fn menu_cb_runWithFullTrust(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { corre(me, false, true) }
fn menu_cb_runSelection(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { corre(me, true, false) }
fn menu_cb_runSelectionWithFullTrust(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { corre(me, true, true) }
fn pon_archivo(me: ScriptEditor, cmd: EditorCommand) { cmd.SET_STRING("scriptFile", &me.file.as_ref().map_or("(please save your script first)".into(), |f| f.to_string_lossy().into_owned())) }
fn menu_cb_addToMenu(me: ScriptEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add to menu", Some("Add to fixed menu..."))? {
        cmd.WORD("window", "Window", "?")?;
        cmd.SENTENCE("menu", "Menu", "File")?;
        cmd.SENTENCE("command", "Command", "Do it...")?;
        cmd.SENTENCE("afterCommand", "After command", "")?;
        cmd.INTEGER("depth", "Depth", "0")?;
        cmd.INFILE("scriptFile", "Script file", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        if let Some(c) = &me.optionalOwningEditorClassName { cmd.SET_STRING("window", c) }
        pon_archivo(me, cmd);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    praat_addMenuCommandScript(&v.texto("window"), &v.texto("menu"), &v.texto("command"), &v.texto("afterCommand"), v.entero("depth"), &v.texto("scriptFile"))?;
    praat_show();
    Ok(())
}
fn menu_cb_addToFixedMenu(me: ScriptEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add to fixed menu", Some("Add to fixed menu..."))? {
        cmd.CHOICESTR("window", "Window", 1)?;
        cmd.OPTION("Objects");
        cmd.OPTION("Picture");
        cmd.SENTENCE("menu", "Menu", "New")?;
        cmd.SENTENCE("command", "Command", "Do it...")?;
        cmd.SENTENCE("afterCommand", "After command", "")?;
        cmd.INTEGER("depth", "Depth", "0")?;
        cmd.INFILE("scriptFile", "Script file", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { pon_archivo(me, cmd); return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    praat_addMenuCommandScript(&v.texto("window"), &v.texto("menu"), &v.texto("command"), &v.texto("afterCommand"), v.entero("depth"), &v.texto("scriptFile"))?;
    praat_show();
    Ok(())
}
fn menu_cb_addToDynamicMenu(me: ScriptEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Add to dynamic menu", Some("Add to dynamic menu..."))? {
        cmd.WORD("class1", "Class 1", "Sound")?;
        cmd.INTEGER("number1", "Number 1", "0")?;
        cmd.WORD("class2", "Class 2", "")?;
        cmd.INTEGER("number2", "Number 2", "0")?;
        cmd.WORD("class3", "Class 3", "")?;
        cmd.INTEGER("number3", "Number 3", "0")?;
        cmd.SENTENCE("command", "Command", "Do it...")?;
        cmd.SENTENCE("afterCommand", "After command", "")?;
        cmd.INTEGER("depth", "Depth", "0")?;
        cmd.INFILE("scriptFile", "Script file", "")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { pon_archivo(me, cmd); return cmd.EDITOR_DO(); }
    let v = cmd.EDITOR_LEE(e)?;
    praat_addActionScript([&v.texto("class1"), &v.texto("class2"), &v.texto("class3")], [v.entero("number1"), v.entero("number2"), v.entero("number3")], &v.texto("command"), &v.texto("afterCommand"), v.entero("depth"), &v.texto("scriptFile"))?;
    praat_show();
    Ok(())
}
fn menu_cb_clearHistory(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { UiHistory_clear(); Ok(()) }
fn menu_cb_pasteHistory(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> {
    if UiHistory_get().is_empty() { return throw("No history."); }
    if !UiHistory_get().ends_with('\n') { UiHistory_write("\n") }
    let history = UiHistory_get();
    let history = history.strip_prefix('\n').unwrap_or(&history);
    let (_, first, last) = GuiText_getStringAndSelectionPosition(me.textWidget);
    GuiText_replace(me.textWidget, first, last, history);
    GuiText_setSelection(me.textWidget, first, first + history.chars().count() as i64);
    GuiText_scrollToSelection(me.textWidget);
    Ok(())
}
fn menu_cb_expandIncludeFiles(me: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { expande(me, false) }
pub(crate) fn expande(me: impl Into<TextEditor>, onlyInCodeChunks: bool) -> R<()> {
    let me: TextEditor = me.into();
    let mut text: Vec<char> = GuiText_getString(me.textWidget).chars().collect();
    en_el_interprete(Yo::NULO, me.file.as_deref(), |p| p.Melder_includeIncludeFiles(&mut text, onlyInCodeChunks))?;
    GuiText_setString(me.textWidget, &text.iter().collect::<String>());
    Ok(())
}
fn menu_cb_AboutScriptEditor(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("ScriptEditor"); Ok(()) }
fn menu_cb_ScriptingTutorial(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Scripting"); Ok(()) }
fn menu_cb_ScriptingExamples(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Scripting examples"); Ok(()) }
fn menu_cb_PraatScript(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Praat script"); Ok(()) }
fn menu_cb_FormulasTutorial(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Formulas"); Ok(()) }
fn menu_cb_Functions(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Functions"); Ok(()) }
fn menu_cb_DemoWindow(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Demo window"); Ok(()) }
fn menu_cb_TheHistoryMechanism(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("History mechanism"); Ok(()) }
fn menu_cb_InitializationScripts(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Initialization script"); Ok(()) }
fn menu_cb_AddingToAFixedMenu(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Add to fixed menu..."); Ok(()) }
fn menu_cb_AddingToADynamicMenu(_: ScriptEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_help("Add to dynamic menu..."); Ok(()) }

/// En C++ de esto se encarga ~structEditor: los guiones del editor que se cierra se quedan sin dueño y cambian de título.
pub fn ScriptEditor_editorCerrado(editor: Editor) {
    for mut e in guiones_abiertos() { if e.optionalReferenceToOwningEditor == editor { e.optionalReferenceToOwningEditor = Yo::NULO; e.v_nameChanged() } }
}
pub fn ScriptEditor_editorConNombreNuevo(editor: Editor) { for e in guiones_abiertos() { if e.optionalReferenceToOwningEditor == editor { e.v_nameChanged() } } }
pub fn ScriptEditor_init(mut me: ScriptEditor, optionalOwningEditor: Editor, initialText: Option<&str>) -> R<()> {
    if optionalOwningEditor.si() {
        me.optionalOwningEditorClassName = Some(Thing_className(optionalOwningEditor).into());
        me.optionalReferenceToOwningEditor = optionalOwningEditor;
    }
    TextEditor_init(me, initialText)?;
    theReferencesToAllOpenScriptEditors.with(|t| t.borrow_mut().push(me));
    Ok(())
}
/// `optionalOwningEditor`: the scripting environment; if null, the scripting environment consists of the global windows
pub fn ScriptEditor_createFromText(optionalOwningEditor: Editor, initialText: Option<&str>) -> R<ScriptEditor> {
    let mut me = ScriptEditor::nuevo(Default::default());
    me.classInfo = &cScriptEditor;
    ScriptEditor_init(me, optionalOwningEditor, initialText).context(|| "Script window not created.".into())?;
    Ok(me)
}
/// `None` si ya estaba abierto: lo pone delante y avisa.
pub fn ScriptEditor_createFromScript_canBeNull(optionalOwningEditor: Editor, script: &Path) -> R<Option<ScriptEditor>> {
    if let Some(editor) = guiones_abiertos().into_iter().find(|e| e.file.as_deref() == Some(script)) {
        Editor_raise(editor);
        let mut s = cat!("The script ", MelderFile_messageName(script), " is already open and has been moved to the front.");
        if editor.dirty { s += "\nChoose “Reopen from disk” if you want to revert to the old version." }
        Melder_flushError(&MelderError(s), "");
        return Ok(None);
    }
    let text = MelderFile_readText(script).context(|| "Script window not created.".into())?;
    let mut me = ScriptEditor_createFromText(optionalOwningEditor, Some(&text)).context(|| "Script window not created.".into())?;
    me.file = Some(script.into());
    Script_recuerda(script);
    me.v_nameChanged();
    Ok(Some(me))
}

pub struct claseScriptEditor; pub const cScriptEditor: claseScriptEditor = claseScriptEditor;
impl Clase for claseScriptEditor {
    fn nombre(&self) -> &'static str { "ScriptEditor" }
    fn madre(&self) -> &'static dyn Clase { &cTextEditor }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_extension(&self, _: DataGui) -> &'static str { ".praat" }
    fn v9_destroy(&self, dg: DataGui) {
        let mut me: ScriptEditor = dg.como();
        vacia_pila(me);
        if me.argsDialog.si() { UiForm_destroy(std::mem::replace(&mut me.argsDialog, nulo())) }
        theReferencesToAllOpenScriptEditors.with(|t| t.borrow_mut().retain(|e| *e != me));
        cTextEditor.v9_destroy(dg);
    }
    /// El título: si tiene archivo y cuál, si está modificado y de qué editor es.
    fn v_nameChanged(&self, dg: DataGui) {
        let me: ScriptEditor = dg.como();
        let dirtinessAlreadyShown = GuiWindow_setDirty(me.windowForm, me.dirty);
        let mut s = String::from(if me.file.is_none() { "untitled script" } else { "Script" });
        if let Some(c) = &me.optionalOwningEditorClassName {
            s += &if me.optionalReferenceToOwningEditor.si() { cat!(" [editor “", me.optionalReferenceToOwningEditor.name, "”]") } else { cat!(" [closed ", c, "]") }
        }
        if let Some(f) = &me.file { s += " "; s += &MelderFile_messageName(f) }
        if me.dirty && !dirtinessAlreadyShown { s += " (modified)" }
        GuiShell_setTitle(me.windowForm, &s);
        if let Some(f) = &me.file { Script_recuerda(f); }
    }
    fn v_createMenus(&self, dg: DataGui) {
        let me: ScriptEditor = dg.como();
        cTextEditor.v_createMenus(dg);
        let pon = move |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| Editor_addCommand(me, menu, titulo, flags, f).expect("menú");
        if me.wasCreatedInAnEditor() {
            pon("File", "Add to menu...", 0, cb!(menu_cb_addToMenu));
        } else {
            pon("File", "Add to fixed menu...", 0, cb!(menu_cb_addToFixedMenu));
            pon("File", "Add to dynamic menu...", 0, cb!(menu_cb_addToDynamicMenu));
        }
        pon("File", "-- close --", 0, None);
        pon("Edit", "-- history --", 0, None);
        pon("Edit", "Clear history", 0, cb!(menu_cb_clearHistory));
        pon("Edit", "Paste history", 'H' as u32, cb!(menu_cb_pasteHistory));
        pon("Convert", "-- expand --", 0, None);
        pon("Convert", "Expand include files", 0, cb!(menu_cb_expandIncludeFiles));
        Editor_addMenu(me, "Run", 0);
        pon("Run", "Run", 'R' as u32, cb!(menu_cb_run));
        pon("Run", "Run selection", 'T' as u32, cb!(menu_cb_runSelection));
        pon("Run", "-- run with full trust --", 0, None);
        pon("Run", "Run with FULL TRUST", GuiMenu_COMMAND_EXTRA | 'R' as u32, cb!(menu_cb_runWithFullTrust));
        pon("Run", "Run selection with FULL TRUST", GuiMenu_COMMAND_EXTRA | 'T' as u32, cb!(menu_cb_runSelectionWithFullTrust));
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cTextEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "About ScriptEditor", '?' as u32, cb!(menu_cb_AboutScriptEditor));
        EditorMenu_addCommand(menu, "Scripting tutorial", 0, cb!(menu_cb_ScriptingTutorial));
        EditorMenu_addCommand(menu, "Scripting examples", 0, cb!(menu_cb_ScriptingExamples));
        EditorMenu_addCommand(menu, "Praat script", 0, cb!(menu_cb_PraatScript));
        EditorMenu_addCommand(menu, "Formulas tutorial", 0, cb!(menu_cb_FormulasTutorial));
        EditorMenu_addCommand(menu, "Functions", 0, cb!(menu_cb_Functions));
        EditorMenu_addCommand(menu, "Demo window", 0, cb!(menu_cb_DemoWindow));
        EditorMenu_addCommand(menu, "-- help history --", 0, None);
        EditorMenu_addCommand(menu, "The History mechanism", 0, cb!(menu_cb_TheHistoryMechanism));
        EditorMenu_addCommand(menu, "Initialization scripts", 0, cb!(menu_cb_InitializationScripts));
        EditorMenu_addCommand(menu, "-- help add --", 0, None);
        EditorMenu_addCommand(menu, "Adding to a fixed menu", 0, cb!(menu_cb_AddingToAFixedMenu));
        EditorMenu_addCommand(menu, "Adding to a dynamic menu", 0, cb!(menu_cb_AddingToADynamicMenu));
    }
}
