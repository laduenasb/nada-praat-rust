// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Interpreter.cpp y Interpreter.h (Paul Boersma): formularios, variables, procedimientos y ejecución línea a línea.
//! Sin ventanas no hay pausas que detengan y reanuden el guion: isHalted, isInSecondPass y compañía no se traducen.
use crate::{directorio_personal, ejecucion::{d, req, Stackel}, formula::*, kar::*, normaliza, puente, IntRef, Melder_iround, Praat, MAT};
use praat_melder::{ftoa, throw, MelderError, R};
use praat_objetos::{clases::Matrix, thing::Data};
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};

/// Melder_preferencesFolder (la fija Melder_setPreferencesFolder; si no, la de Praat 7);
/// PRAAT_PREFERENCIAS la cambia, para las pruebas.
pub fn carpeta_de_preferencias() -> String {
    use praat_melder::files::{Melder_preferencesFolder, Melder_preferencesFolder7};
    std::env::var("PRAAT_PREFERENCIAS").ok().or_else(|| Some(Melder_preferencesFolder()).filter(|p| !p.is_empty())).unwrap_or_else(|| Melder_preferencesFolder7().unwrap_or_default())
}
pub const MAX_CALL_DEPTH: usize = 50;
const MAX_PARAMETER_LENGTH: usize = 99;
const MAX_LABEL_LENGTH: usize = 99;
const MAX_FORMAT_LENGTH: usize = 39;
const MAXIMUM_LEVELS: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Tipo {
    WORD = 1, SENTENCE, TEXT, INFILE, OUTFILE, FOLDER, REAL, NONNEGATIVE, POSITIVE, INTEGER, NATURAL0, NATURAL1, BOOLEAN,
    REALVECTOR, NONNEGATIVEVECTOR, POSITIVEVECTOR, INTEGERVECTOR, NATURAL0VECTOR, NATURAL1VECTOR, REALMATRIX, CHOICE, OPTIONMENU,
    BUTTON, OPTION, HEADING, COMMENT, CAPTION,
}
use Tipo::*;
/// En el orden en que las prueba el original; natural0vector da NATURAL1VECTOR, como allí.
const TIPOS: &[(&str, Tipo)] = &[
    ("word", WORD), ("sentence", SENTENCE), ("infile", INFILE), ("outfile", OUTFILE), ("folder", FOLDER), ("text", TEXT), ("real", REAL), ("nonnegative", NONNEGATIVE), ("positive", POSITIVE),
    ("integer", INTEGER), ("natural0", NATURAL0), ("natural1", NATURAL1), ("natural", NATURAL1), ("boolean", BOOLEAN), ("realvector", REALVECTOR), ("nonnegativevector", NONNEGATIVEVECTOR),
    ("positivevector", POSITIVEVECTOR), ("integervector", INTEGERVECTOR), ("natural0vector", NATURAL1VECTOR), ("natural1vector", NATURAL1VECTOR), ("naturalvector", NATURAL1VECTOR),
    ("realmatrix", REALMATRIX), ("choice", CHOICE), ("optionmenu", OPTIONMENU), ("button", BUTTON), ("option", OPTION), ("comment", COMMENT),
];
impl Tipo { fn es_vector(self) -> bool { (REALVECTOR..=NATURAL1VECTOR).contains(&self) } }

/// Un campo del formulario. Los rótulos de botones y opciones van en `argumento`.
#[derive(Clone, Debug)]
pub struct Parametro { pub tipo: Tipo, pub nombre: String, pub argumento: String, pub eleccion: String, pub formato: String, pub lineas: i64 }

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ReturnType { #[default] VOID_, OBJECT_, REAL_, INTEGER_, BOOLEAN_, STRING_, REALVECTOR_, INTEGERVECTOR_, REALMATRIX_, STRINGARRAY_ }
use ReturnType::*;
/// La orden tal como la deja praat_executeCommand, que la corta tras «:» o «...» al separar los argumentos.
fn cortada(command: &str) -> &str {
    let mut ini = 0;
    while let Some(p) = ["nowarn ", "noprogress ", "nocheck ", "asynchronous "].iter().find(|p| command[ini..].starts_with(**p)) { ini += p.len(); }
    if !command[ini..].starts_with(Melder_isUpperCaseLetter) { return command; }
    let puntos = command[ini..].find("...").map(|i| ini + i + 3);
    let dos = command[ini..].find(':').map(|i| ini + i + 1);
    &command[..puntos.into_iter().chain(dos).min().unwrap_or(command.len())]
}
fn ReturnType_errorMessage(t: ReturnType, command: &str) -> String {
    let command = cortada(command);
    format!("The command \"{command}\" {}", match t {
        VOID_ => "does not return anything", OBJECT_ => "returns an object", REAL_ | INTEGER_ => "returns a number or a string", STRING_ => "returns a string",
        REALVECTOR_ | INTEGERVECTOR_ => "returns a vector", REALMATRIX_ => "returns a matrix", STRINGARRAY_ => "returns a string array", BOOLEAN_ => "has an unknown return type",
    })
}

#[derive(Debug, Default)]
pub struct InterpreterVariable { pub string: String, pub numericValue: f64, pub stringValue: String, pub numericVectorValue: Rc<Vec<f64>>, pub numericMatrixValue: Rc<MAT>, pub stringArrayValue: Rc<Vec<String>> }
impl InterpreterVariable {
    fn create(key: &str) -> R<Self> {
        let e = match key {
            "e" => "You cannot use “e” as the name of a variable (e is the constant 2.71...).",
            "pi" => "You cannot use “pi” as the name of a variable (pi is the constant 3.14...).",
            "undefined" => "You cannot use “undefined” as the name of a variable.",
            "stopwatch" => "You cannot use “stopwatch” as the name of a variable.",
            _ => return Ok(Self { string: key.into(), ..Default::default() }),
        };
        throw(format!("{e}\nInterpreter variable not created."))
    }
    fn es_texto(&self) -> bool { self.string.split('[').next().unwrap_or("").ends_with('$') }
}

/// Un guion conocido y si se confía en él.
#[derive(Debug)]
pub struct Script { pub ruta: String, pub confiado: Cell<bool> }

#[derive(Debug, Default)]
pub struct Interpreter {
    pub(crate) editor_de_origen: Option<usize>,
    pub(crate) editor_dinamico: Option<usize>,
    pub workingDirectory: String,
    pub script: Option<Rc<Script>>,
    pub dialogTitle: String,
    pub parametros: Vec<Parametro>,
    pub variablesMap: HashMap<String, VarRef>,
    pub returnType: ReturnType,
    pub returnedRealVector: Vec<f64>,
    pub returnedRealMatrix: MAT,
    pub returnedStringArray: Vec<String>,
    procedureStackNames: Vec<String>,
    callDepth: usize,
    pub(crate) lineNumber: usize,
    lines: Rc<Vec<Vec<char>>>,
    callStack: Vec<usize>,
    pub running: bool,
    pub(crate) stopped: bool,
    /// Detenido por una pausa, y vuelto a poner en marcha tras ella (pausa.rs).
    pub(crate) isHalted: bool,
    pub(crate) isInSecondPass: bool,
    labels: Vec<(String, usize)>,
    fromif: bool,
    fromendfor: bool,
    assertErrorLineNumber: usize,
    assertErrorString: String,
}

/// Carácter i, o '\0' pasado el final.
pub fn at(s: &[char], i: usize) -> char { s.get(i).copied().unwrap_or('\0') }
fn inicia(s: &[char], p: &str) -> bool { inicia_en(s, 0, p) }
fn inicia_en(s: &[char], i: usize, p: &str) -> bool { p.chars().enumerate().all(|(k, c)| at(s, i + k) == c) }
/// La línea es la palabra sola, o seguida de espacio o «;».
fn es(s: &[char], p: &str) -> bool { inicia(s, p) && (!Melder_staysWithinInk(at(s, p.len())) || at(s, p.len()) == ';') }
/// Hay algo escrito tras la palabra que no es un comentario.
fn sobra(s: &[char], n: usize) -> bool { let p = salta(s, n); p < s.len() && s[p] != ';' }
fn salta(s: &[char], mut p: usize) -> usize { while p < s.len() && Melder_isHorizontalSpace(s[p]) { p += 1; } p }
fn t(s: &[char], a: usize, b: usize) -> String { let b = b.min(s.len()); s[a.min(b)..b].iter().collect() }
fn resto(s: &[char], a: usize) -> String { t(s, a, s.len()) }
/// Busca `p` y da su posición en caracteres.
fn halla(s: &[char], p: &str) -> Option<usize> { (0..s.len()).find(|&i| inicia_en(s, i, p)) }
fn recorta(s: &str, n: usize) -> String { s.chars().take(n).collect() }

fn isCommand(p: &[char]) -> bool {
    if inicia(p, "nowarn ") || inicia(p, "noprogress ") || inicia(p, "nocheck ") || inicia(p, "demo ") { return true; }
    if !Melder_isUpperCaseLetter(at(p, 0)) { return false; }
    let mut i = 0;
    while Melder_isAlphanumeric(at(p, i)) { i += 1; }
    at(p, i) != '_' // con guion bajo es el nombre de un objeto: una fórmula
}
fn asignacion(s: &[char], p: usize) -> Option<(i32, usize)> {
    let igual = at(s, p + 1) == '=';
    match at(s, p) { '=' => Some((0, 1)), '+' if igual => Some((1, 2)), '-' if igual => Some((2, 2)), '*' if igual => Some((3, 2)), '/' if igual => Some((4, 2)), _ => None }
}
fn opera(x: &mut f64, op: i32, y: f64) { match op { 0 => *x = y, 1 => *x += y, 2 => *x -= y, 3 => *x *= y, _ => *x /= y } }
/// parameterMatchesLabel (en Praat no la llama nadie): el nombre coincide con el rótulo, o el rótulo
/// sigue con un paréntesis, quizá tras un espacio («Pitch ceiling» y «Pitch ceiling (Hz)»).
#[allow(dead_code)]
fn parameterMatchesLabel(parameter: &str, label: &str) -> bool {
    label.strip_prefix(parameter).is_some_and(|r| r.is_empty() || r.starts_with('(') || r.starts_with(" ("))
}
fn booleano(s: &str) -> Option<&'static str> { match s { "1" | "yes" | "on" | "Yes" | "On" | "YES" | "ON" => Some("1"), "0" | "no" | "off" | "No" | "Off" | "NO" | "OFF" => Some("0"), _ => None } }

impl Interpreter {
    fn completo(&self, key: &str) -> String { if key.starts_with('.') { format!("{}{key}", self.procedureStackNames.get(self.callDepth).map_or("", |s| s)) } else { key.into() } }
    pub fn hasVariable(&self, key: &str) -> Option<VarRef> { if key.starts_with('.') { self.variablesMap.get(&self.completo(key)).cloned() } else { self.variablesMap.get(key).cloned() } }
    pub fn lookUpVariable(&mut self, key: &str) -> R<VarRef> {
        let key = self.completo(key);
        if let Some(v) = self.variablesMap.get(&key) { return Ok(v.clone()); }
        let v = Rc::new(RefCell::new(InterpreterVariable::create(&key)?));
        self.variablesMap.insert(key, v.clone());
        Ok(v)
    }
    fn nueva(&mut self, key: &str, f: impl FnOnce(&mut InterpreterVariable)) -> R<()> {
        let mut v = InterpreterVariable::create(key)?;
        f(&mut v);
        self.variablesMap.insert(key.into(), Rc::new(RefCell::new(v)));
        Ok(())
    }
    pub fn addNumericVariable(&mut self, key: &str, x: f64) -> R<()> { self.nueva(key, |v| v.numericValue = x) }
    pub fn addStringVariable(&mut self, key: &str, x: &str) -> R<()> { self.nueva(key, |v| v.stringValue = x.into()) }

    /// Interpreter_readParameters: busca el formulario del guion y lee sus campos. Los mensajes citan la línea hasta donde se entendió.
    pub fn Interpreter_readParameters(&mut self, text: &[char]) -> R<usize> {
        self.dialogTitle.clear();
        self.parametros.clear();
        let cuaderno = at(text, 0) == '"';
        let fin_de_linea = |mut p: usize| { while !Melder_isEndOfLine(at(text, p)) { p += 1; } p };
        let es_form = |p: usize| inicia_en(text, p, "form") && (at(text, p + 4) == ':' || Melder_isEndOfInk(at(text, p + 4)));
        let (mut p, mut llaves, mut form) = (0, 0, None);
        loop {
            if cuaderno {
                if at(text, p) == '{' { req!(llaves <= 0, "Opening brace within a code chunk. Don't know how to look for a `form`."); llaves += 1; }
                else if at(text, p) == '}' { req!(llaves > 0, "Closing brace outside a code chunk. Don't know how to look for a `form`."); llaves -= 1; }
            }
            if !cuaderno || llaves > 0 { p = salta(text, p); if es_form(p) { form = Some(p); break; } }
            p = fin_de_linea(p);
            if p >= text.len() { break; }
            p += 1;
        }
        let Some(form) = form else { return Ok(0) };
        let colon = at(text, form + 4) == ':';
        let titulo = salta(text, form + if colon { 5 } else { 4 });
        let mut endOfLine = fin_de_linea(titulo);
        req!(endOfLine < text.len(), "Unfinished form (only a “form” line).");
        // Texto entre comillas a partir de p (tras la primera): las comillas dobles internas se pierden, como en el original.
        let entrecomillado = |mut p: usize, fin: usize| { let mut s = String::new(); while p < fin { if text[p] == '"' { if at(text, p + 1) == '"' { p += 2; continue; } break; } s.push(text[p]); p += 1; } (s, p) };
        if colon {
            req!(at(text, titulo) == '"', "The title of a form should start with a double quote character (\").");
            let (s, p) = entrecomillado(titulo + 1, endOfLine);
            req!(at(text, p) == '"', "Missing closing quote character in the title of the form.");
            let p = salta(text, p + 1);
            req!(Melder_isEndOfLine(at(text, p)) || at(text, p) == ';', "Stray characters after closing quote in form title.");
            self.dialogTitle = s;
        } else { self.dialogTitle = t(text, titulo, endOfLine); }
        let mut npar = 0;
        loop {
            let mut inicio = salta(text, endOfLine + 1);
            while matches!(at(text, inicio), '#' | ';' | '!') || Melder_isEndOfLine(at(text, inicio)) {
                endOfLine = fin_de_linea(inicio);
                req!(endOfLine < text.len(), "Unfinished form (missing “endform”).");
                inicio = salta(text, endOfLine + 1);
            }
            endOfLine = fin_de_linea(inicio);
            if inicia_en(text, inicio, "endform") && Melder_isEndOfInk(at(text, inicio + 7)) { return Ok(npar); }
            let Some(&(palabra, tipo)) = TIPOS.iter().find(|(s, _)| inicia_en(text, inicio, s) && { let c = at(text, inicio + s.len()); c == ':' || Melder_isEndOfInk(c) }) else {
                return throw(format!("Unknown parameter type inside form:\n“{}”.", t(text, inicio, endOfLine)));
            };
            let hasColon = at(text, inicio + palabra.len()) == ':';
            let mut p = inicio + palabra.len() + hasColon as usize;
            // «hasta p inclusive»: el original corta ahí la línea para el mensaje.
            let mal = |m: &str, p: usize| throw::<()>(format!("{m}:\n{}", t(text, inicio, p + 1)));
            let digito = |p: usize| at(text, p).is_ascii_digit();
            let mut campo = Parametro { tipo, nombre: String::new(), argumento: String::new(), eleccion: String::new(), formato: String::new(), lineas: 0 };
            if tipo <= OPTIONMENU {
                p = salta(text, p);
                req!(!Melder_isEndOfLine(at(text, p)), "Missing parameter:\n“{}”.", t(text, inicio, p));
                if hasColon {
                    if digito(p) {
                        req!(matches!(tipo, TEXT | INFILE | OUTFILE | FOLDER) || tipo.es_vector(), "Only “text”, “infile”, “outfile”, “folder” and vector and matrix types support setting the number of lines in a form.");
                        campo.lineas = ftoa::atoi(&t(text, p, endOfLine));
                        while digito(p) { p += 1; }
                        p = salta(text, p);
                        if at(text, p) != ',' { mal("Missing comma after number of lines", p)?; }
                        p = salta(text, p + 1);
                    }
                    if at(text, p) != '"' { mal("Missing opening quote for parameter name in form field", p)?; }
                    (campo.nombre, p) = entrecomillado(p + 1, endOfLine);
                    if at(text, p) != '"' { mal("Missing closing quote character in parameter name", p)?; }
                    p = salta(text, p + 1);
                    if at(text, p) != ',' { mal("Missing comma after parameter name", p)?; }
                    p += 1;
                } else { while Melder_staysWithinInk(at(text, p)) { campo.nombre.push(text[p]); p += 1; } }
                campo.nombre = recorta(&campo.nombre, MAX_PARAMETER_LENGTH);
                npar += 1;
            }
            p = salta(text, p);
            if tipo.es_vector() {
                req!(hasColon, "Vector fields in forms are available only if immediately followed by a colon:\n{}", t(text, inicio, p));
                req!(!Melder_isEndOfLine(at(text, p)), "Missing format:\n“{}”.", t(text, inicio, p));
                if at(text, p) != '"' { mal("Missing opening quote for vector format", p)?; }
                (campo.formato, p) = entrecomillado(p + 1, endOfLine);
                if at(text, p) != '"' { mal("Missing closing quote for vector format", p)?; }
                p = salta(text, p + 1);
                if at(text, p) != ',' { mal("Missing comma after vector format", p)?; }
                p = salta(text, p + 1);
                campo.formato = recorta(&campo.formato, MAX_FORMAT_LENGTH);
            }
            if hasColon {
                let numerico = matches!(tipo, CHOICE | OPTIONMENU | BOOLEAN);
                if digito(p) {
                    if !numerico { mal("Only “choice”, “optionmenu” and “boolean” fields can take a number", p)?; }
                    let v = ftoa::atoi(&t(text, p, endOfLine));
                    campo.argumento = if tipo == BOOLEAN { (v != 0) as i32 as i64 } else { v }.to_string();
                    while digito(p) { p += 1; }
                } else {
                    if at(text, p) != '"' { mal("Missing opening quote after comma in form field", p)?; }
                    if matches!(tipo, CHOICE | OPTIONMENU) { mal("A “choice” field can take only a number, not a string", p)?; }
                    (campo.argumento, p) = entrecomillado(p + 1, endOfLine);
                    if at(text, p) != '"' { mal("Missing closing quote character in default argument", p)?; }
                    p += 1;
                }
                p = salta(text, p);
                if !Melder_isEndOfLine(at(text, p)) && at(text, p) != ';' { return throw(format!("Stray characters after default argument in form title:\n{}", resto(text, inicio))); }
            } else { campo.argumento = t(text, p, endOfLine); }
            self.parametros.push(campo);
            req!(endOfLine < text.len(), "Unfinished form (missing “endform”).");
        }
    }
    /// Cuántos campos, sin contar los últimos si no tienen nombre (botones, comentarios); y nombres de variable a partir de los rótulos.
    fn prepara_nombres(&mut self) -> usize {
        let mut size = self.parametros.len();
        while size >= 1 && self.parametros[size - 1].nombre.is_empty() { size -= 1; }
        for c in &mut self.parametros[..size] {
            let mut n: String = c.nombre.chars().map(|k| if Melder_isHorizontalSpace(k) { '_' } else { k }).collect();
            if let Some(i) = n.find('(') { n.truncate(i); if n.ends_with('_') { n.pop(); } }
            if n.ends_with(':') { n.pop(); }
            c.nombre = n;
        }
        size
    }
    fn parameterToVariable(&mut self, nombre: &str, c: &Parametro) -> R<()> {
        let x = ftoa::atof(&c.argumento);
        match c.tipo {
            k if (REAL..=BOOLEAN).contains(&k) => self.addNumericVariable(nombre, x),
            CHOICE | OPTIONMENU => { self.addNumericVariable(nombre, x)?; self.addStringVariable(&format!("{nombre}$"), &c.eleccion) }
            BUTTON | OPTION | COMMENT => Ok(()),
            k if k.es_vector() => { let v = puente::splitByWhitespace_VEC(&c.argumento)?; self.nueva(&format!("{nombre}#"), |r| r.numericVectorValue = Rc::new(v)) }
            _ => self.addStringVariable(&format!("{nombre}$"), &c.argumento),
        }
    }
}

impl Praat {
    /// Melder_includeIncludeFiles.
    pub fn Melder_includeIncludeFiles(&mut self, text: &mut Vec<char>, onlyInCodeChunks: bool) -> R<()> {
        for depth in 0.. {
            let (mut head, mut n) = (0, 0);
            req!(depth <= 10, "Include files nested too deep. Probably cyclic.");
            loop {
                let s = &text[head.min(text.len())..];
                let Some(i) = (if inicia(s, "include ") { Some(0) } else { halla(s, "\ninclude ").map(|i| i + 1) }) else { break };
                let i = head + i;
                if onlyInCodeChunks {
                    let mut llaves = 0;
                    for k in head..i {
                        if Melder_isEndOfLine(text[k]) {
                            if at(text, k + 1) == '{' { req!(llaves <= 0, "Opening brace within a code chunk. Don't know whether or not to include an include file."); llaves += 1; }
                            else if at(text, k + 1) == '}' { req!(llaves > 0, "Closing brace outside a code chunk. Don't know whether or not to include an include file."); llaves -= 1; }
                        }
                    }
                    if llaves == 0 { head = i + 8; continue; } // con «include» al principio del texto el original no terminaría nunca
                }
                n += 1;
                let nombre = salta(text, i + 8);
                let mut tail = nombre;
                while Melder_staysWithinLine(at(text, tail)) { tail += 1; }
                let f = self.relativePathToFile(&t(text, nombre, tail))?;
                let incluido = self.MelderFile_readText(&f).map_err(|e| MelderError(format!("{}\nInclude file “{f}” not read.", e.0)))?;
                let nuevo: Vec<char> = incluido.chars().chain(['\n']).collect();
                let l = nuevo.len();
                text.splice(i..(tail + 1).min(text.len()), nuevo);
                head = i + l;
            }
            if n == 0 { break; }
        }
        Ok(())
    }

    fn convertBooleansAndChoicesToNumbersAndRelativeToAbsolutePaths(&self, me: &IntRef, size: usize) -> R<()> {
        let mut me = me.borrow_mut();
        let campos = me.parametros.clone();
        for (i, c) in me.parametros[..size].iter_mut().enumerate() {
            let arg = c.argumento.clone();
            match c.tipo {
                INFILE | OUTFILE | FOLDER => c.argumento = self.relativePathToFile(&arg)?,
                BOOLEAN => match booleano(&arg) { Some(b) => c.argumento = b.into(), None => return throw(format!("Unknown value \"{arg}\" for boolean \"{}\".", c.nombre)) },
                CHOICE | OPTIONMENU => {
                    let k = campos[i + 1..].iter().take_while(|o| matches!(o.tipo, BUTTON | OPTION)).position(|o| o.argumento == arg);
                    let Some(k) = k else { return throw(format!("Unknown value \"{arg}\" for {} \"{}\".", if c.tipo == CHOICE { "choice" } else { "option menu" }, c.nombre)) };
                    c.argumento = (k + 1).to_string();
                    c.eleccion = arg;
                }
                _ => {}
            }
        }
        Ok(())
    }
    /// Argumentos en una cadena, separados por espacios (execute, órdenes de menú añadidas).
    pub fn Interpreter_getArgumentsFromString(&mut self, me: &IntRef, arguments: &str) -> R<()> {
        let a: Vec<char> = arguments.chars().collect();
        let size = {
            let mut me = me.borrow_mut();
            let size = me.prepara_nombres();
            let mut p = 0;
            for c in me.parametros[..size.saturating_sub(1)].iter_mut().filter(|c| !c.nombre.is_empty()) {
                c.argumento.clear();
                p = salta(&a, p);
                if at(&a, p) == '"' {
                    p += 1;
                    loop {
                        req!(p < a.len(), "Missing matching quote.");
                        if a[p] == '"' { p += 1; if at(&a, p) != '"' { break; } }
                        c.argumento.push(a[p]);
                        p += 1;
                    }
                } else { while Melder_staysWithinInk(at(&a, p)) { c.argumento.push(a[p]); p += 1; } }
            }
            if size > 0 { me.parametros[size - 1].argumento = resto(&a, salta(&a, p)); }
            size
        };
        self.convertBooleansAndChoicesToNumbersAndRelativeToAbsolutePaths(me, size)
    }
    /// Argumentos de runScript: pierden el tipo, como en el original.
    pub fn Interpreter_getArgumentsFromArgs(&mut self, me: &IntRef, args: &[Stackel]) -> R<()> {
        let a: Vec<String> = args.iter().map(|a| match a { Stackel::Vector(v) => v.iter().map(|&x| d(x) + " ").collect(), Stackel::Numero(_) | Stackel::Texto(_) => a.como_texto(), _ => String::new() }).collect();
        self.reparte_argumentos(me, &a)
    }
    pub fn Interpreter_getArgumentsFromCommandLine(&mut self, me: &IntRef, argv: &[String]) -> R<()> { self.reparte_argumentos(me, argv) }
    fn reparte_argumentos(&mut self, me: &IntRef, args: &[String]) -> R<()> {
        let (size, mut iarg, narg) = (me.borrow_mut().prepara_nombres(), 0, args.len());
        for c in me.borrow_mut().parametros[..size].iter_mut().filter(|c| !c.nombre.is_empty()) {
            req!(iarg < narg, "Found {narg} arguments but expected more.");
            c.argumento = args[iarg].clone();
            iarg += 1;
        }
        req!(iarg >= narg, "Found {narg} arguments but expected only {iarg}.");
        self.convertBooleansAndChoicesToNumbersAndRelativeToAbsolutePaths(me, size)
    }

    /// InterpreterStack::runDown.
    pub fn runDown(&mut self, me: IntRef, text: &[char]) -> R<()> { self.runDown_con(me, text, false) }
    /// `reuseVariables`: el guion ve las variables que ya tenía el intérprete, como los trozos de un cuaderno.
    pub fn runDown_con(&mut self, me: IntRef, text: &[char], reuseVariables: bool) -> R<()> {
        req!(self.interpretes.len() < MAXIMUM_LEVELS, "Cannot have more than {MAXIMUM_LEVELS} levels of nested scripts.");
        let nivel = self.interpretes.len();
        self.interpretes.push(me.clone());
        let carpeta = normaliza(&me.borrow().workingDirectory);
        let r = self.en_carpeta(carpeta, |s| s.Interpreter_run(&me, text, reuseVariables));
        self.interpretes.truncate(nivel);
        if r.is_ok() && !me.borrow().isHalted { if let Some(p) = self.interpretes.last() { p.borrow_mut().isInSecondPass = false; } }
        r
    }

    /// private_Interpreter_initialize: líneas, etiquetas, continuaciones y variables iniciales.
    fn inicializa(&mut self, me: &IntRef, text: &[char], reuseVariables: bool) -> R<Vec<Vec<char>>> {
        let mut lines: Vec<Vec<char>> = text.split(|&c| !Melder_staysWithinLine(c)).map(|l| l[salta(l, 0)..].to_vec()).collect();
        let (mut labels, mut procs) = (vec![], vec![]);
        for (n, l) in lines.iter().enumerate() {
            let nombre = |i: usize, dos: bool| t(l, i, (i..l.len()).find(|&k| Melder_isHorizontalSpace(l[k]) || l[k] == ';' || (dos && l[k] == ':')).unwrap_or(l.len()));
            if inicia(l, "label") && Melder_isHorizontalSpace(at(l, 5)) { labels.push((nombre(6, false), n + 1)); }
            if inicia(l, "procedure") && Melder_isHorizontalSpace(at(l, 9)) { procs.push((nombre(10, true), n + 1)); }
            if inicia(l, "proc") && Melder_isHorizontalSpace(at(l, 4)) { procs.push((nombre(5, true), n + 1)); }
        }
        let ordena = |v: Vec<(String, usize)>| { let (mut a, mut b): (Vec<_>, Vec<_>) = v.into_iter().unzip(); praat_numeros::sort::NUMsortTogether_STRVEC(&mut a, &mut b); a.into_iter().zip(b).collect::<Vec<_>>() };
        let (labels, procs) = (ordena(labels), ordena(procs));
        for w in labels.windows(2) { req!(w[0].0 != w[1].0, "Duplicate label \"{}\" on lines {} and {}.", w[0].0, w[0].1, w[1].1); }
        for w in procs.windows(2).filter(|w| w[0].0 == w[1].0) {
            self.Melder_warning_once(&format!("Duplicate procedure \"{}\" on lines {} and {}. This is probably a bug, for which you may want to contact the author of the script. The script will run, but it is unpredictable which of the two procedure definitions will be chosen.", w[0].0, w[0].1, w[1].1));
        }
        for n in (1..lines.len()).rev() {
            if inicia(&lines[n], "...") { let l = std::mem::take(&mut lines[n]); lines[n - 1].extend_from_slice(&l[3..]); }
        }
        let mut me = me.borrow_mut();
        me.labels = labels;
        if reuseVariables { return Ok(lines) }
        me.variablesMap.clear();
        for c in me.parametros.clone() {
            me.parameterToVariable(&c.nombre, &c)?;
            if c.nombre.starts_with(|k: char| k.is_ascii_uppercase()) { let n = c.nombre[..1].to_ascii_lowercase() + &c.nombre[1..]; me.parameterToVariable(&n, &c)?; }
        }
        let personal = directorio_personal();
        let preferencias = carpeta_de_preferencias();
        for (k, v) in [("newline$", "\n"), ("tab$", "\t"), ("shellDirectory$", &self.shellDirectory), ("defaultDirectory$", &self.carpeta), ("preferencesDirectory$", &preferencias),
            ("homeDirectory$", &personal), ("temporaryDirectory$", &personal), ("praatVersion$", crate::PRAAT_VERSION_STR)] { me.addStringVariable(k, v)?; }
        // Los valores del Praat de Windows para Intel de 64 bits, que es el que se traduce.
        for (k, v) in [("macintosh", 0), ("windows", 1), ("unix", 0), ("praat_intel32", 0), ("praat_intel64", 1), ("praat_arm64", 0), ("praat_s390x", 0), ("praat_armv7", 0), ("praat_32bit", 0), ("praat_64bit", 1),
            ("left", 1), ("right", 2), ("mono", 1), ("stereo", 2), ("all", 0), ("average", 0), ("praatVersion", crate::PRAAT_VERSION_NUM)] { me.addNumericVariable(k, v as f64)?; }
        Ok(lines)
    }

    fn Interpreter_run(&mut self, me: &IntRef, text: &[char], reuseVariables: bool) -> R<()> {
        let lines = self.inicializa(me, text, reuseVariables)?;
        {
            let mut me = me.borrow_mut();
            me.editor_dinamico = me.editor_de_origen;
            (me.lineNumber, me.callDepth, me.fromif, me.fromendfor, me.assertErrorLineNumber) = (1, 0, false, false, 0);
            me.procedureStackNames = vec![String::new(); MAX_CALL_DEPTH + 2];
            me.callStack.clear();
            me.lines = Rc::new(lines);
        }
        self.Interpreter_resume(me)
    }
    pub(crate) fn Interpreter_resume(&mut self, me: &IntRef) -> R<()> {
        let (lines, mut llamadas) = { let mut me = me.borrow_mut(); (me.running, me.stopped, me.isHalted) = (true, false, false); (me.lines.clone(), std::mem::take(&mut me.callStack)) };
        let r = self.recorre(me, &lines, &mut llamadas);
        let mut me = me.borrow_mut();
        me.callStack = llamadas;
        if r.is_err() || !me.isHalted { (me.running, me.stopped) = (false, false); }
        r
    }
    fn recorre(&mut self, me: &IntRef, lines: &[Vec<char>], llamadas: &mut Vec<usize>) -> R<()> {
        let mut assertionFailed = false;
        let linea = || me.borrow().lineNumber;
        while linea() <= lines.len() {
            { let me = me.borrow(); if me.stopped || me.isHalted { break; } }
            let r = self.ejecuta_linea(me, lines, llamadas, &mut assertionFailed).and_then(|comprueba| {
                let mut me = me.borrow_mut();
                if comprueba && me.assertErrorLineNumber != 0 && me.assertErrorLineNumber != me.lineNumber {
                    let n = std::mem::take(&mut me.assertErrorLineNumber);
                    return throw(format!("Script assertion fails in line {n}: error « {} » not raised. Instead: no error.", me.assertErrorString));
                }
                Ok(())
            });
            let r = match r {
                Err(e) if me.borrow().assertErrorLineNumber != 0 => {
                    let mut me = me.borrow_mut();
                    if me.assertErrorLineNumber == me.lineNumber { Ok(()) }
                    else if (e.0.clone() + "\n").contains(&me.assertErrorString) { me.assertErrorLineNumber = 0; Ok(()) }
                    else { throw(format!("Script assertion fails in line {}: error « {} » not raised. Instead:\n{}\n", me.assertErrorLineNumber, me.assertErrorString, e.0)) }
                }
                r => r,
            };
            if let Err(MelderError(mut e)) = r {
                let mut n = linea();
                if n > 0 && !(inicia(&lines[n - 1], "exit ") || e.contains("Script exited.")) && !assertionFailed {
                    while n > 1 && lines[n - 1].is_empty() { n -= 1; } // continuaciones vaciadas
                    e += &format!("\nScript line {n} not performed or completed:\n« {} »", resto(&lines[n - 1], 0));
                }
                return if e == "\nScript exited." { Ok(()) } else { Err(MelderError(e)) };
            }
            me.borrow_mut().lineNumber += 1;
        }
        Ok(())
    }

    /// Sustituye 'nombre' y 'nombre:3' por el valor de la variable.
    fn sustituye(me: &IntRef, c: &mut Vec<char>) {
        let mut p = 0;
        while p < c.len() {
            if c[p] != '\'' { p += 1; continue; }
            let mut q = p + 1;
            while q < c.len() && c[q] != '\'' && q - p < 299 { q += 1; }
            if q >= c.len() { break; }
            if q - p == 1 || q - p >= 299 { p += 1; continue; }
            let nombre = t(c, p + 1, q);
            let (nombre, formato) = match nombre.split_once(':') { Some((n, f)) => (n, Some(f)), None => (nombre.as_str(), None) };
            let precision = formato.map_or(-1, ftoa::atoi);
            let percent = formato.is_some_and(|f| f.contains('%'));
            if let Some(v) = me.borrow().hasVariable(nombre) {
                let v = v.borrow();
                let s = if v.es_texto() { v.stringValue.clone() } else if percent { ftoa::percent(v.numericValue, precision) } else if precision >= 0 { ftoa::fixed(v.numericValue, precision) } else { d(v.numericValue) };
                let s: Vec<char> = s.chars().collect();
                let n = s.len();
                c.splice(p..=q, s);
                p += n;
            } else { p = q; }
        }
    }

    /// Una línea del guion. Da `false` cuando el original pasa a la siguiente sin comprobar asserterror.
    fn ejecuta_linea(&mut self, me: &IntRef, lines: &[Vec<char>], llamadas: &mut Vec<usize>, assertionFailed: &mut bool) -> R<bool> {
        let ln = me.borrow().lineNumber;
        let pon = |n: usize| me.borrow_mut().lineNumber = n;
        let n = lines.len();
        // Línea k, contando desde 1.
        let l = |k: usize| lines[k - 1].as_slice();
        let mut c = lines[ln - 1].clone();
        if c.is_empty() { return Ok(false); }
        Self::sustituye(me, &mut c);
        let c0 = at(&c, 0);
        let minuscula = |k: char| Melder_isLetter(k) && !Melder_isUpperCaseLetter(k);
        if !minuscula(c0) && c0 != '@' && !(c0 == '.' && minuscula(at(&c, 1))) {
            self.praat_executeCommand(me, &resto(&c, 0))?;
            return Ok(true);
        }
        let solo = |c: &[char], p: &str| if sobra(c, p.len()) { throw(format!("Stray text after '{p}'.")) } else { Ok(()) };
        // Lo mismo al recorrer líneas: el error debe citar la línea k.
        let solo_en = |k: usize, p: &str| if sobra(l(k), p.len()) { pon(k); throw(format!("Stray text after '{p}'.")) } else { Ok(()) };
        // La línea en que se está ahora: una pausa en la condición la atrasa, y las búsquedas de Praat parten de ella.
        let ya = || me.borrow().lineNumber;
        // Primera línea después de la actual que cierra el bloque; `abre` lo anida.
        let cierre = |cierra: &str, abre: &str| -> R<Option<usize>> {
            let mut depth = 0;
            for k in ya() + 1..=n {
                if es(l(k), cierra) { solo_en(k, cierra)?; if depth == 0 { return Ok(Some(k)); } depth -= 1; } else if inicia(l(k), abre) { depth += 1; }
            }
            Ok(None)
        };
        // Condición falsa: salta a la siguiente rama. `estricto`: así reconoce elsif la línea if; la propia elsif lo hace de otro modo.
        let rama = |estricto: bool, falta: &str| -> R<()> {
            let mut depth = 0;
            for k in ya() + 1..=n {
                let s = l(k);
                if es(s, "endif") { solo_en(k, "endif")?; if depth == 0 { pon(k); return Ok(()); } depth -= 1; }
                else if es(s, "else") { solo_en(k, "else")?; if depth == 0 { pon(k); return Ok(()); } }
                else if if estricto { inicia(s, "elsif ") || inicia(s, "elif ") } else { (inicia(s, "elsif") && !Melder_staysWithinInk(at(s, 5))) || (inicia(s, "elif") && !Melder_staysWithinInk(at(s, 4))) } {
                    if depth == 0 { pon(k - 1); me.borrow_mut().fromif = true; return Ok(()); }
                } else if inicia(s, "if ") { depth += 1; }
            }
            throw(format!("Unmatched '{falta}'."))
        };
        // Hacia atrás, para los bucles.
        let apertura = |abre: &dyn Fn(&[char]) -> bool, cierra: &dyn Fn(&[char]) -> bool| {
            let mut depth = 0;
            (1..ya()).rev().find(|&k| if abre(l(k)) { if depth == 0 { true } else { depth -= 1; false } } else { if cierra(l(k)) { depth += 1; } false })
        };
        match c0 {
            '@' => { self.do_procedureCall(me, &c, 1, lines, llamadas)?; return Ok(true); }
            'a' if inicia(&c, "assert ") => {
                let e = resto(&c, 7);
                let v = self.Interpreter_numericExpression(me, &e)?;
                if v == 0.0 || !v.is_finite() { *assertionFailed = true; return throw(format!("Script assertion fails in line {ln} ({}):\n   {e}", if v == 0.0 { "false" } else { "undefined" })); }
                return Ok(true);
            }
            'a' if inicia(&c, "asserterror ") => { let mut me = me.borrow_mut(); me.assertErrorString = resto(&c, 12); me.assertErrorLineNumber = ln; return Ok(true); }
            'c' if inicia(&c, "call ") => { self.do_oldProcedureCall(me, &c, 5, lines, llamadas)?; return Ok(true); }
            'd' if inicia(&c, "dec ") => { me.borrow_mut().lookUpVariable(&resto(&c, 4))?.borrow_mut().numericValue -= 1.0; return Ok(true); }
            'i' if inicia(&c, "inc ") => { me.borrow_mut().lookUpVariable(&resto(&c, 4))?.borrow_mut().numericValue += 1.0; return Ok(true); }
            'e' => {
                if es(&c, "endif") { solo(&c, "endif")?; return Ok(true); }
                if es(&c, "endfor") {
                    solo(&c, "endfor")?;
                    let Some(k) = apertura(&|s| inicia(s, "for "), &|s| es(s, "endfor")) else { return throw("Unmatched 'endfor'.") };
                    pon(k - 1);
                    me.borrow_mut().fromendfor = true;
                    return Ok(true);
                }
                if es(&c, "endwhile") {
                    solo(&c, "endwhile")?;
                    let Some(k) = apertura(&|s| inicia(s, "while "), &|s| es(s, "endwhile")) else { return throw("Unmatched 'endwhile'.") };
                    pon(k - 1);
                    return Ok(true);
                }
                if es(&c, "endproc") {
                    solo(&c, "endproc")?;
                    let Some(k) = llamadas.pop() else { return throw("Unmatched 'endproc'.") };
                    pon(k);
                    me.borrow_mut().callDepth -= 1;
                    return Ok(true);
                }
                if es(&c, "else") {
                    solo(&c, "else")?;
                    let Some(k) = cierre("endif", "if ")? else { return throw("Unmatched 'else'.") };
                    pon(k);
                    return Ok(true);
                }
                if inicia(&c, "elsif ") || inicia(&c, "elif ") {
                    if std::mem::take(&mut me.borrow_mut().fromif) {
                        if self.Interpreter_numericExpression(me, &resto(&c, 5))? == 0.0 { rama(false, "elsif")?; }
                    } else {
                        let Some(k) = cierre("endif", "if ")? else { return throw("'elsif' not matched with 'endif'.") };
                        pon(k);
                    }
                    return Ok(true);
                }
                if inicia(&c, "exit") && c.len() == 4 { pon(n); return Ok(true); }
                if inicia(&c, "exit ") { return throw(resto(&c, 5)); }
                if inicia(&c, "echo ") { self.praat_executeCommand(me, &resto(&c, 0))?; return Ok(true); }
            }
            'f' if inicia(&c, "for ") => {
                if self.bucle_for(me, &c)? {
                    let Some(k) = cierre("endfor", "for ")? else { return throw("Unmatched 'for' (matching 'endfor' not found).") };
                    pon(k);
                }
                return Ok(true);
            }
            'f' if inicia(&c, "form") && (at(&c, 4) == ':' || Melder_isEndOfInk(at(&c, 4))) => {
                let Some(k) = (ln + 1..=n).find(|&k| inicia(l(k), "endform") && Melder_isEndOfInk(at(l(k), 7))) else { return throw("Unmatched 'form' (matching 'endform' not found).") };
                pon(k);
                return Ok(true);
            }
            'g' if inicia(&c, "goto ") => {
                let nombre = recorta(&resto(&c, 5), MAX_LABEL_LENGTH);
                let (nombre, condicion) = match nombre.split_once(' ') { Some((n, _)) => (n.to_string(), true), None => (nombre, false) };
                req!(!(condicion && nombre.is_empty()), "Missing label name after 'goto'.");
                if condicion && self.Interpreter_numericExpression(me, &resto(&c, 6 + nombre.chars().count()))? == 0.0 { return Ok(true); }
                let k = { let me = me.borrow(); match me.labels.iter().find(|x| x.0 == nombre) { Some(x) => x.1, None => return throw(format!("Unknown label \"{nombre}\" (we know of {} labels).", me.labels.len())) } };
                pon(k);
                return Ok(true);
            }
            'i' if at(&c, 1) == 'f' && Melder_isHorizontalSpace(at(&c, 2)) => {
                let v = self.Interpreter_numericExpression(me, &resto(&c, 3))?;
                if v == 0.0 { rama(true, "if")?; } else { req!(v.is_finite(), "The value of the 'if' condition is undefined."); }
                return Ok(true);
            }
            'l' if inicia(&c, "label ") => { req!(at(&c, 6) != '=', "\"label\" cannot be used as a variable name."); return Ok(true); }
            'p' if inicia(&c, "procedure") && Melder_isHorizontalSpace(at(&c, 9)) => {
                let Some(k) = (ln + 1..=n).find(|&k| es(l(k), "endproc")) else { return throw("Unmatched 'procedure'.") };
                solo_en(k, "endproc")?;
                pon(k);
                return Ok(true);
            }
            'p' if inicia(&c, "print ") || (inicia(&c, "printline") && matches!(at(&c, 9), ' ' | '\0')) => { self.praat_executeCommand(me, &resto(&c, 0))?; return Ok(true); }
            'r' if es(&c, "repeat") => { solo(&c, "repeat")?; return Ok(true); }
            's' if inicia(&c, "stopwatch") && !Melder_staysWithinInk(at(&c, 9)) => { self.cronometro(); return Ok(true); }
            'u' if inicia(&c, "until ") => {
                if self.Interpreter_numericExpression(me, &resto(&c, 6))? == 0.0 {
                    let Some(k) = apertura(&|s| es(s, "repeat"), &|s| inicia(s, "until ")) else { return throw("Unmatched 'until'.") };
                    pon(k);
                }
                return Ok(true);
            }
            'w' if inicia(&c, "while ") => {
                if self.Interpreter_numericExpression(me, &resto(&c, 6))? == 0.0 {
                    let Some(k) = cierre("endwhile", "while ")? else { return throw("Unmatched 'while'.") };
                    pon(k);
                }
                return Ok(true);
            }
            _ => {}
        }
        self.asigna(me, &c)
    }

    /// Da `true` si el bucle ha terminado.
    fn bucle_for(&mut self, me: &IntRef, c: &[char]) -> R<bool> {
        let (from, Some(to)) = (halla(c, " from "), halla(c, " to ")) else { return throw("Missing 'to' in 'for' loop.") };
        let (mut fin, mut ini) = (from.unwrap_or(to), 4);
        while at(c, fin) == ' ' { fin -= 1; }
        while at(c, ini) == ' ' { ini += 1; }
        req!(fin >= ini, "Missing loop variable after 'for'.");
        let v = me.borrow_mut().lookUpVariable(&t(c, ini, fin + 1))?;
        let hasta = self.Interpreter_numericExpression(me, &resto(c, to + 4))?;
        let x = if std::mem::take(&mut me.borrow_mut().fromendfor) { v.borrow().numericValue + 1.0 }
            else if let Some(f) = from { self.Interpreter_numericExpression(me, &if to > f { t(c, f + 6, to) } else { resto(c, f + 6) })? } else { 1.0 };
        v.borrow_mut().numericValue = x;
        Ok(x > hasta)
    }

    /// Línea de definición de un procedimiento y posición tras su nombre.
    fn define(lines: &[Vec<char>], nombre: &str, moderno: bool) -> R<(usize, usize)> {
        for (k, l) in lines.iter().enumerate() {
            if !inicia(l, "procedure") || if moderno { !Melder_isHorizontalSpace(at(l, 9)) } else { at(l, 9) != ' ' } { continue; }
            let ini = salta(l, 10);
            let mut q = ini;
            while (if moderno { Melder_staysWithinInk(at(l, q)) } else { q < l.len() && !Melder_isHorizontalSpace(l[q]) }) && at(l, q) != '(' && at(l, q) != ':' { q += 1; }
            req!(q != ini, "Missing procedure name after 'procedure'.");
            if t(l, ini, q) == nombre { return Ok((k + 1, q)); }
        }
        throw(format!("Procedure \"{nombre}\" not found."))
    }
    fn entra(me: &IntRef, nombre: &str) -> R<()> {
        let mut me = me.borrow_mut();
        me.callDepth += 1;
        req!(me.callDepth <= MAX_CALL_DEPTH, "Call depth greater than {MAX_CALL_DEPTH}.");
        let k = me.callDepth;
        me.procedureStackNames[k] = nombre.into();
        Ok(())
    }
    fn llama(me: &IntRef, linea: usize, llamadas: &mut Vec<usize>) -> R<()> {
        req!(llamadas.len() < MAX_CALL_DEPTH, "Call depth greater than {MAX_CALL_DEPTH}.");
        llamadas.push(me.borrow().lineNumber);
        me.borrow_mut().lineNumber = linea;
        Ok(())
    }
    /// Los argumentos se calculan en el ámbito de quien llama.
    fn argumento(&mut self, me: &IntRef, parametro: &str, e: &str) -> R<()> {
        me.borrow_mut().callDepth -= 1;
        let tipo = match parametro { p if p.ends_with('$') => EXPRESSION_TYPE_STRING, p if p.ends_with("##") => EXPRESSION_TYPE_NUMERIC_MATRIX, p if p.ends_with("$#") => EXPRESSION_TYPE_STRING_ARRAY, p if p.ends_with('#') => EXPRESSION_TYPE_NUMERIC_VECTOR, _ => EXPRESSION_TYPE_NUMERIC };
        let r = self.expresion(me, e, tipo)?; // si falla, el nivel se queda un escalón abajo, como en el original
        me.borrow_mut().callDepth += 1;
        Self::guarda(me, parametro, r)
    }
    pub(crate) fn guarda(me: &IntRef, nombre: &str, r: Resultado) -> R<()> {
        let v = me.borrow_mut().lookUpVariable(nombre)?;
        let mut v = v.borrow_mut();
        match r { Resultado::Numero(x) => v.numericValue = x, Resultado::Texto(x) => v.stringValue = x, Resultado::Vector(x) => v.numericVectorValue = x, Resultado::Matriz(x) => v.numericMatrixValue = x, Resultado::Textos(x) => v.stringArrayValue = x }
        Ok(())
    }

    /// Interpreter_do_procedureCall: `@nombre: a, b`.
    fn do_procedureCall(&mut self, me: &IntRef, c: &[char], ini: usize, lines: &[Vec<char>], llamadas: &mut Vec<usize>) -> R<()> {
        let mut p = salta(c, ini);
        let nombre = p;
        while Melder_staysWithinInk(at(c, p)) && at(c, p) != '(' && at(c, p) != ':' { p += 1; }
        req!(p != nombre, "Missing procedure name after \"@\".");
        let nombre = t(c, nombre, p);
        if p < c.len() {
            if at(c, p) != '(' && at(c, p) != ':' {
                p = salta(c, p + 1);
                req!(p >= c.len() || at(c, p) == '(' || at(c, p) == ':', "Missing parenthesis or colon after procedure name \"{nombre}\".");
            }
            p += 1;
        }
        let (k, mut q) = Self::define(lines, &nombre, true)?;
        let l = &lines[k - 1];
        Self::entra(me, &nombre)?;
        if q < l.len() {
            let abierto = matches!(l[q], '(' | ':');
            q += 1;
            if !abierto { q = salta(l, q); if matches!(at(l, q), '(' | ':') { q += 1; } }
        }
        while q < l.len() && l[q] != ')' && l[q] != ';' {
            let mut a = String::new();
            p = salta(c, p);
            q = salta(l, q);
            let par = q;
            while Melder_staysWithinInk(at(l, q)) && !matches!(l[q], ',' | ')' | ';') { q += 1; }
            let mut depth = 0;
            while p < c.len() {
                match c[p] {
                    ',' if depth == 0 => break,
                    k @ (')' | ']' | '}') => { if depth == 0 { break; } depth -= 1; a.push(k); }
                    k @ ('(' | '[' | '{') => { depth += 1; a.push(k); }
                    '“' => {
                        a.push('"');
                        loop {
                            p += 1;
                            req!(p < c.len(), "Incomplete curly string literal: the quotes don't match.");
                            match c[p] { '"' => a += "\"\"", '”' => { a.push('"'); break; } k => a.push(k) }
                        }
                    }
                    '"' => {
                        a.push('"');
                        loop {
                            p += 1;
                            req!(p < c.len(), "Incomplete string literal: the quotes don't match.");
                            a.push(c[p]);
                            if c[p] == '"' { if at(c, p + 1) == '"' { p += 1; a.push('"'); } else { break; } }
                        }
                    }
                    k => a.push(k),
                }
                p += 1;
            }
            if q == par { break; }
            if p < c.len() { p += 1; }
            self.argumento(me, &t(l, par, q), &a)?;
            if q < l.len() { q += 1; }
        }
        Self::llama(me, k, llamadas)
    }
    /// Interpreter_do_oldProcedureCall: `call nombre a b`.
    fn do_oldProcedureCall(&mut self, me: &IntRef, c: &[char], ini: usize, lines: &[Vec<char>], llamadas: &mut Vec<usize>) -> R<()> {
        let nombre = salta(c, ini);
        let mut p = nombre;
        while p < c.len() && !Melder_isHorizontalSpace(c[p]) && c[p] != '(' && c[p] != ':' { p += 1; }
        req!(p != nombre, "Missing procedure name after 'call'.");
        let (hasArguments, nombre) = (p < c.len(), t(c, nombre, p));
        let (k, mut q) = Self::define(lines, &nombre, false)?;
        let l = &lines[k - 1];
        let hasParameters = q < l.len();
        req!(!hasArguments || hasParameters, "Call to procedure \"{nombre}\" has too many arguments.");
        req!(!hasParameters || hasArguments, "Call to procedure \"{nombre}\" has too few arguments.");
        Self::entra(me, &nombre)?;
        if hasParameters {
            let abierto = matches!(l[q], '(' | ':');
            q += 1;
            if !abierto { q = salta(l, q); if matches!(at(l, q), '(' | ':') { q += 1; } }
            p += 1;
            while q < l.len() && l[q] != ')' {
                p = salta(c, p);
                while Melder_isHorizontalSpace(at(l, q)) || matches!(at(l, q), ',' | ')') { q += 1; }
                let par = q;
                while q < l.len() && !Melder_isHorizontalSpace(l[q]) && l[q] != ',' && l[q] != ')' { q += 1; }
                let mut a = String::new();
                if q < l.len() {
                    if at(c, p) == '"' {
                        p += 1;
                        while p < c.len() {
                            if c[p] == '"' { if at(c, p + 1) != '"' { break; } p += 1; }
                            a.push(c[p]);
                            p += 1;
                        }
                    } else { while p < c.len() && !Melder_isHorizontalSpace(c[p]) { a.push(c[p]); p += 1; } }
                    if p < c.len() { p += 1; }
                } else { a = resto(c, p); p = c.len(); }
                let parametro = t(l, par, q);
                if parametro.ends_with('$') { Self::guarda(me, &parametro, Resultado::Texto(a))?; }
                else {
                    me.borrow_mut().callDepth -= 1;
                    let x = self.Interpreter_numericExpression(me, &a)?;
                    me.borrow_mut().callDepth += 1;
                    Self::guarda(me, &parametro, Resultado::Numero(x))?;
                }
            }
        }
        Self::llama(me, k, llamadas)
    }

    /// Texto hasta el cierre de un índice, respetando corchetes y comillas.
    fn indice(c: &[char], p: &mut usize, fin: &[char], parentesis: bool) -> Option<String> {
        let (mut depth, mut inString, ini) = (0, false, *p);
        while (depth > 0 || !fin.contains(&at(c, *p)) || inString) && Melder_staysWithinLine(at(c, *p)) {
            match c[*p] {
                '[' if !inString => depth += 1, '(' if !inString && parentesis => depth += 1,
                ']' if !inString => depth -= 1, ')' if !inString && parentesis => depth -= 1,
                '"' => inString = !inString,
                _ => {}
            }
            *p += 1;
        }
        Melder_staysWithinLine(at(c, *p)).then(|| t(c, ini, *p))
    }
    fn entero(&mut self, me: &IntRef, e: &str, mal: &str) -> R<i64> { if let Resultado::Numero(x) = self.Interpreter_anyExpression(me, e)? { Melder_iround(x) } else { throw(mal) } }
    /// `var[i,"b"]`: nombre completo de la variable indexada. `p` empieza en el corchete y acaba tras el otro.
    fn nombre_indexado(&mut self, me: &IntRef, c: &[char], p: &mut usize, nombre: String) -> R<String> {
        let mut r = nombre + "[";
        loop {
            *p += 1;
            let Some(e) = Self::indice(c, p, &[',', ']'], false) else { return throw("Missing closing bracket (]) in indexed variable.") };
            match self.Interpreter_anyExpression(me, &e)? { Resultado::Numero(x) => r += &d(x), Resultado::Texto(s) => r += &format!("\"{s}\""), _ => {} }
            r.push(c[*p]);
            if c[*p] == ']' { *p += 1; return Ok(r); }
        }
    }
    /// Valor numérico a la derecha de una asignación: fórmula, consulta u objeto creado.
    fn valor_derecho(&mut self, me: &IntRef, p: &[char], variable: Option<&str>, de: &str) -> R<f64> {
        let e = resto(p, 0);
        if !isCommand(p) { return self.Interpreter_numericExpression(me, &e); }
        let (r, info) = self.desvia_info("\u{1}", |s| s.praat_executeCommand(me, &e));
        if !r? { return Ok(f64::NAN); }
        let tipo = me.borrow().returnType;
        if tipo == OBJECT_ {
            let o = self.seleccionados(None);
            req!(o.len() <= 1, "Multiple objects selected. Cannot assign object IDs to {de}. Perhaps use a vector variable instead.");
            req!(!o.is_empty(), "No objects selected. Cannot assign object ID to {}.", if variable.is_some() { "variable" } else { de });
            return Ok(o[0].id as f64);
        }
        match variable { Some(v) if tipo != REAL_ && tipo != INTEGER_ => throw(format!("{}; not assigned to the numeric variable \"{v}\".", ReturnType_errorMessage(tipo, &e))), _ => Ok(ftoa::atof(&info)) }
    }

    /// Asignaciones: `c` empieza por el nombre de la variable.
    fn asigna(&mut self, me: &IntRef, c: &[char]) -> R<bool> {
        let mut p = (at(c, 0) == '.') as usize;
        while Melder_isWordCharacter(at(c, p)) || at(c, p) == '.' { p += 1; }
        match (at(c, p), at(c, p + 1)) {
            ('$', '#') => self.asigna_textos(me, c, p + 2)?,
            ('$', _) => self.asigna_texto(me, c, p + 1)?,
            ('#', '#') => self.asigna_tensor(me, c, p + 2, true)?,
            ('#', _) => self.asigna_tensor(me, c, p + 1, false)?,
            _ => {
                if p >= c.len() { self.praat_executeCommand(me, &resto(c, 0))?; return Ok(false); }
                let mut nombre = t(c, 0, p);
                p = salta(c, p);
                if at(c, p) == '[' { nombre = self.nombre_indexado(me, c, &mut p, nombre)?; p = salta(c, p); }
                else if asignacion(c, p).is_none() { self.praat_executeCommand(me, &resto(c, 0))?; return Ok(false); }
                // Tras un índice, cualquier carácter pasa por «=», como en el original.
                let (op, l) = asignacion(c, p).unwrap_or((0, 1));
                p = salta(c, p + l);
                req!(p < c.len(), "Missing expression after variable {nombre}.");
                let x = self.valor_derecho(me, &c[p..], Some(&nombre), "numeric variable")?;
                if op == 0 { Self::guarda(me, &nombre, Resultado::Numero(x))?; }
                else {
                    let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("The variable {nombre} does not exist. You can modify only existing variables.")) };
                    let y = &mut v.borrow_mut().numericValue;
                    if y.is_finite() { if op == 4 && x == 0.0 { *y = f64::NAN; } else { opera(y, op, x); } } else { *y = if y.is_nan() { *y } else { f64::NAN }; }
                }
            }
        }
        Ok(true)
    }
    fn asigna_textos(&mut self, me: &IntRef, c: &[char], p: usize) -> R<()> {
        let nombre = t(c, 0, p);
        let mut p = salta(c, p);
        if at(c, p) == '=' {
            p = salta(c, p + 1);
            req!(p < c.len(), "Missing right-hand expression in assignment to string array {nombre}.");
            let e = resto(c, p);
            if !isCommand(&c[p..]) { let r = self.expresion(me, &e, EXPRESSION_TYPE_STRING_ARRAY)?; return Self::guarda(me, &nombre, r); }
            let status = self.praat_executeCommand(me, &e)?;
            me.borrow_mut().lookUpVariable(&nombre)?;
            let r = if !status { vec![] } else {
                let mut me = me.borrow_mut();
                req!(me.returnType == STRINGARRAY_, "{}; not assigned to the string array variable \"{nombre}\".", ReturnType_errorMessage(me.returnType, &e));
                std::mem::take(&mut me.returnedStringArray)
            };
            return Self::guarda(me, &nombre, Resultado::Textos(Rc::new(r)));
        }
        req!(at(c, p) == '[', "Missing '=' or '[' after string array variable {nombre}.");
        p += 1;
        let Some(e) = Self::indice(c, &mut p, &[']'], false) else { return throw("Missing closing bracket (]) in array element.") };
        let i = self.entero(me, &e, "Element index should be numeric.")?;
        p = salta(c, p + 1);
        req!(at(c, p) == '=', "Missing '=' after string vector element {nombre} [{e}].");
        p = salta(c, p + 1);
        req!(p < c.len(), "Missing expression after string vector element {nombre} [{e}].");
        let v = resto(c, p);
        let x = if isCommand(&c[p..]) { let (r, info) = self.desvia_info("", |s| s.praat_executeCommand(me, &v)); if r? { info } else { String::new() } } else { self.Interpreter_stringExpression(me, &v)? };
        let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("String vector {nombre} does not exist.")) };
        let mut v = v.borrow_mut();
        dentro(i, v.stringArrayValue.len(), "A vector index", "the index you supplied", "elements")?;
        Rc::make_mut(&mut v.stringArrayValue)[i as usize - 1] = x;
        Ok(())
    }
    fn asigna_texto(&mut self, me: &IntRef, c: &[char], p: usize) -> R<()> {
        let mut nombre = t(c, 0, p);
        let mut p = salta(c, p);
        if at(c, p) == '[' { nombre = self.nombre_indexado(me, c, &mut p, nombre)?; p = salta(c, p); }
        let cita = if nombre.contains('[') { nombre.clone() } else { resto(c, 0) }; // el original aún no ha separado el nombre
        let (op, l) = match (at(c, p), at(c, p + 1)) {
            ('=', _) => (0, 1), ('+', '=') => (1, 2), ('+', _) => return throw(format!("Missing “=” after string variable {cita} followed by “+”.")),
            ('<', _) => (2, 1), ('>', '>') => (3, 2), ('>', _) => (4, 1), _ => return throw(format!("Missing “=”, “+=”, “<”, or “>” after string variable {cita}.")),
        };
        p = salta(c, p + l);
        req!(p < c.len(), "Missing {} after variable {nombre}.", if op >= 2 { "file name" } else { "expression" });
        let e = resto(c, p);
        if op >= 2 {
            let f = self.relativePathToFile(&e)?;
            if op == 2 { let s = self.MelderFile_readText(&f)?; return Self::guarda(me, &nombre, Resultado::Texto(s)); }
            req!(self.anfitrion.efectos_permitidos(), "Commands that write to a file are not available inside pictures.");
            let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("Variable {nombre} undefined.")) };
            // El original no pide confianza en esta forma antigua; aquí sí.
            self.confianza_de(me, &format!("{} some text to the file\n“{f}”", if op == 3 { "append" } else { "save" }))?;
            let v = v.borrow();
            return if op == 3 { self.anfitrion.anexa_texto(&f, &v.stringValue) } else { self.anfitrion.escribe_texto(&f, &v.stringValue) };
        }
        if isCommand(&c[p..]) {
            let (r, info) = self.desvia_info("", |s| s.praat_executeCommand(me, &e));
            let status = r?;
            let tipo = me.borrow().returnType;
            req!(!status || matches!(tipo, STRING_ | REAL_ | INTEGER_), "{}; not assigned to the string variable \"{nombre}\".", ReturnType_errorMessage(tipo, &e));
            return Self::guarda(me, &nombre, Resultado::Texto(if status { info } else { String::new() })); // aquí += equivale a =, como en el original
        }
        let s = self.Interpreter_stringExpression(me, &e)?;
        if op == 0 { return Self::guarda(me, &nombre, Resultado::Texto(s)); }
        let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("The string {nombre} does not exist.\nYou can increment (+=) only existing strings.")) };
        v.borrow_mut().stringValue += &s;
        Ok(())
    }
    /// Vectores (`a#`) y matrices (`a##`).
    fn asigna_tensor(&mut self, me: &IntRef, c: &[char], p: usize, matriz: bool) -> R<()> {
        let nombre = t(c, 0, p);
        let (cosa, cosas) = if matriz { ("matrix", "matrices") } else { ("vector", "vectors") };
        let mut p = salta(c, p);
        if at(c, p) == '=' {
            p = salta(c, p + 1);
            req!(p < c.len(), "Missing right-hand expression in assignment to {cosa} {nombre}.");
            let e = resto(c, p);
            if !isCommand(&c[p..]) { let r = self.expresion(me, &e, if matriz { EXPRESSION_TYPE_NUMERIC_MATRIX } else { EXPRESSION_TYPE_NUMERIC_VECTOR })?; return Self::guarda(me, &nombre, r); }
            let status = self.praat_executeCommand(me, &e)?;
            me.borrow_mut().lookUpVariable(&nombre)?;
            let tipo = me.borrow().returnType;
            let r = if !status { if matriz { Resultado::Matriz(Default::default()) } else { Resultado::Vector(Default::default()) } }
                else if matriz && tipo == REALMATRIX_ { Resultado::Matriz(Rc::new(std::mem::take(&mut me.borrow_mut().returnedRealMatrix))) }
                else if !matriz && tipo == OBJECT_ { Resultado::Vector(Rc::new(self.seleccionados(None).iter().map(|o| o.id as f64).collect())) }
                else if !matriz && tipo == REALVECTOR_ { Resultado::Vector(Rc::new(std::mem::take(&mut me.borrow_mut().returnedRealVector))) }
                else { return throw(format!("{}; not assigned to the {cosa} variable \"{nombre}\".", ReturnType_errorMessage(tipo, &e))) };
            return Self::guarda(me, &nombre, r);
        }
        if at(c, p) == '[' { return if matriz { self.elemento_de_matriz(me, c, p + 1, &nombre) } else { self.elemento_de_vector(me, c, p + 1, &nombre) }; }
        if at(c, p) == '~' {
            p = salta(c, p + 1);
            req!(p < c.len(), "Missing formula expression for {cosa} {nombre}.");
            let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("The {cosa} {nombre} does not exist.\nYou can assign a formula only to an existing {cosa}.")) };
            let z = { let v = v.borrow(); if matriz { (*v.numericMatrixValue).clone() } else { MAT { nrow: 1, ncol: v.numericVectorValue.len(), cells: v.numericVectorValue.to_vec() } } };
            let mut o = Matrix::default();
            (o.xmin, o.xmax, o.nx, o.dx, o.x1) = (0.5, z.ncol as f64 + 0.5, z.ncol as i64, 1.0, 1.0);
            (o.ymin, o.ymax, o.ny, o.dy, o.y1) = (0.5, z.nrow as f64 + 0.5, z.nrow as i64, 1.0, 1.0);
            o.z = z;
            let o: Box<dyn Data> = Box::new(o);
            return self.Matrix_formula(&Rc::new(RefCell::new(o)), &resto(c, p), Some(me), Some(&v));
        }
        let Some((op, l)) = asignacion(c, p).filter(|x| x.0 > 0) else {
            return throw(if matriz { format!("Missing '=' after matrix variable {nombre}.") } else { format!("Missing '=' or '+=' or '[' or '~' after vector variable {nombre}.") });
        };
        let (verbo, signo) = [("", ""), ("increment", "+="), ("decrement", "-="), ("multiply", "*="), ("divide", "/=")][op as usize];
        let Some(v) = me.borrow().hasVariable(&nombre) else { return throw(format!("The {cosa} {nombre} does not exist.\nYou can {verbo} ({signo}) only existing {cosas}.")) };
        let r = self.Interpreter_anyExpression(me, &resto(c, p + l))?;
        let mut v = v.borrow_mut();
        let otro = |a: String, b: String| match op {
            1 => format!("You cannot add a {cosa} with size {b} to a {cosa} with a different size ({a})."), 2 => format!("You cannot subtract a {cosa} with size {b} from a {cosa} with a different size ({a})."),
            3 => format!("You cannot multiply a {cosa} with size {a} {} a {cosa} with a different size ({b}).", if matriz { "from" } else { "with" }), _ => format!("You cannot divide a {cosa} with size {a} by a {cosa} with a different size ({b})."),
        };
        match (matriz, r) {
            (false, Resultado::Numero(x)) => Rc::make_mut(&mut v.numericVectorValue).iter_mut().for_each(|y| opera(y, op, x)),
            (true, Resultado::Numero(x)) => Rc::make_mut(&mut v.numericMatrixValue).cells.iter_mut().for_each(|y| opera(y, op, x)),
            (false, Resultado::Vector(x)) => {
                let (a, b) = (v.numericVectorValue.len(), x.len());
                // Con *= y /= el original comprueba al revés: falla con tamaños iguales (y se cerraría con distintos).
                req!(a == b && op <= 2, "{}", otro(a.to_string(), b.to_string()));
                Rc::make_mut(&mut v.numericVectorValue).iter_mut().zip(x.iter()).for_each(|(y, &x)| opera(y, op, x));
            }
            (true, Resultado::Matriz(x)) => {
                let m = Rc::make_mut(&mut v.numericMatrixValue);
                req!(m.nrow == x.nrow && m.ncol == x.ncol, "{}", otro(format!("{}x{}", m.nrow, m.ncol), format!("{}x{}", x.nrow, x.ncol)));
                m.cells.iter_mut().zip(&x.cells).for_each(|(y, &x)| opera(y, op, x));
            }
            _ => return throw(format!("You can {verbo} ({signo}) a numeric {cosa} only with a number or another numeric {cosa}.")),
        }
        Ok(())
    }
    fn elemento_de_vector(&mut self, me: &IntRef, c: &[char], mut p: usize, nombre: &str) -> R<()> {
        let Some(e) = Self::indice(c, &mut p, &[']'], false) else { return throw("Missing closing bracket (]) in array element.") };
        let i = self.entero(me, &e, "Element index should be numeric.")?;
        p = salta(c, p + 1);
        let Some((op, l)) = asignacion(c, p) else { return throw(format!("Missing '=', '+=', '-=', '*=' or '/=' after vector element {nombre} [{e}].")) };
        p = salta(c, p + l);
        req!(p < c.len(), "Missing expression after vector element {nombre} [{e}].");
        let x = self.valor_derecho(me, &c[p..], None, "vector element")?;
        let Some(v) = me.borrow().hasVariable(nombre) else { return throw(format!("Vector {nombre} does not exist.")) };
        let mut v = v.borrow_mut();
        dentro(i, v.numericVectorValue.len(), "A vector index", "the index you supplied", "elements")?;
        opera(&mut Rc::make_mut(&mut v.numericVectorValue)[i as usize - 1], op, x);
        Ok(())
    }
    fn elemento_de_matriz(&mut self, me: &IntRef, c: &[char], mut p: usize, nombre: &str) -> R<()> {
        let Some(f) = Self::indice(c, &mut p, &[','], true) else { return throw("Missing comma in matrix indexing.") };
        let i = self.entero(me, &f, "Row number should be numeric.")?;
        p += 1;
        let Some(e) = Self::indice(c, &mut p, &[']'], false) else { return throw("Missing closing bracket (]) in matrix indexing.") };
        let j = self.entero(me, &e, "Column number should be numeric.")?;
        p = salta(c, p + 1);
        let Some((op, l)) = asignacion(c, p) else { return throw(format!("Missing '=', '+=', '-=', '*=' or '/=' after matrix element {nombre} [{f},{e}].")) };
        p = salta(c, p + l);
        req!(p < c.len(), "Missing expression after matrix element {nombre} [{f},{e}].");
        let x = self.valor_derecho(me, &c[p..], None, "matrix element")?;
        let Some(v) = me.borrow().hasVariable(nombre) else { return throw(format!("Matrix {nombre} does not exist.")) };
        let mut v = v.borrow_mut();
        let m = Rc::make_mut(&mut v.numericMatrixValue);
        dentro(i, m.nrow, "A row number", "the row number you supplied", "rows")?;
        dentro(j, m.ncol, "A column number", "the column number you supplied", "columns")?;
        opera(&mut m[(i as usize, j as usize)], op, x);
        Ok(())
    }
}
fn dentro(i: i64, n: usize, que: &str, cual: &str, de: &str) -> R<()> {
    req!(i >= 1, "{que} cannot be less than 1 ({cual} is {i}).");
    let mut may = cual.chars();
    let may: String = may.next().map(|k| k.to_ascii_uppercase()).into_iter().chain(may).collect();
    req!(i <= n as i64, "{que} cannot be greater than the number of {de} (here {n}). {may} is {i}.");
    Ok(())
}

#[cfg(test)]
mod tests_de_rotulos {
    use super::parameterMatchesLabel as m;
    #[test]
    fn rotulos() {
        assert!(m("Pitch ceiling", "Pitch ceiling") && m("Pitch ceiling", "Pitch ceiling (Hz)") && m("a", "a(s)") && m("", ""));
        assert!(!m("Pitch ceiling", "Pitch ceilings") && !m("Pitch ceiling (Hz)", "Pitch ceiling") && !m("a", "a b"));
    }
}
