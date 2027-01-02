// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Formula.cpp y Formula.h (Paul Boersma): análisis léxico, sintaxis, optimización y paso a código postfijo.
//! El estado global del original vive en `Praat`: las llamadas anidadas (evaluate, do, runScript…) lo pisan igual que en C++.
use crate::{atributos::Atributos, interprete::InterpreterVariable, kar::*, simbolos::*, Obj, Praat, MAT};
use praat_melder::{ftoa, throw, R};
use std::{cell::RefCell, rc::Rc};

pub const EXPRESSION_TYPE_NUMERIC: i32 = 0;
pub const EXPRESSION_TYPE_STRING: i32 = 1;
pub const EXPRESSION_TYPE_NUMERIC_VECTOR: i32 = 2;
pub const EXPRESSION_TYPE_NUMERIC_MATRIX: i32 = 3;
pub const EXPRESSION_TYPE_STRING_ARRAY: i32 = 4;
pub const EXPRESSION_TYPE_UNKNOWN: i32 = 5;
pub const MAXIMUM_NUMBER_OF_LEVELS: usize = 20;
pub const Formula_MAXIMUM_STACK_SIZE: usize = 10000;

pub type VarRef = Rc<RefCell<InterpreterVariable>>;
#[derive(Clone, Default, Debug)]
pub enum Contenido { #[default] Nada, Numero(f64), Etiqueta(i64), Texto(Rc<str>), Objeto(Obj), Variable(VarRef) }
#[derive(Clone, Default, Debug)]
pub struct Instruccion { pub symbol: i64, pub position: i64, pub content: Contenido }
impl Instruccion {
    pub fn number(&self) -> f64 { if let Contenido::Numero(x) = self.content { x } else { 0.0 } }
    pub fn label(&self) -> i64 { if let Contenido::Etiqueta(x) = self.content { x } else { 0 } }
    pub fn string(&self) -> Rc<str> { if let Contenido::Texto(x) = &self.content { x.clone() } else { "".into() } }
    pub fn variable(&self) -> VarRef { if let Contenido::Variable(x) = &self.content { x.clone() } else { panic!("instrucción sin variable") } }
    pub fn object(&self) -> Obj { if let Contenido::Objeto(x) = &self.content { x.clone() } else { panic!("instrucción sin objeto") } }
}
/// Formula_Result. Los vectores y matrices van en `Rc`: una referencia no poseída se copia al modificarla.
#[derive(Clone, Debug)]
pub enum Resultado { Numero(f64), Texto(String), Vector(Rc<Vec<f64>>), Matriz(Rc<MAT>), Textos(Rc<Vec<String>>) }

fn entre_comillas(symbol: i64) -> String {
    let n = NOMBRES[symbol as usize];
    if n.contains(' ') { n.into() } else { format!("“{n}”") }
}

impl Praat {
    fn en(&self, i: i64) -> char { self.theExpression.get(i as usize).copied().unwrap_or('\0') }
    fn formulaError<T>(&self, message: &str, position: i64) -> R<T> {
        let truncated: String = self.theExpression.iter().take((position + 1) as usize).take_while(|&&c| c != '\0').collect();
        throw(format!("{message}:\n« {truncated}"))
    }
    fn hasVariable(&self, name: &str) -> Option<VarRef> { self.interprete().borrow().hasVariable(name) }

    fn newtok(&mut self, symbol: i64, ikar: i64) { self.lexan.push(Instruccion { symbol, position: ikar, content: Contenido::Nada }); }
    fn tok(&mut self, symbol: i64, ikar: i64, content: Contenido) { self.lexan.push(Instruccion { symbol, position: ikar, content }); }
    /// Nombre que puede ser una variable: existente, por indexar o todavía desconocida.
    fn nombre_de_variable(&mut self, token: &str, isString: bool, rank: i32, ikar: i64) -> R<()> {
        let mut jkar = ikar + 1;
        while Melder_isHorizontalSpace(self.en(jkar)) { jkar += 1; }
        if self.en(jkar) == '[' && rank == 0 {
            self.tok(if isString { INDEXED_STRING_VARIABLE_ } else { INDEXED_NUMERIC_VARIABLE_ }, ikar, Contenido::Texto(token.into()));
            return Ok(());
        }
        let Some(var) = self.hasVariable(token) else {
            self.tok(VARIABLE_NAME_, ikar, Contenido::Texto(token.into()));
            return Ok(());
        };
        let s = match (rank, isString) {
            (0, true) => STRING_VARIABLE_,
            (0, false) => NUMERIC_VARIABLE_,
            (1, true) => STRING_ARRAY_VARIABLE_,
            (1, false) => NUMERIC_VECTOR_VARIABLE_,
            (2, true) => return self.formulaError("String matrices not implemented.", ikar),
            (2, false) => NUMERIC_MATRIX_VARIABLE_,
            (3, _) => return self.formulaError("Rank-3 tensors not implemented.", ikar),
            _ => return self.formulaError("Rank-4 tensors not implemented.", ikar),
        };
        self.tok(s, ikar, Contenido::Variable(var));
        Ok(())
    }

    fn Formula_lexan(&mut self) -> R<()> {
        self.lexan.clear();
        self.lexan.push(Instruccion::default());
        self.ilexan = 0;
        self.iparse = 0;
        self.ilabel = 0;
        let mut ikar: i64 = -1;
        let mut kar;
        macro_rules! newchar { () => {{ ikar += 1; kar = self.en(ikar); }}; }
        macro_rules! tokchar { ($t:ident) => {{ $t.push(kar); newchar!(); }}; }
        loop {
            newchar!();
            let itok = self.lexan.len() - 1;
            let ultimo = self.lexan[itok].symbol;
            if Melder_isHorizontalOrVerticalSpace(kar) {
            } else if kar == '\0' {
                self.newtok(END_, ikar);
            } else if kar.is_ascii_digit() {
                let mut token = String::new();
                if kar == '0' && self.en(ikar + 1) == 'x' {
                    newchar!();
                    newchar!();
                    // Melder_isHexadecimalDigit acepta todas las letras ASCII, y strtoull para en la primera que no lo sea.
                    loop { tokchar!(token); if !kar.is_ascii_alphanumeric() { break; } }
                    ikar -= 1;
                    let mut v: u64 = 0;
                    for d in token.chars().map_while(|c| c.to_digit(16)) { v = v.checked_mul(16).map_or(u64::MAX, |x| x | d as u64); }
                    self.tok(NUMBER_, ikar, Contenido::Numero(v as f64));
                } else {
                    loop { tokchar!(token); if !kar.is_ascii_digit() { break; } }
                    if kar == '.' { loop { tokchar!(token); if !kar.is_ascii_digit() { break; } } }
                    if kar == 'e' || kar == 'E' {
                        kar = 'e';
                        tokchar!(token);
                        if kar == '-' { tokchar!(token); } else if kar == '+' { newchar!(); }
                        if !kar.is_ascii_digit() { return self.formulaError("Missing exponent", ikar); }
                        loop { tokchar!(token); if !kar.is_ascii_digit() { break; } }
                    }
                    if kar == '%' { tokchar!(token); }
                    ikar -= 1;
                    self.tok(NUMBER_, ikar, Contenido::Numero(ftoa::atof(&token)));
                }
            } else if (Melder_isLetter(kar) && !Melder_isUpperCaseLetter(kar))
                || (kar == '.' && Melder_isLetter(self.en(ikar + 1)) && !Melder_isUpperCaseLetter(self.en(ikar + 1))
                    && (itok == 0 || (ultimo != MATRIX_ && ultimo != MATRIX_STR_ && ultimo != CLOSING_BRACKET_)))
            {
                let (mut token, mut isString, mut rank) = (String::new(), false, 0);
                loop { tokchar!(token); if !(Melder_isWordCharacter(kar) || kar == '.') { break; } }
                if kar == '$' {
                    isString = true;
                    tokchar!(token);
                    if kar == '#' { rank += 1; tokchar!(token); }
                }
                // Con una cadena vectorial, el original también admite más almohadillas (y las rechaza después).
                for _ in 0..4 { if kar == '#' { rank += 1; tokchar!(token); } else { break; } }
                ikar -= 1;
                let tok = self.Formula_hasLanguageName(&token);
                if tok != 0 {
                    if tok == NUMBER_PI_ { self.tok(NUMBER_, ikar, Contenido::Numero(std::f64::consts::PI)); }
                    else if tok == NUMBER_E_ { self.tok(NUMBER_, ikar, Contenido::Numero(std::f64::consts::E)); }
                    else if tok == NUMBER_UNDEFINED_ { self.tok(NUMBER_, ikar, Contenido::Numero(f64::NAN)); }
                    else if tok == FI_ { self.newtok(ENDIF_, ikar); }
                    else if (LOW_FUNCTION..=HIGH_FUNCTION).contains(&tok) {
                        let mut jkar = ikar + 1;
                        while Melder_isHorizontalSpace(self.en(jkar)) { jkar += 1; }
                        if self.en(jkar) == '(' || self.en(jkar) == ':' { self.newtok(tok, ikar); }
                        else { self.nombre_de_variable(&token, isString, rank, ikar)?; }
                    } else if (LOW_ATTRIBUTE..=HIGH_ATTRIBUTE).contains(&tok) {
                        if itok > 0 && ultimo == PERIOD_ {
                            self.newtok(tok, ikar);
                        } else if let Some(source) = self.theSource.clone() {
                            if self.hasVariable(&token).is_some() {
                                return throw(format!("«{token}» is ambiguous: a variable or an attribute of the current object. Please change variable name."));
                            }
                            if tok != ROW_ && tok != COL_ && tok != X_ && tok != Y_ {
                                self.tok(MATRIX_, ikar, Contenido::Objeto(source));
                                self.newtok(PERIOD_, ikar);
                            }
                            self.newtok(tok, ikar);
                        } else {
                            self.nombre_de_variable(&token, isString, rank, ikar)?;
                        }
                    } else {
                        self.newtok(tok, ikar);
                    }
                } else {
                    let mut jkar = ikar + 1;
                    while Melder_isHorizontalSpace(self.en(jkar)) { jkar += 1; }
                    if self.en(jkar) == '(' || self.en(jkar) == ':' { return throw(format!("Unknown function «{token}» in formula.")); }
                    self.nombre_de_variable(&token, isString, rank, ikar)?;
                }
            } else if kar.is_ascii_uppercase() {
                let (mut token, mut endsInDollarSign) = (String::new(), false);
                loop { tokchar!(token); if !(Melder_isAlphanumeric(kar) || kar == '_') { break; } }
                if kar == '$' { tokchar!(token); endsInDollarSign = true; }
                ikar -= 1;
                let s = if endsInDollarSign { MATRIX_STR_ } else { MATRIX_ };
                if token == "Self" || token == "Self$" {
                    let Some(source) = self.theSource.clone() else {
                        return self.formulaError(&format!("Cannot use “{token}” if there is no current object."), ikar);
                    };
                    self.tok(s, ikar, Contenido::Objeto(source));
                } else if !token.contains('_') {
                    return throw(format!("Unknown symbol «{token}» in formula (variables start with nonupper case; object names contain an underscore)."));
                } else {
                    let objects = self.anfitrion.objetos();
                    let found = if let Some(id) = token.strip_prefix("Object_") {
                        let id = ftoa::atoi(id);
                        objects.iter().rev().find(|o| o.id == id).cloned()
                    } else {
                        let name = token.replacen('_', " ", 1);
                        let name = if endsInDollarSign { &name[..name.len() - 1] } else { &name };
                        objects.iter().rev().find(|o| o.nombre_completo() == name).cloned()
                    };
                    let Some(o) = found else { return self.formulaError("No such object (note: variables start with nonupper case)", ikar) };
                    self.tok(s, ikar, Contenido::Objeto(o.objeto));
                }
            } else {
                // Un signo; el segundo carácter, si lo hay, se consume.
                macro_rules! doble { ($($c:literal => $s:expr),* ; $uno:expr) => {{ newchar!(); match kar { $($c => self.newtok($s, ikar),)* _ => { ikar -= 1; self.newtok($uno, ikar); } } }}; }
                match kar {
                    '(' => doble!('=' => END_; OPENING_PARENTHESIS_),
                    ')' => self.newtok(CLOSING_PARENTHESIS_, ikar),
                    '+' => self.newtok(ADD_, ikar),
                    '-' => self.newtok(if itok == 0 || ultimo <= MINUS_ { MINUS_ } else { SUB_ }, ikar),
                    '*' => doble!('*' => POWER_; MUL_),
                    '/' => doble!('=' => NE_; RDIV_),
                    '=' => { self.newtok(EQ_, ikar); newchar!(); if kar != '=' { ikar -= 1; } }
                    '>' => doble!('=' => GE_; GT_),
                    '<' => doble!('=' => LE_, '>' => NE_; LT_),
                    '!' => doble!('=' => NE_; NOT_),
                    ',' => self.newtok(COMMA_, ikar),
                    ':' => self.newtok(COLON_, ikar),
                    ';' => self.newtok(END_, ikar),
                    '^' => self.newtok(POWER_, ikar),
                    '@' => {
                        loop { newchar!(); if !Melder_isHorizontalSpace(kar) { break; } }
                        let mut token = String::new();
                        loop { tokchar!(token); if !(Melder_isWordCharacter(kar) || kar == '.') { break; } }
                        ikar -= 1;
                        self.tok(CALL_, ikar, Contenido::Texto(token.into()));
                    }
                    '"' => {
                        newchar!();
                        let mut token = String::new();
                        loop {
                            if kar == '\0' { return self.formulaError("No closing quote in string constant", ikar); }
                            if kar == '"' {
                                newchar!();
                                if kar == '"' { tokchar!(token); } else { break; }
                            } else { tokchar!(token); }
                        }
                        ikar -= 1;
                        self.tok(STRING_, ikar, Contenido::Texto(token.into()));
                    }
                    '“' => {
                        newchar!();
                        let mut token = String::new();
                        loop {
                            if kar == '\0' { return self.formulaError("No closing quote in string constant", ikar); }
                            if kar == '”' { break; }
                            tokchar!(token);
                        }
                        self.tok(STRING_, ikar, Contenido::Texto(token.into()));
                    }
                    '~' => {
                        newchar!();
                        let mut token = String::new();
                        while kar != '\0' { tokchar!(token); }
                        ikar -= 1;
                        self.tok(STRING_, ikar, Contenido::Texto(token.into()));
                    }
                    '|' => { self.newtok(OR_, ikar); newchar!(); if kar != '|' { ikar -= 1; } }
                    '&' => { self.newtok(AND_, ikar); newchar!(); if kar != '&' { ikar -= 1; } }
                    '[' => self.newtok(OPENING_BRACKET_, ikar),
                    ']' => self.newtok(CLOSING_BRACKET_, ikar),
                    '{' => self.newtok(OPENING_BRACE_, ikar),
                    '}' => self.newtok(CLOSING_BRACE_, ikar),
                    '.' => self.newtok(PERIOD_, ikar),
                    _ => return self.formulaError("Unknown symbol", ikar),
                }
            }
            if self.lexan.last().unwrap().symbol == END_ && self.lexan.len() > 1 { break; }
        }
        self.lexan.push(Instruccion { symbol: END_, position: ikar, content: Contenido::Nada }); // guarda
        Ok(())
    }
    fn Formula_hasLanguageName(&self, f: &str) -> i64 { self.nombres.get(f).copied().unwrap_or(0) }

    // Sintaxis.
    fn newread(&mut self) -> i64 { self.ilexan += 1; self.lexan[self.ilexan].symbol }
    fn oldread(&mut self) { self.ilexan -= 1; }
    fn pos(&self) -> i64 { self.lexan[self.ilexan].position }
    fn newlabel(&mut self) -> i64 { self.ilabel -= 1; self.ilabel }
    fn fit(&mut self, symbol: i64) -> R<()> {
        let y = self.newread();
        if symbol == y { return Ok(()); }
        self.formulaError(&format!("Expected {}, but found {}", entre_comillas(symbol), entre_comillas(y)), self.pos())
    }
    fn fitArguments(&mut self) -> R<bool> {
        let symbol = self.newread();
        if symbol == OPENING_PARENTHESIS_ { return Ok(true); }
        if symbol == COLON_ { return Ok(false); }
        self.formulaError(&format!("Expected “(” or “:”, but found {}", entre_comillas(symbol)), self.pos())
    }
    fn newparse(&mut self, symbol: i64) { self.pon(symbol, Contenido::Nada); }
    fn pon(&mut self, symbol: i64, content: Contenido) {
        self.iparse += 1;
        if self.iparse >= self.parse.len() as i64 { self.parse.resize(self.iparse as usize + 16, Instruccion::default()); }
        self.parse[self.iparse as usize] = Instruccion { symbol, position: 0, content };
    }
    fn parsenumber(&mut self, x: f64) { self.pon(NUMBER_, Contenido::Numero(x)); }
    fn salto(&mut self, symbol: i64, label: i64) { self.pon(symbol, Contenido::Etiqueta(label)); }
    /// Argumentos entre paréntesis o tras dos puntos: `n` expresiones separadas por comas.
    fn argumentos(&mut self, n: usize) -> R<()> {
        let isParenthesis = self.fitArguments()?;
        for i in 0..n { if i > 0 { self.fit(COMMA_)?; } self.parseExpression()?; }
        if isParenthesis { self.fit(CLOSING_PARENTHESIS_)?; }
        Ok(())
    }
    /// Número variable de argumentos; devuelve cuántos.
    fn lista(&mut self) -> R<i64> {
        let mut n = 0;
        let isParenthesis = self.fitArguments()?;
        if self.newread() != CLOSING_PARENTHESIS_ {
            self.oldread();
            self.parseExpression()?;
            n += 1;
            while self.newread() == COMMA_ { self.parseExpression()?; n += 1; }
            self.oldread();
            if isParenthesis { self.fit(CLOSING_PARENTHESIS_)?; }
        }
        Ok(n)
    }
    /// `expr]` o `expr, expr]` (el mismo esquema se repite con paréntesis).
    fn uno_o_dos(&mut self, uno: i64, dos: i64, cierre: i64, content: Contenido) -> R<()> {
        self.parseExpression()?;
        if self.newread() == COMMA_ {
            self.parseExpression()?;
            self.pon(dos, content);
        } else {
            self.oldread();
            self.pon(uno, content);
        }
        self.fit(cierre)
    }

    fn parsePowerFactor(&mut self) -> R<()> {
        let mut symbol = self.newread();
        let leido = self.lexan[self.ilexan].content.clone();
        if (LOW_VALUE..=HIGH_VALUE).contains(&symbol) {
            self.pon(symbol, if symbol == NUMBER_ { leido } else { Contenido::Nada });
            return Ok(());
        }
        if symbol == STRING_ || symbol == NUMERIC_VARIABLE_ || symbol == STRING_VARIABLE_ {
            self.pon(symbol, leido);
            return Ok(());
        }
        if symbol == INDEXED_NUMERIC_VARIABLE_ || symbol == INDEXED_STRING_VARIABLE_ {
            self.newread(); // siempre "["
            let mut n = 0;
            if self.newread() != CLOSING_BRACKET_ {
                self.oldread();
                self.parseExpression()?;
                n += 1;
                while self.newread() == COMMA_ { self.parseExpression()?; n += 1; }
                self.oldread();
                self.fit(CLOSING_BRACKET_)?;
            }
            self.parsenumber(n as f64);
            self.pon(symbol, leido);
            return Ok(());
        }
        if symbol == NUMERIC_VECTOR_VARIABLE_ || symbol == NUMERIC_MATRIX_VARIABLE_ || symbol == STRING_ARRAY_VARIABLE_ {
            if self.newread() == OPENING_BRACKET_ {
                self.parseExpression()?;
                if symbol == NUMERIC_MATRIX_VARIABLE_ { self.fit(COMMA_)?; self.parseExpression()?; }
                self.fit(CLOSING_BRACKET_)?;
                symbol = if symbol == NUMERIC_VECTOR_VARIABLE_ { VEC_CELL_ } else if symbol == NUMERIC_MATRIX_VARIABLE_ { MAT_CELL_ } else { STRVEC_CELL_ };
            } else {
                self.oldread();
            }
            self.pon(symbol, leido);
            return Ok(());
        }
        if symbol == VARIABLE_NAME_ {
            let Some(var) = self.hasVariable(&self.lexan[self.ilexan].string()) else { return self.formulaError("Unknown variable", self.pos()) };
            self.pon(NUMERIC_VARIABLE_, Contenido::Variable(var));
            return Ok(());
        }
        if symbol == SELF_ || symbol == SELF_STR_ {
            let t = symbol == SELF_STR_;
            let n = Contenido::Nada;
            match self.newread() {
                OPENING_BRACKET_ => return if t { self.uno_o_dos(SELFMATRIX1_STR_, SELFMATRIX2_STR_, CLOSING_BRACKET_, n) } else { self.uno_o_dos(SELFMATRIX1_, SELFMATRIX2_, CLOSING_BRACKET_, n) },
                OPENING_PARENTHESIS_ => return if t { self.uno_o_dos(SELFFUNCTION1_STR_, SELFFUNCTION2_STR_, CLOSING_PARENTHESIS_, n) } else { self.uno_o_dos(SELFFUNCTION1_, SELFFUNCTION2_, CLOSING_PARENTHESIS_, n) },
                _ => {}
            }
            self.oldread();
            self.newparse(if t { SELFSTR0_ } else { SELF0_ });
            return Ok(());
        }
        if symbol == OBJECT_ {
            symbol = self.newread();
            if symbol == OPENING_BRACKET_ {
                self.parseExpression()?; // nombre o ID del objeto
                self.newparse(TO_OBJECT_);
                if self.newread() == CLOSING_BRACKET_ {
                    symbol = self.newread();
                    if symbol == PERIOD_ {
                        let s = match self.newread() {
                            XMIN_ => OBJECT_XMIN_, XMAX_ => OBJECT_XMAX_, YMIN_ => OBJECT_YMIN_, YMAX_ => OBJECT_YMAX_,
                            NX_ => OBJECT_NX_, NY_ => OBJECT_NY_, DX_ => OBJECT_DX_, DY_ => OBJECT_DY_,
                            NROW_ => OBJECT_NROW_, NCOL_ => OBJECT_NCOL_,
                            s @ (ROW_STR_ | COL_STR_) => {
                                self.fit(OPENING_BRACKET_)?;
                                self.parseExpression()?;
                                self.newparse(if s == ROW_STR_ { OBJECT_ROW_STR_ } else { OBJECT_COL_STR_ });
                                return self.fit(CLOSING_BRACKET_);
                            }
                            _ => return self.formulaError("After “object [number].” there should be “xmin”, “xmax”, “ymin”, “ymax”, “nx”, “ny”, “dx”, “dy”, “nrow” or “ncol”", self.pos()),
                        };
                        self.newparse(s);
                    } else if symbol == OPENING_BRACKET_ {
                        return self.uno_o_dos(OBJECTCELL1_, OBJECTCELL2_, CLOSING_BRACKET_, Contenido::Nada);
                    } else {
                        self.oldread();
                        self.newparse(OBJECTCELL0_);
                    }
                } else {
                    self.oldread();
                    self.fit(COMMA_)?;
                    return self.uno_o_dos(OBJECTCELL1_, OBJECTCELL2_, CLOSING_BRACKET_, Contenido::Nada);
                }
            } else if symbol == OPENING_PARENTHESIS_ {
                self.parseExpression()?;
                self.newparse(TO_OBJECT_);
                if self.newread() == CLOSING_PARENTHESIS_ { self.newparse(OBJECTLOCATION0_); }
                else {
                    self.oldread();
                    self.fit(COMMA_)?;
                    return self.uno_o_dos(OBJECTLOCATION1_, OBJECTLOCATION2_, CLOSING_PARENTHESIS_, Contenido::Nada);
                }
            } else {
                return self.formulaError("After “object” there should be “(” or “[”", self.pos());
            }
            return Ok(());
        }
        if symbol == OBJECT_STR_ {
            symbol = self.newread();
            let (cierre, s0, s1, s2) = if symbol == OPENING_BRACKET_ { (CLOSING_BRACKET_, OBJECTCELL0_STR_, OBJECTCELL1_STR_, OBJECTCELL2_STR_) }
                else if symbol == OPENING_PARENTHESIS_ { (CLOSING_PARENTHESIS_, OBJECTLOCATION0_STR_, OBJECTLOCATION1_STR_, OBJECTLOCATION2_STR_) }
                else { return self.formulaError("After “object$” there should be “(” or “[”", self.pos()) };
            self.parseExpression()?;
            self.newparse(TO_OBJECT_);
            if self.newread() == cierre { self.newparse(s0); return Ok(()); }
            self.oldread();
            self.fit(COMMA_)?;
            return self.uno_o_dos(s1, s2, cierre, Contenido::Nada);
        }
        if symbol == OPENING_PARENTHESIS_ {
            self.parseExpression()?;
            return self.fit(CLOSING_PARENTHESIS_);
        }
        if symbol == IF_ {
            let elseLabel = self.newlabel();
            let endifLabel = self.newlabel();
            self.parseExpression()?;
            self.salto(IFFALSE_, elseLabel);
            self.fit(THEN_)?;
            self.parseExpression()?;
            self.salto(GOTO_, endifLabel);
            self.fit(ELSE_)?;
            self.salto(LABEL_, elseLabel);
            self.parseExpression()?;
            self.fit(ENDIF_)?;
            self.salto(LABEL_, endifLabel);
            return Ok(());
        }
        if symbol == MATRIX_ {
            let thee = self.lexan[self.ilexan].object();
            symbol = self.newread();
            if symbol == OPENING_BRACKET_ {
                if self.newread() == CLOSING_BRACKET_ { self.pon(MATRIX0_, leido); return Ok(()); }
                self.oldread();
                return self.uno_o_dos(MATRIX1_, MATRIX2_, CLOSING_BRACKET_, leido);
            }
            if symbol == OPENING_PARENTHESIS_ {
                if self.newread() == CLOSING_PARENTHESIS_ { self.pon(FUNCTION0_, leido); return Ok(()); }
                self.oldread();
                return self.uno_o_dos(FUNCTION1_, FUNCTION2_, CLOSING_PARENTHESIS_, leido);
            }
            if symbol != PERIOD_ { return self.formulaError("After a name of a matrix there should be “(”, “[”, or “.”", self.pos()); }
            symbol = self.newread();
            let o = thee.borrow();
            let valor = match symbol {
                XMIN_ => o.v_getXmin(), XMAX_ => o.v_getXmax(), YMIN_ => o.v_getYmin(), YMAX_ => o.v_getYmax(),
                NX_ => o.v_getNx(), NY_ => o.v_getNy(), DX_ => o.v_getDx(), DY_ => o.v_getDy(),
                NCOL_ => o.v_getNcol(), NROW_ => o.v_getNrow(),
                ROW_STR_ | COL_STR_ => {
                    if if symbol == ROW_STR_ { o.v_hasGetRowStr() } else { o.v_hasGetColStr() } {
                        self.fit(OPENING_BRACKET_)?;
                        self.parseExpression()?;
                        self.pon(symbol, leido);
                        return self.fit(CLOSING_BRACKET_);
                    }
                    None
                }
                _ => return self.formulaError("Unknown attribute.", self.pos()),
            };
            let Some(x) = valor else { return self.formulaError(&format!("Attribute “{}” not defined for this object", NOMBRES[symbol as usize]), self.pos()) };
            self.parsenumber(x);
            return Ok(());
        }
        if symbol == MATRIX_STR_ {
            if self.newread() != OPENING_BRACKET_ { return self.formulaError("After a name of a matrix$ there should be “[”", self.pos()); }
            if self.newread() == CLOSING_BRACKET_ { self.pon(MATRIX0_STR_, leido); return Ok(()); }
            self.oldread();
            return self.uno_o_dos(MATRIX1_STR_, MATRIX2_STR_, CLOSING_BRACKET_, leido);
        }
        for (a, b, n) in [(LOW_FUNCTION_1, HIGH_FUNCTION_1, 1), (LOW_FUNCTION_2, HIGH_FUNCTION_2, 2), (LOW_FUNCTION_3, HIGH_FUNCTION_3, 3), (LOW_FUNCTION_4, HIGH_FUNCTION_4, 4)] {
            if (a..=b).contains(&symbol) {
                self.argumentos(n)?;
                self.newparse(symbol);
                return Ok(());
            }
        }
        if (LOW_FUNCTION_N..=HIGH_FUNCTION_N).contains(&symbol) {
            let n = self.lista()?;
            self.parsenumber(n as f64);
            self.newparse(symbol);
            return Ok(());
        }
        if symbol == OPENING_BRACE_ {
            if self.newread() == CLOSING_BRACE_ {
                self.parsenumber(0.0);
                self.newparse(TENSOR_LITERAL_);
                return Ok(());
            }
            self.oldread();
            self.parseExpression()?;
            let mut n = 1;
            while self.newread() == COMMA_ { self.parseExpression()?; n += 1; }
            self.oldread();
            self.fit(CLOSING_BRACE_)?;
            self.parsenumber(n as f64);
            if self.newread() == OPENING_BRACKET_ {
                self.parseExpression()?;
                self.fit(CLOSING_BRACKET_)?;
                self.newparse(TENSOR_LITERAL_CELL_);
            } else {
                self.oldread();
                self.newparse(TENSOR_LITERAL_);
            }
            return Ok(());
        }
        if symbol == CALL_ {
            let n = self.lista()?;
            self.parsenumber(n as f64);
            self.pon(CALL_, leido);
            return Ok(());
        }
        if (LOW_STRING_FUNCTION..=HIGH_STRING_FUNCTION).contains(&symbol) {
            if (LOW_FUNCTION_STR1..=HIGH_FUNCTION_STR1).contains(&symbol) { self.argumentos(1)?; }
            else if (LOW_FUNCTION_STR2..=HIGH_FUNCTION_STR2).contains(&symbol) || symbol == EXTRACT_WORD_STR_ || symbol == EXTRACT_LINE_STR_ { self.argumentos(2)?; }
            else if (LOW_FUNCTION_STR0..=HIGH_FUNCTION_STR0).contains(&symbol) { self.fit(OPENING_PARENTHESIS_)?; self.fit(CLOSING_PARENTHESIS_)?; }
            else { self.argumentos(4)?; } // replace$, replace_regex$
            self.newparse(symbol);
            return Ok(());
        }
        if symbol == SUM_OVER_ {
            self.parsenumber(0.0); // la suma
            let isParenthesis = self.fitArguments()?;
            let var = match self.newread() {
                NUMERIC_VARIABLE_ => self.lexan[self.ilexan].variable(),
                VARIABLE_NAME_ => { let n = self.lexan[self.ilexan].string(); self.interprete().borrow_mut().lookUpVariable(&n)? }
                _ => return self.formulaError("Numeric variable expected", self.pos()),
            };
            self.pon(VARIABLE_REFERENCE_, Contenido::Variable(var));
            if self.newread() == FROM_ { self.parseExpression()?; } else { self.oldread(); self.parsenumber(1.0); }
            self.newparse(DECREMENT_AND_ASSIGN_); // vuelve a dejar la variable en la pila
            self.fit(TO_)?;
            self.parseExpression()?;
            // En la pila: suma, variable, valor final.
            let startLabel = self.newlabel();
            let endLabel = self.newlabel();
            self.salto(LABEL_, startLabel);
            self.salto(INCREMENT_GREATER_GOTO_, endLabel);
            self.fit(COMMA_)?;
            self.parseExpression()?;
            if isParenthesis { self.fit(CLOSING_PARENTHESIS_)?; }
            self.newparse(ADD_3DOWN_);
            self.salto(GOTO_, startLabel);
            self.salto(LABEL_, endLabel);
            self.newparse(POP_2_);
            return Ok(());
        }
        if symbol == STOPWATCH_ { self.newparse(symbol); return Ok(()); }
        self.oldread();
        let p = self.lexan[self.ilexan + 1].position;
        self.formulaError("Symbol misplaced", p)
    }
    fn parsePowerFactors(&mut self) -> R<()> {
        if self.newread() == POWER_ {
            if self.ilexan > 2 && self.lexan[self.ilexan - 2].symbol == MINUS_ && self.lexan[self.ilexan - 1].symbol == NUMBER_ {
                self.oldread();
                let p = self.lexan[self.ilexan + 1].position;
                return self.formulaError("Expressions like -3^4 are ambiguous; use (-3)^4 or -(3^4) or -(3)^4", p);
            }
            self.parseFactor()?; // como a^-b
            self.newparse(POWER_);
        } else { self.oldread(); }
        Ok(())
    }
    fn parseFactor(&mut self) -> R<()> {
        if self.newread() == MINUS_ {
            self.parseFactor()?;
            self.newparse(MINUS_);
            return Ok(());
        }
        self.oldread();
        self.parsePowerFactor()?; // como -a^b
        self.parsePowerFactors()
    }
    fn parseTerm(&mut self) -> R<()> {
        self.parseFactor()?;
        loop {
            let symbol = self.newread();
            if symbol != MUL_ && symbol != RDIV_ && symbol != IDIV_ && symbol != MOD_ { break; }
            self.parseFactor()?;
            self.newparse(symbol);
        }
        self.oldread();
        Ok(())
    }
    fn parseSum(&mut self) -> R<()> {
        self.parseTerm()?;
        loop {
            let symbol = self.newread();
            if symbol != ADD_ && symbol != SUB_ { break; }
            self.parseTerm()?;
            self.newparse(symbol);
        }
        self.oldread();
        Ok(())
    }
    fn parseNot(&mut self) -> R<()> {
        self.parseSum()?;
        let symbol = self.newread();
        if (EQ_..=GT_).contains(&symbol) { self.parseSum()?; self.newparse(symbol); } else { self.oldread(); }
        Ok(())
    }
    fn parseAnd(&mut self) -> R<()> {
        if self.newread() == NOT_ { self.parseAnd()?; self.newparse(NOT_); return Ok(()); }
        self.oldread();
        self.parseNot()
    }
    fn parseOr(&mut self) -> R<()> {
        self.parseAnd()?;
        if self.newread() == AND_ {
            let falseLabel = self.newlabel();
            let andLabel = self.newlabel();
            loop {
                self.salto(IFFALSE_, falseLabel);
                self.parseAnd()?;
                if self.newread() != AND_ { break; }
            }
            self.salto(IFFALSE_, falseLabel);
            self.newparse(TRUE_);
            self.salto(GOTO_, andLabel);
            self.salto(LABEL_, falseLabel);
            self.newparse(FALSE_);
            self.salto(LABEL_, andLabel);
        }
        self.oldread();
        Ok(())
    }
    fn parseExpression(&mut self) -> R<()> {
        self.parseOr()?;
        if self.newread() == OR_ {
            let trueLabel = self.newlabel();
            let orLabel = self.newlabel();
            loop {
                self.salto(IFTRUE_, trueLabel);
                self.parseOr()?;
                if self.newread() != OR_ { break; }
            }
            self.salto(IFTRUE_, trueLabel);
            self.newparse(FALSE_);
            self.salto(GOTO_, orLabel);
            self.salto(LABEL_, trueLabel);
            self.newparse(TRUE_);
            self.salto(LABEL_, orLabel);
        }
        self.oldread();
        Ok(())
    }
    fn Formula_parseExpression(&mut self) -> R<()> {
        self.ilabel = 0;
        self.ilexan = 0;
        self.iparse = 0;
        if self.lexan[1].symbol == END_ { return throw("Empty formula."); }
        self.parseExpression()?;
        self.fit(END_)?;
        self.newparse(END_);
        self.numberOfInstructions = self.iparse;
        Ok(())
    }

    // Optimización.
    fn ps(&self, i: i64) -> i64 { self.parse.get(i as usize).map_or(0, |x| x.symbol) }
    fn pl(&self, i: i64) -> i64 { self.parse.get(i as usize).map_or(0, |x| x.label()) }
    fn cambia(&mut self, i: i64, symbol: i64, label: i64) { self.parse[i as usize] = Instruccion { symbol, position: 0, content: Contenido::Etiqueta(label) }; }
    fn shift(&mut self, begin: i64, distance: i64) {
        self.numberOfInstructions -= distance;
        for j in begin..=self.numberOfInstructions { self.parse[j as usize] = self.parse[(j + distance) as usize].clone(); }
    }
    fn findLabel(&self, label: i64) -> i64 {
        let mut result = self.numberOfInstructions;
        while self.ps(result) != LABEL_ || self.pl(result) != label { result -= 1; }
        result
    }
    fn Formula_optimizeFlow(&mut self) {
        loop {
            let mut improved = false;
            let mut i = 1;
            while i <= self.numberOfInstructions {
                let s = self.ps(i);
                // 1: true goto x -> goto y / __ … label x iftrue y (y lo análogo con false)
                if (s == TRUE_ || s == FALSE_) && self.ps(i + 1) == GOTO_ {
                    let volg = self.findLabel(self.pl(i + 1)) + 1;
                    if self.ps(volg) == if s == TRUE_ { IFTRUE_ } else { IFFALSE_ } {
                        improved = true;
                        self.cambia(i, GOTO_, self.pl(volg));
                        self.shift(i + 1, 1);
                    }
                }
                // 2: true goto x … label x iffalse y -> goto z … label x iffalse y label z
                let s = self.ps(i);
                if (s == TRUE_ || s == FALSE_) && self.ps(i + 1) == GOTO_ {
                    let volg = self.findLabel(self.pl(i + 1)) + 1;
                    if self.ps(volg) == if s == TRUE_ { IFFALSE_ } else { IFTRUE_ } {
                        improved = true;
                        let z = self.newlabel();
                        self.cambia(i, GOTO_, z);
                        for j in i + 1..volg { self.parse[j as usize] = self.parse[(j + 1) as usize].clone(); }
                        self.cambia(volg, LABEL_, z);
                    }
                }
                // 3a y 3b: iftrue x goto y label x -> iffalse y label x
                for (a, b) in [(IFTRUE_, IFFALSE_), (IFFALSE_, IFTRUE_)] {
                    if self.ps(i) == a && self.ps(i + 1) == GOTO_ && self.ps(i + 2) == LABEL_ && self.pl(i) == self.pl(i + 2) {
                        improved = true;
                        self.cambia(i, b, self.pl(i + 1));
                        self.shift(i + 1, 1);
                    }
                }
                // 4: después de un goto va una etiqueta.
                if self.ps(i) == GOTO_ && self.ps(i + 1) != LABEL_ {
                    improved = true;
                    let mut j = i + 2;
                    while self.ps(j) != LABEL_ { j += 1; }
                    self.shift(i + 1, j - i - 1);
                }
                // 5: en el original la condición es imposible (compara dos veces la misma instrucción).
                // 6: true iffalse x -> nada
                let (s, t) = (self.ps(i), self.ps(i + 1));
                if (s == TRUE_ && t == IFFALSE_) || (s == FALSE_ && t == IFTRUE_) { improved = true; self.shift(i, 2); }
                // 7: true iftrue x -> goto x
                let (s, t) = (self.ps(i), self.ps(i + 1));
                if (s == TRUE_ && t == IFTRUE_) || (s == FALSE_ && t == IFFALSE_) {
                    improved = true;
                    self.cambia(i, GOTO_, self.pl(i + 1));
                    self.shift(i + 1, 1);
                }
                // 8: iftrue x -> iftrue y / __ … label x goto y
                let s = self.ps(i);
                if s == IFTRUE_ || s == IFFALSE_ {
                    let volg = self.findLabel(self.pl(i)) + 1;
                    if self.ps(volg) == GOTO_ { improved = true; self.cambia(i, s, self.pl(volg)); }
                }
                // 9a y 9b: not iftrue x -> iffalse x
                for (a, b) in [(IFTRUE_, IFFALSE_), (IFFALSE_, IFTRUE_)] {
                    if self.ps(i) == NOT_ && self.ps(i + 1) == a {
                        improved = true;
                        self.cambia(i, b, self.pl(i + 1));
                        self.shift(i + 1, 1);
                    }
                }
                i += 1;
            }
            // Etiquetas a las que nadie se refiere.
            let mut i = 1;
            while i <= self.numberOfInstructions {
                if self.ps(i) == LABEL_ {
                    let l = self.pl(i);
                    let found = (1..=self.numberOfInstructions).any(|j| matches!(self.ps(j), GOTO_ | IFFALSE_ | IFTRUE_ | INCREMENT_GREATER_GOTO_) && self.pl(j) == l);
                    if !found { improved = true; self.shift(i, 1); }
                }
                i += 1;
            }
            if !improved { break; }
        }
    }
    fn Formula_evaluateConstants(&mut self) -> R<()> {
        loop {
            let mut improved = false;
            let mut i = 1;
            while i <= self.numberOfInstructions {
                let mut gain = 0;
                let k = i as usize;
                let (s1, s2) = (self.ps(i + 1), self.ps(i + 2));
                match self.ps(i) {
                    NUMBER_ => {
                        let x = self.parse[k].number();
                        let mut pon = |s: &mut Self, g: i64, v: f64| { gain = g; s.parse[k].content = Contenido::Numero(v); };
                        if x == 2.0 && s1 == POWER_ { gain = 1; self.parse[k].symbol = SQR_; }
                        else if s1 == MINUS_ { pon(self, 1, -x); }
                        else if s1 == SQR_ { pon(self, 1, x * x); }
                        else if s1 == NUMBER_ {
                            let y = self.parse[k + 1].number();
                            match s2 { ADD_ => pon(self, 2, x + y), SUB_ => pon(self, 2, x - y), MUL_ => pon(self, 2, x * y), RDIV_ => pon(self, 2, x / y), _ => {} }
                        } else if s1 == TO_OBJECT_ {
                            self.parse[k].symbol = OBJECT_;
                            let o = self.praat_findObjectById(crate::Melder_iround(x)?)?;
                            self.parse[k].content = Contenido::Objeto(o.objeto);
                            gain = 1;
                        }
                    }
                    STRING_ if s1 == TO_OBJECT_ => {
                        self.parse[k].symbol = OBJECT_;
                        let o = self.praat_findObjectByName(&self.parse[k].string())?;
                        self.parse[k].content = Contenido::Objeto(o.objeto);
                        gain = 1;
                    }
                    NUMERIC_VARIABLE_ => {
                        let v = self.parse[k].variable().borrow().numericValue;
                        self.parse[k] = Instruccion { symbol: NUMBER_, position: 0, content: Contenido::Numero(v) };
                        improved = true;
                    }
                    STRING_VARIABLE_ => {
                        let v = self.parse[k].variable().borrow().stringValue.as_str().into();
                        self.parse[k] = Instruccion { symbol: STRING_, position: 0, content: Contenido::Texto(v) };
                        improved = true;
                    }
                    _ => {}
                }
                if gain > 0 { improved = true; self.shift(i + 1, gain); }
                i += 1;
            }
            if !improved { return Ok(()); }
        }
    }
    fn Formula_removeLabels(&mut self) {
        let salta = |s: i64| matches!(s, GOTO_ | IFTRUE_ | IFFALSE_ | INCREMENT_GREATER_GOTO_);
        // Etiquetas simbólicas (< 0) a posiciones (> 0).
        for i in 1..=self.numberOfInstructions {
            if salta(self.ps(i)) {
                let label = self.pl(i);
                for j in 1..=self.numberOfInstructions {
                    if self.ps(j) == LABEL_ && self.pl(j) == label { self.parse[i as usize].content = Contenido::Etiqueta(j); }
                }
            }
        }
        if self.theOptimize {
            let mut i = 1;
            while i <= self.numberOfInstructions {
                if self.ps(i) == LABEL_ {
                    self.shift(i, 1);
                    for j in 1..=self.numberOfInstructions {
                        let l = self.pl(j);
                        if salta(self.ps(j)) && l > i { self.parse[j as usize].content = Contenido::Etiqueta(l - 1); }
                    }
                } else { i += 1; }
            }
        }
        self.numberOfInstructions -= 1; // END_ no se interpreta
    }

    /// Las instrucciones por la consola (Melder_casual), con «Debug: "no", 17».
    fn Formula_print(&self, f: &[Instruccion]) {
        for (i, x) in f.iter().enumerate().skip(1) {
            let n = NOMBRES[x.symbol as usize];
            let resto = match x.symbol {
                NUMBER_ => format!(" {}", ftoa::double(x.number())),
                GOTO_ | IFFALSE_ | IFTRUE_ | LABEL_ | INCREMENT_GREATER_GOTO_ => format!(" {}", x.label()),
                NUMERIC_VARIABLE_ => { let v = x.variable(); let v = v.borrow(); format!(" {} {}", v.string, ftoa::double(v.numericValue)) }
                STRING_VARIABLE_ => { let v = x.variable(); let v = v.borrow(); format!(" {} {}", v.string, v.stringValue) }
                STRING_ | VARIABLE_NAME_ | INDEXED_NUMERIC_VARIABLE_ | INDEXED_STRING_VARIABLE_ | CALL_ => format!(" {}", x.string()),
                MATRIX_ | MATRIX_STR_ | MATRIX1_ | MATRIX1_STR_ | MATRIX2_ | MATRIX2_STR_ | ROW_STR_ | COL_STR_ => match &x.content {
                    Contenido::Objeto(o) => self.anfitrion.objetos().iter().find(|e| Rc::ptr_eq(&e.objeto, o))
                        .map_or_else(String::new, |e| format!(" {} {}", o.borrow().class_info().name, e.nombre)),
                    _ => String::new(),
                },
                _ => String::new(),
            };
            eprintln!("{i} {n}{resto}");
            if x.symbol == END_ { break; }
        }
    }

    pub fn Formula_compile(&mut self, interpreter: Option<&crate::IntRef>, data: Option<Obj>, expression: &str, expressionType: i32, optimize: bool) -> R<()> {
        self.theInterpreter = Some(match interpreter {
            Some(i) => i.clone(),
            None => {
                let local = match &self.theLocalInterpreter { Some(l) => l.clone(), None => self.crea_interprete(None, None)? };
                local.borrow_mut().variablesMap.clear();
                self.theLocalInterpreter = Some(local.clone());
                local
            }
        });
        self.theSource = data;
        self.theExpression = expression.chars().take_while(|&c| c != '\0').collect();
        let l = self.theLevel;
        self.theExpressionType[l] = expressionType;
        self.theOptimize = optimize;
        let depura = crate::gsl_fdistinv::MELDER_DEBUG.get() == 17;
        self.Formula_lexan()?;
        if depura { self.Formula_print(&self.lexan); }
        self.Formula_parseExpression()?;
        if depura { self.Formula_print(&self.parse); }
        if self.theOptimize {
            self.Formula_optimizeFlow();
            if depura { self.Formula_print(&self.parse); }
            self.Formula_evaluateConstants()?;
            if depura { self.Formula_print(&self.parse); }
        }
        self.Formula_removeLabels();
        if depura { self.Formula_print(&self.parse); }
        Ok(())
    }
}
