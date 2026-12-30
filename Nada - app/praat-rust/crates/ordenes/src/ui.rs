// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Ui.cpp (Paul Boersma): comprobar los argumentos de una orden según su formulario, y los colores de melder_colour.cpp.
use crate::registro::{registro, Campo, Funcion, Tipo::*};
use praat_interprete::{ejecucion::Stackel, IntRef, Praat, MAT};
use praat_melder::{abcio::equal_first_insensitive, ftoa::{self, double}, throw, Context, R};
use praat_numeros::{num::Melder_iround, strvec::splitByWhitespace_STRVEC, vec::{splitByWhitespaceWithRanges_INTVEC, splitByWhitespace_VEC}};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color { pub red: f64, pub green: f64, pub blue: f64, pub transparency: f64 }
const fn rgb(red: f64, green: f64, blue: f64) -> Color { Color { red, green, blue, transparency: 0.0 } }
fn recorta(x: f64) -> f64 { if x > 0.0 { if x < 1.0 { x } else { 1.0 } } else if x.is_nan() { x } else { 0.0 } }
pub const NEGRO: Color = rgb(0.0, 0.0, 0.0);
const COLORES: &[(&str, Color)] = &[
    ("black", NEGRO), ("white", rgb(1.0, 1.0, 1.0)), ("red", rgb(0.865, 0.034, 0.026)), ("green", rgb(0.0, 0.5, 0.069)), ("blue", rgb(0.0, 0.0, 0.828)),
    ("cyan", rgb(0.009, 0.669, 0.918)), ("magenta", rgb(0.949, 0.033, 0.519)), ("yellow", rgb(0.984, 0.951, 0.020)), ("maroon", rgb(0.5, 0.0, 0.0)), ("lime", rgb(0.0, 1.0, 0.0)),
    ("navy", rgb(0.0, 0.0, 0.5)), ("teal", rgb(0.0, 0.5, 0.5)), ("purple", rgb(0.5, 0.0, 0.5)), ("olive", rgb(0.5, 0.5, 0.0)), ("silver", rgb(0.75, 0.75, 0.75)), ("grey", rgb(0.5, 0.5, 0.5)),
    ("gray", rgb(0.5, 0.5, 0.5)), ("pink", rgb(1.0, 0.75, 0.75)),   // MelderColour_namePrettyOrNull no conoce «pink»
];
impl Color {
    pub fn gris(x: f64) -> Self { let x = recorta(x); rgb(x, x, x) }
    /// MelderColour_fromColourNameOrRGBString; `None` si el nombre no existe.
    pub fn de_texto(s: &str) -> Option<Self> {
        let p = s.trim_start();
        if let Some(q) = p.strip_prefix('{') {
            let r = recorta(ftoa::atof(q));
            if r.is_nan() { return None }
            let Some((_, q)) = q.split_once(',') else { return Some(rgb(r, r, r)) };
            let g = recorta(ftoa::atof(q));
            let Some((_, q)) = q.split_once(',') else { return Some(rgb(r, g, 0.5)) };
            return Some(rgb(r, g, recorta(ftoa::atof(q))));
        }
        COLORES.iter().find(|c| p.to_lowercase() == c.0).map(|c| c.1)
    }
    pub fn de_vector(v: &[f64]) -> Self {
        let c = |i: usize| recorta(v[i]);
        match v.len() { 0 => rgb(0.5, 0.5, 0.5), 1 => Self::gris(v[0]), 2 => rgb(c(0), c(1), 0.0), n => Color { transparency: if n >= 4 { c(3) } else { 0.0 }, ..rgb(c(0), c(1), c(2)) } }
    }
    /// MelderColour_name
    pub fn nombre(&self) -> String {
        match COLORES[..16].iter().find(|c| (c.1.red, c.1.green, c.1.blue) == (self.red, self.green, self.blue)) {
            Some(c) => c.0.into(), None => format!("{{{},{},{}}}", ftoa::fixed(self.red, 6), ftoa::fixed(self.green, 6), ftoa::fixed(self.blue, 6)),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Valor { Real(f64), Entero(i64), Texto(String), Logico(bool), Vector(Rc<Vec<f64>>), Enteros(Vec<i64>), Matriz(Rc<MAT>), Textos(Rc<Vec<String>>), Color(Color), Opcion(i64, String) }
use Valor as V;
/// Los valores ya comprobados, con el nombre de la variable de C++.
#[derive(Default)]
pub struct Args { pub funcion: &'static str, pub v: Vec<(&'static str, Valor)> }
macro_rules! saca { ($($f:ident $t:ty: $p:pat => $e:expr;)*) => { $(pub fn $f(&self, n: &str) -> $t { match self.busca(n) { $p => $e, x => panic!("{}: el argumento {n} es {x:?}", self.funcion) } })* } }
impl Args {
    fn busca(&self, n: &str) -> &Valor { self.v.iter().find(|x| x.0 == n || x.0.split_whitespace().any(|y| y == n)).map(|x| &x.1).unwrap_or_else(|| panic!("{}: no hay argumento {n}", self.funcion)) }
    saca! { r f64: V::Real(x) => *x; i i64: V::Entero(x) | V::Opcion(x, _) => *x; s &str: V::Texto(x) | V::Opcion(_, x) => x; b bool: V::Logico(x) => *x; v &[f64]: V::Vector(x) => x;
        iv &[i64]: V::Enteros(x) => x; m &MAT: V::Matriz(x) => x; t &[String]: V::Textos(x) => x; c Color: V::Color(x) => *x; }
}

fn opciones(k: &Campo) -> R<Vec<String>> {
    let Some(e) = &k.opciones_de else { return Ok(k.opciones.clone()) };
    crate::anfitrion::lista_de(e)
}
/// Elige una opción: igual, o igual salvo la mayúscula inicial. La última que valga.
fn elige(s: &str, o: &[String]) -> i64 {
    o.iter().rposition(|x| x == s).or_else(|| o.iter().rposition(|x| equal_first_insensitive(s, x))).map_or(0, |i| i as i64 + 1)
}
/// Enumeración: la primera que valga, en el orden de los *_enums.h; tabulador y salto de línea son DEFAULT y MAX.
fn elige_enum(s: &str, nombre: &str) -> Option<i64> {
    let e = &registro().enumeraciones[nombre];
    e.valores.iter().find(|v| equal_first_insensitive(s, &v.1)).map(|v| v.0).or_else(|| match s { "\t" => Some(e.omision), "\n" => e.valores.iter().map(|v| v.0).max(), _ => None })
}
fn comprueba_vector(k: &Campo, v: &[f64]) -> R<()> {
    if k.tipo == PositiveVector { if let Some(i) = v.iter().position(|x| *x <= 0.0) { return throw(format!("Element {} of vector “{}” is {} but should be greater than 0.0.", i + 1, k.nombre, double(v[i]))); } }
    Ok(())
}
fn comprueba_enteros(k: &Campo, v: &[i64]) -> R<()> {
    let min = match k.tipo { Natural0Vector => 0, Natural1Vector => 1, _ => return Ok(()) };
    match v.iter().position(|x| *x < min) { Some(i) => throw(format!("Element {} of vector “{}” is {} but should be greater than {}0.", i + 1, k.nombre, v[i], if min == 0 { "or equal to " } else { "" })), None => Ok(()) }
}

/// UiField_argToValue
fn valor_de_argumento(k: &Campo, a: &Stackel) -> R<Valor> {
    let n = &k.nombre;
    let que = |debe: &str| throw(format!("Argument “{n}” should be {debe}, not {}.", a.whichText()));
    Ok(match k.tipo {
        Real | RealOrUndefined | Nonnegative | Positive => {
            let Stackel::Numero(x) = *a else { return que("a number") };
            if x.is_nan() && k.tipo != RealOrUndefined { return throw(format!("Argument “{n}” has the value “undefined”.")); }
            if k.tipo == Nonnegative && x < 0.0 { return throw(format!("Argument “{n}” must be greater than or equal to 0.0.")); }
            if k.tipo == Positive && x <= 0.0 { return throw(format!("Argument “{n}” must be greater than 0.0.")); }
            V::Real(x)
        }
        Integer | Natural0 | Natural1 | Channel => match a {
            Stackel::Texto(s) if k.tipo == Channel => V::Entero(match s.as_str() {
                "All" | "Average" => 0, "Left" | "Mono" => 1, "Right" | "Stereo" => 2,
                _ => return throw(format!("Channel argument “{n}” can only be a number or one of the strings “All”, “Average”, “Left”, “Right”, “Mono” or “Stereo”.")),
            }),
            Stackel::Numero(x) => {
                let i = Melder_iround(*x)?;
                if i as f64 != *x { return throw(format!("Argument “{n}” should be a whole number.")); }
                if k.tipo == Natural0 && i < 0 { return throw(format!("Argument “{n}” should be a nonnegative whole number.")); }
                if k.tipo == Natural1 && i < 1 { return throw(format!("Argument “{n}” should be a positive whole number.")); }
                V::Entero(i)
            }
            _ => return que("a number"),
        },
        Word | Sentence | Text | Formula | Infile | Outfile | Folder => { let Stackel::Texto(s) = a else { return que("a string") }; V::Texto(s.clone()) }
        RealVector | PositiveVector => {
            let v = match a { Stackel::Texto(s) => Rc::new(splitByWhitespace_VEC(s)), Stackel::Vector(v) => v.clone(), _ => return que("a numeric vector") };
            comprueba_vector(k, &v)?;
            V::Vector(v)
        }
        IntegerVector | Natural0Vector | Natural1Vector => {
            let v = match a {
                Stackel::Texto(s) => splitByWhitespaceWithRanges_INTVEC(s)?,
                Stackel::Vector(v) => {
                    let mut r = Vec::with_capacity(v.len());
                    for (i, x) in v.iter().enumerate() {
                        let y = Melder_iround(*x)?;
                        if y as f64 != *x { return throw(format!("Element {} of vector “{n}” is {} but should be a whole number.", i + 1, double(*x))); }
                        r.push(y);
                    }
                    r
                }
                _ => return que("a numeric vector"),
            };
            comprueba_enteros(k, &v)?;
            V::Enteros(v)
        }
        RealMatrix => { let Stackel::Matriz(m) = a else { return que("a numeric matrix") }; V::Matriz(m.clone()) }
        StringArray => match a { Stackel::Texto(s) => V::Textos(Rc::new(splitByWhitespace_STRVEC(s))), Stackel::Textos(v) => V::Textos(v.clone()), _ => return que("a string array") },
        Boolean => match a {
            Stackel::Texto(s) => V::Logico(match s.as_str() { "no" | "off" => false, "yes" | "on" => true, _ => return throw(format!("Boolean argument “{n}” can only be a number or one of the strings “yes” or “no”.")) }),
            Stackel::Numero(x) => V::Logico(*x != 0.0),
            _ => return throw(format!("Boolean argument “{n}” should be a number (0 or 1), not {}.", a.whichText())),
        },
        Choice => {
            let Stackel::Texto(s) = a else { return throw(format!("Option argument “{n}” should be a string, not {}.", a.whichText())) };
            match opcion(k, s)? { Some(v) => v, None if k.texto => V::Opcion(0, s.clone()), None => return throw(format!("Option argument “{n}” cannot have the value “{s}”.")) }
        }
        List => {
            let Stackel::Texto(s) = a else { return throw(format!("List argument “{n}” should be a string, not {}.", a.whichText())) };
            de_lista(k, s)?
        }
        Colour => V::Color(match a {
            Stackel::Numero(x) => {
                if *x < 0.0 || *x > 1.0 { return throw(format!("Grey colour argument “{n}” has to lie between 0.0 and 1.0.")); }
                rgb(*x, *x, *x)
            }
            Stackel::Texto(s) => match Color::de_texto(s) { Some(c) => c, None => return throw(format!("Cannot compute a colour from “{s}”.")) },
            Stackel::Vector(v) => Color::de_vector(v),
            _ => return throw(format!("Colour argument “{n}” should be a string or number or numeric vector, not {}.", a.whichText())),
        }),
    })
}
fn opcion(k: &Campo, s: &str) -> R<Option<Valor>> {
    if let Some(e) = &k.enumeracion {
        return Ok(elige_enum(s, e).map(|v| V::Opcion(v, registro().enumeraciones[e].texto(v).into())));
    }
    let o = opciones(k)?;
    let i = elige(s, &o);
    Ok((i > 0).then(|| V::Opcion(i - k.resta, o[i as usize - 1].clone())))
}
fn de_lista(k: &Campo, s: &str) -> R<Valor> {
    let o = opciones(k)?;
    match o.iter().position(|x| x == s) {
        Some(i) => Ok(V::Opcion(i as i64 + 1, s.into())), None if k.fuera_de_lista => Ok(V::Opcion(0, s.into())),
        None => throw(format!("List argument “{}” cannot have the value “{s}”.", k.nombre)),
    }
}

/// UiForm_call
pub fn UiForm_call(f: &'static Funcion, args: &[Stackel]) -> R<Args> {
    let mut v = vec![];
    for (i, k) in f.campos.iter().enumerate() {
        let Some(a) = args.get(i) else { return throw(format!("Command requires more than the given {} arguments: argument “{}” not given.", args.len(), k.nombre)) };
        v.push((k.variable.as_str(), valor_de_argumento(k, a)?));
    }
    if v.len() < args.len() { return throw(format!("Command requires only {} arguments, not the {} given.", v.len(), args.len())); }
    Ok(Args { funcion: &f.nombre, v })
}

/// UiField_stringToValue: la sintaxis antigua, con puntos suspensivos.
fn valor_de_texto(p: &mut Praat, i: &IntRef, k: &Campo, s: &str) -> R<Valor> {
    let n = &k.nombre;
    let vacio = || if s.trim_matches([' ', '\t']).is_empty() { throw(format!("Argument “{n}” empty.")) } else { Ok(()) };
    Ok(match k.tipo {
        Real | RealOrUndefined | Nonnegative | Positive => {
            vacio()?;
            let x = p.Interpreter_numericExpression(i, s)?;
            if x.is_nan() && k.tipo != RealOrUndefined { return throw(format!("“{n}” has the value “undefined”.")); }
            if k.tipo == Nonnegative && x < 0.0 { return throw(format!("“{n}” must be greater than or equal to 0.0.")); }
            if k.tipo == Positive && x <= 0.0 { return throw(format!("“{n}” must be greater than 0.0.")); }
            V::Real(x)
        }
        Integer | Natural0 | Natural1 | Channel => {
            vacio()?;
            let x = match s { "All" | "Average" if k.tipo == Channel => 0, "Left" | "Mono" if k.tipo == Channel => 1, "Right" | "Stereo" if k.tipo == Channel => 2, _ => Melder_iround(p.Interpreter_numericExpression(i, s)?)? };
            if k.tipo == Natural0 && x < 0 { return throw(format!("“{n}” should be a nonnegative whole number.")); }
            if k.tipo == Natural1 && x < 1 { return throw(format!("“{n}” should be a positive whole number.")); }
            V::Entero(x)
        }
        Word | Sentence | Text | Formula | Infile | Outfile | Folder => V::Texto(s.into()),
        RealVector | PositiveVector => { let v = splitByWhitespace_VEC(s); comprueba_vector(k, &v)?; V::Vector(Rc::new(v)) }
        IntegerVector | Natural0Vector | Natural1Vector => { let v = splitByWhitespaceWithRanges_INTVEC(s)?; comprueba_enteros(k, &v)?; V::Enteros(v) }
        StringArray => V::Textos(Rc::new(splitByWhitespace_STRVEC(s))),
        Boolean => { if s.is_empty() { return throw("Empty argument for toggle button."); } V::Logico(s.starts_with(['1', 'y', 'Y', 't', 'T'])) }
        Choice => match opcion(k, s)? { Some(v) => v, None => return throw(format!("Field “{n}” must not have the value “{s}”.")) },
        List => de_lista(k, s)?,
        Colour => V::Color(match Color::de_texto(s) {
            Some(c) => c,
            None => match p.Interpreter_numericExpression(i, s) { Ok(x) => Color::gris(x), Err(_) => return throw(format!("Cannot compute a colour from “{s}”.")) },
        }),
        RealMatrix => return throw("Unknown field type 26."),
    })
}
/// UiForm_parseString
pub fn UiForm_parseString(p: &mut Praat, i: &IntRef, f: &'static Funcion, arguments: &str) -> R<Args> {
    let mut v = vec![];
    let a: Vec<char> = arguments.chars().collect();
    let mut q = 0;
    let blanco = |c: char| praat_interprete::kar::Melder_isHorizontalOrVerticalSpace(c);
    for (j, k) in f.campos.iter().enumerate() {
        while q < a.len() && blanco(a[q]) { q += 1; }
        let s: String = if j + 1 == f.campos.len() { a[q..].iter().collect() } else if a.get(q) == Some(&'"') {
            q += 1;
            let mut s = String::new();
            loop {
                match a.get(q) {
                    None => return throw("Missing matching quote."),
                    Some('"') => { q += 1; if a.get(q) != Some(&'"') { break; } s.push('"'); q += 1; }
                    Some(c) => { s.push(*c); q += 1; }
                }
            }
            s
        } else { let d = q; while q < a.len() && !matches!(a[q], ' ' | '\t') { q += 1; } a[d..q].iter().collect() };
        v.push((k.variable.as_str(), valor_de_texto(p, i, k, &s).context(|| format!("Don't understand contents of field “{}”.", k.nombre))?));
    }
    Ok(Args { funcion: &f.nombre, v })
}
