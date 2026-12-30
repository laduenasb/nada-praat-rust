// SPDX-License-Identifier: GPL-3.0-or-later
//! Praat 7.0.04, sys/Ui.cpp, UiFile.cpp y Ui_enums.h: los formularios en su ventana. Copyright (C) 1992-2026 Paul Boersma.
//!
//! Comprobar los argumentos de un guion (UiForm_call, UiForm_parseString) está en praat-ordenes, ui.rs, y aquí se usan sus
//! mismos `Valor` y `Color`. En C++ cada campo guarda un puntero a la variable de la orden; aquí guarda su nombre, y la
//! orden pide los valores. Falta UiForm_info, que solo usa Praat como biblioteca.
use crate::*;
use Tipo::{TEXT, *};
use praat_interprete::{ejecucion::Stackel, MAT};
use praat_melder::ftoa;
use praat_numeros::{mat::splitByLinesAndWhitespace_MAT, num::Melder_iround, strvec::{splitByWhitespace_STRVEC, splitBy_STRVEC}, vec::{iround_INTVEC, splitByWhitespaceWithRanges_INTVEC, splitByWhitespace_VEC}};
use praat_ordenes::ui::{Color, Valor};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

/// _kUiField_type, con sus números.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Tipo {
    REAL = 1, REAL_OR_UNDEFINED, NONNEGATIVE, POSITIVE, INTEGER, NATURAL0, NATURAL1, WORD, SENTENCE, COLOUR, CHANNEL, HEADING, COMMENT, CAPTION,
    TEXT, FORMULA, INFILE, OUTFILE, FOLDER, REALVECTOR, NONNEGATIVEVECTOR, POSITIVEVECTOR, INTEGERVECTOR, NATURAL0VECTOR, NATURAL1VECTOR, REALMATRIX, STRINGARRAY, BOOLEAN, CHOICE, OPTIONMENU, LIST,
}
impl Tipo {
    pub fn de_nombre(s: &str) -> Option<Self> {
        const T: [Tipo; 31] = [REAL, REAL_OR_UNDEFINED, NONNEGATIVE, POSITIVE, INTEGER, NATURAL0, NATURAL1, WORD, SENTENCE, COLOUR, CHANNEL, HEADING, COMMENT, CAPTION, TEXT, FORMULA, INFILE, OUTFILE, FOLDER,
            REALVECTOR, NONNEGATIVEVECTOR, POSITIVEVECTOR, INTEGERVECTOR, NATURAL0VECTOR, NATURAL1VECTOR, REALMATRIX, STRINGARRAY, BOOLEAN, CHOICE, OPTIONMENU, LIST];
        T.into_iter().find(|t| format!("{t:?}") == s)
    }
    fn esRotulado(self) -> bool { (REAL..=CHANNEL).contains(&self) }
    pub fn esComentario(self) -> bool { (HEADING..=CAPTION).contains(&self) }
    pub fn esVector(self) -> bool { (REALVECTOR..=NATURAL1VECTOR).contains(&self) }
    /// Los que llevan la etiqueta encima.
    fn esAncho(self) -> bool { (TEXT..=STRINGARRAY).contains(&self) }
}
pub const kUi_realVectorFormat: [&str; 2] = ["(whitespace-separated)", "(formula)"];
pub const kUi_integerVectorFormat: [&str; 3] = ["(whitespace-separated)", "(ranges)", "(formula)"];
pub const kUi_realMatrixFormat: [&str; 2] = ["(one row per line)", "(formula)"];
pub const kUi_stringArrayFormat: [&str; 6] = ["(whitespace-separated)", "(comma-separated)", "(semicolon-separated)", "(pipe-separated)", "(one per line)", "(formula)"];

/// Interpreter_numericExpression y compañía sin intérprete.
pub type Evaluador = Rc<dyn Fn(&str, Que) -> R<Stackel>>;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Que { Numero, Vector, Matriz, Textos }
/// Falso, o un error que sube hasta el botón.
type Permiso = Rc<dyn Fn() -> R<bool>>;
thread_local! {
    static theRealMatrixFormat: Cell<i32> = const { Cell::new(1) };
    static theStringArrayFormat: Cell<i32> = const { Cell::new(1) };
    static theHistory: RefCell<String> = const { RefCell::new(String::new()) };
    static theAllowExecutionHookHint: RefCell<Option<Permiso>> = const { RefCell::new(None) };
    static EVALUA: RefCell<Option<Evaluador>> = const { RefCell::new(None) };
    static AYUDA: RefCell<Option<Rc<dyn Fn(&str)>>> = const { RefCell::new(None) };
}
/// Ui_prefs: las dos preferencias, Ui.realMatrixFormat y Ui.stringArrayFormat.
pub fn Ui_prefs() -> (i32, i32) { (theRealMatrixFormat.get(), theStringArrayFormat.get()) }
pub fn pon_Ui_prefs(realMatrixFormat: i32, stringArrayFormat: i32) { theRealMatrixFormat.set(realMatrixFormat.clamp(1, 2)); theStringArrayFormat.set(stringArrayFormat.clamp(1, 6)) }
pub fn pon_evaluador(f: impl Fn(&str, Que) -> R<Stackel> + 'static) { EVALUA.with(|e| *e.borrow_mut() = Some(Rc::new(f))) }
/// Melder_help
pub fn pon_ayuda(f: impl Fn(&str) + 'static) { AYUDA.with(|e| *e.borrow_mut() = Some(Rc::new(f))) }
pub fn Melder_help(query: &str) { if let Some(f) = AYUDA.with(|a| a.borrow().clone()) { f(query) } }
pub fn Ui_setAllowExecutionHook(f: Option<Permiso>) { theAllowExecutionHookHint.with(|t| *t.borrow_mut() = f) }
fn evalua(s: &str, que: Que) -> R<Stackel> { match EVALUA.with(|e| e.borrow().clone()) { Some(f) => f(s, que), None => throw("Interpreter: no evaluator.") } }
pub fn Interpreter_numericExpression(s: &str) -> R<f64> { numericExpression(s) }
fn numericExpression(s: &str) -> R<f64> { if let Stackel::Numero(x) = evalua(s, Que::Numero)? { Ok(x) } else { throw("Not a number.") } }

// La historia de lo que se ha hecho, para pegarla en un guion.
pub fn UiHistory_write(s: &str) { theHistory.with(|h| h.borrow_mut().push_str(s)) }
fn comillas(s: &str) -> String { s.replace('"', "\"\"") }
pub fn UiHistory_write_expandQuotes(s: &str) { UiHistory_write(&comillas(s)) }
pub fn UiHistory_write_colonize(s: &str) { UiHistory_write(&s.replace("...", ":")) }
pub fn UiHistory_get() -> String { theHistory.with(|h| h.borrow().clone()) }
pub fn UiHistory_clear() { theHistory.with(|h| h.borrow_mut().clear()) }

/// formatNumericMatrix
pub fn formatNumericMatrix(m: &MAT, formato: i32) -> String {
    let filas = |a: &str| (1..=m.nrow).map(|i| m.row(i).iter().map(|x| ftoa::double(*x)).collect::<Vec<_>>().join(a)).collect::<Vec<_>>();
    if formato == 1 { filas(" ").join("\n") } else if m.nrow == 0 || m.ncol == 0 { "zero## (0, 0)".into() } else { format!("{{ {} }}", filas(", ").iter().map(|f| format!("{{ {f} }}")).collect::<Vec<_>>().join(", ")) }
}
/// formatStringArray
pub fn formatStringArray(v: &[String], formato: i32) -> String {
    let citada = |s: &String| format!("\"{}\"", comillas(s));
    let une = |sep: &str, cita: &dyn Fn(&String) -> bool| v.iter().map(|s| if cita(s) { citada(s) } else { s.clone() }).collect::<Vec<_>>().join(sep);
    match formato {
        1 => une(" ", &|s| s.contains('"') || s.chars().any(|c| praat_numeros::kar::Melder_isHorizontalOrVerticalSpace(c as _))),
        2 => une(",", &|s| s.contains(['"', ','])),
        3 => une(";", &|s| s.contains(['"', ';'])),
        4 => une("|", &|s| s.contains(['"', '|'])),
        5 => v.join("\n"),
        _ => if v.is_empty() { "empty$# (0)".into() } else { format!("{{ {} }}", une(", ", &|_| true)) },
    }
}

/// structUiField. En los comentarios, `stringValue` es el texto que se ve.
pub struct structUiField {
    pub tipo: Tipo, pub labelText: Option<String>, pub name: String, pub variableName: String,
    pub stringDefaultValue: String, pub integerDefaultValue: i64, pub numericMatrixDefaultValue: MAT, pub stringArrayDefaultValue: Vec<String>, pub formatoPorOmision: i32,
    pub stringValue: String, pub integerValue: i64, pub valor: Option<Valor>, pub previouslySelectedListString: Option<String>,
    pub options: Vec<String>, pub strings: Vec<String>, pub subtract: i64, pub numberOfLines: i64, pub y: i32,
    pub label: GuiLabel, pub text: GuiText, pub checkButton: GuiCheckButton, pub radioButtons: Vec<GuiRadioButton>, pub optionMenu: GuiOptionMenu, pub list: GuiList, pub pushButton: GuiButton,
}
pub type UiField = Ref<structUiField>;
pub type UiCallback = Rc<dyn Fn(UiForm) -> R<()>>;
/// structUiForm, también para elegir archivos.
#[derive(Default)]
pub struct structUiForm {
    pub name: String, pub d_dialogParent: GuiWindow, pub d_dialogForm: GuiDialog, pub okCallback: Option<UiCallback>, pub cancelCallback: Option<Rc<dyn Fn(UiForm)>>,
    pub invokingButtonTitle: String, pub helpTitle: Option<String>, pub fields: Vec<UiField>, referenceToLatestUsedChoiceOrOptionMenu: UiField,
    pub okButton: GuiButton, pub applyButton: GuiButton, pub cancelButton: GuiButton, pub revertButton: GuiButton, pub helpButton: GuiButton, pub continueButtons: Vec<GuiButton>,
    pub isPauseForm: bool, pub numberOfContinueButtons: i32, pub defaultContinueButton: i32, pub cancelContinueButton: i32, pub clickedContinueButton: i32, pub continueTexts: Vec<String>,
    pub destroyWhenUnmanaged: bool, allowExecutionHook: Option<Permiso>, pub allowMultipleFiles: bool, pub file: PathBuf,
}
pub type UiForm = Ref<structUiForm>;

/// Sin intérprete ni padre no hay ventana: UiForm_finish no hace nada.
pub fn UiForm_create(parent: GuiWindow, title: &str, okCallback: UiCallback, invokingButtonTitle: Option<&str>, helpTitle: Option<&str>) -> UiForm {
    UiForm::nuevo(structUiForm { d_dialogParent: parent, name: title.into(), okCallback: Some(okCallback), invokingButtonTitle: invokingButtonTitle.unwrap_or("").into(), helpTitle: helpTitle.map(Into::into), ..Default::default() })
}
pub fn UiForm_destroy(me: UiForm) { if me.d_dialogForm.si() { GuiObject_destroy(me.d_dialogForm.d_widget) } }
pub fn UiForm_setPauseForm(mut me: UiForm, defaultContinueButton: i32, cancelContinueButton: i32, continueTexts: &[&str], cancelCallback: impl Fn(UiForm) + 'static) {
    me.isPauseForm = true;
    me.numberOfContinueButtons = continueTexts.len() as i32;
    me.defaultContinueButton = defaultContinueButton;
    me.cancelContinueButton = cancelContinueButton;
    me.continueTexts = continueTexts.iter().map(|s| s.to_string()).collect();
    me.cancelCallback = Some(Rc::new(cancelCallback));
}
pub fn UiForm_destroyWhenUnmanaged(mut me: UiForm) { me.destroyWhenUnmanaged = true }
pub fn UiForm_getClickedContinueButton(me: UiForm) -> i32 { me.clickedContinueButton }

const MAXIMUM_NUMBER_OF_FIELDS: usize = 50;
/// UiForm_addField y UiField_create.
fn UiForm_addField(mut me: UiForm, tipo: Tipo, variableName: &str, labelText: Option<&str>) -> R<UiField> {
    if me.fields.len() == MAXIMUM_NUMBER_OF_FIELDS { return throw(format!("Cannot have more than {MAXIMUM_NUMBER_OF_FIELDS}fields in a form.")); }
    let f = UiField::nuevo(structUiField {
        tipo, labelText: labelText.map(Into::into), name: praat_ordenes::registro::nombre_de_campo(labelText.unwrap_or("")), variableName: variableName.into(), stringDefaultValue: String::new(), integerDefaultValue: 0,
        numericMatrixDefaultValue: MAT::default(), stringArrayDefaultValue: vec![], formatoPorOmision: 1, stringValue: String::new(), integerValue: 0, valor: None, previouslySelectedListString: None,
        options: vec![], strings: vec![], subtract: 0, numberOfLines: 1, y: 0,
        label: nulo(), text: nulo(), checkButton: nulo(), radioButtons: vec![], optionMenu: nulo(), list: nulo(), pushButton: nulo(),
    });
    me.fields.push(f);
    me.referenceToLatestUsedChoiceOrOptionMenu = if tipo == CHOICE || tipo == OPTIONMENU { f } else { nulo() };
    Ok(f)
}
/// UiForm_addReal, addInteger, addWord, addSentence, addColour, addChannel, addText, addFormula, addInfile, addOutfile, addFolder…
pub fn UiForm_addTexto(me: UiForm, tipo: Tipo, variableName: &str, labelText: &str, defaultValue: &str, numberOfLines: i64) -> R<UiField> {
    let mut f = UiForm_addField(me, tipo, variableName, Some(labelText))?;
    f.stringDefaultValue = defaultValue.into();
    f.numberOfLines = numberOfLines.clamp(1, 33);
    Ok(f)
}
/// UiForm_addRealVector, addIntegerVector… `formato` cuenta desde 1.
pub fn UiForm_addVector(me: UiForm, tipo: Tipo, variableName: &str, labelText: &str, formato: i32, defaultValue: &str, numberOfLines: i64) -> R<UiField> {
    let mut f = UiForm_addTexto(me, tipo, variableName, labelText, defaultValue, numberOfLines)?;
    f.formatoPorOmision = formato;
    Ok(f)
}
pub fn UiForm_addRealMatrix(me: UiForm, variableName: &str, labelText: &str, defaultValue: MAT, numberOfLines: i64) -> R<UiField> {
    let mut f = UiForm_addTexto(me, REALMATRIX, variableName, labelText, "", numberOfLines)?;
    f.numericMatrixDefaultValue = defaultValue;
    Ok(f)
}
pub fn UiForm_addStringArray(me: UiForm, variableName: &str, labelText: &str, defaultValue: Vec<String>, numberOfLines: i64) -> R<UiField> {
    let mut f = UiForm_addTexto(me, STRINGARRAY, variableName, labelText, "", numberOfLines)?;
    f.stringArrayDefaultValue = defaultValue;
    Ok(f)
}
/// UiForm_addHeading, addComment y addCaption: sin nombre, para que se les pueda poner cualquier texto.
pub fn UiForm_addComentario(me: UiForm, tipo: Tipo, variableName: &str, labelText: &str) -> R<UiField> {
    let mut f = UiForm_addField(me, tipo, variableName, Some(""))?;
    f.stringValue = labelText.into();
    Ok(f)
}
pub fn UiForm_addBoolean(me: UiForm, variableName: &str, labelText: &str, defaultValue: bool) -> R<UiField> {
    let mut f = UiForm_addField(me, BOOLEAN, variableName, Some(labelText))?;
    f.integerDefaultValue = defaultValue as i64;
    Ok(f)
}
/// UiForm_addChoice y addOptionMenu, también con enumeraciones. `defaultValue` cuenta desde 1.
pub fn UiForm_addOpciones(me: UiForm, tipo: Tipo, variableName: &str, labelText: &str, defaultValue: i64, base: i64) -> R<UiField> {
    let mut f = UiForm_addField(me, tipo, variableName, Some(labelText))?;
    f.integerDefaultValue = defaultValue;
    f.subtract = if base == 1 { 0 } else { 1 };
    Ok(f)
}
/// `false` si no hay antes un CHOICE o un OPTIONMENU.
pub fn UiForm_addOption(me: UiForm, optionText: &str) -> bool {
    let mut f = me.referenceToLatestUsedChoiceOrOptionMenu;
    if f.si() { f.options.push(optionText.into()) }
    f.si()
}
pub fn UiForm_addList(me: UiForm, variableName: &str, labelText: &str, strings: Vec<String>, defaultValue: i64) -> R<UiField> {
    let mut f = UiForm_addField(me, LIST, variableName, Some(labelText))?;
    f.strings = strings;
    f.integerDefaultValue = defaultValue;
    Ok(f)
}

fn UiField_setDefault(me: UiField) {
    match me.tipo {
        HEADING | COMMENT | CAPTION => (),
        REALMATRIX => { theRealMatrixFormat.set(GuiOptionMenu_getValue(me.optionMenu)); GuiText_setString(me.text, &formatNumericMatrix(&me.numericMatrixDefaultValue, theRealMatrixFormat.get())) }
        STRINGARRAY => { theStringArrayFormat.set(GuiOptionMenu_getValue(me.optionMenu)); GuiText_setString(me.text, &formatStringArray(&me.stringArrayDefaultValue, theStringArrayFormat.get())) }
        t if t.esVector() => { GuiOptionMenu_setValue(me.optionMenu, me.formatoPorOmision); GuiText_setString(me.text, &me.stringDefaultValue) }
        BOOLEAN => GuiCheckButton_setValue(me.checkButton, me.integerDefaultValue != 0),
        CHOICE => if let Some(b) = me.radioButtons.get((me.integerDefaultValue - 1) as usize) { GuiRadioButton_set(*b) },
        OPTIONMENU => GuiOptionMenu_setValue(me.optionMenu, me.integerDefaultValue as i32),
        LIST => if me.integerDefaultValue > 0 { GuiList_selectItem(me.list, me.integerDefaultValue) },
        _ => GuiText_setString(me.text, &me.stringDefaultValue),
    }
}
fn UiField_widgetToValue(mut me: UiField) -> R<()> {
    let n = me.name.clone();
    let texto = || GuiText_getString(me.text);
    let valor = match me.tipo {
        HEADING | COMMENT | CAPTION => return Ok(()),
        REAL | REAL_OR_UNDEFINED | NONNEGATIVE | POSITIVE => {
            let x = numericExpression(&texto())?;
            if x.is_nan() && me.tipo != REAL_OR_UNDEFINED { return throw(format!("“{n}” has the value “undefined”.")); }
            if me.tipo == NONNEGATIVE && x < 0.0 { return throw(format!("“{n}” should be greater than or equal to 0.0.")); }
            if me.tipo == POSITIVE && x <= 0.0 { return throw(format!("“{n}” should be greater than 0.0.")); }
            Valor::Real(x)
        }
        INTEGER | NATURAL0 | NATURAL1 | CHANNEL => {
            let t = texto();
            let i = match t.as_str() {
                "Left" | "Mono" if me.tipo == CHANNEL => 1,
                "Right" | "Stereo" if me.tipo == CHANNEL => 2,
                _ => { let x = numericExpression(&t)?; let i = Melder_iround(x)?; if i as f64 != x { return throw(format!("“{n}” should be a whole number.")); } i }
            };
            if me.tipo == NATURAL0 && i < 0 { return throw(format!("“{n}” should be a nonnegative whole number.")); }
            if me.tipo == NATURAL1 && i < 1 { return throw(format!("“{n}” should be a positive whole number.")); }
            if me.tipo == CHANNEL && i < 0 { return throw(format!("“{n}” should be a positive whole number or zero.")); }
            Valor::Entero(i)
        }
        WORD => {
            let t = texto();
            if t.chars().any(|c| praat_numeros::kar::Melder_isHorizontalOrVerticalSpace(c as _)) { return throw(format!("“{n}” should be a single ink-word and cannot contain a space.")); }
            Valor::Texto(t)
        }
        SENTENCE | TEXT | FORMULA | INFILE | OUTFILE | FOLDER => Valor::Texto(texto()),
        REALVECTOR | NONNEGATIVEVECTOR | POSITIVEVECTOR => {
            let t = texto();
            let v = if GuiOptionMenu_getValue(me.optionMenu) == 1 { Rc::new(splitByWhitespace_VEC(&t)) } else if let Stackel::Vector(v) = evalua(&t, Que::Vector)? { v } else { return throw("Not a vector.") };
            for (i, x) in v.iter().enumerate() {
                let mal = if me.tipo == NONNEGATIVEVECTOR && *x < 0.0 { "greater than or equal to 0.0" } else if me.tipo == POSITIVEVECTOR && *x <= 0.0 { "greater than 0.0" } else { continue };
                return throw(format!("Element {} of vector “{n}” is {} but should be {mal}.", i + 1, ftoa::double(*x)));
            }
            Valor::Vector(v)
        }
        INTEGERVECTOR | NATURAL0VECTOR | NATURAL1VECTOR => {
            let t = texto();
            let v = match GuiOptionMenu_getValue(me.optionMenu) {
                1 => iround_INTVEC(&splitByWhitespace_VEC(&t))?,
                2 => splitByWhitespaceWithRanges_INTVEC(&t)?,
                _ => {
                    let Stackel::Vector(v) = evalua(&t, Que::Vector)? else { return throw("Not a vector.") };
                    let mut r = vec![];
                    for (i, x) in v.iter().enumerate() {
                        let y = Melder_iround(*x)?;
                        if y as f64 != *x { return throw(format!("Element {} of vector “{n}” is {} but should be a whole number.", i + 1, ftoa::double(*x))); }
                        r.push(y);
                    }
                    r
                }
            };
            for (i, x) in v.iter().enumerate() {
                let mal = if me.tipo == NATURAL0VECTOR && *x < 0 { "greater than or equal to 0" } else if me.tipo == NATURAL1VECTOR && *x <= 0 { "greater than 0" } else { continue };
                return throw(format!("Element {} of vector “{n}” is {x} but should be {mal}.", i + 1));
            }
            Valor::Enteros(v)
        }
        REALMATRIX => {
            let t = texto();
            // El formato elegido aquí no se recuerda; el de las listas de textos sí.
            Valor::Matriz(if GuiOptionMenu_getValue(me.optionMenu) == 1 { Rc::new(splitByLinesAndWhitespace_MAT(&t)?) } else if let Stackel::Matriz(m) = evalua(&t, Que::Matriz)? { m } else { return throw("Not a matrix.") })
        }
        STRINGARRAY => {
            let t = texto();
            theStringArrayFormat.set(GuiOptionMenu_getValue(me.optionMenu));
            Valor::Textos(match theStringArrayFormat.get() {
                1 => Rc::new(splitByWhitespace_STRVEC(&t)),
                f @ 2..=5 => Rc::new(splitBy_STRVEC(&t, [",", ";", "|", "\n"][f as usize - 2])?),
                _ => if t.is_empty() { Rc::default() } else if let Stackel::Textos(v) = evalua(&t, Que::Textos)? { v } else { return throw("Not a string array.") },
            })
        }
        BOOLEAN => { me.integerValue = GuiCheckButton_getValue(me.checkButton) as i64; Valor::Logico(me.integerValue != 0) }
        CHOICE | OPTIONMENU => {
            me.integerValue = if me.tipo == CHOICE { me.radioButtons.iter().rposition(|b| GuiRadioButton_getValue(*b)).map_or(0, |i| i as i64 + 1) } else { GuiOptionMenu_getValue(me.optionMenu) as i64 };
            if me.integerValue == 0 { return throw(format!("No option chosen for “{n}”.")); }
            Valor::Opcion(me.integerValue - me.subtract, me.options[me.integerValue as usize - 1].clone())
        }
        LIST => {
            let selected = GuiList_getSelectedPositions(me.list);
            if selected.is_empty() { Melder_warning("No items selected.") } else if selected.len() > 1 { Melder_warning("More than one item selected.") }
            me.integerValue = selected.first().copied().unwrap_or(1);
            let s = me.strings.get(me.integerValue as usize - 1).cloned();
            if s.is_some() { me.previouslySelectedListString = s.clone() }
            Valor::Opcion(me.integerValue, s.unwrap_or_default())
        }
        COLOUR => { let t = texto(); Valor::Color(match Color::de_texto(&t) { Some(c) => c, None => Color::gris(numericExpression(&t)?) }) }
    };
    if let Valor::Entero(i) = &valor { me.integerValue = *i }
    if let Valor::Texto(s) = &valor { me.stringValue = s.clone() }
    me.valor = Some(valor);
    Ok(())
}
fn gui_button_cb_revert(me: UiForm) { for f in me.fields.clone() { UiField_setDefault(f) } }
fn gui_button_cb_cancel(me: UiForm) {
    if let Some(f) = me.cancelCallback.clone() { f(me) }
    GuiThing_hide(me.d_dialogForm);
    if me.destroyWhenUnmanaged { UiForm_destroy(me) }
}
fn sensibles(me: UiForm, si: bool) { for b in [me.okButton, me.applyButton, me.cancelButton, me.revertButton, me.helpButton].iter().chain(&me.continueButtons) { if b.si() { GuiThing_setSensitive(*b, si) } } }
/// Lo que un campo escribe en la historia: la misma orden en un guion.
fn enHistoria(f: UiField) -> Option<String> {
    let lista = |v: Vec<String>, vacia: &str| if v.is_empty() { vacia.to_string() } else { format!("{{ {} }}", v.join(", ")) };
    let citada = |s: &str| format!("\"{}\"", comillas(s));
    Some(match f.valor.as_ref()? {
        Valor::Real(x) => ftoa::double(*x),
        Valor::Entero(i) => i.to_string(),
        Valor::Texto(s) | Valor::Opcion(_, s) => citada(s),
        Valor::Logico(b) => if *b { "\"yes\"" } else { "\"no\"" }.into(),
        Valor::Vector(v) => lista(v.iter().map(|x| ftoa::double(*x)).collect(), "zero# (0)"),
        Valor::Enteros(v) => lista(v.iter().map(|x| x.to_string()).collect(), "zero# (0)"),
        Valor::Matriz(m) => formatNumericMatrix(m, 2),
        Valor::Textos(v) => lista(v.iter().map(|s| citada(s)).collect(), "empty$# (0)"),
        Valor::Color(c) => { let n = c.nombre(); if !n.starts_with('{') { citada(&n) } else if c.red == c.green && c.green == c.blue { ftoa::double(c.red) } else { n } }
    })
}
fn UiForm_okOrApply(mut me: UiForm, button: GuiButton, hide: bool) -> R<()> {
    if let Some(f) = me.allowExecutionHook.clone() { if !f()? { Melder_flushError(&MelderError(String::new()), &format!("Cannot execute command window “{}”.", me.name)); return Ok(()); } }
    for f in me.fields.clone() { if let Err(e) = UiField_widgetToValue(f) { Melder_flushError(&e, &format!("Please correct command window “{}” or cancel.", me.name)); return Ok(()); } }
    sensibles(me, false);
    unsafe { windows_sys::Win32::Graphics::Gdi::GdiFlush(); }
    if me.isPauseForm { if let Some(i) = me.continueButtons.iter().position(|b| *b == button) { me.clickedContinueButton = i as i32 + 1 } }
    let ok = me.okCallback.clone().expect("okCallback");
    match ok(me) {
        Ok(()) => {
            if !me.isPauseForm {
                UiHistory_write("\n");
                UiHistory_write_colonize(&me.invokingButtonTitle);
                let campos: Vec<String> = me.fields.iter().filter_map(|f| enHistoria(*f)).collect();
                if !campos.is_empty() { UiHistory_write(&format!(" {}", campos.join(", "))) }
            }
            if hide { GuiThing_hide(me.d_dialogForm); if me.destroyWhenUnmanaged { UiForm_destroy(me); return Ok(()); } }
        }
        Err(e) => {
            // If a solution has already been suggested, or the "error" was actually a conscious user action, do not add anything more.
            let linea = if ["Please ", "You could ", "You interrupted ", "Interrupted!"].iter().any(|s| e.0.contains(s)) { String::new() }
                else if e.0.contains("Selection changed!") { format!("Please change the selection in the object list, or click Cancel in the command window “{}”.", me.name) }
                else { format!("Please change something in the command window “{}”, or click Cancel in that window.", me.name) };
            Melder_flushError(&e, &linea)
        }
    }
    sensibles(me, true);
    Ok(())
}
fn multiLineTextHeight(numberOfLines: i64) -> i32 { if numberOfLines <= 1 { Gui_TEXTFIELD_HEIGHT } else { numberOfLines as i32 * (Gui_TEXTFIELD_HEIGHT - 4) + 21 } }
fn conDosPuntos(s: &str) -> String { if s.is_empty() || s.ends_with([':', '?', '.']) { s.into() } else { format!("{s}:") } }
const HEADER_LABEL_HEIGHT: i32 = Gui_TEXTFIELD_HEIGHT - 6;
const DIALOG_WIDTH: i32 = 520;
const LIST_HEIGHT: i32 = 192;
/// Pone la `y` de cada campo y devuelve la altura del formulario.
pub fn alturas(me: UiForm) -> i32 {
    let mut dialogHeight = 0;
    let n = me.fields.len();
    let mut anterior = UiField::default();
    for (i, f) in me.fields.clone().into_iter().enumerate() {
        let mut f = f;
        let ultimo = i + 1 == n;
        dialogHeight += if i == 0 { Gui_TOP_DIALOG_SPACING }
            else if f.tipo == CHOICE || anterior.tipo == CHOICE { Gui_VERTICAL_DIALOG_SPACING_DIFFERENT }
            else if f.tipo.esRotulado() && f.name.starts_with("right ") && anterior.tipo.esRotulado() && anterior.name.starts_with("left ") { -Gui_TEXTFIELD_HEIGHT }
            else { Gui_VERTICAL_DIALOG_SPACING_SAME };
        if f.tipo.esAncho() && f.labelText.is_some() { dialogHeight += HEADER_LABEL_HEIGHT + Gui_VERTICAL_DIALOG_SPACING_SAME }
        f.y = dialogHeight;
        let s = &f.stringValue;
        let sigue = !s.is_empty() && !s.ends_with('.') && !ultimo;
        dialogHeight += match f.tipo {
            BOOLEAN => Gui_CHECKBUTTON_HEIGHT,
            CHOICE => f.options.len() as i32 * Gui_RADIOBUTTON_HEIGHT + (f.options.len() as i32 - 1) * Gui_RADIOBUTTON_SPACING,
            OPTIONMENU => Gui_OPTIONMENU_HEIGHT,
            LIST => LIST_HEIGHT,
            COMMENT if sigue && !s.ends_with(':') => HEADER_LABEL_HEIGHT - 5,
            HEADING | COMMENT | CAPTION if sigue => HEADER_LABEL_HEIGHT,
            t if t.esAncho() => multiLineTextHeight(f.numberOfLines),
            _ => Gui_TEXTFIELD_HEIGHT,
        };
        anterior = f;
    }
    dialogHeight + 2 * Gui_BOTTOM_DIALOG_SPACING + Gui_PUSHBUTTON_HEIGHT
}
pub fn UiForm_finish(mut me: UiForm) {
    if me.d_dialogParent.nulo() && !me.isPauseForm { return; }
    let dialogHeight = alturas(me);
    let fieldX = DIALOG_WIDTH / 2 + Gui_LABEL_SPACING / 2;
    let labelWidth = fieldX - Gui_LABEL_SPACING - Gui_LEFT_DIALOG_SPACING;
    let fieldWidth = labelWidth;
    let halfFieldWidth = fieldWidth / 2 - 6;
    let mut okButtonIsDefault = true;
    let form = GuiDialog_create(me.d_dialogParent, 150, 70, DIALOG_WIDTH, dialogHeight, &me.name, cb(move |()| { gui_button_cb_cancel(me); Ok(()) }), GuiDialog_Modality::MODELESS);
    me.d_dialogForm = form;
    GuiDialog_setDefaultCallback(form, cb(move |()| { UiForm_okOrApply(me, me.continueButtons.get((me.defaultContinueButton - 1) as usize).copied().unwrap_or_default(), true) }));
    for f in me.fields.clone() {
        let mut f = f;
        let y = f.y;
        let rotulo = conDosPuntos(f.labelText.as_deref().unwrap_or(""));
        match f.tipo {
            t if t.esRotulado() => {
                let etiqueta = |s: &str| GuiLabel_createShown(form, 0, Gui_LEFT_DIALOG_SPACING + labelWidth, y, y + Gui_TEXTFIELD_HEIGHT, s, GuiLabel_RIGHT);
                let campo = |a, b| GuiText_createShown(form, a, b, y, y + Gui_TEXTFIELD_HEIGHT, 0);
                if f.name.starts_with("left ") {
                    f.label = etiqueta(&conDosPuntos(&f.labelText.as_deref().unwrap_or("")[5..]));
                    f.text = campo(fieldX, fieldX + halfFieldWidth);
                } else if f.name.starts_with("right ") {
                    f.text = campo(fieldX + halfFieldWidth + 12, fieldX + fieldWidth);
                } else {
                    f.label = etiqueta(&rotulo);
                    f.text = campo(fieldX, fieldX + fieldWidth);
                }
            }
            t if t.esAncho() => {
                let ylabel = y + 5 - HEADER_LABEL_HEIGHT - Gui_VERTICAL_DIALOG_SPACING_SAME;
                let archivo = (INFILE..=FOLDER).contains(&t);
                // allow to extend into the margin
                f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, if archivo { DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING - 100 } else { DIALOG_WIDTH }, ylabel, ylabel + Gui_TEXTFIELD_HEIGHT, &rotulo, 0);
                let texto = || GuiText_createShown(form, Gui_LEFT_DIALOG_SPACING, DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING, y, y + multiLineTextHeight(f.numberOfLines), GuiText_SCROLLED | if archivo { GuiText_CHARWRAP } else if t == REALMATRIX { 0 } else { GuiText_INKWRAP });
                let menu = |opciones: &[&str]| {
                    let m = GuiOptionMenu_createShown(form, DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING - 200, DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING, y - Gui_OPTIONMENU_HEIGHT, y, 0);
                    for o in opciones { GuiOptionMenu_addOption(m, o) }
                    m
                };
                let (m, x);
                match t {
                    _ if t.esVector() => { m = menu(if t <= POSITIVEVECTOR { &kUi_realVectorFormat } else { &kUi_integerVectorFormat }); x = texto() }
                    REALMATRIX => { x = texto(); m = menu(&kUi_realMatrixFormat); GuiOptionMenu_setValue(m, theRealMatrixFormat.get()); okButtonIsDefault = false } // because otherwise, the Enter key would be ambiguous
                    STRINGARRAY => { x = texto(); m = menu(&kUi_stringArrayFormat); GuiOptionMenu_setValue(m, theStringArrayFormat.get()) }
                    _ => { x = texto(); m = nulo() }
                }
                (f.text, f.optionMenu) = (x, m);
                if archivo {
                    f.pushButton = GuiButton_createShown(form, DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING - 100, DIALOG_WIDTH - Gui_LEFT_DIALOG_SPACING, y - 3 - Gui_PUSHBUTTON_HEIGHT, y - 3, "Browse...", cb(move |_| {
                        let elegido = match t {
                            INFILE => GuiFileSelect_getInfileNames(nulo(), "Open file", false).into_iter().next(),
                            OUTFILE => GuiFileSelect_getOutfileName(nulo(), "Save file", ""),
                            _ => Some(GuiFileSelect_getFolderName(nulo(), "Choose folder")),
                        };
                        if let Some(s) = elegido { GuiText_setString(f.text, &s) }
                        Ok(())
                    }), 0);
                }
            }
            HEADING | COMMENT => f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, DIALOG_WIDTH, y + 5, y + 5 + Gui_TEXTFIELD_HEIGHT, &f.stringValue, if f.tipo == HEADING { GuiLabel_BOLD } else { 0 }),
            CAPTION => f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, DIALOG_WIDTH, y - 10, y - 10 + Gui_TEXTFIELD_HEIGHT, &f.stringValue, GuiLabel_RIGHT),
            CHOICE => {
                f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, Gui_LEFT_DIALOG_SPACING + labelWidth, y, y + Gui_RADIOBUTTON_HEIGHT, &rotulo, GuiLabel_RIGHT);
                GuiRadioGroup_begin();
                f.radioButtons = f.options.iter().enumerate().map(|(i, o)| {
                    let y = y + i as i32 * (Gui_RADIOBUTTON_HEIGHT + Gui_RADIOBUTTON_SPACING);
                    GuiRadioButton_createShown(form, fieldX, DIALOG_WIDTH, y, y + Gui_RADIOBUTTON_HEIGHT, o, None, 0)
                }).collect();
                GuiRadioGroup_end();
            }
            OPTIONMENU => {
                f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, Gui_LEFT_DIALOG_SPACING + labelWidth, y, y + Gui_OPTIONMENU_HEIGHT, &rotulo, GuiLabel_RIGHT);
                f.optionMenu = GuiOptionMenu_createShown(form, fieldX, fieldX + fieldWidth, y, y + Gui_OPTIONMENU_HEIGHT, 0);
                for o in f.options.clone() { GuiOptionMenu_addOption(f.optionMenu, &o) }
            }
            BOOLEAN => f.checkButton = GuiCheckButton_createShown(form, fieldX, DIALOG_WIDTH, y, y + Gui_CHECKBUTTON_HEIGHT, f.labelText.as_deref().unwrap_or(""), None, 0),
            _ => {
                let listWidth = if me.fields.len() == 1 { DIALOG_WIDTH - fieldX } else { fieldWidth };
                f.label = GuiLabel_createShown(form, Gui_LEFT_DIALOG_SPACING, Gui_LEFT_DIALOG_SPACING + labelWidth, y + 1, y + 21, &rotulo, GuiLabel_RIGHT);
                f.list = GuiList_create(form, fieldX, fieldX + listWidth, y, y + LIST_HEIGHT, false, Some(&rotulo));
                for s in f.strings.clone() { GuiList_insertItem(f.list, &s, 0) }
                GuiThing_show(f.list);
            }
        }
    }
    gui_button_cb_revert(me);
    let y = dialogHeight - Gui_BOTTOM_DIALOG_SPACING - Gui_PUSHBUTTON_HEIGHT;
    let yo = me;
    let boton = |x: i32, ancho: i32, texto: &str, f: fn(UiForm, GuiButton) -> R<()>, flags: u32| GuiButton_createShown(form, x, x + ancho, y, y + Gui_PUSHBUTTON_HEIGHT, texto, cb(move |e: GuiButtonEvent| f(yo, e.button)), flags);
    const HELP_BUTTON_X: i32 = 20;
    const HELP_BUTTON_WIDTH: i32 = 60;
    const REVERT_BUTTON_WIDTH: i32 = 60;
    if me.helpTitle.is_some() { me.helpButton = boton(HELP_BUTTON_X, HELP_BUTTON_WIDTH, "Help", |me, _| { Melder_help(me.helpTitle.as_deref().unwrap_or("")); Ok(()) }, 0) }
    if me.fields.iter().any(|f| !f.tipo.esComentario()) {
        me.revertButton = if me.isPauseForm { boton(HELP_BUTTON_X, REVERT_BUTTON_WIDTH, "Undo", |me, _| { gui_button_cb_revert(me); Ok(()) }, 0) }
            else { boton(HELP_BUTTON_X + HELP_BUTTON_WIDTH + Gui_HORIZONTAL_DIALOG_SPACING, 100, "Standards", |me, _| { gui_button_cb_revert(me); Ok(()) }, 0) };
    }
    let ok: fn(UiForm, GuiButton) -> R<()> = |me, b| UiForm_okOrApply(me, b, true);
    if me.isPauseForm {
        let mut x = HELP_BUTTON_X + REVERT_BUTTON_WIDTH + Gui_HORIZONTAL_DIALOG_SPACING;
        if me.cancelContinueButton == 0 { me.cancelButton = boton(x, 50, "Stop", |me, _| { gui_button_cb_cancel(me); Ok(()) }, GuiButton_CANCEL); x += 50 + 7 } else { x += 30 }
        let n = me.numberOfContinueButtons;
        let roomPerContinueButton = (DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING - x) / n;
        let horizontalSpacing = if n > 7 { Gui_HORIZONTAL_DIALOG_SPACING - 2 * (n - 7) } else { Gui_HORIZONTAL_DIALOG_SPACING };
        me.continueButtons = (1..=n).map(|i| boton(DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING - roomPerContinueButton * (n - i + 1) + horizontalSpacing, roomPerContinueButton - horizontalSpacing, &me.continueTexts[i as usize - 1], ok,
            if i == me.defaultContinueButton && okButtonIsDefault { GuiButton_DEFAULT } else if i == me.cancelContinueButton { GuiButton_CANCEL } else { 0 })).collect();
    } else {
        let mut x = DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING - Gui_OK_BUTTON_WIDTH - 2 * Gui_HORIZONTAL_DIALOG_SPACING - Gui_APPLY_BUTTON_WIDTH - Gui_CANCEL_BUTTON_WIDTH;
        me.cancelButton = boton(x, Gui_CANCEL_BUTTON_WIDTH, "Cancel", |me, _| { gui_button_cb_cancel(me); Ok(()) }, GuiButton_CANCEL);
        x = DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING - Gui_OK_BUTTON_WIDTH - Gui_HORIZONTAL_DIALOG_SPACING - Gui_APPLY_BUTTON_WIDTH;
        // Sin campos, C++ mira un campo que no existe; ningún formulario suyo está vacío.
        if me.fields.len() > 1 || me.fields.first().is_some_and(|f| !f.tipo.esComentario()) { me.applyButton = boton(x, Gui_APPLY_BUTTON_WIDTH, "Apply", |me, b| UiForm_okOrApply(me, b, false), 0) }
        me.okButton = boton(DIALOG_WIDTH - Gui_RIGHT_DIALOG_SPACING - Gui_OK_BUTTON_WIDTH, Gui_OK_BUTTON_WIDTH, "OK", ok, if okButtonIsDefault { GuiButton_DEFAULT } else { 0 });
    }
}
/// Enseña el formulario. Con `modified` (mayúsculas al elegir la orden) se ejecuta ya, con lo que hubiera.
pub fn UiForm_do(mut me: UiForm, modified: bool) -> R<()> {
    me.allowExecutionHook = theAllowExecutionHookHint.with(|t| t.borrow().clone());
    GuiThing_show(me.d_dialogForm);
    if modified { UiForm_okOrApply(me, nulo(), true) } else { Ok(()) }
}

// Cambiar un campo por su variable. Pedir una que no existe es un fallo del programa.
fn busca(me: UiForm, variable: &str, que: &str) -> UiField {
    me.fields.iter().copied().find(|f| f.variableName.split(' ').any(|v| v == variable)).unwrap_or_else(|| panic!("{que} field not found in command window “{}”: {variable}.", me.name))
}
fn fatalField(me: UiForm) -> ! { panic!("Wrong field in command window “{}”.", me.name) }
pub fn UiForm_setReal(me: UiForm, variable: &str, value: f64) {
    let f = busca(me, variable, "Real");
    if !(REAL..=POSITIVE).contains(&f.tipo) { fatalField(me) }
    let d = &f.stringDefaultValue;
    if value == ftoa::atof(d) { return GuiText_setString(f.text, d); }
    let mut s = ftoa::double(value);
    // If the default is overtly real, the shown value should be as well.
    if d.contains(['.', 'e']) && !s.contains(['.', 'e']) { s += ".0" }
    GuiText_setString(f.text, &s)
}
pub fn UiForm_setInteger(me: UiForm, variable: &str, value: i64) {
    let f = busca(me, variable, "Integer");
    match f.tipo {
        INTEGER | NATURAL0 | NATURAL1 | CHANNEL => GuiText_setString(f.text, &if value == ftoa::atoi(&f.stringDefaultValue) { f.stringDefaultValue.clone() } else { value.to_string() }),
        LIST => GuiList_selectItem(f.list, if value < 1 || value > f.strings.len() as i64 { 1 } else { value }), // guard against incorrect prefs file
        _ => fatalField(me),
    }
}
/// UiForm_setRealAsString, setIntegerAsString y setString.
pub fn UiForm_setString(me: UiForm, variable: &str, value: &str) {
    let f = busca(me, variable, "Text");
    match f.tipo {
        HEADING | COMMENT | CAPTION => GuiLabel_setText(f.label, value),
        LIST => GuiList_selectItem(f.list, f.strings.iter().position(|s| s == value).map_or(1, |i| i as i64 + 1)),
        t if t.esRotulado() || (TEXT..=FOLDER).contains(&t) => GuiText_setString(f.text, value),
        _ => fatalField(me),
    }
}
pub fn UiForm_setBoolean(me: UiForm, variable: &str, value: bool) { let f = busca(me, variable, "Boolean"); if f.tipo != BOOLEAN { fatalField(me) } GuiCheckButton_setValue(f.checkButton, value) }
/// `value` cuenta desde 1.
pub fn UiForm_setOption(me: UiForm, variable: &str, value: i32) {
    let f = busca(me, variable, "Option");
    let value = if value < 1 || value > f.options.len() as i32 { 1 } else { value };
    match f.tipo { CHOICE => GuiRadioButton_set(f.radioButtons[value as usize - 1]), OPTIONMENU => GuiOptionMenu_setValue(f.optionMenu, value), _ => fatalField(me) }
}
pub fn UiForm_setOptionAsString(me: UiForm, variable: &str, value: &str) {
    let f = busca(me, variable, "Option");
    let i = f.options.iter().position(|o| o == value);
    // Si no está, los botones se quedan igual, pero el menú se queda sin nada marcado.
    match f.tipo { CHOICE => if let Some(i) = i { GuiRadioButton_set(f.radioButtons[i]) }, OPTIONMENU => GuiOptionMenu_setValue(f.optionMenu, i.map_or(0, |i| i as i32 + 1)), _ => fatalField(me) }
}
pub fn UiForm_setList(me: UiForm, variable: &str, strings: Vec<String>, defaultValue: i64) {
    let mut f = busca(me, variable, "List");
    if f.tipo != LIST { fatalField(me) }
    f.strings = strings;
    GuiList_deleteAllItems(f.list);
    for s in f.strings.clone() { GuiList_insertItem(f.list, &s, 0) }
    let mut i = f.previouslySelectedListString.as_ref().and_then(|p| f.strings.iter().position(|s| s == p)).map_or(defaultValue, |i| i as i64 + 1);
    if i < 1 || i > f.strings.len() as i64 { i = 1 }
    if !f.strings.is_empty() { GuiList_selectItem(f.list, i) }
}
pub fn UiForm_setColourAsGreyValue(me: UiForm, variable: &str, greyValue: f64) { let f = busca(me, variable, "Colour"); if f.tipo != COLOUR { fatalField(me) } GuiText_setString(f.text, &ftoa::double(greyValue)) }

/// UiForm_getReal_check, getInteger_check, getString_check, getColour_check…: el valor del campo con ese nombre.
pub fn UiForm_getValor_check(me: UiForm, fieldName: &str) -> R<Valor> {
    match me.fields.iter().find(|f| f.name == fieldName) {
        Some(f) => f.valor.clone().map_or_else(|| throw(format!("Wrong field in command window “{}”.", me.name)), Ok),
        None => throw(format!("Cannot find field “{fieldName}” in form.\nThe script may have changed while the form was open.\nPlease click Cancel in the form and try again.")),
    }
}
/// Los valores con el nombre de su variable, como los da praat_ordenes::ui::UiForm_call.
pub fn UiForm_valores(me: UiForm) -> Vec<(String, Valor)> { me.fields.iter().filter_map(|f| Some((f.variableName.clone(), f.valor.clone()?))).collect() }
/// Los valores como argumentos de un guion: así se ejecuta la orden con praat-ordenes.
pub fn UiForm_stackels(me: UiForm) -> Vec<Stackel> {
    me.fields.iter().filter_map(|f| f.valor.as_ref()).map(|v| match v.clone() {
        Valor::Real(x) => Stackel::Numero(x),
        Valor::Entero(i) => Stackel::Numero(i as f64),
        Valor::Logico(b) => Stackel::Numero(b as i32 as f64),
        Valor::Texto(s) | Valor::Opcion(_, s) => Stackel::Texto(s),
        Valor::Vector(v) => Stackel::Vector(v),
        Valor::Enteros(v) => Stackel::Vector(Rc::new(v.iter().map(|x| *x as f64).collect())),
        Valor::Matriz(m) => Stackel::Matriz(m),
        Valor::Textos(t) => Stackel::Textos(t),
        Valor::Color(c) => Stackel::Vector(Rc::new(vec![c.red, c.green, c.blue])),
    }).collect()
}
/// UiForm_Interpreter_addVariables: «Number of people» pasa a `number_of_people`, con $ o # si toca. Los colores están por hacer, y las matrices y listas de textos no salen.
pub fn UiForm_variables(me: UiForm) -> Vec<(String, Stackel)> {
    let mut r = vec![];
    for f in &me.fields {
        let mut c = f.name.chars();
        let n: String = c.next().map(|c| char::from_u32(praat_numeros::kar::Melder_toLowerCase(c as _)).unwrap_or(c)).into_iter().chain(c).map(|c| if praat_numeros::kar::Melder_isHorizontalSpace(c as _) { '_' } else { c }).collect();
        match f.valor.as_ref() {
            Some(Valor::Real(x)) => r.push((n, Stackel::Numero(*x))),
            Some(Valor::Entero(_) | Valor::Logico(_)) => r.push((n, Stackel::Numero(f.integerValue as f64))),
            Some(Valor::Opcion(_, s)) => { r.push((n.clone(), Stackel::Numero(f.integerValue as f64))); r.push((n + "$", Stackel::Texto(s.clone()))) }
            Some(Valor::Texto(s)) => r.push((n + "$", Stackel::Texto(s.clone()))),
            Some(Valor::Vector(v)) => r.push((n + "#", Stackel::Vector(v.clone()))),
            Some(Valor::Enteros(v)) => r.push((n + "#", Stackel::Vector(Rc::new(v.iter().map(|x| *x as f64).collect())))),
            _ => (),
        }
    }
    r
}

// UiFile.cpp
pub fn UiFile_getFile(me: UiForm) -> PathBuf { me.file.clone() }
pub fn UiInfile_create(parent: GuiWindow, title: &str, okCallback: UiCallback, invokingButtonTitle: &str, helpTitle: Option<&str>, allowMultipleFiles: bool) -> UiForm {
    let mut me = UiForm_create(parent, title, okCallback, Some(invokingButtonTitle), helpTitle);
    me.allowMultipleFiles = allowMultipleFiles;
    me
}
pub fn UiInfile_do(me: UiForm) { UiInfile_con(me, GuiFileSelect_getInfileNames(me.d_dialogParent, &me.name, me.allowMultipleFiles)) }
/// UiInfile_do después de elegir. Un error deja sin leer los archivos que quedaran.
pub fn UiInfile_con(mut me: UiForm, elegidos: Vec<String>) {
    let r = (|| {
        for n in elegidos {
            me.file = PathBuf::from(&n);
            UiHistory_write("\n");
            UiHistory_write_colonize(&me.invokingButtonTitle);
            UiHistory_write(&format!(" \"{}\"", comillas(&n)));
            let ok = me.okCallback.clone().expect("okCallback");
            if let Err(e) = ok(me) { return throw(format!("{}\nFile “{n}” not finished.", e.0.trim_end_matches('\n'))); }
        }
        Ok(())
    })();
    if let Err(e) = r { Melder_flushError(&e, "") }
}
pub fn UiOutfile_create(parent: GuiWindow, title: &str, okCallback: UiCallback, invokingButtonTitle: &str, helpTitle: Option<&str>) -> UiForm {
    let mut me = UiForm_create(parent, title, okCallback, Some(invokingButtonTitle), helpTitle);
    me.allowExecutionHook = theAllowExecutionHookHint.with(|t| t.borrow().clone());
    me
}
pub fn UiOutfile_do(me: UiForm, defaultName: &str) -> R<()> { UiOutfile_con(me, GuiFileSelect_getOutfileName(me.d_dialogParent, &me.name, defaultName)) }
/// UiOutfile_do después de elegir. En la historia, el nombre no dobla las comillas y sale aunque falle.
pub fn UiOutfile_con(mut me: UiForm, elegido: Option<String>) -> R<()> {
    let Some(n) = elegido else { return Ok(()) }; // cancelled
    if let Some(f) = me.allowExecutionHook.clone() { if !f()? { Melder_flushError(&MelderError(String::new()), &format!("Dialog “{}” cancelled.", me.name)); return Ok(()); } }
    me.file = PathBuf::from(&n);
    UiHistory_write("\n");
    UiHistory_write_colonize(&me.invokingButtonTitle);
    let ok = me.okCallback.clone().expect("okCallback");
    if let Err(e) = ok(me) { Melder_flushError(&e, &format!("File “{n}” not finished.")) }
    UiHistory_write(&format!(" \"{n}\""));
    Ok(())
}
