// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/TextEditor.h y sys/TextEditor.cpp: una ventana de texto, con sus archivos, su búsqueda y sus sangrías.
//! Copyright (C) 1997-2026 Paul Boersma, 2010 Franz Brausse
use crate::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

editor! { structTextEditor as TextEditor : structEditor => structEditor, structDataGui ; {
    /// El archivo del texto, si ya lo tiene.
    file: Option<PathBuf> = None,
    textWidget: GuiText = nulo(),
    openDialog: UiForm = nulo(), saveDialog: UiForm = nulo(),
    dirty: bool = false,
    dirtyNewDialog: GuiDialog = nulo(), dirtyOpenDialog: GuiDialog = nulo(), dirtyReopenDialog: GuiDialog = nulo(), dirtyCloseDialog: GuiDialog = nulo(),
    fontSizeButton_10: GuiMenuItem = nulo(), fontSizeButton_12: GuiMenuItem = nulo(), fontSizeButton_14: GuiMenuItem = nulo(), fontSizeButton_18: GuiMenuItem = nulo(), fontSizeButton_24: GuiMenuItem = nulo(),
} }
thread_local! {
    static theReferencesToAllOpenTextEditors: RefCell<Vec<TextEditor>> = RefCell::default();
    static theFindString: RefCell<Option<String>> = RefCell::default();
    static theReplaceString: RefCell<Option<String>> = RefCell::default();
}
fn largo(s: &str) -> i64 { s.chars().count() as i64 }
/// MelderFile_messageName: la ruta entre comillas.
pub fn MelderFile_messageName(file: &std::path::Path) -> String { cat!("“", file.to_string_lossy().as_ref(), "”") }

// Menú File
fn openDocument(mut me: TextEditor, file: PathBuf) -> R<()> {
    let otro = theReferencesToAllOpenTextEditors.with(|t| t.borrow().iter().find(|e| **e != me && e.file.as_ref() == Some(&file)).copied());
    if let Some(editor) = otro {
        Editor_raise(editor);
        // Primero el mensaje, luego la destrucción y al final enseñarlo.
        let e = MelderError(cat!("Text file ", MelderFile_messageName(&file), " is already open."));
        forget(me);
        Melder_flushError(&e, "");
        return Ok(());
    }
    let text = MelderFile_readText(&file)?;
    GuiText_setString(me.textWidget, &text);
    me.dirty = false; // GuiText_setString ha avisado del cambio
    me.file = Some(file);
    me.v_nameChanged();
    Ok(())
}
fn newDocument(mut me: TextEditor) {
    GuiText_setString(me.textWidget, "");
    me.dirty = false;
    me.file = None;
    if me.v_fileBased() { me.v_nameChanged() }
}
fn saveDocument(mut me: TextEditor, file: PathBuf) -> R<()> {
    MelderFile_writeText(&file, &GuiText_getString(me.textWidget))?;
    me.dirty = false;
    me.file = Some(file);
    if me.v_fileBased() { me.v_nameChanged() }
    Ok(())
}
fn cb_showOpen(mut me: TextEditor) {
    if me.openDialog.nulo() { me.openDialog = UiInfile_create(me.windowForm, "Open", Rc::new(move |f| openDocument(me, UiFile_getFile(f))), "", None, false) }
    UiInfile_do(me.openDialog)
}
fn menu_cb_saveAs(mut me: TextEditor, _: EditorCommand, _: Envio) -> R<()> {
    if me.saveDialog.nulo() { me.saveDialog = UiOutfile_create(me.windowForm, "Save", Rc::new(move |f| saveDocument(me, UiFile_getFile(f))), "", None) }
    let defaultName = if !me.v_fileBased() { "info.txt".into() } else {
        match &me.file { None => cat!("untitled", me.v_extension()), Some(f) => f.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()) }
    };
    UiOutfile_do(me.saveDialog, &defaultName)
}
/// Guarda, preguntando el nombre si no lo tiene; si lo tiene, sigue con `luego`.
fn guarda_y(me: TextEditor, luego: impl FnOnce()) -> R<()> {
    match me.file.clone() {
        None => menu_cb_saveAs(me, Yo::NULO, Envio::Menu),
        Some(f) => { saveDocument(me, f)?; luego(); Ok(()) }
    }
}
/// Los cuatro cuadros de «Text changed». Con dos botones, el segundo es el elegido.
fn cuadro(me: TextEditor, texto: &str, buttonWidth: i32, botones: Vec<(&str, Rc<dyn Fn() -> R<()>>)>) -> GuiDialog {
    let buttonSpacing = 20;
    let n = botones.len() as i32;
    let d = GuiDialog_create(me.windowForm, 150, 70, Gui_LEFT_DIALOG_SPACING + n * buttonWidth + (n - 1) * buttonSpacing + Gui_RIGHT_DIALOG_SPACING,
        Gui_TOP_DIALOG_SPACING + Gui_TEXTFIELD_HEIGHT + Gui_VERTICAL_DIALOG_SPACING_SAME + 2 * Gui_BOTTOM_DIALOG_SPACING + Gui_PUSHBUTTON_HEIGHT, "Text changed", None, GuiDialog_Modality::MODAL);
    GuiLabel_createShown(d, Gui_LEFT_DIALOG_SPACING, -Gui_RIGHT_DIALOG_SPACING, Gui_TOP_DIALOG_SPACING, Gui_TOP_DIALOG_SPACING + Gui_LABEL_HEIGHT, texto, 0);
    let (mut x, y) = (Gui_LEFT_DIALOG_SPACING, -Gui_BOTTOM_DIALOG_SPACING);
    for (i, (titulo, f)) in botones.into_iter().enumerate() {
        let marca = if n == 2 { [GuiButton_CANCEL, GuiButton_DEFAULT][i] } else { 0 };
        GuiButton_createShown(d, x, x + buttonWidth, y - Gui_PUSHBUTTON_HEIGHT, y, titulo, cb(move |_| { GuiThing_hide(d); f() }), marca);
        x += buttonWidth + buttonSpacing;
    }
    d
}
fn tres(me: TextEditor, que: &str, luego: fn(TextEditor)) -> GuiDialog {
    cuadro(me, "The text has changed! Save changes?", 120, vec![
        (&cat!("Discard & ", que), Rc::new(move || { luego(me); Ok(()) })),
        ("Cancel", Rc::new(|| Ok(()))),
        (&cat!("Save & ", que), Rc::new(move || guarda_y(me, || luego(me)))),
    ])
}
fn menu_cb_open(mut me: TextEditor, _: EditorCommand, _: Envio) -> R<()> {
    if !me.dirty { cb_showOpen(me); return Ok(()); }
    if me.dirtyOpenDialog.nulo() { me.dirtyOpenDialog = tres(me, "Open", cb_showOpen) }
    GuiThing_show(me.dirtyOpenDialog);
    Ok(())
}
fn menu_cb_new(mut me: TextEditor, _: EditorCommand, _: Envio) -> R<()> {
    if !me.v_fileBased() || !me.dirty { newDocument(me); return Ok(()); }
    if me.dirtyNewDialog.nulo() { me.dirtyNewDialog = tres(me, "New", newDocument) }
    GuiThing_show(me.dirtyNewDialog);
    Ok(())
}
fn menu_cb_reopen(mut me: TextEditor, _: EditorCommand, _: Envio) -> R<()> {
    Melder_assert(me.v_fileBased());
    let Some(file) = me.file.clone() else { return throw("Cannot reopen from disk, because the text has never been saved yet.") };
    if !me.dirty { return openDocument(me, file); }
    if me.dirtyReopenDialog.nulo() {
        me.dirtyReopenDialog = cuadro(me, "The text in the editor contains changes! Reopen nevertheless?", 250, vec![
            ("Keep visible version", Rc::new(|| Ok(()))),
            ("Replace with version from disk", Rc::new(move || me.file.clone().map_or(Ok(()), |f| openDocument(me, f)))),
        ])
    }
    GuiThing_show(me.dirtyReopenDialog);
    Ok(())
}
fn menu_cb_clear(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { me.v_clear(); Ok(()) }
fn menu_cb_save(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { guarda_y(me, || ()) }

// Menú Edit
fn menu_cb_undo(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_undo(me.textWidget); Ok(()) }
fn menu_cb_redo(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_redo(me.textWidget); Ok(()) }
fn menu_cb_cut(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_cut(me.textWidget); Ok(()) }
fn menu_cb_copy(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_copy(me.textWidget); Ok(()) }
fn menu_cb_paste(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_paste(me.textWidget); Ok(()) }
fn menu_cb_erase(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { GuiText_remove(me.textWidget); Ok(()) }
/// La primera línea de la selección y, si no está vacía, la última. Un salto de línea al final de la selección es de la línea anterior.
pub(crate) fn getSelectedLines(text: &str, left: i64, right: i64) -> (i64, Option<i64>) {
    let text: Vec<char> = text.chars().collect();
    let (left, right) = (left as usize, right as usize);
    assert!(right <= text.len(), "The end of the selection is at position {right}, which is beyond the end of the text, which is at position {}.", text.len());
    let saltos = |t: &[char]| t.iter().filter(|c| **c == '\n').count() as i64;
    let firstLine = 1 + saltos(&text[..left]);
    (firstLine, if left == right { None } else { Some(firstLine + saltos(&text[left..(right - 1).max(left)])) })
}
/// Un tabulador al principio de cada línea de la selección: el texto nuevo y su selección.
pub(crate) fn a_la_derecha(oldText: &str, leftPosition: i64, rightPosition: i64) -> (String, i64, i64) {
    let t: Vec<char> = oldText.chars().collect();
    let (left, right) = (leftPosition as usize, rightPosition as usize);
    let antes = t[..left].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1);
    let mut newText: Vec<char> = t[..antes].to_vec();
    newText.push('\t');
    newText.extend(&t[antes..left]);
    for p in left..right {
        newText.push(t[p]);
        if p + 1 < right && t[p] == '\n' { newText.push('\t') }
    }
    let fin = newText.len() as i64;
    newText.extend(&t[right..]);
    (newText.into_iter().collect(), leftPosition + 1, fin)
}
/// Quita un tabulador del principio de cada línea de la selección.
pub(crate) fn a_la_izquierda(oldText: &str, leftPosition: i64, rightPosition: i64) -> (String, i64, i64) {
    let t: Vec<char> = oldText.chars().collect();
    let (left, right) = (leftPosition as usize, rightPosition as usize);
    let es = |p: usize| t.get(p) == Some(&'\t');
    // Dónde está el tabulador de la línea en que empieza la selección.
    let inicio = t[..left].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1);
    let quita = if es(inicio) { Some(inicio) } else { None };
    let mut newText: Vec<char> = match quita { Some(p) if p != left => [&t[..p], &t[p + 1..left]].concat(), _ => t[..left].to_vec() };
    for p in left + (quita == Some(left)) as usize..right {
        if t[p] != '\t' || p > left && t[p - 1] != '\n' { newText.push(t[p]) }
    }
    let fin = newText.len() as i64;
    newText.extend(t.iter().skip(right + (quita == Some(right)) as usize));
    (newText.into_iter().collect(), leftPosition - quita.is_some_and(|p| p != left) as i64, fin)
}
fn cambia(me: TextEditor, f: fn(&str, i64, i64) -> (String, i64, i64)) {
    let (oldText, leftPosition, rightPosition) = GuiText_getStringAndSelectionPosition(me.textWidget);
    let (newText, a, b) = f(&oldText, leftPosition, rightPosition);
    GuiText_setString(me.textWidget, &newText);
    enseña(me, a, b)
}
fn enseña(me: TextEditor, first: i64, last: i64) {
    GuiText_setSelection(me.textWidget, first, last);
    GuiText_scrollToSelection(me.textWidget);
    GuiThing_show(me.windowForm)
}
fn menu_cb_shiftRight(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { cambia(me, a_la_derecha); Ok(()) }
fn menu_cb_shiftLeft(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { cambia(me, a_la_izquierda); Ok(()) }

// Menú Search
/// Busca desde `right` y, si no está, desde el principio.
pub(crate) fn busca(text: &str, right: i64, find: &str) -> Option<i64> {
    let corte = text.char_indices().nth(right as usize).map_or(text.len(), |(i, _)| i);
    text[corte..].find(find).map(|i| i + corte).or_else(|| text.find(find)).map(|i| largo(&text[..i]))
}
fn do_find(me: TextEditor) {
    let Some(find) = theFindString.with(|f| f.borrow().clone()) else { return };
    let (text, _, right) = GuiText_getStringAndSelectionPosition(me.textWidget);
    match busca(&text, right, &find) { Some(index) => enseña(me, index, index + largo(&find)), None => Melder_beep() }
}
fn do_replace(me: TextEditor) {
    let Some(replace) = theReplaceString.with(|f| f.borrow().clone()) else { return };
    let selection = GuiText_getSelection(me.textWidget);
    if selection.unwrap_or_default() != theFindString.with(|f| f.borrow().clone()).unwrap_or_default() { return do_find(me); }
    let (_, left, right) = GuiText_getStringAndSelectionPosition(me.textWidget);
    GuiText_replace(me.textWidget, left, right, &replace);
    enseña(me, left, left + largo(&replace))
}
fn menu_cb_find(me: TextEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Find", None)? {
        cmd.TEXTFIELD("findString", "Find", "", 5)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        if let Some(f) = theFindString.with(|f| f.borrow().clone()) { cmd.SET_STRING("findString", &f) }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    theFindString.with(|f| *f.borrow_mut() = Some(v.texto("findString")));
    do_find(me);
    Ok(())
}
fn menu_cb_findAgain(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { do_find(me); Ok(()) }
fn menu_cb_useSelectionForFind(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { theFindString.with(|f| *f.borrow_mut() = GuiText_getSelection(me.textWidget)); Ok(()) }
fn menu_cb_replace(me: TextEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Find", None)? {
        cmd.COMMENT("This is a \"slow\" find-and-replace method;")?;
        cmd.COMMENT("if the selected text is identical to the Find string,")?;
        cmd.COMMENT("the selected text will be replaced by the Replace string;")?;
        cmd.COMMENT("otherwise, the next occurrence of the Find string will be selected.")?;
        cmd.COMMENT("So you typically need two clicks on Apply to get a text replaced.")?;
        cmd.TEXTFIELD("findString", "Find", "", 5)?;
        cmd.TEXTFIELD("replaceString", "Replace with", "", 5)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        if let Some(f) = theFindString.with(|f| f.borrow().clone()) { cmd.SET_STRING("findString", &f) }
        if let Some(f) = theReplaceString.with(|f| f.borrow().clone()) { cmd.SET_STRING("replaceString", &f) }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    theFindString.with(|f| *f.borrow_mut() = Some(v.texto("findString")));
    theReplaceString.with(|f| *f.borrow_mut() = Some(v.texto("replaceString")));
    do_replace(me);
    Ok(())
}
fn menu_cb_replaceAgain(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { do_replace(me); Ok(()) }
fn lineas(me: TextEditor) -> (i64, Option<i64>) { let (t, a, b) = GuiText_getStringAndSelectionPosition(me.textWidget); getSelectedLines(&t, a, b) }
fn menu_cb_whereAmI(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> {
    Melder_information(&match lineas(me) {
        (a, None) => cat!("The cursor is on line ", a, "."),
        (a, Some(b)) if a == b => cat!("The selection is on line ", a, "."),
        (a, Some(b)) => cat!("The selection runs from line ", a, " to line ", b, "."),
    });
    Ok(())
}
/// Dónde empieza y acaba una línea, con su salto. Si no hay tantas, el final del texto.
pub(crate) fn linea(text: &str, lineToGo: i64) -> (i64, i64) {
    let t: Vec<char> = text.chars().collect();
    let left = if lineToGo == 1 { 0 } else { t.iter().enumerate().filter(|x| *x.1 == '\n').nth((lineToGo - 2).max(0) as usize).map_or(t.len(), |x| x.0 + 1) };
    let right = t[left..].iter().position(|c| *c == '\n').map_or(t.len(), |i| left + i + 1);
    (left as i64, right as i64)
}
fn menu_cb_goToLine(me: TextEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Go to line", None)? {
        cmd.NATURAL("lineToGo", "Line", "1")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_INTEGER("lineToGo", lineas(me).0);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let (left, right) = linea(&GuiText_getString(me.textWidget), v.entero("lineToGo"));
    GuiText_setSelection(me.textWidget, left, right);
    GuiText_scrollToSelection(me.textWidget);
    Ok(())
}

// Menú Convert
pub(crate) fn a_texto_de_C(text: &str) -> String {
    let mut s = String::from("\"");
    for kar in text.chars() {
        match kar {
            '\n' => s += "\\n\"\n\"",
            '\t' => s += "   ",
            '"' => s += "\\\"",
            '\\' => s += "\\\\",
            k if k as u32 > 0xFFFF => s += &format!("\\U{:08X}", k as u32),
            k if k as u32 > 127 => s += &format!("\\u{:04X}", k as u32),
            k => s.push(k),
        }
    }
    s + "\""
}
fn menu_cb_convertToCString(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { Melder_information(&a_texto_de_C(&GuiText_getString(me.textWidget))); Ok(()) }

// Menú Font
fn updateSizeMenu(me: TextEditor) {
    for (b, n) in [(me.fontSizeButton_10, 10.0), (me.fontSizeButton_12, 12.0), (me.fontSizeButton_14, 14.0), (me.fontSizeButton_18, 18.0), (me.fontSizeButton_24, 24.0)] {
        if b.si() { GuiMenuItem_check(b, me.iR("fontSize") == n) }
    }
}
fn setFontSize(me: TextEditor, fontSize: f64) {
    GuiText_setFontSize(me.textWidget, fontSize);
    me.setInstancePref("fontSize", fontSize);
    updateSizeMenu(me);
}
fn menu_cb_10(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 10.0); Ok(()) }
fn menu_cb_12(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 12.0); Ok(()) }
fn menu_cb_14(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 14.0); Ok(()) }
fn menu_cb_18(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 18.0); Ok(()) }
fn menu_cb_24(me: TextEditor, _: EditorCommand, _: Envio) -> R<()> { setFontSize(me, 24.0); Ok(()) }
fn menu_cb_fontSize(me: TextEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Text window: Font size", None)? {
        cmd.POSITIVE("fontSize", "Font size (points)", "12")?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("fontSize", me.iR("fontSize"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    setFontSize(me, v.real("fontSize"));
    Ok(())
}

pub fn TextEditor_init(me: impl Into<TextEditor>, initialText: Option<&str>) -> R<()> {
    let mut me: TextEditor = me.into();
    // Monaco 12 mide 0.689 de su tamaño: un tabulador y 84 letras.
    let characterWidth = 0.689 * 12.0;
    let width = (8.0 * characterWidth + 84.0 * characterWidth + 0.5 * characterWidth) as i32;
    Editor_init(me, 0, 0, width, 400, "", None)?;
    setFontSize(me, me.iR("fontSize"));
    if let Some(initialText) = initialText {
        GuiText_setString(me.textWidget, initialText);
        me.dirty = false; // GuiText_setString ha avisado del cambio
        if me.v_fileBased() { me.v_nameChanged() }
    }
    theReferencesToAllOpenTextEditors.with(|t| t.borrow_mut().push(me));
    Ok(())
}
pub fn TextEditor_create(initialText: Option<&str>) -> R<TextEditor> {
    let mut me = TextEditor::nuevo(Default::default());
    me.classInfo = &cTextEditor;
    TextEditor_init(me, initialText).context(|| "Text window not created.".into())?;
    Ok(me)
}
pub fn TextEditor_showOpen(me: impl Into<TextEditor>) { cb_showOpen(me.into()) }

pub struct claseTextEditor; pub const cTextEditor: claseTextEditor = claseTextEditor;
impl Clase for claseTextEditor {
    fn nombre(&self) -> &'static str { "TextEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_fileBased(&self, _: DataGui) -> bool { true }
    fn v_extension(&self, _: DataGui) -> &'static str { ".txt" }
    fn v_clear(&self, _: DataGui) {}
    fn v_canReportSettings(&self, _: DataGui) -> bool { false }
    fn v9_destroy(&self, dg: DataGui) {
        let me: TextEditor = dg.como();
        theReferencesToAllOpenTextEditors.with(|t| t.borrow_mut().retain(|e| *e != me));
        cEditor.v9_destroy(dg);
    }
    /// Con archivo, el título no es el nombre que da el dueño, sino el archivo y si está modificado.
    fn v_nameChanged(&self, dg: DataGui) {
        let me: TextEditor = dg.como();
        if !me.v_fileBased() { return cEditor.v_nameChanged(dg); }
        let dirty = me.dirty && !GuiWindow_setDirty(me.windowForm, me.dirty);
        GuiShell_setTitle(me.windowForm, &match &me.file {
            None => cat!("(untitled", if dirty { ", modified" } else { "" }, ")"),
            Some(f) => cat!("File ", MelderFile_messageName(f), if dirty { " (modified)" } else { "" }),
        });
    }
    fn v_goAway(&self, dg: DataGui) {
        let mut me: TextEditor = dg.como();
        if !me.v_fileBased() || !me.dirty { return forget(me); }
        if me.dirtyCloseDialog.nulo() { me.dirtyCloseDialog = tres(me, "Close", |me| forget(me)) }
        for d in [me.dirtyNewDialog, me.dirtyOpenDialog, me.dirtyReopenDialog] { if d.si() { GuiThing_hide(d) } }
        GuiThing_show(me.dirtyCloseDialog)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: TextEditor = dg.como();
        me.textWidget = GuiText_createShown(me.windowForm, 0, 0, Machine_getMenuBarBottom(), 0, GuiText_SCROLLED);
        GuiText_setChangedCallback(me.textWidget, cb(move |_: GuiTextEvent| { let mut me = me; if !me.dirty { me.dirty = true; me.v_nameChanged() } Ok(()) }));
    }
    fn v_createMenus(&self, dg: DataGui) {
        let mut me: TextEditor = dg.como();
        cEditor.v_createMenus(dg);
        let yo = me;
        let pon = move |menu: &str, titulo: &str, flags: u32, f: Option<Orden>| Editor_addCommand(yo, menu, titulo, flags, f).expect("menú");
        if me.v_fileBased() {
            pon("File", "New", 'N' as u32, cb!(menu_cb_new));
            pon("File", "Open...", 'O' as u32, cb!(menu_cb_open));
            pon("File", "Reopen from disk", GuiMenu_COMMAND_EXTRA | 'O' as u32, cb!(menu_cb_reopen));
        } else { pon("File", "Clear", 'N' as u32, cb!(menu_cb_clear)); }
        pon("File", "-- save --", 0, None);
        if me.v_fileBased() {
            pon("File", "Save", 'S' as u32, cb!(menu_cb_save));
            pon("File", "Save as...", 0, cb!(menu_cb_saveAs));
        } else { pon("File", "Save as...", 'S' as u32, cb!(menu_cb_saveAs)); }
        pon("File", "-- close --", 0, None);
        GuiText_setUndoItem(me.textWidget, pon("Edit", "Undo", 'Z' as u32, cb!(menu_cb_undo)));
        GuiText_setRedoItem(me.textWidget, pon("Edit", "Redo", 'Y' as u32, cb!(menu_cb_redo)));
        pon("Edit", "-- cut copy paste --", 0, None);
        pon("Edit", "Cut", 'X' as u32, cb!(menu_cb_cut));
        pon("Edit", "Copy", 'C' as u32, cb!(menu_cb_copy));
        pon("Edit", "Paste", 'V' as u32, cb!(menu_cb_paste));
        pon("Edit", "Erase", 0, cb!(menu_cb_erase));
        pon("Edit", "-- layout --", 0, None);
        pon("Edit", "Shift right", ']' as u32, cb!(menu_cb_shiftRight));
        pon("Edit", "Shift left", '[' as u32, cb!(menu_cb_shiftLeft));
        Editor_addMenu(me, "Search", 0);
        pon("Search", "Find...", 'F' as u32, cb!(menu_cb_find));
        pon("Search", "Find again", 'G' as u32, cb!(menu_cb_findAgain));
        pon("Search", "Replace...", GuiMenu_COMMAND_EXTRA | 'F' as u32, cb!(menu_cb_replace));
        pon("Search", "Replace again", GuiMenu_COMMAND_EXTRA | 'G' as u32, cb!(menu_cb_replaceAgain));
        pon("Search", "Use selection for find", 'E' as u32, cb!(menu_cb_useSelectionForFind));
        pon("Search", "-- line --", 0, None);
        pon("Search", "Where am I?", 0, cb!(menu_cb_whereAmI));
        pon("Search", "Go to line...", 'L' as u32, cb!(menu_cb_goToLine));
        Editor_addMenu(me, "Convert", 0);
        pon("Convert", "Convert to C string", 0, cb!(menu_cb_convertToCString));
        Editor_addMenu(me, "Font", 0);
        pon("Font", "Font size...", 0, cb!(menu_cb_fontSize));
        me.fontSizeButton_10 = pon("Font", "10", GuiMenu_CHECKBUTTON, cb!(menu_cb_10));
        me.fontSizeButton_12 = pon("Font", "12", GuiMenu_CHECKBUTTON, cb!(menu_cb_12));
        me.fontSizeButton_14 = pon("Font", "14", GuiMenu_CHECKBUTTON, cb!(menu_cb_14));
        me.fontSizeButton_18 = pon("Font", "18", GuiMenu_CHECKBUTTON, cb!(menu_cb_18));
        me.fontSizeButton_24 = pon("Font", "24", GuiMenu_CHECKBUTTON, cb!(menu_cb_24));
    }
}
