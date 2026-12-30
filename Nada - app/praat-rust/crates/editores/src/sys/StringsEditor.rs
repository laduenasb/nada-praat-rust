// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/StringsEditor.h y sys/StringsEditor.cpp: la lista de un Strings, con botones para cambiarla.
//! Copyright (C) 1993-2011,2015-2023 David Weenink & Paul Boersma
use crate::*;
use praat_melder::Context;
use praat_objetos::clases::Strings;
use praat_ordenes::fon::{Strings_insert, Strings_remove, Strings_replace};

editor! { structStringsEditor as StringsEditor : structEditor => structEditor, structDataGui ; { list: GuiList = nulo(), text: GuiText = nulo() } }
impl structStringsEditor { pub fn strings(&self) -> Yo<Strings> { self.data().hijo() } }
fn updateList(me: StringsEditor) {
    GuiList_deleteAllItems(me.list);
    for s in &me.strings().strings { GuiList_insertItem(me.list, s.as_deref().unwrap_or(""), 0) }
}
fn elige(me: StringsEditor, position: i64) { GuiList_deselectAllItems(me.list); GuiList_selectItem(me.list, position); Editor_broadcastDataChanged(me) }
fn gui_button_cb_insert(me: StringsEditor) -> R<()> {
    let position = GuiList_getSelectedPositions(me.list).first().copied().unwrap_or(me.strings().strings.len() as i64 + 1);
    let text = GuiText_getString(me.text);
    Strings_insert(&mut me.strings(), position, &text)?;
    GuiList_insertItem(me.list, &text, position);
    elige(me, position);
    Ok(())
}
fn gui_button_cb_append(me: StringsEditor) -> R<()> {
    let text = GuiText_getString(me.text);
    Strings_insert(&mut me.strings(), 0, &text)?;
    GuiList_insertItem(me.list, &text, 0);
    elige(me, me.strings().strings.len() as i64);
    Ok(())
}
fn gui_button_cb_remove(me: StringsEditor) -> R<()> {
    for i in GuiList_getSelectedPositions(me.list).into_iter().rev() { Strings_remove(&mut me.strings(), i)? }
    updateList(me);
    Editor_broadcastDataChanged(me);
    Ok(())
}
fn gui_button_cb_replace(me: StringsEditor) -> R<()> {
    let text = GuiText_getString(me.text);
    for i in GuiList_getSelectedPositions(me.list) {
        Strings_replace(&mut me.strings(), i, &text)?;
        GuiList_replaceItem(me.list, &text, i)
    }
    Editor_broadcastDataChanged(me);
    Ok(())
}
pub fn StringsEditor_create(title: &str, strings: Obj) -> R<StringsEditor> {
    let mut me = StringsEditor::nuevo(Default::default());
    me.classInfo = &cStringsEditor;
    Editor_init(me, 20, 40, 600, 600, title, Some(strings)).context(|| "Strings window not created.".into())?;
    updateList(me);
    Ok(me)
}

pub struct claseStringsEditor; pub const cStringsEditor: claseStringsEditor = claseStringsEditor;
impl Clase for claseStringsEditor {
    fn nombre(&self) -> &'static str { "StringsEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "StringsEditor help", '?' as u32, cb!(|_: StringsEditor, _, _| { Melder_help("StringsEditor"); Ok(()) }));
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: StringsEditor = dg.como();
        me.list = GuiList_create(me.windowForm, 1, 0, Machine_getMenuBarBottom(), -70, true, None);
        GuiThing_show(me.list); // el doble clic no hace nada tampoco en Praat
        me.text = GuiText_createShown(me.windowForm, 0, 0, -40 - Gui_TEXTFIELD_HEIGHT, -40, 0);
        let boton = |x: i32, t: &str, f: fn(StringsEditor) -> R<()>, flags: u32| { GuiButton_createShown(me.windowForm, x, x + 90, -10 - Gui_PUSHBUTTON_HEIGHT, -10, t, cb(move |_| f(me)), flags); };
        boton(10, "Insert", gui_button_cb_insert, GuiButton_DEFAULT);
        boton(110, "Append", gui_button_cb_append, 0);
        boton(210, "Replace", gui_button_cb_replace, 0);
        boton(310, "Remove", gui_button_cb_remove, 0);
    }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) { updateList(dg.como()) }
}
