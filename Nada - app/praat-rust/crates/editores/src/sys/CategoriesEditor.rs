// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/CategoriesEditor.h, dwtools/CategoriesEditor.cpp y dwsys/Command.cpp: la lista de un Categories, con botones para cambiarla y deshacer.
//! Copyright (C) 1993-2019 David Weenink, 2008,2011-2013,2015-2018,2022,2023,2025,2026 Paul Boersma
use crate::*;
use praat_objetos::clases::{Categories, SimpleString};

type Dato = Box<dyn Data>;
const CategoriesEditor_EMPTYLABEL: &str = "(empty)";
fn SimpleString_create(s: &str) -> Dato { Box::new(SimpleString { string: Some(s.into()), ..Default::default() }) }
fn texto_de(x: &Dato) -> &str { x.as_any().downcast_ref::<SimpleString>().and_then(|s| s.string.as_deref()).unwrap_or("") }
/// addItemAtPosition_move: fuera de la lista, al final. Las posiciones cuentan desde 1.
fn pon_en(v: &mut Vec<Dato>, x: Dato, position: i64) { let n = v.len(); v.insert(if position < 1 || position as usize > n { n } else { position as usize - 1 }, x) }

#[derive(Clone, Copy, PartialEq)]
enum Que { Insert, Remove, Replace, MoveUp, MoveDown }
/// CategoriesEditorCommand y sus cinco hijas.
struct Comando { que: Que, categories: Vec<Dato>, selection: Vec<i64>, newPos: i64 }
#[derive(Default)]
pub struct CommandHistory { at: Vec<Comando>, current: usize }
impl CommandHistory {
    /// dwsys/Command.cpp. No la llama nadie.
    pub fn CommandHistory_isEmpty(&self) -> bool { self.at.is_empty() }
    fn insertItem_move(&mut self, c: Comando) {
        self.at.truncate(self.current);
        self.at.push(c);
        while self.at.len() > 20 { self.at.remove(0); }
        self.current = self.at.len();
    }
    fn commandName(&self, offsetFromCurrent: usize) -> Option<&'static str> {
        let pos = self.current + offsetFromCurrent;
        if pos < 1 { return None }
        Some(match self.at.get(pos - 1)?.que { Que::Insert => "Insert", Que::Remove => "Remove", Que::Replace => "Replace", Que::MoveUp => "Move up", Que::MoveDown => "Move down" })
    }
}
#[cfg(test)]
mod pruebas_historial {
    use super::*;
    #[test]
    fn vacio_hasta_la_primera_orden() {
        let mut h = CommandHistory::default();
        assert!(h.CommandHistory_isEmpty());
        h.insertItem_move(Comando { que: Que::Insert, categories: vec![], selection: vec![], newPos: 0 });
        assert!(!h.CommandHistory_isEmpty());
    }
}

editor! { structCategoriesEditor as CategoriesEditor : structEditor => structEditor, structDataGui ; {
    history: Option<CommandHistory> = None, position: i64 = 0, list: GuiList = nulo(), text: GuiText = nulo(), undo: GuiButton = nulo(), redo: GuiButton = nulo(), outOfView: GuiLabel = nulo(),
    remove: GuiButton = nulo(), insert: GuiButton = nulo(), insertAtEnd: GuiButton = nulo(), replace: GuiButton = nulo(), moveUp: GuiButton = nulo(), moveDown: GuiButton = nulo(),
} }
impl structCategoriesEditor {
    pub fn categories(&self) -> Yo<Categories> { self.data().hijo() }
    fn size(&self) -> i64 { self.categories().items.len() as i64 }
}

/// Precondition: newpos <= position [1] || newpos >= position [npos]
fn Ordered_moveItems(me: &mut Vec<Dato>, position: &[i64], newpos: i64) {
    let (Some(min), Some(max)) = (position.iter().min(), position.iter().max()) else { return };
    Melder_assert(*min >= 1 && *max <= me.len() as i64 && (newpos <= *min || newpos >= *max));
    let pos = if newpos <= *min { newpos } else { newpos - position.len() as i64 + 1 };
    let mut a: Vec<Option<Dato>> = me.drain(..).map(Some).collect();
    let tmp: Vec<Dato> = position.iter().map(|i| a[*i as usize - 1].take().expect("posición repetida")).collect();
    me.extend(a.into_iter().flatten());
    for (i, x) in tmp.into_iter().enumerate() { me.insert(pos as usize - 1 + i, x) }
}
/// Remove the item at position 'from' and insert it at position 'to'.
fn Ordered_moveItem(me: &mut Vec<Dato>, from: i64, to: i64) {
    let n = me.len() as i64;
    let q = |i: i64| (if i < 1 || i > n { n } else { i }) as usize - 1;
    let x = me.remove(q(from));
    me.insert(q(to), x)
}

fn notifyNumberOfSelected(me: CategoriesEditor) {
    let n = GuiList_getSelectedPositions(me.list).len();
    GuiLabel_setText(me.outOfView, &if n > 0 { cat!(n, " selection", if n > 1 { "s." } else { "." }) } else { String::new() })
}
fn updateWidgets(mut me: CategoriesEditor) {   // all buttons except undo & redo
    let size = me.size();
    let posList = GuiList_getSelectedPositions(me.list);
    GuiThing_setSensitive(me.insert, posList.len() == 1);
    GuiThing_setSensitive(me.insertAtEnd, true);
    GuiThing_setSensitive(me.replace, !posList.is_empty());
    GuiThing_setSensitive(me.remove, !(posList.len() == 1 && size == 1 && texto_de(&me.categories().items[0]) == CategoriesEditor_EMPTYLABEL));
    let (mut arriba, mut abajo) = (false, false);
    if let (Some(&firstPos), Some(&lastPos)) = (posList.first(), posList.last()) {
        let contiguous = lastPos - firstPos + 1 == posList.len() as i64;
        arriba = contiguous && firstPos > 1;
        abajo = contiguous && lastPos < size;
        me.position = firstPos;
    }
    GuiThing_setSensitive(me.moveUp, arriba);
    GuiThing_setSensitive(me.moveDown, abajo);
    if let Some(h) = &me.history {
        for (boton, que, nombre) in [(me.undo, "undo", h.commandName(0)), (me.redo, "redo", h.commandName(1))] {
            match nombre {
                None => GuiButton_setText(boton, &cat!("Cannot ", que)),
                Some(c) => GuiButton_setText(boton, &cat!(if que == "undo" { "Undo" } else { "Redo" }, " \"", c, "\"")),
            }
            GuiThing_setSensitive(boton, nombre.is_some());
        }
    }
    notifyNumberOfSelected(me);
}
fn update(me: CategoriesEditor, mut from: i64, mut to: i64, select: &[i64]) {
    let size = me.size();
    if size == 0 {
        me.categories().items.push(SimpleString_create(CategoriesEditor_EMPTYLABEL));
        return update(me, 0, 0, &[]);
    }
    if from == 0 && to == 0 { (from, to) = (1, size) }
    if from < 1 || from > size { from = size }
    if to < 1 || to > size { to = size }
    if from > to { (from, to) = (to, from) }
    let table = |i: i64| cat!(i, " ", texto_de(&me.categories().items[i as usize - 1]));
    let mut itemCount = GuiList_getNumberOfItems(me.list);
    if itemCount > size {   // have any items been removed from the Categories?
        for j in (size + 1..=itemCount).rev() { GuiList_deleteItem(me.list, j) }
        itemCount = size;
    }
    for j in 1..=to - itemCount { GuiList_insertItem(me.list, &table(itemCount + j), 0) }
    for j in from..=to.min(itemCount) { GuiList_replaceItem(me.list, &table(j), j) }
    // HIGHLIGHT
    GuiList_deselectAllItems(me.list);
    if size == 1 { // the only item is always selected
        GuiList_selectItem(me.list, 1);
        updateWidgets(me);
        GuiText_setString(me.text, texto_de(&me.categories().items[0]));
    } else { for i in select { GuiList_selectItem(me.list, (*i).min(size)) } }
    // VIEWPORT
    let mut top = GuiList_getTopPosition(me.list);
    let bottom = GuiList_getBottomPosition(me.list);
    let visible = bottom - top + 1;
    match (select.first(), select.last()) {
        (Some(&primero), Some(&ultimo)) => {
            if ultimo < top { top = primero }   // selection above visible area
            else if primero > bottom { top = ultimo - visible + 1 }   // selection below visible area
            else {
                let (nUpdate, nSelect) = (to - from + 1, select.len() as i64);
                top += if from == primero && to == ultimo || nUpdate > 2 && nSelect == 1 { 0 }   // replace, insert
                    else if nUpdate == nSelect + 1 && primero == from + 1 { 1 }   // down
                    else { -1 }
            }
        }
        _ => top = me.position - visible / 2,
    }
    Melder_clip!(1, top, size - visible + 1);
    GuiList_setTopPosition(me.list, top);
}

fn v_do(me: CategoriesEditor, c: &mut Comando) {
    let mut categories = me.categories();
    let items = &mut categories.items;
    let (s, n) = (c.selection.clone(), c.selection.len() as i64);
    let (primero, ultimo) = (s[0], s[s.len() - 1]);
    match c.que {
        Que::Insert => { pon_en(items, c.categories[0].data_copy(), primero); update(me, primero, 0, &s) }
        Que::Remove => {
            for i in s.iter().rev() { c.categories.insert(0, items.remove(*i as usize - 1)) }
            update(me, primero, 0, &[])
        }
        Que::Replace => {
            for i in s.iter().rev() {
                let other = std::mem::replace(&mut items[*i as usize - 1], c.categories[0].data_copy());
                pon_en(&mut c.categories, other, 2)
            }
            update(me, primero, ultimo, &s)
        }
        Que::MoveUp => { Ordered_moveItems(items, &s, c.newPos); update(me, c.newPos, ultimo, &(0..n).map(|i| c.newPos + i).collect::<Vec<_>>()) }
        Que::MoveDown => { Ordered_moveItems(items, &s, c.newPos); update(me, primero, c.newPos, &(1..=n).map(|i| c.newPos - n + i).collect::<Vec<_>>()) }
    }
}
fn v_undo(me: CategoriesEditor, c: &Comando) {
    let mut categories = me.categories();
    let items = &mut categories.items;
    let s = &c.selection;
    let (primero, ultimo) = (s[0], s[s.len() - 1]);
    match c.que {
        Que::Insert => { items.remove(primero as usize - 1); update(me, primero, 0, s) }
        Que::Remove => { for (x, i) in c.categories.iter().zip(s) { pon_en(items, x.data_copy(), *i) } update(me, primero, 0, s) }
        Que::Replace => { for (x, i) in c.categories[1..].iter().zip(s) { items[*i as usize - 1] = x.data_copy() } update(me, primero, ultimo, s) }
        Que::MoveUp => { for _ in s { Ordered_moveItem(items, c.newPos, ultimo) } update(me, c.newPos, ultimo, s) }
        Que::MoveDown => { for _ in s { Ordered_moveItem(items, c.newPos, primero) } update(me, primero, c.newPos, s) }
    }
}
fn hazlo(mut me: CategoriesEditor, que: Que, categories: Vec<Dato>, selection: Vec<i64>, newPos: i64) {
    let mut c = Comando { que, categories, selection, newPos };
    v_do(me, &mut c);
    if let Some(h) = &mut me.history { h.insertItem_move(c) }
    updateWidgets(me);
}

fn elegidos(me: CategoriesEditor, f: impl FnOnce(Vec<i64>)) { let posList = GuiList_getSelectedPositions(me.list); if !posList.is_empty() { f(posList) } }
fn gui_button_cb_remove(me: CategoriesEditor) { elegidos(me, |p| hazlo(me, Que::Remove, vec![], p, 0)) }
fn insert(me: CategoriesEditor, position: i64) {
    let text = GuiText_getString(me.text);
    if !text.is_empty() { hazlo(me, Que::Insert, vec![SimpleString_create(&text)], vec![position], 0) }
}
fn gui_button_cb_insert(me: CategoriesEditor) { insert(me, me.position) }
fn gui_button_cb_insertAtEnd(mut me: CategoriesEditor) { insert(me, me.size() + 1); me.position = me.size() }
fn gui_button_cb_replace(me: CategoriesEditor) {
    elegidos(me, |p| { let text = GuiText_getString(me.text); if !text.is_empty() { hazlo(me, Que::Replace, vec![SimpleString_create(&text)], p, 0) } })
}
/// Precondition: contiguous selection
fn gui_button_cb_moveUp(me: CategoriesEditor) { elegidos(me, |p| { let n = p[0] - 1; hazlo(me, Que::MoveUp, vec![], p, n) }) }
fn gui_button_cb_moveDown(me: CategoriesEditor) { elegidos(me, |p| { let n = p[p.len() - 1] + 1; hazlo(me, Que::MoveDown, vec![], p, n) }) }
fn gui_list_cb_doubleClick(me: CategoriesEditor) { if GuiList_getSelectedPositions(me.list) == [me.position] { GuiText_setString(me.text, texto_de(&me.categories().items[me.position as usize - 1])) } }
fn gui_button_cb_undo(mut me: CategoriesEditor) {
    let h = me.history.as_ref().expect("historia");
    if h.current == 0 { return }
    v_undo(me, &h.at[h.current - 1]);
    me.history.as_mut().expect("historia").current -= 1;
    updateWidgets(me)
}
fn gui_button_cb_redo(me: CategoriesEditor) {
    let mut yo = me;
    let h = yo.history.as_mut().expect("historia");
    h.current += 1;
    if h.current > h.at.len() { return }
    v_do(me, &mut h.at[h.current - 1]);
    updateWidgets(me)
}

pub fn CategoriesEditor_create(title: &str, categories: Obj) -> R<CategoriesEditor> {
    let mut me: CategoriesEditor = Thing_new(&cCategoriesEditor);
    Editor_init(me, 20, 40, 600, 600, title, Some(categories)).context(|| "Categories window not created.".into())?;
    me.history = Some(CommandHistory::default());
    update(me, 0, 0, &[]);
    updateWidgets(me);
    Ok(me)
}
pub struct claseCategoriesEditor; pub const cCategoriesEditor: claseCategoriesEditor = claseCategoriesEditor;
impl Clase for claseCategoriesEditor {
    fn nombre(&self) -> &'static str { "CategoriesEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "CategoriesEditor help", '?' as u32, cb!(|_: CategoriesEditor, _, _| { Melder_help("CategoriesEditor"); Ok(()) }));
    }
    // origin is at top left.
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: CategoriesEditor = dg.como();
        let forma = me.windowForm;
        const button_width: i32 = 130; const button_height: i32 = 40; const list_width: i32 = 260; const list_height: i32 = 420; const delta_x: i32 = 15; const delta_y: i32 = 20;
        let mut top = 3 + 40;
        let rotulo = |left: i32, ancho: i32, top: i32, alto: i32, t: &str| GuiLabel_createShown(forma, left, left + ancho, top, top + alto, t, 0);
        rotulo(5, button_width, top, button_height / 2, "Positions:");
        rotulo(5 + button_width + delta_x, button_width, top, button_height / 2, "Values:");
        let list_bottom = top + list_height;
        me.list = GuiList_create(forma, 0, list_width, top, list_bottom, true, None);
        GuiList_setSelectionChangedCallback(me.list, cb(move |_| { updateWidgets(me); Ok(()) }));
        GuiList_setDoubleClickCallback(me.list, cb(move |_| { gui_list_cb_doubleClick(me); Ok(()) }));
        GuiList_setScrollCallback(me.list, cb(move |_| { notifyNumberOfSelected(me); Ok(()) }));
        GuiThing_show(me.list);
        let left = list_width + 2 * delta_x;
        let derecha = left + button_width + delta_x;
        rotulo(left, button_width, top, button_height, "Value:");
        me.text = GuiText_createShown(forma, derecha, derecha + button_width, top, top + button_height, 0);
        GuiText_setString(me.text, CategoriesEditor_EMPTYLABEL);
        let boton = |left: i32, ancho: i32, top: i32, t: &str, f: fn(CategoriesEditor), flags: u32| GuiButton_createShown(forma, left, left + ancho, top, top + button_height, t, cb(move |_| { f(me); Ok(()) }), flags);
        let mut baja = || { top += button_height + delta_y; top };
        let y = baja();
        let ancho = button_width * 3 / 2;
        let insert = boton(left, button_width, y, "Insert", gui_button_cb_insert, GuiButton_DEFAULT);
        let replace = boton(derecha, button_width, y, "Replace", gui_button_cb_replace, 0);
        let insertAtEnd = boton(left, ancho, baja(), "Insert at end", gui_button_cb_insertAtEnd, 0);
        let undo = boton(left, ancho, baja(), "Undo", gui_button_cb_undo, 0);
        let redo = boton(left, ancho, baja(), "Redo", gui_button_cb_redo, 0);
        let remove = boton(left, ancho, baja(), "Remove", gui_button_cb_remove, 0);
        let moveUp = boton(left, ancho, baja(), "Move selection up", gui_button_cb_moveUp, 0);
        let moveDown = boton(left, ancho, baja(), "Move selection down", gui_button_cb_moveDown, 0);
        (me.insert, me.replace, me.insertAtEnd, me.undo, me.redo, me.remove, me.moveUp, me.moveDown) = (insert, replace, insertAtEnd, undo, redo, remove, moveUp, moveDown);
        me.outOfView = rotulo(5, 200, list_bottom + delta_y, button_height, "");
    }
    fn v1_dataChanged(&self, dg: DataGui, _: Editor) { let me: CategoriesEditor = dg.como(); update(me, 0, 0, &[]); updateWidgets(me) }
}
