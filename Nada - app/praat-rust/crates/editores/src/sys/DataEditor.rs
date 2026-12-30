// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/DataEditor.h y sys/DataEditor.cpp: el inspector, que enseña los campos de cualquier objeto y deja cambiarlos.
//! Copyright (C) 1995-2022 Paul Boersma. Traducido de Praat 7.0.04.
//! StructEditor, VectorEditor, MatrixEditor, ClassEditor y DataEditor comparten aquí los datos de DataSubEditor; los distingue `que`.
use crate::*;
use praat_melder::{ftoa::{atoi, dcomplex}, Context};
use praat_objetos::{describe::*, thing::Data};

const TEXT_X: i32 = 250;
const BUTTON_X: i32 = 250;
const LIST_Y: i32 = 2 * Gui_TOP_DIALOG_SPACING + Gui_PUSHBUTTON_HEIGHT;
const EDITOR_WIDTH: i32 = 820;
const ROW_HEIGHT: i32 = 31;
const kDataSubEditor_MAXNUM_ROWS: usize = 12;

#[derive(Clone, Copy, PartialEq, Default)]
enum Que { #[default] Struct, Vector, Matrix, Class }
struct FieldData { label: GuiLabel, button: GuiButton, text: GuiText, address: Dir, description: Option<Descr>, minimum: i64, maximum: i64, min2: i64, max2: i64, history: String, y: i32 }

editor! { structDataSubEditor as DataSubEditor : structEditor => structEditor, structDataGui ; {
    root: DataSubEditor = Yo::NULO, que: Que = Que::Struct, d_address: Dir = Dir::Nada, d_description: Descr = &[], d_scrollBar: GuiScrollBar = nulo(),
    d_irow: usize = 0, d_topField: i64 = 1, d_numberOfFields: i64 = 0, d_fieldData: Vec<FieldData> = vec![],
    d_minimum: i64 = 0, d_maximum: i64 = 0, d_min2: i64 = 0, d_max2: i64 = 0,
    /// Las ventanas abiertas desde esta; solo las tiene la principal.
    children: Vec<DataSubEditor> = vec![],
} }
fn strip_d(s: &str) -> &str { s.strip_prefix("d_").unwrap_or(s) }
/// La descripción a la que lleva un miembro.
fn tag(m: &Miembro) -> Option<Descr> { m.tag.and_then(|f| f()) }

fn update(mut me: DataSubEditor) {
    for f in &mut me.d_fieldData {   // hide all the existing widgets
        (f.address, f.description) = (Dir::Nada, None);
        GuiThing_hide(f.label);
        GuiThing_hide(f.button);
        GuiThing_hide(f.text)
    }
    me.d_irow = 0;
    v_showMembers(me)
}
fn DataSubEditor_findNumberUse(me: DataSubEditor, number: &str) -> Option<&'static Miembro> {
    let structDescription = match me.que {
        Que::Matrix => return None,   // no structs inside
        Que::Vector if me.d_description[0].tipo != structwa => return None,
        Que::Vector => tag(&me.d_description[0])?,
        _ => me.d_description,
    };
    Data_Description_findNumberUse(structDescription, number).or_else(|| Data_Description_findNumberUse(structDescription, &cat!(number, " - 1")))
}
fn avisa(x: String) { if let Err(e) = throw::<()>(x) { Melder_flushError(&e, "") } }
/// Falso si el texto no vale.
fn cambia(me: DataSubEditor, address: Dir, m: &'static Miembro, text: &str) -> bool {
    // Un número del que depende el tamaño de una lista no se puede cambiar.
    let libre = |cambia: bool| cambia && match DataSubEditor_findNumberUse(me, m.name) {
        Some(numberUse) => { avisa(cat!("Changing field \"", strip_d(m.name), "\" would damage the array \"", strip_d(numberUse.name), "\".")); false }
        None => true,
    };
    let entero = || atoi(text) as i64;
    // Entre < y >.
    let entre = || { let mut c = text.chars(); c.next(); c.next_back(); c.as_str() };
    unsafe { match address {
        Dir::Fijo(x) => { libre(entero() != x); }
        Dir::Byte(p) => { let v = entero() as i8; if libre(v != *p) { *p = v } }
        Dir::Int16(p) => { let v = entero(); if libre(v != *p as i64) {
            if v < i16::MIN as i64 || v > i16::MAX as i64 { avisa(cat!("Field \"", strip_d(m.name), "\" can have no values less than ", i16::MIN as i64, " or greater than ", i16::MAX as i64, ".")) } else { *p = v as i16 }
        } }
        Dir::Int(p) => if let Some(e) = m.enumerado {
            if text.chars().count() < 3 { return false }
            let v = (e.valor)(entre());
            if v < 0 { return false }
            *p = v as i8 as i32
        } else { let v = entero() as i32; if libre(v != *p) { *p = v } }
        Dir::Integer(p) => { let v = entero(); if libre(v != *p) { *p = v } }
        Dir::Ubyte(p) => *p = entero() as u8,
        Dir::Double(p) => *p = Melder_atof(text),
        Dir::Complex(p) => {   // sscanf "%lf + %lf i"
            let mut t = text.splitn(2, " + ").map(|x| x.trim().trim_end_matches('i').trim().parse::<f64>().ok());
            if let Some(Some(re)) = t.next() { (*p).0 = re }
            if let Some(Some(im)) = t.next() { (*p).1 = im }
        }
        Dir::Boolean(p) => {
            let (si, no) = if m.tipo == questionwa { ("<yes>", "<no>") } else { ("<true>", "<false>") };
            if text.starts_with(si) { *p = true } else if text.starts_with(no) { *p = false } else { return false }
        }
        Dir::String(p) => *p = Some(text.into()),
        _ => (),
    } }
    true
}
fn gui_button_cb_change(me: DataSubEditor) {
    for i in 0..kDataSubEditor_MAXNUM_ROWS {
        let f = &me.d_fieldData[i];
        if !XtIsManaged(f.text.d_widget) { continue }
        let Some(m) = f.description.map(|d| &d[0]) else { continue };
        if m.tipo > maxsingletypewa { continue }
        if !cambia(me, f.address, m, &GuiText_getString(f.text)) { return avisa(cat!("Edit field \"", strip_d(m.name), "\" or click \"Cancel\".")) }
    }
    // Se avisa a quien creó la ventana principal, para que avise a los demás editores, y a las ventanas hermanas.
    let root = me.root;
    Editor_broadcastDataChanged(root);
    update(me);
    for sub in root.children.clone() { if sub != me { update(sub) } }
}
fn gui_button_cb_open(me: DataSubEditor, button: GuiButton) -> R<()> {
    let f = me.d_fieldData.iter().find(|f| f.button == button).expect("botón");
    let Some(d) = f.description else { praat_ordenes::comun::Melder_casual("Not yet implemented."); return Ok(()) };
    let (m, address) = (&d[0], f.address);
    let nombre = cat!(f.history, ". ", strip_d(m.name));
    let limites = [f.minimum, f.maximum, f.min2, f.max2];
    let tramo = |a: i64, b: i64| cat!(" [", a, "..", b, "]");
    if m.rank == 1 || m.rank == 3 || m.rank < 0 {
        crea(me.root, Que::Vector, &(nombre + &tramo(f.minimum, f.maximum)), address, Some(d), limites).context(|| "Vector inspector window not created.".into())
    } else if m.rank == 2 {
        crea(me.root, Que::Matrix, &(nombre + &tramo(f.minimum, f.maximum) + &tramo(f.min2, f.max2)), address, Some(d), limites).context(|| "Matrix inspector window not created.".into())
    } else if m.tipo == structwa {
        crea(me.root, Que::Struct, &nombre, address, tag(m), limites).context(|| "Struct inspector window not created.".into())
    } else {
        let (titulo, d) = if matches!(m.tipo, objectwa | collectionofwa | collectionwa) { (nombre, tag(m)) } else { (f.history.clone(), Some(d)) };
        crea(me.root, Que::Class, &titulo, address, d, limites).context(|| "Class inspector window not created.".into())
    }
}
fn crea(root: DataSubEditor, que: Que, title: &str, address: Dir, description: Option<Descr>, [min1, max1, min2, max2]: [i64; 4]) -> R<()> {
    let mut me = DataSubEditor::nuevo(Default::default());
    me.classInfo = match que { Que::Struct => &cStructEditor, Que::Vector => &cVectorEditor, Que::Matrix => &cMatrixEditor, Que::Class => &cClassEditor };
    me.que = que;
    (me.d_minimum, me.d_maximum, me.d_min2, me.d_max2) = (min1, max1, min2, max2);
    DataSubEditor_init(me, root, title, address, description)
}
fn nombre_de_clase(address: Dir) -> &'static str { match address { Dir::Objeto(x) => unsafe { (*x).class_info().name }, _ => "Collection" } }
fn DataSubEditor_init(mut me: DataSubEditor, mut root: DataSubEditor, title: &str, address: Dir, description: Option<Descr>) -> R<()> {
    let Some(description) = description else { return throw(cat!("Class ", nombre_de_clase(address), " cannot be inspected.")) };
    me.root = root;
    if me != root { root.children.push(me) }
    (me.d_address, me.d_description, me.d_topField) = (address, description, 1);
    me.d_numberOfFields = v_countFields(me);
    let alto = Machine_getMenuBarBottom() + LIST_Y + kDataSubEditor_MAXNUM_ROWS as i32 * ROW_HEIGHT + 29;
    if let Err(e) = Editor_init(me, 0, 0, EDITOR_WIDTH, alto, title, None) { root.children.retain(|x| *x != me); return Err(e) }
    update(me);
    Ok(())
}
/// Los campos de un elemento: si es una estructura, los suyos y una línea de título.
fn elementSize(me: DataSubEditor) -> i64 { let m = &me.d_description[0]; if m.tipo == structwa { tag(m).map_or(0, Data_Description_countMembers) + 1 } else { 1 } }
fn v_countFields(me: DataSubEditor) -> i64 {
    match me.que {
        Que::Struct | Que::Class => Data_Description_countMembers(me.d_description),
        Que::Vector => (me.d_maximum - me.d_minimum + 1) * elementSize(me),
        Que::Matrix => (me.d_maximum - me.d_minimum + 1) * (me.d_max2 - me.d_min2 + 1) * elementSize(me),
    }
}
fn singleTypeToText(address: Dir, m: &Miembro) -> String {
    unsafe { match address {
        Dir::Fijo(x) => Melder_integer(x),
        Dir::Byte(p) => Melder_integer(*p as i64),
        Dir::Int16(p) => Melder_integer(*p as i64),
        Dir::Int(p) => match m.enumerado { Some(e) => cat!("<", (e.texto)(*p), ">"), None => Melder_integer(*p as i64) },
        Dir::Integer(p) => Melder_integer(*p),
        Dir::Ubyte(p) => Melder_integer(*p as i64),
        Dir::Double(p) => if m.tipo == floatwa { Melder_single(*p) } else { Melder_double(*p) },
        Dir::Complex(p) => dcomplex(*p),
        Dir::Boolean(p) => match (m.tipo == questionwa, *p) { (false, true) => "<true>", (false, false) => "<false>", (true, true) => "<yes>", (true, false) => "<no>" }.into(),
        Dir::String(p) => (*p).clone().unwrap_or_default(),
        _ => "(unknown)".into(),
    } }
}
/// Rellena una fila y enseña su botón.
fn boton(f: &mut FieldData, address: Dir, d: Descr, limites: [i64; 4], history: &str) {
    (f.address, f.description) = (address, Some(d));
    [f.minimum, f.maximum, f.min2, f.max2] = limites;
    f.history = history.into();
    GuiThing_show(f.button)
}
fn casilla(f: &mut FieldData, address: Dir, d: Descr) {
    XtVaSetValues(f.text.d_widget, &[praat_ventanas::Arg::XmNcolumns(60)]);
    GuiText_setString(f.text, &singleTypeToText(address, &d[0]));
    GuiThing_show(f.text);
    (f.address, f.description) = (address, Some(d))
}
/// `i`: el puesto del miembro en `d`.
fn showStructMember(structAddress: Dir, d: Descr, i: usize, f: &mut FieldData, history: &str) {
    let (m, esta) = (&d[i], &d[i..]);
    let (tipo, rank) = (m.tipo, m.rank);
    if tipo == inheritwa { GuiLabel_setText(f.label, &cat!("Class part \"", m.name, "\":")) }
    else { GuiLabel_setText(f.label, &cat!("   ", strip_d(m.name), if rank == 0 { "" } else if rank == 2 { " [ ] [ ]" } else { " [ ]" })) }
    GuiThing_show(f.label);
    if tipo == inheritwa { return }
    let address = structAddress.miembro(d, i);
    let evalua = |formula| Data_Description_evaluateInteger(structAddress, d, formula);
    if tipo <= maxsingletypewa && rank == 0 { casilla(f, address, esta) }
    else if rank == 3 {   // an in-line set
        let c = m.conjunto.expect("conjunto");
        boton(f, address, esta, [((c.texto)(0) == "_") as i64, (c.valor)("\n") as i64, 0, 0], history)
    }
    else if address.nada() {}   // no button for empty fields
    else if rank == 1 {
        let maximum = evalua(m.max1);
        if maximum >= 1 { boton(f, address, esta, [1, maximum, 0, 0], history) }
    }
    else if rank == 2 {
        let (max1, max2) = (evalua(m.max1), evalua(m.max2));
        if max1 >= 1 && max2 >= 1 { boton(f, address, esta, [1, max1, 1, max2], history) }
    }
    else { boton(f, address, esta, [0; 4], history) }
}
fn showStructMembers(mut me: DataSubEditor, structAddress: Dir, d: Descr, fromMember: i64, history: &str) {
    for i in (fromMember - 1).max(0) as usize..d.len() {
        me.d_irow += 1;
        let irow = me.d_irow;
        if irow > kDataSubEditor_MAXNUM_ROWS { return }
        showStructMember(structAddress, d, i, &mut me.d_fieldData[irow - 1], history)
    }
}
fn v_showMembers(me: DataSubEditor) {
    match me.que {
        Que::Struct => showStructMembers(me, me.d_address, me.d_description, me.d_topField, &me.name.clone()),
        Que::Class => ClassEditor_showMembers_recursive(me, match me.d_address { Dir::Objeto(x) => unsafe { (*x).class_info() }, _ => &praat_objetos::thing::Collection_class }),
        Que::Vector => VectorEditor_showMembers(me),
        Que::Matrix => MatrixEditor_showMembers(me),
    }
}
fn VectorEditor_showMembers(mut me: DataSubEditor) {
    let d = me.d_description;
    let (m, tamano) = (&d[0], elementSize(me));
    let firstElement = me.d_minimum + (me.d_topField - 1) / tamano;
    // Things like [1..100] are replaced by things like [19].
    let nombre = me.name.clone();
    let base = if nombre.ends_with(']') { &nombre[..nombre.rfind('[').expect("corchete")] } else { &nombre };
    for ielement in firstElement..=me.d_maximum {
        let skip = if ielement == firstElement { (me.d_topField - 1) % tamano } else { 0 };
        me.d_irow += 1;
        let irow = me.d_irow;
        if irow > kDataSubEditor_MAXNUM_ROWS { return }
        let address = me.d_address;
        let f = &mut me.d_fieldData[irow - 1];
        let rotulo = |f: &FieldData, t: &str| { GuiControl_move(f.label, 0, f.y); GuiLabel_setText(f.label, t); GuiThing_show(f.label) };
        let history = cat!(base, "[", ielement, "]");
        if m.tipo <= maxsingletypewa {
            let cual = m.conjunto.map_or_else(|| Melder_integer(ielement), |c| (c.texto)(ielement as i32).into());
            rotulo(f, &cat!(strip_d(m.name), " [", cual, "]"));
            if let Some(a) = address.elemento(ielement - 1) { casilla(f, a, d) }
        } else if m.tipo == structwa {
            if skip != 0 { me.d_irow -= 1 } else { rotulo(f, &cat!(strip_d(m.name), " [", ielement, "]: ---------------------------")) }
            if let (Some(a), Some(d)) = (address.elemento(ielement - 1), tag(m)) { showStructMembers(me, a, d, skip, &history) }
        } else if m.tipo == objectwa {
            rotulo(f, &cat!(strip_d(m.name), " [", ielement, "]"));
            let Some(object) = address.elemento(ielement - 1) else { return };   // no button if no object
            let Some(d) = object.describe() else { return };   // no button if no description for this class
            boton(f, object, d, [0; 4], &history)
        }
    }
}
fn MatrixEditor_showMembers(mut me: DataSubEditor) {
    let d = me.d_description;
    let rowSize = me.d_max2 - me.d_min2 + 1;
    let firstRow = me.d_minimum + (me.d_topField - 1) / rowSize;
    let firstColumn = me.d_min2 + (me.d_topField - 1 - (firstRow - me.d_minimum) * rowSize);
    for irow in firstRow..=me.d_maximum { for icolumn in if irow == firstRow { firstColumn } else { me.d_min2 }..=me.d_max2 {
        me.d_irow += 1;
        let fila = me.d_irow;
        if fila > kDataSubEditor_MAXNUM_ROWS { return }
        let address = me.d_address;
        let f = &mut me.d_fieldData[fila - 1];
        GuiControl_move(f.label, 0, f.y);
        GuiLabel_setText(f.label, &cat!(strip_d(d[0].name), " [", irow, "] [", icolumn, "]"));
        GuiThing_show(f.label);
        if let Some(a) = address.elemento((irow - 1) * rowSize + icolumn - 1) { casilla(f, a, d) }
    } }
}
fn ClassEditor_showMembers_recursive(me: DataSubEditor, klas: &'static praat_objetos::thing::ClassInfo) {
    // Class_getDescription, de un objeto de esa clase; los que comparten la lista de miembros cuentan como uno.
    let de = |k: &praat_objetos::thing::ClassInfo| (k.create)().describe();
    let Some(description) = de(klas) else { return };
    let mut parentClass = klas.parent;
    while let Some(p) = parentClass { if de(p).is_some_and(|d| misma(d, description)) { parentClass = p.parent } else { break } }
    let mut classFieldsTraversed = 0;
    if let Some(p) = parentClass { if p.name != "Daata" {
        ClassEditor_showMembers_recursive(me, p);
        classFieldsTraversed = de(p).map_or(0, Data_Description_countMembers)
    } }
    showStructMembers(me, me.d_address, description, if me.d_irow != 0 { 1 } else { me.d_topField - classFieldsTraversed }, &me.name.clone())
}
/// Se destruyen de la más nueva a la más vieja, ya separadas de la principal para que no intenten quitarse de su lista.
fn DataEditor_destroyAllChildren(mut me: DataSubEditor) {
    while let Some(mut child) = me.children.pop() {
        child.root = Yo::NULO;
        forget(child)
    }
}
pub fn DataEditor_create(title: &str, data: &Obj) -> R<DataSubEditor> {
    let mut me = DataSubEditor::nuevo(Default::default());
    me.classInfo = &cDataEditor;
    me.que = Que::Class;
    let address = Dir::Objeto(unsafe { &mut **data.as_ptr() as *mut dyn Data });
    DataSubEditor_init(me, me, title, address, address.describe()).context(|| "Inspector window not created.".into())?;
    Ok(me)
}

pub struct claseDataSubEditor; pub const cDataSubEditor: claseDataSubEditor = claseDataSubEditor;
impl Clase for claseDataSubEditor {
    fn nombre(&self) -> &'static str { "DataSubEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v9_destroy(&self, dg: DataGui) {
        let me: DataSubEditor = dg.como();
        let mut root = me.root;
        if root.si() { root.children.retain(|x| *x != me) }
        cEditor.v9_destroy(dg)
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: DataSubEditor = dg.como();
        let forma = me.windowForm;
        const buttonWidth: i32 = 120;
        let (x, y) = (Gui_LEFT_DIALOG_SPACING, Gui_TOP_DIALOG_SPACING + Machine_getMenuBarBottom());
        GuiButton_createShown(forma, x, x + buttonWidth, y, y + Gui_PUSHBUTTON_HEIGHT, "Change", cb(move |_| { gui_button_cb_change(me); Ok(()) }), 0);
        let x = x + buttonWidth + Gui_HORIZONTAL_DIALOG_SPACING;
        GuiButton_createShown(forma, x, x + buttonWidth, y, y + Gui_PUSHBUTTON_HEIGHT, "Cancel", cb(move |_| { update(me); Ok(()) }), 0);
        let mut y = Machine_getMenuBarBottom() + LIST_Y;
        let (n, filas) = (me.d_numberOfFields as f64, kDataSubEditor_MAXNUM_ROWS as f64);
        me.d_scrollBar = GuiScrollBar_createShown(forma, -Machine_getScrollBarWidth(), 0, y, 0, [0.0, n, 0.0, if n < filas { n } else { filas }, 1.0, filas - 1.0], cb(move |e: GuiScrollBarEvent| {
            let mut me = me;
            me.d_topField = GuiScrollBar_getValue(e.scrollBar) as i64 + 1;
            update(me);
            Ok(())
        }), 0);
        y += 10;
        for _ in 0..kDataSubEditor_MAXNUM_ROWS {
            let abajo = y + Gui_TEXTFIELD_HEIGHT;
            let label = GuiLabel_create(forma, 0, 200, y, abajo, "label", 0);   // no fixed x value: sometimes indent
            let button = GuiButton_create(forma, BUTTON_X, BUTTON_X + buttonWidth, y, abajo, "Open", cb(move |e: GuiButtonEvent| gui_button_cb_open(me, e.button)), 0);
            let text = GuiText_create(forma, TEXT_X, -30, y, abajo, 0);
            me.d_fieldData.push(FieldData { label, button, text, address: Dir::Nada, description: None, minimum: 0, maximum: 0, min2: 0, max2: 0, history: String::new(), y });
            y += ROW_HEIGHT
        }
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "DataEditor help", '?' as u32, cb!(|_: DataSubEditor, _, _| { Melder_help("Inspect"); Ok(()) }));
    }
}
macro_rules! hija { ($($t:ident $c:ident $n:literal : $madre:ident),*) => { $(pub struct $t; pub const $c: $t = $t; impl Clase for $t { fn nombre(&self) -> &'static str { $n } fn madre(&self) -> &'static dyn Clase { &$madre } })* } }
hija!(claseStructEditor cStructEditor "StructEditor": cDataSubEditor, claseVectorEditor cVectorEditor "VectorEditor": cDataSubEditor, claseMatrixEditor cMatrixEditor "MatrixEditor": cDataSubEditor, claseClassEditor cClassEditor "ClassEditor": cStructEditor);
pub struct claseDataEditor; pub const cDataEditor: claseDataEditor = claseDataEditor;
impl Clase for claseDataEditor {
    fn nombre(&self) -> &'static str { "DataEditor" }
    fn madre(&self) -> &'static dyn Clase { &cClassEditor }
    fn v9_destroy(&self, dg: DataGui) {
        DataEditor_destroyAllChildren(dg.como());
        cClassEditor.v9_destroy(dg)
    }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: DataSubEditor = dg.como();
        if Editor::from(me) == sender { return }
        // Someone else changed our data, so we do not know whether what the subeditors show is still valid: they are closed.
        update(me);
        DataEditor_destroyAllChildren(me)
    }
}
