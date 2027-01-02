// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/praat_script.cpp (Paul Boersma): ejecución de una orden y de guiones.
//! Las órdenes antiguas que escriben o lanzan programas (unix, system, filedelete, fileappend, fappendinfo) pasan aquí por la misma confianza que las nuevas; en el original no la piden.
use crate::{anfitrion::{Argumentos, ObjetoEnLista}, carpeta_de, ejecucion::{req, Stackel}, ejecucion_objetos::clase, interprete::{at, Interpreter, ReturnType, Script}, kar::*, IntRef, Praat};
use praat_melder::{throw, Context, MelderError, R};
use std::{cell::Cell, rc::Rc};

const MAXIMUM_NUMBER_OF_FIELDS: usize = 50;

impl Praat {
    fn praat_findObjectFromString(&mut self, i: &IntRef, string: &str) -> R<ObjetoEnLista> {
        let string = string.trim_start_matches(' ');
        (|| {
            if string.starts_with(|c: char| c.is_ascii_uppercase()) {
                let Some((c, dado)) = string.split_once(' ') else { return throw("Missing space in name.") };
                let busca = |c: &str| self.anfitrion.objetos().into_iter().rev().find(|o| o.objeto.borrow().class_info().name == c && o.nombre == dado);
                if let Some(o) = busca(c) { return Ok(o); }
                if let Some(o) = busca(clase(c)?.name) { return Ok(o); }
                throw("No object with that name.")
            } else {
                let id = self.Interpreter_numericExpression(i, string)? as i64;
                self.praat_findObjectById(id)
            }
        })().context(|| format!("Object \"{string}\" does not exist."))
    }

    fn parseCommaSeparatedArguments(&mut self, i: &IntRef, a: &[char]) -> R<Vec<Stackel>> {
        let mut args = vec![];
        let (mut depth, mut p, mut inicio) = (0, 0, 0);
        loop {
            let fin = p >= a.len();
            match at(a, p) {
                c if fin || (c == ',' && depth == 0) => {
                    req!(args.len() < MAXIMUM_NUMBER_OF_FIELDS, "Cannot have more than {MAXIMUM_NUMBER_OF_FIELDS} arguments");
                    let e: String = a[inicio.min(a.len())..p.min(a.len())].iter().collect();
                    args.push(self.Interpreter_anyExpression(i, &e)?.into());
                    inicio = p + 1;
                }
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                '"' => loop {
                    p += 1;
                    if p >= a.len() { break; } // el original seguiría leyendo más allá del final
                    if a[p] == '"' { if at(a, p + 1) == '"' { p += 1; } else { break; } }
                },
                _ => {}
            }
            if fin { return Ok(args); }
            p += 1;
        }
    }

    /// `false`: la orden iba con nocheck y falló.
    pub fn praat_executeCommand(&mut self, i: &IntRef, command: &str) -> R<bool> {
        i.borrow_mut().returnType = ReturnType::VOID_;
        let c: Vec<char> = command.chars().collect();
        let (c0, c1) = (at(&c, 0), at(&c, 1));
        if matches!(c0, '\0' | '#' | '!' | ';') { return Ok(true); }
        let a = self.anfitrion.clone();
        let ninguno = || for o in a.objetos() { a.selecciona(o.id, false); };
        if matches!(c0, '.' | '+' | '-') && c1.is_ascii_uppercase() {
            let o = self.praat_findObjectFromString(i, &command[1..])?;
            if c0 == '.' { ninguno(); }
            a.selecciona(o.id, c0 != '-');
            return Ok(true);
        }
        if !Melder_isLetter(c0) || Melder_isUpperCaseLetter(c0) { return self.orden_de_menu(i, command, &c); }
        let efectos = |que: &str| if a.efectos_permitidos() { Ok(()) } else { throw(format!("The script command “{que}” is not available inside manuals.")) };
        if let Some(r) = command.strip_prefix("select ") {
            if r.starts_with("all") && matches!(at(&c, 10), '\0' | ' ' | '\t') { for o in a.objetos() { a.selecciona(o.id, true); } }
            else { let o = self.praat_findObjectFromString(i, r)?; ninguno(); a.selecciona(o.id, true); }
        } else if let Some(r) = command.strip_prefix("plus ") {
            let o = self.praat_findObjectFromString(i, r)?;
            a.selecciona(o.id, true);
        } else if let Some(r) = command.strip_prefix("minus ") {
            let o = self.praat_findObjectFromString(i, r)?;
            a.selecciona(o.id, false);
        } else if let Some(r) = command.strip_prefix("echo ") {
            self.Melder_information(r);
        } else if command.starts_with("clearinfo") {
            self.Melder_clearInfo();
        } else if let Some(r) = command.strip_prefix("print ") {
            self.MelderInfo_write(r);
            self.MelderInfo_drain();
        } else if command.starts_with("printtab") {
            self.MelderInfo_write("\t");
            self.MelderInfo_drain();
        } else if let Some(r) = command.strip_prefix("printline") {
            if let Some(r) = r.strip_prefix(' ') { self.MelderInfo_write(r); }
            self.MelderInfo_write("\n");
            self.MelderInfo_drain();
        } else if let Some(r) = command.strip_prefix("fappendinfo ") {
            let f = self.relativePathToFile(r)?;
            self.confianza_de(i, &format!("append some text to the file\n“{f}”"))?;
            a.anexa_texto(&f, self.Melder_getInfo())?;
        } else if let Some((que, r)) = ["unix ", "unix_nocheck ", "system ", "system_nocheck "].iter().find_map(|p| Some((p.trim_end(), command.strip_prefix(p)?))) {
            efectos(que)?;
            self.confianza_de(i, &format!("run the system command:\n“{r}”"))?;
            let hecho = if self.asincrono > 0 { a.lanza(r, None).map(|()| String::new()) } else { a.sistema(r, false) };
            if !que.ends_with("nocheck") {
                hecho.context(|| if que == "unix" { format!("Unix command “{r}” returned error status;\nif you want to ignore this, use `unix_nocheck' instead of `unix'.") } else { format!("System command “{r}” returned error status;\nif you want to ignore this, use “system_nocheck” instead of “system”.") })?;
            }
        } else if let Some(r) = command.strip_prefix("nowarn ") {
            self.sinAvisos += 1;
            let hecho = self.praat_executeCommand(i, r);
            self.sinAvisos -= 1;
            return hecho;
        } else if let Some(r) = command.strip_prefix("noprogress ") {
            return praat_melder::progreso::sin_progreso(|| self.praat_executeCommand(i, r));
        } else if let Some(r) = command.strip_prefix("asynchronous ") {
            self.asincrono += 1;
            let hecho = self.praat_executeCommand(i, r);
            self.asincrono -= 1;
            return hecho;
        } else if let Some(r) = command.strip_prefix("nocheck ") {
            return Ok(self.praat_executeCommand(i, r).unwrap_or(false));
        } else if let Some(r) = command.strip_prefix("demo ") {
            // sys/praat_script.cpp: autoDemoOpen solo abarca esta orden.
            return a.con_demo(&mut || self.praat_executeCommand(i, r));
        } else if command.starts_with("pause ") || command == "pause" {
            self.theInterpreter = Some(i.clone());
            a.pausas().pauseScript(&self.pausa(), if command == "pause" { "..." } else { &command[6..] })?;
        } else if let Some(r) = command.strip_prefix("execute ") {
            self.praat_runOldExecuteCommand(r)?;
        } else if let Some(r) = command.strip_prefix("editor") {
            efectos("editor")?;
            if let Some(nombre) = r.strip_prefix(' ').filter(|_| Melder_isLetter(at(&c, 7))) {
                i.borrow_mut().editor_dinamico = Some(self.editor_por_nombre(nombre)?);
            } else if r.is_empty() {
                Self::restaura_editor(i, "script command")?;
            } else {
                self.Interpreter_numericExpression(i, command)?;
            }
        } else if command.starts_with("endeditor") {
            efectos("endeditor")?;
            i.borrow_mut().editor_dinamico = None;
        } else if let Some(r) = command.strip_prefix("filedelete ") {
            efectos("filedelete")?;
            let r = r.trim_start_matches([' ', '\t']);
            req!(!r.is_empty(), "Missing file name after “filedelete”.");
            let f = self.relativePathToFile(r)?;
            self.confianza_de(i, &format!("delete the file\n“{f}”"))?;
            a.borra_archivo(&f)?;
        } else if let Some(r) = command.strip_prefix("fileappend ") {
            efectos("fileappend")?;
            let r = r.trim_start_matches([' ', '\t']);
            req!(!r.is_empty(), "Missing file name after “fileappend”.");
            let (ruta, resto) = if let Some(r) = r.strip_prefix('"') {
                let (mut ruta, r, mut k) = (String::new(), r.chars().collect::<Vec<_>>(), 0);
                while k < r.len() { if r[k] == '"' { k += 1; if at(&r, k) != '"' { break; } } ruta.push(r[k]); k += 1; }
                (ruta, r[k..].iter().collect::<String>())
            } else { let n = r.find([' ', '\t']).unwrap_or(r.len()); (r[..n].to_string(), r[n..].to_string()) };
            if let Some(texto) = resto.strip_prefix([' ', '\t']) {
                let f = self.relativePathToFile(&ruta)?;
                self.confianza_de(i, &format!("append some text to the file\n“{f}”"))?;
                a.anexa_texto(&f, texto)?;
            }
        } else {
            self.Interpreter_numericExpression(i, command)?; // Interpreter_voidExpression
        }
        Ok(true)
    }

    fn orden_de_menu(&mut self, i: &IntRef, command: &str, c: &[char]) -> R<bool> {
        // Separa la orden de sus argumentos: por dos puntos o por tres puntos.
        let (mut hasDots, mut hasColon) = (false, false);
        let (mut fin, mut arguments) = (c.len(), c.len());
        for k in 0..c.len() {
            if c[k] == ':' {
                hasColon = true;
                if k + 1 < c.len() { req!(c[k + 1] == ' ', "There should be a space after the colon."); fin = k + 1; arguments = k + 2; }
                break;
            }
            if c[k] == '.' && at(c, k + 1) == '.' && at(c, k + 2) == '.' {
                hasDots = true;
                if k + 3 < c.len() { req!(c[k + 3] == ' ', "There should be a space after the three dots."); fin = k + 3; arguments = k + 4; }
                break;
            }
        }
        let solo: String = c[..fin].iter().collect();
        let texto: String = c[arguments.min(c.len())..].iter().collect();
        let lista = if hasColon { self.parseCommaSeparatedArguments(i, &c[arguments.min(c.len())..])? } else { vec![] };
        let command2 = if hasColon { solo.replacen(':', "...", 1) } else { solo.clone() };
        let args = if hasColon { Argumentos::Lista(&lista) } else { Argumentos::Texto(&texto) };
        let a = self.anfitrion.clone();
        self.theInterpreter = Some(i.clone());
        if let Some(editor) = self.editor_activo(i) {
            a.ejecuta_orden_de_editor(self, i, editor, &command2, args)?;
            return Ok(true);
        }
        if !a.efectos_permitidos() && ["Save ", "Write ", "Append to ", "Export ", "Quit"].iter().any(|x| command.starts_with(x)) {
            return throw("Commands that write files (including Quit) are not available inside manuals.");
        }
        let sobra = hasDots && texto.ends_with(' ');
        let consejo = |r: R<bool>, comillas: (&str, &str)| match r { Err(e) if sobra => Err(MelderError(format!("{}\nIt may be helpful to remove the trailing spaces in {}{texto}{}.", e.0, comillas.0, comillas.1))), r => r };
        if consejo(a.praat_doAction(self, &command2, args), ("\"", "\""))? || consejo(a.praat_doMenuCommand(self, &command2, args), ("“", "”"))? { return Ok(true); }
        let n = solo.chars().count();
        let o: Vec<char> = solo.chars().collect();
        let no = format!("Command “{solo}” not available for current selection.");
        throw(if solo.starts_with("ARGS ") { "Command “ARGS” no longer supported. Instead use “form” and “endform”.".into() }
            else if solo.contains('=') { format!("Command “{solo}” not recognized.\nProbable cause: you are trying to use a variable name that starts with {}.", if o[0] == '_' { "an underscore" } else { "a capital letter" }) }
            else if n >= 1 && Melder_isHorizontalSpace(o[n - 1]) { format!("{no} It may be helpful to remove the trailing spaces.") }
            else if n >= 2 && Melder_isHorizontalSpace(o[n - 2]) && o[n - 1] == ':' { format!("{no} It may be helpful to remove the space before the colon.") }
            else if solo.starts_with("\"ooTextFile\"") { format!("{no} It is possible that this file is not a Praat script but a Praat data file that you can open with “Read from file...”.") }
            else { no })
    }

    pub(crate) fn editor_activo(&self, i: &IntRef) -> Option<usize> {
        i.borrow().editor_dinamico.filter(|&editor| self.anfitrion.editor_vigente(editor))
    }

    pub(crate) fn editor_por_nombre(&self, nombre: &str) -> R<usize> {
        let nombre = nombre.trim_start_matches(' ');
        self.anfitrion.busca_editor_por_nombre(nombre)
            .map_or_else(|| throw(format!("Editor \"{nombre}\" does not exist.")), Ok)
    }

    pub(crate) fn restaura_editor(i: &IntRef, origen: &str) -> R<()> {
        let mut i = i.borrow_mut();
        req!(i.editor_de_origen.is_some(), "The {origen} “editor” requires an argument when called from outside an editor.");
        i.editor_dinamico = i.editor_de_origen;
        Ok(())
    }

    /// Lee un guion y le incluye los archivos que pida, con nombres relativos a su carpeta.
    fn lee_guion(&mut self, f: &str) -> R<Vec<char>> {
        let mut t: Vec<char> = self.MelderFile_readText(f)?.chars().collect();
        self.en_carpeta(carpeta_de(f), |s| s.Melder_includeIncludeFiles(&mut t, false))?;
        Ok(t)
    }
    // Sin pila (una fórmula escrita en una ventana) no hay de quién heredar: no se confía.
    fn hereda(&self) -> bool { self.interpretes.last().is_some_and(|p| p.borrow().script.as_ref().is_none_or(|s| s.confiado.get())) }

    /// runScript.
    pub fn praat_runScript(&mut self, fileName: &str, args: &[Stackel]) -> R<()> {
        if let Some(r) = self.sigue_el_siguiente() { return r; }
        let f = self.relativePathToFile(fileName)?;
        (|| {
            let t = self.lee_guion(&f)?;
            let editor = self.interpretes.last().and_then(|i| self.editor_activo(i));
            let me = self.crea_interprete(Some(&f), editor)?;
            me.borrow_mut().Interpreter_readParameters(&t)?;
            self.Interpreter_getArgumentsFromArgs(&me, args)?;
            me.borrow_mut().script = Some(self.recuerda(&f, self.hereda()));
            self.runDown(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    /// praat_runNotebook. Los argumentos se comprueban al leer los parámetros y no se usan, como en Praat.
    pub fn praat_runNotebook(&mut self, fileName: &str) -> R<()> {
        if let Some(r) = self.sigue_el_siguiente() { return r; }
        let f = self.relativePathToFile(fileName)?;
        (|| {
            let t = self.MelderFile_readText(&f)?;
            req!(t.starts_with('"'), "File “{f}” is not a Praat notebook.");
            let t = self.lee_guion(&f)?;
            let editor = self.interpretes.last().and_then(|i| self.editor_activo(i));
            let me = self.crea_interprete(Some(&f), editor)?;
            me.borrow_mut().Interpreter_readParameters(&t)?;
            self.anfitrion.clone().abre_cuaderno(self, me, &t, &f)
        })().context(|| format!("Notebook “{f}” not completed."))
    }
    /// praat_runScriptWithForm: con su propia pila de intérpretes y sin heredar la confianza. Sin formulario se ejecuta; con él hace falta la ventana.
    pub fn praat_runScriptWithForm(&mut self, fileName: &str) -> R<()> {
        let f = self.relativePathToFile(fileName)?;
        (|| {
            let t = self.lee_guion(&f)?;
            let me = self.crea_interprete(Some(&f), None)?;
            me.borrow_mut().script = Some(self.recuerda(&f, false));
            req!(me.borrow_mut().Interpreter_readParameters(&t)? == 0, "Pendiente de traducir: la ventana del formulario de runScriptWithForm.");
            self.en_pila_nueva(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    /// praat_executeScriptFromFileNameWithArguments: lo que lanza un botón o un programa ajeno, siempre sin confianza.
    pub fn praat_executeScriptFromFileNameWithArguments(&mut self, nameAndArguments: &str) -> R<()> {
        let (ruta, arguments) = separa(nameAndArguments);
        let f = self.relativePathToFile(&ruta)?;
        (|| {
            let t = self.lee_guion(&f)?;
            let me = self.Interpreter_createFromEnvironment(Some(&f))?;
            me.borrow_mut().Interpreter_readParameters(&t)?;
            self.Interpreter_getArgumentsFromString(&me, &arguments)?;
            me.borrow_mut().script = Some(self.recuerda(&f, false));
            self.en_pila_nueva(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    fn en_pila_nueva(&mut self, me: IntRef, t: &[char]) -> R<()> {
        let fuera = std::mem::take(&mut self.interpretes);
        let r = self.runDown(me, t);
        self.interpretes = fuera;
        r
    }
    fn praat_runOldExecuteCommand(&mut self, nameAndArguments: &str) -> R<()> {
        let (ruta, arguments) = separa(nameAndArguments);
        let f = self.relativePathToFile(&ruta)?;
        if let Some(r) = self.sigue_el_siguiente() { return r; }
        (|| {
            let t = self.lee_guion(&f)?;
            let me = self.crea_interprete(Some(&f), None)?;
            me.borrow_mut().Interpreter_readParameters(&t)?;
            self.Interpreter_getArgumentsFromString(&me, &arguments)?;
            me.borrow_mut().script = Some(self.recuerda(&f, self.hereda()));
            self.runDown(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    /// El guion que se pide por la línea de órdenes.
    pub fn praat_executeScriptFromCommandLine(&mut self, fileName: &str, argv: &[String], fullTrust: bool) -> R<()> {
        let f = self.relativePathToFile(fileName)?;
        (|| {
            let t = self.lee_guion(&f)?;
            let me = self.crea_interprete(Some(&f), None)?;
            me.borrow_mut().Interpreter_readParameters(&t)?;
            self.Interpreter_getArgumentsFromCommandLine(&me, argv)?;
            me.borrow_mut().script = Some(self.recuerda(&f, fullTrust));
            self.runDown(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    /// praat_executeScript_noGUI: complementos y mensajes de otros programas. No lee formulario y usa su propia pila.
    pub fn praat_executeScript_noGUI(&mut self, fileName: &str, fullTrust: bool) -> R<()> {
        let f = self.relativePathToFile(fileName)?;
        (|| {
            let t = self.lee_guion(&f)?;
            let me = self.crea_interprete(Some(&f), None)?;
            let trusted = fullTrust && t.iter().collect::<String>().contains("\n# --FULL-TRUST\n");
            me.borrow_mut().script = Some(Rc::new(Script { ruta: f.clone(), confiado: Cell::new(trusted) }));
            self.en_pila_nueva(me, &t)
        })().context(|| format!("Script “{f}” not completed."))
    }
    /// praat_executeCommandFromStandardInput (`praat -`): una orden por línea. Acaba con el error
    /// «Cannot read input.» cuando no hay más entrada, como el original.
    pub fn praat_executeCommandFromStandardInput(&mut self, programName: &str) -> R<()> {
        use std::io::Write;
        let me = self.crea_interprete(None, None)?;
        loop {
            print!("{programName} > ");
            let _ = std::io::stdout().flush();
            let Some(command8) = lee_entrada(&mut std::io::stdin().lock()) else { return throw("Cannot read input.") };
            let command32: String = praat_melder::readtext::decode(&command8)?.into_iter().collect();
            if let Err(e) = self.praat_executeCommand(&me, &command32) {
                let _ = std::io::stdout().flush();
                eprintln!("Error: {}\n{programName}: Command “{}” not executed.\n", e.0, String::from_utf8_lossy(&command8));
            }
        }
    }
    /// Guion sin archivo.
    pub fn praat_executeScriptFromText(&mut self, text: &str) -> R<()> {
        self.ejecuta_texto(text, None)
    }

    pub fn praat_executeScriptFromText_en_editor(&mut self, text: &str, editor: usize) -> R<()> {
        self.ejecuta_texto(text, Some(editor))
    }

    fn ejecuta_texto(&mut self, text: &str, editor: Option<usize>) -> R<()> {
        (|| {
            let me = self.crea_interprete(None, editor)?;
            self.en_pila_nueva(me, &text.chars().collect::<Vec<_>>())
        })().context(|| "Script not completed.".into())
    }
    /// Interpreter_rememberScript: si el guion ya se conocía, la confianza solo puede subir.
    fn recuerda(&self, f: &str, fullTrust: bool) -> Rc<Script> {
        for i in &self.interpretes {
            if let Some(s) = i.borrow().script.as_ref().filter(|s| s.ruta == f) { if fullTrust { s.confiado.set(true); } return s.clone(); }
        }
        Rc::new(Script { ruta: f.into(), confiado: Cell::new(fullTrust) })
    }
    pub fn Interpreter_createFromEnvironment(&mut self, file: Option<&str>) -> R<IntRef> {
        self.crea_interprete(file, self.anfitrion.editor_de_inicio())
    }
    pub(crate) fn crea_interprete(&self, file: Option<&str>, editor: Option<usize>) -> R<IntRef> {
        let mut me = Interpreter::default();
        me.workingDirectory = file.map_or_else(|| self.carpeta.clone(), carpeta_de);
        me.editor_de_origen = editor;
        me.editor_dinamico = editor;
        Ok(Rc::new(std::cell::RefCell::new(me)))
    }
}
/// `fgets (command8, 999, stdin)`: hasta 998 bytes, sin el fin de línea; `None` al acabarse la entrada.
fn lee_entrada(f: &mut impl std::io::BufRead) -> Option<Vec<u8>> {
    use std::io::{BufRead, Read};
    let mut b = Vec::new();
    if f.take(998).read_until(b'\n', &mut b).ok()? == 0 { return None }
    if let Some(n) = b.iter().position(|c| *c == b'\n' || *c == 0) { b.truncate(n) }
    Some(b)
}
/// Nombre de archivo (quizá entre comillas) y resto.
fn separa(s: &str) -> (String, String) {
    let s = s.trim_start_matches([' ', '\t']);
    let (ruta, r) = match s.strip_prefix('"') { Some(s) => s.split_once('"').unwrap_or((s, "")), None => { let n = s.find(' ').unwrap_or(s.len()); (&s[..n], &s[n..]) } };
    (ruta.into(), r.strip_prefix(' ').unwrap_or(r).into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn lineas_de_la_entrada_estandar() {
        let largo = "x".repeat(1000);
        let texto = format!("uno\r\n\n{largo}\nfin");
        let mut f = std::io::Cursor::new(texto.into_bytes());
        let mut lee = || super::lee_entrada(&mut f).map(|b| String::from_utf8(b).unwrap());
        assert_eq!(lee().unwrap(), "uno\r");
        assert_eq!(lee().unwrap(), "");
        assert_eq!(lee().unwrap().len(), 998);
        assert_eq!(lee().unwrap(), "xx");
        assert_eq!(lee().unwrap(), "fin");
        assert_eq!(lee(), None);
    }
}
