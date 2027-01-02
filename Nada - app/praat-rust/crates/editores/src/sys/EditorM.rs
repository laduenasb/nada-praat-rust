// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/EditorM.h: los formularios de las órdenes de los editores. Las macros de C++ son aquí métodos de la orden.
//! Copyright (C) 1992-2026 Paul Boersma.
//!
//! En C++ una orden se llama tres veces: desde el menú (enseña el formulario), desde un guion (lee los argumentos, que la vuelve a llamar)
//! y desde el formulario (trabaja). Aquí `EDITOR_LEE` da los valores en los dos últimos casos y la orden sigue.
use crate::*;
use praat_interprete::{ejecucion::Stackel, interprete::ReturnType, IntRef, Praat};
use praat_ordenes::registro::{Campo, Funcion};
use praat_ordenes::ui::{UiForm_call, UiForm_parseString};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

pub const GuiMenu_DEPTH_1: u32 = GuiMenu_DEPTH(1);
pub const GuiMenu_DEPTH_2: u32 = GuiMenu_DEPTH(2);
pub const GuiMenu_DEPTH_3: u32 = GuiMenu_DEPTH(3);
pub const GuiMenu_F3: u32 = GuiMenu_F1 + 2;
pub const GuiMenu_F4: u32 = GuiMenu_F1 + 3;
pub const GuiMenu_F6: u32 = GuiMenu_F1 + 5;
pub const GuiMenu_F7: u32 = GuiMenu_F1 + 6;
pub const GuiMenu_F8: u32 = GuiMenu_F1 + 7;
pub const GuiMenu_F9: u32 = GuiMenu_F1 + 8;
pub const GuiMenu_F10: u32 = GuiMenu_F1 + 9;
pub const GuiMenu_F11: u32 = GuiMenu_F1 + 10;

/// Quién llama a la orden: EDITOR_ARGS.
#[derive(Clone, Copy)]
pub enum Envio<'a> { Menu, Forma(UiForm), Lista(&'a [Stackel]), Texto(&'a str) }
impl Envio<'_> { pub fn menu(&self) -> bool { matches!(self, Envio::Menu) } }
/// DataGuiCommandCallback. El primer argumento es quien la puso en el menú: un editor o una zona suya.
pub type Orden = fn(DataGui, EditorCommand, Envio) -> R<()>;

/// Los valores de un formulario, por el nombre de la variable de C++.
#[derive(Clone, Debug, Default)]
pub struct Valores(pub Vec<(String, Valor)>);
impl Valores {
    #[track_caller]
    fn busca(&self, n: &str) -> &Valor { &self.0.iter().find(|x| x.0 == n).unwrap_or_else(|| panic!("no hay campo {n}")).1 }
    #[track_caller] pub fn real(&self, n: &str) -> f64 { match self.busca(n) { Valor::Real(x) => *x, x => panic!("{n}: {x:?}") } }
    #[track_caller] pub fn entero(&self, n: &str) -> i64 { match self.busca(n) { Valor::Entero(x) | Valor::Opcion(x, _) => *x, x => panic!("{n}: {x:?}") } }
    #[track_caller] pub fn opcion(&self, n: &str) -> i32 { self.entero(n) as i32 }
    #[track_caller] pub fn logico(&self, n: &str) -> bool { match self.busca(n) { Valor::Logico(x) => *x, x => panic!("{n}: {x:?}") } }
    #[track_caller] pub fn texto(&self, n: &str) -> String { match self.busca(n) { Valor::Texto(x) | Valor::Opcion(_, x) => x.clone(), x => panic!("{n}: {x:?}") } }
    #[track_caller] pub fn vector(&self, n: &str) -> Vec<f64> { match self.busca(n) { Valor::Vector(x) => x.to_vec(), Valor::Enteros(x) => x.iter().map(|x| *x as f64).collect(), x => panic!("{n}: {x:?}") } }
    #[track_caller] pub fn colour(&self, n: &str) -> MelderColour { match self.busca(n) { Valor::Color(c) => colour(c.red, c.green, c.blue), x => panic!("{n}: {x:?}") } }
}

thread_local! {
    /// optionalInterpreter, mientras dura una orden que manda un guion.
    static INTERPRETE: RefCell<Option<IntRef>> = RefCell::default();
    static PRAAT: Cell<*mut Praat> = const { Cell::new(std::ptr::null_mut()) };
}
pub fn optionalInterpreter() -> Option<IntRef> { INTERPRETE.with(|i| i.borrow().clone()) }
/// Hacer algo con el intérprete del guion puesto.
pub fn con_interprete<T>(p: &mut Praat, i: Option<IntRef>, f: impl FnOnce() -> T) -> T {
    let antes = (INTERPRETE.with(|x| x.replace(i)), PRAAT.replace(p));
    let (r, respuesta) = respuesta_de_editor(f);
    INTERPRETE.with(|x| x.replace(antes.0));
    PRAAT.set(antes.1);
    // Melder del intérprete decide si el destino es Info, una asignación o do$/do.
    if let Some(texto) = respuesta { p.Melder_information(&texto) }
    r
}
fn devuelve(t: ReturnType) { if let Some(i) = optionalInterpreter() { i.borrow_mut().returnType = t } }

fn tipo_de_registro(t: Tipo) -> Option<praat_ordenes::registro::Tipo> {
    use praat_ordenes::registro::Tipo as T;
    Some(match t {
        Tipo::REAL => T::Real, Tipo::REAL_OR_UNDEFINED => T::RealOrUndefined, Tipo::NONNEGATIVE => T::Nonnegative, Tipo::POSITIVE => T::Positive, Tipo::INTEGER => T::Integer, Tipo::NATURAL0 => T::Natural0, Tipo::NATURAL1 => T::Natural1,
        Tipo::WORD => T::Word, Tipo::SENTENCE => T::Sentence, Tipo::COLOUR => T::Colour, Tipo::CHANNEL => T::Channel, Tipo::TEXT => T::Text, Tipo::FORMULA => T::Formula, Tipo::INFILE => T::Infile, Tipo::OUTFILE => T::Outfile, Tipo::FOLDER => T::Folder,
        Tipo::REALVECTOR => T::RealVector, Tipo::POSITIVEVECTOR => T::PositiveVector, Tipo::INTEGERVECTOR => T::IntegerVector, Tipo::NATURAL0VECTOR => T::Natural0Vector, Tipo::NATURAL1VECTOR => T::Natural1Vector, Tipo::REALMATRIX => T::RealMatrix, Tipo::STRINGARRAY => T::StringArray,
        Tipo::BOOLEAN => T::Boolean, Tipo::CHOICE | Tipo::OPTIONMENU => T::Choice, Tipo::LIST => T::List,
        _ => return None,
    })
}
/// Los campos de un formulario ya hecho, para leer los argumentos como praat-ordenes. Se hace una vez por orden.
fn funcion_de(me: UiForm, titulo: &str) -> &'static Funcion {
    let campos = me.fields.iter().filter_map(|f| Some(Campo {
        etiqueta: f.labelText.clone().unwrap_or_default(),
        tipo: tipo_de_registro(f.tipo)?, variable: f.variableName.clone(), nombre: f.name.clone(), omision: f.stringDefaultValue.clone(), opciones: if f.tipo == Tipo::LIST { f.strings.clone() } else { f.options.clone() },
        opciones_de: None, enumeracion: None, resta: f.subtract, fuera_de_lista: false, texto: false,
    })).collect();
    Box::leak(Box::new(Funcion { nombre: titulo.into(), tipo: "FORM".into(), archivo: String::new(), linea: 0, titulo: Some(me.name.clone()), modelo: String::new(), alternativa: None, campos }))
}

impl EditorCommand {
    fn forma(self) -> UiForm { self.d_uiform }
    /// EDITOR_FORM: `true` la primera vez, cuando hay que poner los campos.
    pub fn EDITOR_FORM(mut self, title: &str, helpTitle: Option<&str>) -> R<bool> {
        if self.d_uiform.si() { return Ok(false); }
        let cmd = self;
        self.d_uiform = UiForm_create(self.ventana(), title, std::rc::Rc::new(move |f| (cmd.commandCallback.expect("orden"))(cmd.sender, cmd, Envio::Forma(f))), Some(&self.itemTitle), helpTitle);
        Ok(true)
    }
    fn ventana(self) -> GuiWindow { if self.d_editor.si() { self.d_editor.windowForm } else { nulo() } }
    pub fn EDITOR_OK(mut self) { UiForm_finish(self.d_uiform); self.funcion = Some(funcion_de(self.d_uiform, &self.itemTitle)) }
    pub fn EDITOR_DO(self) -> R<()> { UiForm_do(self.d_uiform, false) }
    pub fn EDITOR_LEE(self, e: Envio) -> R<Valores> {
        let f = self.funcion.expect("EDITOR_OK");
        let a = match e {
            Envio::Menu => unreachable!("el formulario ya se ha enseñado"),
            Envio::Forma(f) => return Ok(Valores(UiForm_valores(f))),
            Envio::Lista(l) => UiForm_call(f, l)?,
            Envio::Texto(s) => {
                let p = PRAAT.get();
                let i = match optionalInterpreter() { Some(i) if !p.is_null() => i, _ => return throw("Editor command: no interpreter.") };
                // Quien manda la orden tiene prestado su Praat mientras dura.
                UiForm_parseString(unsafe { &mut *p }, &i, f, s)?
            }
        };
        Ok(Valores(a.v.into_iter().map(|(n, v)| (n.to_string(), v)).collect()))
    }
    /// EDITOR_DO_ALTERNATIVE: si los argumentos no valen, la orden de antes; `None` si ya la ha hecho ella.
    pub fn EDITOR_LEE_O(mut self, e: Envio, alternativa: Option<Orden>) -> R<Option<Valores>> {
        let error = match (self.EDITOR_LEE(e), alternativa) { (Ok(v), _) => return Ok(Some(v)), (Err(x), None) => return Err(x), (Err(x), _) => x };
        if self.alternativa.nulo() { self.alternativa = EditorCommand::nuevo(structEditorCommand::default()) }
        let mut a = self.alternativa;
        (a.d_editor, a.sender, a.menu, a.itemTitle, a.commandCallback, a.script) = (self.d_editor, self.sender, self.menu, self.itemTitle.clone(), alternativa, self.script.clone());
        match alternativa.expect("orden")(self.sender, a, e) { Ok(()) => Ok(None), Err(_) => Err(error) }
    }
}
macro_rules! campos_de_texto { ($($n:ident $t:ident)*) => { impl EditorCommand { $(pub fn $n(self, variable: &str, labelText: &str, defaultStringValue: impl AsRef<str>) -> R<()> { UiForm_addTexto(self.forma(), Tipo::$t, variable, labelText, defaultStringValue.as_ref(), 1).map(|_| ()) })* } } }
campos_de_texto!(REAL REAL REAL_OR_UNDEFINED REAL_OR_UNDEFINED POSITIVE POSITIVE NONNEGATIVE NONNEGATIVE INTEGER INTEGER NATURAL0 NATURAL0 NATURAL1 NATURAL1 NATURAL NATURAL1 WORD WORD SENTENCE SENTENCE COLOUR COLOUR CHANNEL CHANNEL FORMULA FORMULA INFILE INFILE OUTFILE OUTFILE FOLDER FOLDER);
impl EditorCommand {
    fn vector(self, tipo: Tipo, variable: &str, labelText: &str, formato: i32, defaultValue: &str) -> R<()> { UiForm_addVector(self.forma(), tipo, variable, labelText, formato, defaultValue, 1).map(|_| ()) }
    pub fn REALVECTOR(self, variable: &str, labelText: &str, formato: i32, defaultValue: &str) -> R<()> { self.vector(Tipo::REALVECTOR, variable, labelText, formato, defaultValue) }
    pub fn NATURAL0VECTOR(self, variable: &str, labelText: &str, formato: i32, defaultValue: &str) -> R<()> { self.vector(Tipo::NATURAL0VECTOR, variable, labelText, formato, defaultValue) }
    pub fn NATURAL1VECTOR(self, variable: &str, labelText: &str, formato: i32, defaultValue: &str) -> R<()> { self.vector(Tipo::NATURAL1VECTOR, variable, labelText, formato, defaultValue) }
    pub fn TEXTFIELD(self, variable: &str, labelText: &str, defaultValue: impl AsRef<str>, numberOfLines: i64) -> R<()> { UiForm_addTexto(self.forma(), Tipo::TEXT, variable, labelText, defaultValue.as_ref(), numberOfLines).map(|_| ()) }
    pub fn BOOLEAN(self, variable: &str, labelText: &str, defaultValue: bool) -> R<()> { UiForm_addBoolean(self.forma(), variable, labelText, defaultValue).map(|_| ()) }
    pub fn HEADING(self, labelText: &str) -> R<()> { UiForm_addComentario(self.forma(), Tipo::HEADING, "", labelText).map(|_| ()) }
    pub fn COMMENT(self, labelText: &str) -> R<()> { UiForm_addComentario(self.forma(), Tipo::COMMENT, "", labelText).map(|_| ()) }
    pub fn CAPTION(self, labelText: &str) -> R<()> { UiForm_addComentario(self.forma(), Tipo::CAPTION, "", labelText).map(|_| ()) }
    pub fn MUTABLE_COMMENT(self, variable: &str, labelText: &str) -> R<()> { UiForm_addComentario(self.forma(), Tipo::COMMENT, variable, labelText).map(|_| ()) }
    pub fn MUTABLE_CAPTION(self, variable: &str, labelText: &str) -> R<()> { UiForm_addComentario(self.forma(), Tipo::CAPTION, variable, labelText).map(|_| ()) }
    fn opciones(self, tipo: Tipo, variable: &str, labelText: &str, defaultValue: i64, base: i64) -> R<()> { UiForm_addOpciones(self.forma(), tipo, variable, labelText, defaultValue, base).map(|_| ()) }
    pub fn CHOICE(self, variable: &str, labelText: &str, defaultValue: i64) -> R<()> { self.opciones(Tipo::CHOICE, variable, labelText, defaultValue, 1) }
    pub fn OPTIONMENU(self, variable: &str, labelText: &str, defaultValue: i64) -> R<()> { self.opciones(Tipo::OPTIONMENU, variable, labelText, defaultValue, 1) }
    pub fn CHOICESTR(self, variable: &str, labelText: &str, defaultValue: i64) -> R<()> { self.CHOICE(variable, labelText, defaultValue) }
    pub fn OPTIONMENUSTR(self, variable: &str, labelText: &str, defaultValue: i64) -> R<()> { self.OPTIONMENU(variable, labelText, defaultValue) }
    pub fn OPTION(self, labelText: &str) { UiForm_addOption(self.forma(), labelText); }
    fn enumeracion(self, tipo: Tipo, e: &Enum, variable: &str, labelText: &str, defaultValue: i32) -> R<()> {
        self.opciones(tipo, variable, labelText, (defaultValue - e.min + 1) as i64, e.min as i64)?;
        for t in e.textos { self.OPTION(t) }
        Ok(())
    }
    pub fn CHOICE_ENUM(self, e: &Enum, variable: &str, labelText: &str, defaultValue: i32) -> R<()> { self.enumeracion(Tipo::CHOICE, e, variable, labelText, defaultValue) }
    pub fn OPTIONMENU_ENUM(self, e: &Enum, variable: &str, labelText: &str, defaultValue: i32) -> R<()> { self.enumeracion(Tipo::OPTIONMENU, e, variable, labelText, defaultValue) }
    pub fn LIST(self, variable: &str, labelText: &str, strings: Vec<String>, defaultOptionNumber: i64) -> R<()> { UiForm_addList(self.forma(), variable, labelText, strings, defaultOptionNumber).map(|_| ()) }
    pub fn LISTSTR(self, variable: &str, labelText: &str, strings: Vec<String>, defaultOptionNumber: i64) -> R<()> { self.LIST(variable, labelText, strings, defaultOptionNumber) }

    pub fn SET_INTEGER_AS_STRING(self, variable: &str, x: impl AsRef<str>) { UiForm_setString(self.forma(), variable, x.as_ref()) }
    pub fn SET_LIST(self, variable: &str, strings: Vec<String>, defaultValue: i64) { UiForm_setList(self.forma(), variable, strings, defaultValue) }
    pub fn SET_REAL(self, variable: &str, x: f64) { UiForm_setReal(self.forma(), variable, x) }
    pub fn SET_INTEGER(self, variable: &str, x: i64) { UiForm_setInteger(self.forma(), variable, x) }
    pub fn SET_BOOLEAN(self, variable: &str, x: bool) { UiForm_setBoolean(self.forma(), variable, x) }
    pub fn SET_OPTION(self, variable: &str, x: i32) { UiForm_setOption(self.forma(), variable, x) }
    pub fn SET_STRING(self, variable: &str, x: &str) { UiForm_setString(self.forma(), variable, x) }
    pub fn SET_ENUM(self, variable: &str, e: &Enum, x: i32) { UiForm_setOption(self.forma(), variable, x - e.min + 1) }

    /// EDITOR_FORM_SAVE y EDITOR_DO_SAVE: `None` si se acaba de abrir el cuadro de archivos.
    pub fn EDITOR_SAVE(mut self, e: Envio, title: &str, helpTitle: Option<&str>, defaultName: impl FnOnce() -> String) -> R<Option<PathBuf>> {
        if self.d_uiform.nulo() {
            let cmd = self;
            self.d_uiform = UiOutfile_create(self.ventana(), title, std::rc::Rc::new(move |f| (cmd.commandCallback.expect("orden"))(cmd.sender, cmd, Envio::Forma(f))), &self.itemTitle, helpTitle);
        }
        if e.menu() { UiOutfile_do(self.d_uiform, &defaultName())?; return Ok(None); }
        self.archivo(e, "write").map(Some)
    }
    pub fn EDITOR_READ(mut self, e: Envio, title: &str, helpTitle: Option<&str>) -> R<Option<PathBuf>> {
        if self.d_uiform.nulo() {
            let cmd = self;
            self.d_uiform = UiInfile_create(self.ventana(), title, std::rc::Rc::new(move |f| (cmd.commandCallback.expect("orden"))(cmd.sender, cmd, Envio::Forma(f))), &self.itemTitle, helpTitle, false);
        }
        if e.menu() { UiInfile_do(self.d_uiform); return Ok(None); }
        self.archivo(e, "read").map(Some)
    }
    fn archivo(self, e: Envio, que: &str) -> R<PathBuf> {
        let ruta = rutaCompleta;
        match e {
            Envio::Lista(l) => {
                if l.len() != 1 { return throw(cat!("Command requires exactly 1 argument, the name of the file to ", que, ", instead of the given ", l.len(), " arguments.")); }
                let Stackel::Texto(s) = &l[0] else { return throw(cat!("The file name argument should be a string, not ", l[0].whichText(), ".")) };
                Ok(ruta(s).into())
            }
            Envio::Texto(s) => Ok(ruta(s).into()),
            _ => Ok(UiFile_getFile(self.d_uiform)),
        }
    }

    pub fn INFO_END(self) { devuelve(ReturnType::STRING_) }
    pub fn FOR_REAL(self, result: f64, resto: &str) { devuelve(ReturnType::REAL_); Melder_information(&cat!(result, resto)) }
    pub fn FOR_INTEGER(self, result: i64, resto: &str) { devuelve(ReturnType::INTEGER_); Melder_information(&cat!(result as f64, resto)) }
    pub fn FOR_STRING(self, result: &str) { devuelve(ReturnType::STRING_); Melder_information(result) }
    /// CONVERT_DATA_TO_ONE_END y CREATE_ONE_END: el objeto nuevo se publica con ese nombre.
    pub fn CONVERT_DATA_TO_ONE_END(self, result: impl Data, name: &str) -> R<()> { self.publica(Box::new(result), name) }
    pub fn publica(self, mut result: Box<dyn Data>, name: &str) -> R<()> {
        devuelve(ReturnType::OBJECT_);
        result.thing_mut().name = Some(name.into());
        Editor_broadcastPublication(self.sender.boss(), result)
    }
}
