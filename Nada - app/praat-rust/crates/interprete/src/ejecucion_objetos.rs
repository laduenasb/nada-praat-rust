// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Formula.cpp (Paul Boersma): las funciones que tocan objetos (self, object[…], Sound_x[…]), la selección, los formularios de pausa, la ventana Demo y los datos del programa.
use crate::{anfitrion::ObjetoEnLista, atributos::Atributos, ejecucion::{req, Stackel, Stackel::*}, formula::*, pausa::Campo, simbolos::*, Melder_iround, Obj, Praat};
use praat_melder::{throw, R};
use praat_objetos::{data::class_from_name, thing::{data_equal, ClassInfo}};
use std::rc::Rc;

/// Thing_classFromClassName.
pub fn clase(nombre: &str) -> R<&'static ClassInfo> { class_from_name(nombre).map_or_else(|| throw(format!("Class “{nombre}” not recognized.")), Ok) }

/// De dónde sale el objeto: decide la redacción de los mensajes.
#[derive(Clone, Copy, PartialEq)]
enum De { Self_, Objeto, Matriz }

impl Praat {
    pub(crate) fn instruccion2(&mut self, symbol: i64, row: i64, col: i64) -> R<()> {
        let k = self.programPointer as usize;
        let nombre = NOMBRES[symbol as usize];
        match symbol {
            SELECTED_ | SELECTED_STR_ => {
                let n = self.narg();
                let mal = || throw(format!("The function “{nombre}” requires a string (an object type name) and/or a number."));
                let (klas, lugar) = if n == 0.0 { (None, 0) }
                    else if n == 1.0 { match self.pop() { Texto(s) => (Some(clase(&s)?), 0), Numero(x) => (None, Melder_iround(x)?), _ => return mal() } }
                    else if n == 2.0 {
                        match (self.pop(), self.pop()) {
                            (Numero(x), Texto(s)) => (Some(clase(&s)?), Melder_iround(x)?),
                            _ if symbol == SELECTED_STR_ => return throw("The function “selected$” requires a string (an object type name) and a number."),
                            _ => return mal(),
                        }
                    } else { return throw(format!("The function “{nombre}” requires 0, 1, or 2 arguments, not {}.", crate::ejecucion::d(n))) };
                let o = self.praat_selected(klas, lugar)?;
                if symbol == SELECTED_ { self.pushNumber(o.id as f64) } else { self.pushString(if klas.is_some() { o.nombre } else { o.nombre_completo() }) }
            }
            NUMBER_OF_SELECTED_ | SELECTED_VEC_ | SELECTED_STRVEC_ => {
                let n = self.narg();
                let klas = if n == 0.0 { None }
                    else if n == 1.0 { match self.pop() { Texto(s) => Some(clase(&s)?), x => return throw(format!("The function “{nombre}” requires a string (an object type name), not {}.", x.whichText())) } }
                    else { return throw(format!("The function “{nombre}” requires 0 or 1 arguments, not {}.", crate::ejecucion::d(n))) };
                let o = self.seleccionados(klas);
                match symbol {
                    NUMBER_OF_SELECTED_ => self.pushNumber(o.len() as f64),
                    SELECTED_VEC_ => { self.pila.push(Vector(Rc::new(o.iter().map(|o| o.id as f64).collect()))); Ok(()) }
                    _ => { self.pila.push(Textos(Rc::new(o.into_iter().map(|o| if klas.is_some() { o.nombre } else { o.nombre_completo() }).collect()))); Ok(()) }
                }
            }
            SELECT_OBJECT_ | PLUS_OBJECT_ | MINUS_OBJECT_ | REMOVE_OBJECT_ => {
                let n = self.narg();
                let a = self.anfitrion.clone();
                if symbol == SELECT_OBJECT_ { for o in a.objetos() { a.selecciona(o.id, false); } }
                for _ in 0..n as usize {
                    let ids = match self.pop() {
                        Numero(x) => vec![self.praat_findObjectById(Melder_iround(x)?)?.id],
                        Texto(s) => vec![self.praat_findObjectByName(&s)?.id],
                        Vector(v) => {
                            // Uno a uno: el original actúa sobre los anteriores antes de fallar en el que falte.
                            for &x in v.iter() { let id = self.praat_findObjectById(Melder_iround(x)?)?.id; if symbol == REMOVE_OBJECT_ { a.elimina(id); } else { a.selecciona(id, symbol != MINUS_OBJECT_); } }
                            continue;
                        }
                        x => return throw(format!("The function “{nombre}” takes numbers, strings, or numeric vectors, not {}{}", x.whichText(), if symbol == SELECT_OBJECT_ { "" } else { "." })),
                    };
                    for id in ids { if symbol == REMOVE_OBJECT_ { a.elimina(id); } else { a.selecciona(id, symbol != MINUS_OBJECT_); } }
                }
                self.pushNumber(1.0)
            }
            OBJECT_XMIN_ | OBJECT_XMAX_ | OBJECT_YMIN_ | OBJECT_YMAX_ | OBJECT_NX_ | OBJECT_NY_ | OBJECT_DX_ | OBJECT_DY_ | OBJECT_NROW_ | OBJECT_NCOL_ => {
                let atributo = match symbol { OBJECT_XMIN_ => "xmin", OBJECT_XMAX_ => "xmax", OBJECT_YMIN_ => "ymin", OBJECT_YMAX_ => "ymax", OBJECT_NX_ => "nx", OBJECT_NY_ => "ny", OBJECT_DX_ => "dx", OBJECT_DY_ => "dy", OBJECT_NROW_ => "nrow", _ => "ncol" };
                let o = self.pop();
                let o = self.do_object(o, &format!("object[xx].{atributo}"))?;
                let o = o.borrow();
                let r = match symbol { OBJECT_XMIN_ => o.v_getXmin(), OBJECT_XMAX_ => o.v_getXmax(), OBJECT_YMIN_ => o.v_getYmin(), OBJECT_YMAX_ => o.v_getYmax(), OBJECT_NX_ => o.v_getNx(), OBJECT_NY_ => o.v_getNy(), OBJECT_DX_ => o.v_getDx(), OBJECT_DY_ => o.v_getDy(), OBJECT_NROW_ => o.v_getNrow(), _ => o.v_getNcol() };
                match r { Some(x) => self.pushNumber(x), None => throw(format!("An object of type {} has no “{atributo}” attribute.", o.className())) }
            }
            OBJECT_ROW_STR_ | OBJECT_COL_STR_ => {
                let fila = symbol == OBJECT_ROW_STR_;
                let at = if fila { "row$[]" } else { "col$[]" };
                let (i, o) = (self.pop(), self.pop());
                let o = self.do_object(o, &format!("object[xx].{at}"))?;
                let o = o.borrow();
                req!(if fila { o.v_hasGetRowStr() } else { o.v_hasGetColStr() }, "An object of type {} has no “{at}” attribute.", o.className());
                let Numero(i) = i else { return throw(format!("The expression “object[].{}[xx]” requires xx to be a number, not {}.", if fila { "row$" } else { "col$" }, i.whichText())) };
                let i = Melder_iround(i)?;
                match if fila { o.v_getRowStr(i) } else { o.v_getColStr(i) } { Some(s) => self.pushString(s), None => throw(format!("{} index out of bounds.", if fila { "Row" } else { "Column" })) }
            }
            // self y compañía.
            OBJECT_ => { let o = self.parse[k].object(); self.pushObject(o) }
            SELF0_ | SELFSTR0_ | SELFMATRIX1_ | SELFMATRIX1_STR_ | SELFMATRIX2_ | SELFMATRIX2_STR_ | SELFFUNCTION1_ | SELFFUNCTION2_ => {
                let me = self.theSource.clone();
                match symbol {
                    SELF0_ => self.celda0(me, De::Self_, false, row, col),
                    SELFSTR0_ => self.celda0(me, De::Self_, true, row, col),
                    SELFMATRIX1_ | SELFMATRIX1_STR_ => { let c = self.pop(); self.celda1(me, De::Self_, symbol == SELFMATRIX1_STR_, row, c) }
                    SELFMATRIX2_ | SELFMATRIX2_STR_ => { let (c, r) = (self.pop(), self.pop()); self.celda2(me, De::Self_, symbol == SELFMATRIX2_STR_, r, c) }
                    SELFFUNCTION1_ => {
                        let x = self.pop();
                        let Numero(x) = x else { return throw(format!("{} objects like “self” accept only numeric x values.", me.map_or("(null)", |m| m.borrow().className()))) };
                        let Some(me) = me else { return throw("The name “self” is restricted to formulas for objects.") };
                        self.valor(&me, De::Self_, Some(x), row, col)
                    }
                    _ => { let (y, x) = (self.pop(), self.pop()); self.valor2(me, De::Self_, x, y) }
                }
            }
            TO_OBJECT_ => {
                let o = self.pop();
                let lista = self.anfitrion.objetos();
                let r = match &o {
                    Numero(x) => match lista.into_iter().rev().find(|o| o.id as f64 == *x) { Some(o) => o, None => return throw(format!("No such object: {}", crate::ejecucion::d(*x))) },
                    Texto(s) => match lista.into_iter().rev().find(|o| o.nombre_completo() == *s) { Some(o) => o, None => return throw(format!("No such object: {s}")) },
                    _ => return throw(format!("The first argument to “object” should be a number (unique ID) or a string (name), not {}.", o.whichText())),
                };
                self.pushObject(r.objeto)
            }
            OBJECTCELL0_ | OBJECTCELL1_ | OBJECTCELL1_STR_ | OBJECTCELL2_ | OBJECTCELL2_STR_ | OBJECTLOCATION0_ | OBJECTLOCATION1_ | OBJECTLOCATION2_ => {
                let n = match symbol { OBJECTCELL0_ | OBJECTLOCATION0_ => 0, OBJECTCELL2_ | OBJECTCELL2_STR_ | OBJECTLOCATION2_ => 2, _ => 1 };
                let b = if n == 2 { self.pop() } else { Default::default() };
                let a = if n >= 1 { self.pop() } else { Default::default() };
                let thee = match self.pop() { Objeto(o) => o, x => return throw(format!("Expected an object, not {}.", x.whichText())) };
                self.accede(thee, De::Objeto, symbol, n, a, b, row, col)
            }
            MATRIX0_ | MATRIX1_ | MATRIX1_STR_ | MATRIX2_ | MATRIX2_STR_ | FUNCTION0_ | FUNCTION1_ | FUNCTION2_ => {
                let n = match symbol { MATRIX0_ | FUNCTION0_ => 0, MATRIX2_ | MATRIX2_STR_ | FUNCTION2_ => 2, _ => 1 };
                let thee = self.parse[k].object();
                let b = if n == 2 { self.pop() } else { Default::default() };
                let a = if n >= 1 { self.pop() } else { Default::default() };
                self.accede(thee, De::Matriz, symbol, n, a, b, row, col)
            }
            ROW_STR_ | COL_STR_ => {
                let thee = self.parse[k].object();
                let i = self.pop();
                let o = thee.borrow();
                let r = if symbol == ROW_STR_ { o.v_getRowStr(fila(&i, &**o)?) } else { o.v_getColStr(columna(&i, &**o)?) };
                match r { Some(s) => self.pushString(s), None => throw(format!("{} index out of bounds.", if symbol == ROW_STR_ { "Row" } else { "Column" })) }
            }
            // Formularios de pausa.
            ASK_FOR_TRUST_ => {
                self.fuera_de_manuales()?;
                req!(self.narg() == 0.0, "The function “askForTrust” should have no arguments.");
                let i = self.interprete();
                let guion = i.borrow().script.clone();
                if !guion.as_ref().is_some_and(|s| s.confiado.get()) {
                    let a = self.anfitrion.clone();
                    if a.pide_confianza(guion.as_ref().map(|s| s.ruta.as_str()))? { if let Some(s) = guion { s.confiado.set(true); } }
                }
                self.pushNumber(1.0)
            }
            LOWER_CASE_APP_NAME_STR_ | UPPER_CASE_APP_NAME_STR_ | CLOCK_ | APP_VERSION_ | APP_VERSION_STR_ | APP_YEAR_ | APP_MONTH_ | APP_MONTH_STR_ | APP_DAY_ => {
                let n = self.narg();
                req!(n == 0.0, "The function “{nombre}” requires 0 arguments, not {}.", crate::ejecucion::d(n));
                use praat_melder::app;
                match symbol {
                    LOWER_CASE_APP_NAME_STR_ => self.pushString(&app::Melder_lowerCaseAppName()), UPPER_CASE_APP_NAME_STR_ => self.pushString(&app::Melder_upperCaseAppName()),
                    CLOCK_ => { let x = self.reloj(); self.pushNumber(x) }
                    APP_VERSION_ => self.pushNumber(app::Melder_appVersion() as f64), APP_VERSION_STR_ => self.pushString(&app::Melder_appVersionSTR()),
                    APP_YEAR_ => self.pushNumber(app::Melder_appYear() as f64), APP_MONTH_ => self.pushNumber(app::Melder_appMonth() as f64), APP_MONTH_STR_ => self.pushString(app::Melder_appMonthSTR()), _ => self.pushNumber(app::Melder_appDay() as f64),
                }
            }
            BEGIN_PAUSE_ | END_PAUSE_ => self.pausa_con_ventana(symbol),
            REAL_..=COMMENT_ if symbol != END_PAUSE_ => self.campo_de_pausa(symbol),
            CHOOSE_READ_FILE_STR_ | CHOOSE_WRITE_FILE_STR_ | CHOOSE_FOLDER_STR_ | CHOOSE_DIRECTORY_STR_
            | DEMO_WINDOW_TITLE_..=DEMO_OPTION_KEY_PRESSED_ => self.con_ventana(symbol),
            EDITOR_ => self.do_editor(),
            _ => throw(format!("Symbol “{nombre}” without action.")),
        }
    }

    fn accede(&mut self, thee: Obj, de: De, symbol: i64, n: i32, a: Stackel, b: Stackel, row: i64, col: i64) -> R<()> {
        let texto = matches!(symbol, OBJECTCELL1_STR_ | OBJECTCELL2_STR_ | MATRIX1_STR_ | MATRIX2_STR_);
        let valor = matches!(symbol, OBJECTLOCATION0_ | OBJECTLOCATION1_ | OBJECTLOCATION2_ | FUNCTION0_ | FUNCTION1_ | FUNCTION2_);
        match (valor, n) {
            (false, 0) => self.celda0(Some(thee), de, texto, row, col),
            (false, 1) => self.celda1(Some(thee), de, texto, row, a),
            (false, _) => self.celda2(Some(thee), de, texto, a, b),
            (true, 0) => self.valor(&thee, de, None, row, col),
            (true, 1) => match a { Numero(x) => self.valor(&thee, de, Some(x), row, col), _ => throw(format!("{} objects accept only numeric x values.", thee.borrow().className())) },
            _ => self.valor2(Some(thee), de, a, b),
        }
    }
    pub(crate) fn do_x_y(&mut self, equis: bool, row: i64, col: i64) -> R<()> {
        let c = if equis { "x" } else { "y" };
        let Some(me) = self.theSource.clone() else { return throw(format!("The variable “{c}” is not available in this context.")) };
        let me = me.borrow();
        match if equis { me.v_getX(col) } else { me.v_getY(row) } {
            Some(x) => self.pushNumber(x),
            None => throw(format!("No values for “{c}” for this object.")),
        }
    }
    fn do_object(&mut self, o: Stackel, expresion: &str) -> R<Obj> {
        Ok(match o {
            Numero(x) => self.praat_findObjectById(Melder_iround(x)?)?.objeto,
            Texto(s) => self.praat_findObjectByName(&s)?.objeto,
            Objeto(o) => o,
            o => return throw(format!("The expression “{expresion}” requires xx to be a number or a string, not {}.", o.whichText())),
        })
    }
    pub(crate) fn do_objects_are_identical(&mut self) -> R<()> {
        let (b, a) = (self.pop(), self.pop());
        let (Numero(x), Numero(y)) = (&a, &b) else { return throw(format!("The function objectsAreIdentical requires two numeric arguments (object IDs), not {} and {}.", a.whichText(), b.whichText())) };
        let busca = |s: &Self, x: f64| -> R<Obj> {
            let id = Melder_iround(x)?;
            s.praat_findObjectById(id).map(|o| o.objeto).or_else(|_| throw(format!("Object #{id} does not exist in function objectsAreIdentical.")))
        };
        let (a, b) = (busca(self, *x)?, busca(self, *y)?);
        let r = Rc::ptr_eq(&a, &b) || data_equal(&**a.borrow(), &**b.borrow());
        self.pushNumber(r as i32 as f64)
    }
    fn praat_selected(&self, klas: Option<&'static ClassInfo>, inplace: i64) -> R<ObjetoEnLista> {
        let mut o = self.seleccionados(klas);
        let place = if inplace == 0 { 1 } else { inplace };
        let i = if place > 0 { place - 1 } else { o.len() as i64 + place };
        if i >= 0 && i < o.len() as i64 { return Ok(o.swap_remove(i as usize)); }
        let c = klas.map_or("object", |k| k.name);
        throw(if inplace != 0 { format!("No {c} #{inplace} selected.") } else { format!("No {c} selected.") })
    }
    pub fn seleccionados(&self, klas: Option<&'static ClassInfo>) -> Vec<ObjetoEnLista> {
        self.anfitrion.objetos().into_iter().filter(|o| o.seleccionado && klas.is_none_or(|k| o.objeto.borrow().class_info().name == k.name)).collect()
    }

    /// do_self0, do_selfStr0, do_objectCell0 y do_matrix0.
    fn celda0(&mut self, me: Option<Obj>, de: De, texto: bool, row: i64, col: i64) -> R<()> {
        let Some(me) = me else { return throw(format!("The name “self{}” is restricted to formulas for objects.", if texto { "$" } else { "" })) };
        let o = me.borrow();
        // Atajo para la fórmula de una matriz, celda a celda: lo mismo que v_getMatrix.
        if let (false, true, Some(m)) = (texto, row > 0 && col > 0, o.as_any().downcast_ref::<praat_objetos::clases::Matrix>()) {
            return self.pushNumber(if row > m.ny || col > m.nx { 0.0 } else { m.z[(row as usize, col as usize)] });
        }
        let c = o.className();
        let (este, tras) = if de == De::Self_ { (format!("the current {c} object (self)."), "") } else { (format!("this {c} object."), "") };
        if if texto { o.v_getVectorStr(1).is_some() } else { o.v_hasGetVector() } {
            if col == 0 {
                let m = if de == De::Self_ { "We are not in a loop, hence" } else { "We are not in a loop,\nhence" };
                return throw(format!("{m} no implicit column index for {este}{tras}\nTry using{}", if de == De::Objeto { ": object [id, column]." } else { " the [column] index explicitly." }));
            }
            return if texto { self.pushString(o.v_getVectorStr(col).unwrap()) } else { self.pushNumber(o.v_getVector(row, col)?) };
        }
        if if texto { o.v_getMatrixStr(0, 0).is_some() } else { o.v_getMatrix(1, 1).is_some() } {
            if row == 0 && col == 0 {
                return throw(format!("We are not in a loop over rows and columns,\nhence no implicit row and column indexing for {este}\nTry using{}", if de == De::Objeto { ": object [id, row, column]." } else { " both [row, column] indexes explicitly." }));
            }
            if row == 0 {
                return throw(format!("We are not in a loop over columns only,\nhence no implicit row index for {este}\nTry using{}", if de == De::Objeto { ": object [id, row]." } else { " the [row] index explicitly." }));
            }
            return if texto { self.pushString(o.v_getMatrixStr(row, col).unwrap()) } else { self.pushNumber(o.v_getMatrix(row, col).unwrap()) };
        }
        throw(format!("{c} objects{} accept no [] indexing.", if de == De::Self_ { " (like self)" } else { "" }))
    }
    /// do_selfMatrix1, do_objectCell1, do_matrix1 y sus variantes de texto.
    fn celda1(&mut self, me: Option<Obj>, de: De, texto: bool, row: i64, c: Stackel) -> R<()> {
        let Some(me) = me else { return throw(format!("The name “self{}” is restricted to formulas for objects.", if texto { "$" } else { "" })) };
        let o = me.borrow();
        let col = columna(&c, &**o)?;
        let c = o.className();
        if texto { if let Some(s) = o.v_getVectorStr(col) { return self.pushString(s); } }
        else if o.v_hasGetVector() { return self.pushNumber(o.v_getVector(row, col)?); }
        if if texto { o.v_getMatrixStr(0, 0).is_some() } else { o.v_getMatrix(1, 1).is_some() } {
            if row == 0 {
                return throw(format!("We are not in a loop,\nhence no implicit row index for {}\nTry using{}",
                    if de == De::Self_ { format!("the current {c} object (self).") } else { format!("this {c} object.") }, if de == De::Objeto { ": object [id, row, column]." } else { " both [row, column] indexes instead." }));
            }
            return if texto { self.pushString(o.v_getMatrixStr(row, col).unwrap()) } else { self.pushNumber(o.v_getMatrix(row, col).unwrap()) };
        }
        throw(format!("{c} objects{} accept no [column] indexes{}.", if de == De::Self_ { " (like self)" } else { "" }, if texto && de != De::Self_ { " for string cells" } else { "" }))
    }
    fn celda2(&mut self, me: Option<Obj>, de: De, texto: bool, r: Stackel, c: Stackel) -> R<()> {
        let Some(me) = me else { return throw(format!("The name “self{}” is restricted to formulas for objects.", if texto { "$" } else { "" })) };
        let o = me.borrow();
        let (r, c) = (fila(&r, &**o)?, columna(&c, &**o)?);
        if texto { if let Some(s) = o.v_getMatrixStr(r, c) { return self.pushString(s); } } else if let Some(x) = o.v_getMatrix(r, c) { return self.pushNumber(x); }
        let quien = match (de, texto) { (De::Self_, false) => " like “self”", (De::Self_, true) => " like “self$”", _ => "" };
        throw(format!("{} objects{quien} accept no [{}row, column] indexing{}.", o.className(), if de == De::Objeto { "id, " } else { "" }, if texto { " for string cells" } else { "" }))
    }
    /// do_selfFunction1, do_objectLocation0/1 y do_function0/1.
    fn valor(&mut self, thee: &Obj, de: De, x: Option<f64>, row: i64, col: i64) -> R<()> {
        let o = thee.borrow();
        let c = o.className();
        let yo = self.theSource.clone();
        let implicito = |eje: &str, todos: &str, consejo: &str| -> R<f64> {
            let Some(me) = &yo else { return throw(format!("No current object (we are not in a Formula command),\nhence no implicit {todos} for this {c} object.\n{consejo}")) };
            let me = me.borrow();
            match if eje == "x" { me.v_getX(col) } else { me.v_getY(row) } {
                Some(v) => Ok(v),
                None if de == De::Self_ => throw(format!("The current {} object (self) accepts no implicit y values.\nTry using both (x, y) arguments instead.", me.className())),
                None => throw(format!("The current {} object gives no implicit {eje} values,\nhence no implicit {eje} value for this {c} object.\n{consejo}", me.className())),
            }
        };
        let consejo2 = match (de, x) { (De::Objeto, _) => "Try using: object (id, x, y).", (_, None) => "Try using both (x, y) arguments explicitly.", _ => "Try using both (x, y) arguments instead." };
        if o.v_hasGetFunction1() {
            let x = match x { Some(x) => x, None => implicito("x", "x value", if de == De::Objeto { "Try using: object (id, x)." } else { "Try using the (x) argument explicitly." })? };
            let r = o.v_getFunction1(row, x)?;
            return self.pushNumber(r);
        }
        if o.v_hasGetFunction2() {
            let (x, y) = match x {
                Some(x) => (x, implicito("y", "y value", consejo2)?),
                None => (implicito("x", "x or y values", consejo2)?, implicito("y", "", if de == De::Objeto { "Try using: object (id, y)." } else { "Try using the (y) argument explicitly." })?),
            };
            let r = o.v_getFunction2(x, y)?;
            return self.pushNumber(r);
        }
        throw(format!("{c} objects{} accept no ({}) values.", if de == De::Self_ { " like “self”" } else { "" }, if x.is_some() { "x" } else { "" }))
    }
    fn valor2(&mut self, me: Option<Obj>, de: De, x: Stackel, y: Stackel) -> R<()> {
        let c = me.as_ref().map_or("(null)", |m| m.borrow().className());
        let (Numero(x), Numero(y)) = (x, y) else { return throw(format!("{c} objects accept only numeric x values.")) };
        let Some(me) = me else { return throw("The name “self” is restricted to formulas for objects.") };
        let o = me.borrow();
        req!(o.v_hasGetFunction2(), "{c} objects{} accept no (x, y) values.", if de == De::Self_ { " like “self”" } else { "" });
        let r = o.v_getFunction2(x, y)?;
        self.pushNumber(r)
    }
}
/// Stackel_getRowNumber.
fn fila(r: &Stackel, o: &dyn praat_objetos::thing::Data) -> R<i64> {
    match r {
        Numero(x) => Melder_iround(*x),
        Texto(s) => match o.v_getRowIndex(s) {
            None => throw(format!("Objects of type {} do not have row labels, so row indexes have to be numbers.", o.className())),
            Some(x) if x == 0.0 => throw(format!("Object “{}” has no row labelled “{s}”.", o.thing().name.as_deref().unwrap_or(""))),
            Some(x) => Ok(x as i64),
        },
        r => throw(format!("A row index should be a number or a string, not {}.", r.whichText())),
    }
}
fn columna(r: &Stackel, o: &dyn praat_objetos::thing::Data) -> R<i64> {
    match r {
        Numero(x) => Melder_iround(*x),
        Texto(s) => match o.v_getColIndex(s) {
            None => throw(format!("Objects of type {} do not have column labels, so column indexes have to be numbers.", o.className())),
            Some(x) if x == 0.0 => throw(format!("Object {} has no column labelled “{s}”.", messageName(o))),
            Some(x) => Ok(x as i64),
        },
        r => throw(format!("A column index should be a number or a string, not {}.", r.whichText())),
    }
}
/// Thing_messageName.
pub fn messageName(o: &dyn praat_objetos::thing::Data) -> String { let c = o.class_info().name; match &o.thing().name { Some(n) => format!("{c} “{n}”"), None => c.into() } }
impl Praat {
    /// sys/Formula.cpp, do_editor.
    fn do_editor(&mut self) -> R<()> {
        let n = self.narg();
        let i = self.interprete();
        match n {
            0.0 => Self::restaura_editor(&i, "function")?,
            1.0 => {
                let editor = match self.pop() {
                    Texto(nombre) => self.editor_por_nombre(&nombre)?,
                    Numero(x) => {
                        let id = Melder_iround(x)?;
                        self.anfitrion.busca_editor_por_id(id)
                            .map_or_else(|| throw(format!("Editor {id} does not exist.")), Ok)?
                    }
                    x => return throw(format!("The function “editor” requires a numeric or string argument, not {}.", x.whichText())),
                };
                i.borrow_mut().editor_dinamico = Some(editor);
            }
            _ => return throw(format!("The function “editor” requires 0 or 1 arguments, not {}.", crate::ejecucion::d(n))),
        }
        self.pushNumber(1.0)
    }

    /// Lo que cada función con ventana comprueba antes de abrirla.
    fn con_ventana(&mut self, symbol: i64) -> R<()> {
        let nombre = NOMBRES[symbol as usize];
        let f = if symbol == DEMO_KEY_ { "demoKey" } else { nombre };
        let demo = (DEMO_WINDOW_TITLE_..=DEMO_OPTION_KEY_PRESSED_).contains(&symbol);
        req!(demo || self.anfitrion.efectos_permitidos(), "The function “{f}” is not available inside manuals.");
        let n = self.narg();
        let dn = crate::ejecucion::d(n);
        let (cuantos, cuales) = match symbol {
            CHOOSE_READ_FILE_STR_ | CHOOSE_FOLDER_STR_ | CHOOSE_DIRECTORY_STR_ | DEMO_WINDOW_TITLE_ => (1.0, " (a title)"),
            CHOOSE_WRITE_FILE_STR_ => (2.0, "s (a title and a default name)"), DEMO_INPUT_ => (1.0, " (keys)"), DEMO_CLICKED_IN_ => (4.0, "s (x and y ranges)"), _ => (0.0, "s"),
        };
        req!(n == cuantos, "The function “{f}” requires {cuantos} argument{cuales}, not {dn}.");
        let a = self.pila.split_off(self.pila.len().saturating_sub(n as usize));
        let textos = a.iter().all(|x| matches!(x, Texto(_)));
        let w = a.first().map_or("", |x| x.whichText());
        match symbol {
            CHOOSE_READ_FILE_STR_ | DEMO_WINDOW_TITLE_ => req!(textos, "The argument of “{f}” should be a string (the title), not {w}."),
            CHOOSE_FOLDER_STR_ | CHOOSE_DIRECTORY_STR_ => req!(textos, "The argument of “{f}” should be a string (the title)."),
            CHOOSE_WRITE_FILE_STR_ => req!(textos, "The arguments of “chooseWriteFile$” should be two strings (the title and the default name)."),
            DEMO_INPUT_ => req!(textos, "The argument of “demoInput” should be a string (the keys), not {w}."),
            DEMO_CLICKED_IN_ => req!(a.iter().all(|x| matches!(x, Numero(_))), "All arguments of “demoClickedIn” should be numbers (the x and y ranges)."),
            _ => {}
        }
        // sys/Formula.cpp, do_demo* y do_choose*Str. Los tipos y la cantidad ya se comprobaron.
        if demo {
            let h = self.anfitrion.clone();
            let numero = match (symbol, a.as_slice()) {
                (DEMO_WINDOW_TITLE_, [Texto(t)]) => { h.demo_titulo(t)?; 1.0 }
                (DEMO_SHOW_, []) => { h.demo_muestra()?; 1.0 }
                (DEMO_WAIT_FOR_INPUT_, []) => { h.demo_espera(&self.pausa())?; 1.0 }
                (DEMO_PEEK_INPUT_, []) => { h.demo_sondea(&self.pausa())?; 1.0 }
                (DEMO_INPUT_, [Texto(teclas)]) => h.demo_entrada(teclas)? as u8 as f64,
                (DEMO_CLICKED_IN_, [Numero(izq), Numero(der), Numero(abajo), Numero(arriba)]) =>
                    h.demo_clic_en(*izq, *der, *abajo, *arriba)? as u8 as f64,
                (DEMO_CLICKED_, []) => h.demo_clic()? as u8 as f64,
                (DEMO_X_, []) => h.demo_x()?,
                (DEMO_Y_, []) => h.demo_y()?,
                (DEMO_KEY_PRESSED_, []) => h.demo_tecla_pulsada()? as u8 as f64,
                (DEMO_KEY_, []) => {
                    let tecla = h.demo_tecla()?;
                    return self.pushString(if tecla == '\0' { String::new() } else { tecla.to_string() });
                }
                (DEMO_SHIFT_KEY_PRESSED_, []) => h.demo_mayusculas()? as u8 as f64,
                (DEMO_COMMAND_KEY_PRESSED_, []) => h.demo_comando()? as u8 as f64,
                (DEMO_OPTION_KEY_PRESSED_, []) => h.demo_opcion()? as u8 as f64,
                _ => unreachable!(),
            };
            return self.pushNumber(numero);
        }
        let ruta = match (symbol, a.as_slice()) {
            (CHOOSE_READ_FILE_STR_, [Texto(t)]) => self.anfitrion.elige_lectura(t),
            (CHOOSE_WRITE_FILE_STR_, [Texto(t), Texto(n)]) => self.anfitrion.elige_escritura(t, n),
            (CHOOSE_FOLDER_STR_ | CHOOSE_DIRECTORY_STR_, [Texto(t)]) => self.anfitrion.elige_carpeta(t),
            _ => return Ok(()),
        };
        self.pushString(ruta)
    }
    /// do_beginPause y do_endPause.
    fn pausa_con_ventana(&mut self, symbol: i64) -> R<()> {
        let v = self.anfitrion.pausas();
        if symbol == BEGIN_PAUSE_ {
            req!(self.anfitrion.efectos_permitidos(), "The function “beginPause” is not available inside manuals.");
            let n = self.narg();
            req!(n == 1.0, "The function “beginPause” requires 1 argument (a title), not {}.", crate::ejecucion::d(n));
            let t = match self.pop() { Texto(t) => t, x => return throw(format!("The function “beginPause” requires a string (the title), not {}.", x.whichText())) };
            v.empieza(&self.pausa(), &t)?;
            return self.pushNumber(1.0);
        }
        req!(self.anfitrion.efectos_permitidos(), "The function “endPause” is not available inside manuals.");
        let n = self.narg();
        req!((2.0..=12.0).contains(&n), "The function “endPause” requires 2 to 12 arguments, not {}.", crate::ejecucion::d(n));
        let mut a = self.pila.split_off(self.pila.len().saturating_sub(n as usize));
        let x = a.pop().unwrap_or_default();
        let Numero(x) = x else { return throw(format!("The last argument of “endPause” should be a number (the default or cancel continue button), not {}.", x.whichText())) };
        let (mut omision, mut cancela) = (Melder_iround(x)?, 0);
        if let Some(Numero(y)) = a.last() {
            cancela = omision;
            omision = Melder_iround(*y)?;
            a.pop();
            req!(cancela >= 0 && cancela <= a.len() as i64, "Your last argument of “endPause” is the number of the cancel button; it cannot be {cancela} but should be 0 (no cancel or stop button) or lie between 1 and {}.", a.len());
            if cancela == 0 { cancela = -1; }
        }
        // De atrás adelante, como en el original: se cita el último que esté mal.
        if let Some(m) = a.iter().rev().find(|x| !matches!(x, Texto(_))) { return throw(format!("Each of the first {} argument(s) of “endPause” should be a string (a button text), not {}.", a.len(), m.whichText())) }
        let botones: Vec<String> = a.iter().map(|x| x.como_texto()).collect();
        let r = v.fin(&self.pausa(), omision, cancela, &botones)?;
        self.pushNumber(r as f64)
    }
    /// real, choice, text… de los formularios de pausa.
    fn campo_de_pausa(&mut self, symbol: i64) -> R<()> {
        let f = match symbol {
            REAL_ => "real", POSITIVE_ => "positive", INTEGER_ => "integer", NATURAL_ => "natural", WORD_ => "word", SENTENCE_ => "sentence", TEXT_ => "text", INFILE_ => "infile", OUTFILE_ => "outfile", FOLDER_ => "folder",
            REALVECTOR_ => "realvector", POSITIVEVECTOR_ => "positivevector", INTEGERVECTOR_ => "integervector", NATURALVECTOR_ => "naturalvector", BOOLEAN_ => "boolean", CHOICE_ => "choice", OPTIONMENU_ | OPTION_MENU_ => "optionmenu", OPTION_ => "option", HEADING_ => "heading", _ => "comment",
        };
        req!(self.anfitrion.efectos_permitidos(), "The function “{f}” is not available inside manuals.");
        let vector = f.ends_with("vector");
        let (min, max, cuales) = match f {
            "text" | "infile" | "outfile" | "folder" => (2, 3, "s (an optional number of lines, a label text, and a default value)"),
            "option" | "heading" | "comment" => (1, 1, " (a text)"),
            _ if vector => (3, 4, "s (an optional number of lines, a label text, a format, and a default value)"),
            _ => (2, 2, "s (a label text and a default value)"),
        };
        let n = self.narg();
        let rango = if min == max { min.to_string() } else { format!("{min} or {max}") };
        req!(n >= min as f64 && n <= max as f64, "The function “{f}” requires {rango} argument{cuales}, not {}.", crate::ejecucion::d(n));
        let mut a = self.pila.split_off(self.pila.len().saturating_sub(n as usize));
        let dados = a.clone();
        let es = |a: &Stackel| matches!(a, Texto(_));
        let mal = |cual: &str, que: &str, debe: &str, a: &Stackel| throw::<()>(format!("The {cual}argument of “{f}” ({que}) should be {debe}, not {}.", a.whichText()));
        if min == 1 { req!(es(&a[0]), "The argument of “{f}” should be a string (the text), not {}.", a[0].whichText()); }
        else if min == 2 && max == 2 {
            match (f, &a[1]) {
                ("word" | "sentence", x) if !es(x) => mal("second ", "the default value", "a string", x)?,
                ("choice" | "optionmenu", x) if !matches!(x, Numero(_)) => mal("second ", "the default value", "a whole number", x)?,
                ("boolean", Texto(s)) => req!(["on", "yes", "ON", "YES", "On", "Yes", "off", "no", "OFF", "NO", "Off", "No"].contains(&s.as_str()), "If the second argument of “boolean” is a string, it can only be “yes”, “no”, “on”, or “off”, not “{s}”."),
                ("boolean", Numero(_)) | (_, Texto(_) | Numero(_)) => {}
                ("boolean", x) => mal("second ", "the default value", "a number (0 or 1) or a string (“yes”, “no”, “on”, “off”)", x)?,
                (_, x) => mal("second ", "the default value", "a string or a number", x)?,
            }
            if !es(&a[0]) { mal("first ", "the label text", "a string", &a[0])?; }
        } else if f == "text" {
            if a.len() == 3 && !(es(&a[0]) && es(&a[1]) && matches!(a[2], Numero(_))) {
                if !es(&a[2]) { mal("third ", "the default value", "a string", &a[2])?; }
                if !es(&a[1]) { mal("second ", "the label", "a string", &a[1])?; }
                if !matches!(a[0], Numero(_)) { mal("first ", "the number of lines", "a number", &a[0])?; }
            } else if a.len() == 2 {
                if !es(&a[1]) { mal("second ", "the default value", "a string", &a[1])?; }
                if !es(&a[0]) { mal("first ", "the label text", "a string", &a[0])?; }
            }
        } else {
            let x = a.pop().unwrap_or_default();
            // La errata «naturalector» es del original.
            if f == "naturalvector" && !es(&x) && !matches!(x, Vector(_)) { return throw(format!("The last argument of “naturalector” (the default value) should be a string or a numeric vector, not {}.", x.whichText())); }
            if !es(&x) && !(vector && matches!(x, Vector(_))) { mal("last ", "the default value", if vector { "a string or a numeric vector" } else { "a string" }, &x)?; }
            if vector {
                let x = a.pop().unwrap_or_default();
                let Texto(s) = &x else { return mal("penultimate ", "the format", "a string", &x) };
                if f.starts_with(['i', 'n']) { req!(["(whitespace-separated)", "(ranges)", "(formula)"].contains(&s.as_str()), "The format should be “(whitespace-separated)”, “(ranges)”, or “(formula)”, not “{s}”."); }
                else { req!(s == "(whitespace-separated)" || s == "(formula)", "The format should be “(whitespace-separated)” or “(formula)”, not “{s}”."); }
            }
            let x = a.pop().unwrap_or_default();
            if !es(&x) { mal(if vector { "antepenultimate " } else { "penultimate " }, "the label text", "a string", &x)?; }
            if let Some(x) = a.pop() { if !matches!(x, Numero(_)) { mal("first ", "the number of lines", "a number", &x)?; } }
        }
        self.anfitrion.pausas().campo(campo(f, dados)?)?;
        self.pushNumber(1.0)
    }
}
/// Los argumentos, ya comprobados, de una función de campo. Los que son números se escriben como lo haría Melder_double.
fn campo(f: &'static str, mut a: Vec<Stackel>) -> R<Campo> {
    let mut texto = |i: usize| a.get(i).map_or(String::new(), |x| match x { Vector(v) => v.iter().map(|&x| crate::ejecucion::d(x) + " ").collect(), x => x.como_texto() });
    Ok(match f {
        "option" => Campo::Opcion(texto(0)),
        "heading" | "comment" => Campo::Comentario { tipo: f, texto: texto(0) },
        "boolean" => Campo::Booleano { etiqueta: texto(0), valor: match &a[1] { Numero(x) => *x != 0.0, x => ["on", "yes", "ON", "YES", "On", "Yes"].contains(&x.como_texto().as_str()) } },
        "choice" | "optionmenu" => Campo::Opciones { tipo: f, etiqueta: texto(0), valor: if let Numero(x) = a[1] { Melder_iround(x)? } else { 0 } },
        _ if f.ends_with("vector") => {
            let lineas = if a.len() == 4 { a.remove(0) } else { Numero(7.0) };
            let mut texto = |i: usize| match &a[i] { Vector(v) => v.iter().map(|&x| crate::ejecucion::d(x) + " ").collect(), x => x.como_texto() };
            let formato = match (texto(1).as_str(), f.starts_with(['i', 'n'])) { ("(formula)", true) => 3, ("(formula)", false) | ("(ranges)", _) => 2, _ => 1 };
            Campo::Vector { tipo: f, etiqueta: texto(0), formato, valor: texto(2), lineas: if let Numero(x) = lineas { Melder_iround(x)? } else { 7 } }
        }
        _ => {
            // El número de líneas va delante; en «text» también puede ir al final.
            let omision = match f { "infile" | "outfile" | "folder" => 3.0, _ => 1.0 };
            let lineas = if a.len() < 3 { Numero(omision) } else if f == "text" && matches!((&a[0], &a[1], &a[2]), (Texto(_), Texto(_), Numero(_))) { a.remove(2) } else { a.remove(0) };
            Campo::Texto { tipo: f, etiqueta: a[0].como_texto(), valor: a[1].como_texto(), lineas: if let Numero(x) = lineas { Melder_iround(x)? } else { 1 } }
        }
    })
}
