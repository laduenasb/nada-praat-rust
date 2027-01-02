// SPDX-License-Identifier: GPL-3.0-or-later
//! Lo que el lenguaje necesita del programa: órdenes de menú, lista de objetos, ventana de información y archivos.
//! Todo recibe `&self`: el anfitrión guarda su estado con mutabilidad interior.
use crate::{ejecucion::Stackel, Obj, Praat};
use praat_melder::{throw, R};
use std::{io::{Read, Write}, process::Command, rc::Rc};

#[derive(Clone)]
pub struct ObjetoEnLista { pub id: i64, pub objeto: Obj, pub nombre: String, pub seleccionado: bool }
impl ObjetoEnLista { pub fn nombre_completo(&self) -> String { format!("{} {}", self.objeto.borrow().class_info().name, self.nombre) } }

/// Argumentos de una orden: ya calculados («Orden: 1, "a"») o en texto («Orden... 1 a»).
#[derive(Clone, Copy)]
pub enum Argumentos<'a> { Lista(&'a [Stackel]), Texto(&'a str) }

pub trait Anfitrion {
    /// Sin interfaz, no hay selección. Estos diálogos solo devuelven nombres.
    fn elige_lectura(&self, _titulo: &str) -> String { String::new() }
    fn elige_escritura(&self, _titulo: &str, _nombre: &str) -> String { String::new() }
    fn elige_carpeta(&self, _titulo: &str) -> String { String::new() }

    /// Ejecuta una orden en el dibujo de la ventana Demo.
    fn con_demo(&self, _f: &mut dyn FnMut() -> R<bool>) -> R<bool> { throw("La ventana Demo requiere una interfaz gráfica.") }
    fn demo_titulo(&self, _titulo: &str) -> R<()> { throw("La ventana Demo requiere una interfaz gráfica.") }
    fn demo_muestra(&self) -> R<()> { Ok(()) }
    fn demo_espera(&self, _i: &crate::pausa::Pausa) -> R<()> { throw("Cannot do demoWaitForInput() if the Demo window isn’t visible.") }
    fn demo_sondea(&self, _i: &crate::pausa::Pausa) -> R<()> { Ok(()) }
    fn demo_entrada(&self, _teclas: &str) -> R<bool> { Ok(false) }
    fn demo_clic_en(&self, _izq: f64, _der: f64, _abajo: f64, _arriba: f64) -> R<bool> { Ok(false) }
    fn demo_clic(&self) -> R<bool> { Ok(false) }
    fn demo_x(&self) -> R<f64> { Ok(f64::NAN) }
    fn demo_y(&self) -> R<f64> { Ok(f64::NAN) }
    fn demo_tecla_pulsada(&self) -> R<bool> { Ok(false) }
    fn demo_tecla(&self) -> R<char> { Ok('\0') }
    fn demo_mayusculas(&self) -> R<bool> { Ok(false) }
    fn demo_comando(&self) -> R<bool> { Ok(false) }
    fn demo_opcion(&self) -> R<bool> { Ok(false) }

    /// Editor que abre el guion. El identificador representa una ventana durante toda su vida.
    fn editor_de_inicio(&self) -> Option<usize> { None }
    fn busca_editor_por_nombre(&self, _nombre: &str) -> Option<usize> { None }
    fn busca_editor_por_id(&self, _id: i64) -> Option<usize> { None }
    fn editor_vigente(&self, _editor: usize) -> bool { false }
    fn ejecuta_orden_de_editor(&self, _p: &mut Praat, _i: &crate::IntRef, _editor: usize, _orden: &str, _args: Argumentos) -> R<()> { throw("Editor does not exist.") }

    /// Orden del menú dinámico (depende de la selección). `false` si no existe.
    fn praat_doAction(&self, _p: &mut Praat, _command: &str, _args: Argumentos) -> R<bool> { Ok(false) }
    /// Orden de menú fija.
    fn praat_doMenuCommand(&self, _p: &mut Praat, _command: &str, _args: Argumentos) -> R<bool> { Ok(false) }

    /// praat_runNotebook desde que hace falta la ventana: el cuaderno `archivo` ya leído, con sus inclusiones y sus parámetros en `_i`.
    fn abre_cuaderno(&self, _p: &mut Praat, _i: crate::IntRef, _texto: &[char], _archivo: &str) -> R<()> { praat_melder::throw("Cannot view a notebook from batch.") }

    fn objetos(&self) -> Vec<ObjetoEnLista> { vec![] }
    fn selecciona(&self, _id: i64, _si: bool) {}
    fn elimina(&self, _id: i64) {}

    /// Texto que se añade a la ventana de información.
    fn escribe_info(&self, texto: &str);
    fn vacia_info(&self) {}
    fn aviso(&self, texto: &str);
    /// Los formularios de pausa. Sin ventana, como en Praat por lotes.
    fn pausas(&self) -> Rc<dyn crate::pausa::VentanaDePausa> { Rc::new(crate::pausa::PorLotes) }
    /// gui_trust: ¿deja la persona que el guion haga `accion`? `Some(true)`: y que haga lo que quiera desde ahora; `Some(false)`: solo esto;
    /// error: no. `None`: no hay a quién preguntar, y se niega. Solo se llama si aún no se confía en el guion.
    fn pide_permiso(&self, _guion: Option<&str>, _accion: &str) -> R<Option<bool>> { Ok(None) }
    /// askForTrust. Solo debe dar `true` si la persona lo concede.
    fn pide_confianza(&self, _guion: Option<&str>) -> R<bool> { throw("Pendiente de traducir: askForTrust sin ventanas.") }
    /// Falso dentro de los manuales.
    fn efectos_permitidos(&self) -> bool { true }

    fn lee_archivo(&self, f: &str) -> R<Vec<u8>> { std::fs::read(en_disco(f)).or_else(|e| throw(no_abre("open", f, &e))) }
    fn archivo_legible(&self, f: &str) -> bool { std::fs::File::open(en_disco(f)).is_ok() }
    fn carpeta_existe(&self, f: &str) -> bool { std::path::Path::new(&en_disco(f)).is_dir() }
    // Las que siguen solo se llaman después de comprobar la confianza.
    fn prueba_a_escribir(&self, f: &str, anexa: bool) -> bool { std::fs::OpenOptions::new().create(true).write(!anexa).append(anexa).truncate(!anexa).open(en_disco(f)).is_ok() }
    fn borra_archivo(&self, f: &str) -> R<()> { let _ = std::fs::remove_file(en_disco(f)); Ok(()) }
    /// MelderFile_moveAndOrRename: como `_wrename`, no pisa un archivo que ya exista.
    fn mueve_archivo(&self, a: &str, b: &str) -> R<()> {
        renombra(&en_disco(a), &en_disco(b)).or_else(|e| throw(format!("{}\nCould not rename “{a}” to “{b}”.", match e {
            // De error de Windows a errno, como _dosmaperr de la biblioteca de C; lo que no está en su tabla es EINVAL.
            5 | 16 | 19..=36 | 65 | 82 | 83 | 108 | 132 | 158 | 167 => "A folder in one of the paths doesn’t allow reading and/or writing access.".into(),
            2 | 3 | 15 | 18 | 53 | 67 | 161 | 206 => "A folder or file in the path does not exist.".into(),
            112 => "Folder cannot be extended.".into(),
            80 | 183 => "Unknown error 17.".into(),
            17 => "Unknown error 18.".into(),
            145 => "Unknown error 41.".into(),
            _ => String::from("Invalid path (recursive? dots?)."),
        })))
    }
    fn crea_carpeta(&self, f: &str) -> R<()> { if std::fs::create_dir(en_disco(f)).is_ok() || self.carpeta_existe(f) { Ok(()) } else { throw(format!("Cannot create folder “{f}”.")) } }
    fn escribe_bytes(&self, f: &str, b: &[u8]) -> R<()> { std::fs::write(en_disco(f), b).or_else(|e| throw(no_abre("create", f, &e))) }
    /// dwtools/LongSound_extensions.cpp, LongSounds_appendToExistingSoundFile
    /// y MelderFile_truncate (David Weenink). El destino ya debe existir.
    fn anexa_audio(&self, f: &str, original: &[u8], muestras: &[u8], cabecera: &[u8]) -> R<()> {
        use std::io::{Seek, SeekFrom};
        let mut opciones = std::fs::OpenOptions::new();
        opciones.read(true).write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opciones.share_mode(0);
        }
        let mut archivo = opciones.open(en_disco(f)).or_else(|e| throw(no_abre("append to", f, &e)))?;
        let inicio = archivo.seek(SeekFrom::End(0)).or_else(|e| throw(no_abre("seek in", f, &e)))?;
        if inicio != original.len() as u64 { return throw(format!("File “{f}” changed before appending.")); }
        let mut actualizando = false;
        let resultado = (|| -> std::io::Result<()> {
            archivo.write_all(muestras)?;
            archivo.rewind()?;
            actualizando = true;
            archivo.write_all(cabecera)?;
            archivo.flush()
        })();
        if let Err(error) = resultado {
            let restauracion = if actualizando {
                archivo.rewind().and_then(|_| archivo.write_all(&original[..cabecera.len().min(original.len())]))
            } else { Ok(()) };
            if let Err(e) = archivo.set_len(inicio) {
                return throw(format!("Truncating failed for file “{f}” ({e})."));
            }
            if let Err(e) = restauracion {
                return throw(format!("Cannot restore header of file “{f}” ({e})."));
            }
            return throw(format!("File “{f}” restored to original size ({error})."));
        }
        Ok(())
    }
    fn escribe_texto(&self, f: &str, texto: &str) -> R<()> { std::fs::write(en_disco(f), fin_de_windows(texto)).or_else(|e| throw(no_abre("create", f, &e))) }
    /// MelderFile_appendText: respeta el UTF-16 de un archivo que ya lo sea; si no, UTF-8.
    fn anexa_texto(&self, f: &str, texto: &str) -> R<()> {
        let mut cabeza = [0; 2];
        match std::fs::File::open(en_disco(f)) { Ok(mut a) => { let _ = a.read(&mut cabeza); } Err(_) => return self.escribe_texto(f, texto) }
        let t = fin_de_windows(texto);
        let bytes = match cabeza { [0xfe, 0xff] => t.encode_utf16().flat_map(u16::to_be_bytes).collect(), [0xff, 0xfe] => t.encode_utf16().flat_map(u16::to_le_bytes).collect(), _ => t.into_bytes() };
        std::fs::OpenOptions::new().append(true).open(en_disco(f)).and_then(|mut a| a.write_all(&bytes)).or_else(|e| throw(no_abre("append to", f, &e)))
    }
    fn sistema(&self, orden: &str, salida: bool) -> R<String> {
        ejecuta(if salida { "runSystem$" } else { "runSystem" }, &std::env::var("COMSPEC").unwrap_or("cmd.exe".into()), &format!("/c {orden}"), salida)
    }
    /// runAny_STR con Melder_asynchronous: lanza sin esperar ni recoger la salida. Con `args`, un subproceso.
    fn lanza(&self, orden: &str, args: Option<&[String]>) -> R<()> {
        let (programa, args) = match args {
            None => (std::env::var("COMSPEC").unwrap_or("cmd.exe".into()), format!("/c {orden}")),
            Some(a) => (orden.into(), a.iter().map(|a| entrecomilla(a)).collect::<Vec<_>>().join(" ")),
        };
        let mut c = Command::new(&programa);
        #[cfg(windows)]
        { use std::os::windows::process::CommandExt; c.raw_arg(&args).creation_flags(0x0800_0000); }
        #[cfg(not(windows))]
        c.arg(&args);
        c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        match c.spawn() { Ok(_) => Ok(()), Err(_) => throw(format!("cannot start subprocess <<{programa}>>.")) }
    }
    fn subproceso(&self, orden: &str, args: &[String]) -> R<String> { ejecuta("runSubprocess$", orden, &args.iter().map(|a| entrecomilla(a)).collect::<Vec<_>>().join(" "), true) }
}
/// Melder_peek32toW_fileSystem: la ruta en la forma C de Unicode, con las tildes unidas a su letra (NormalizeString de Windows).
pub fn en_disco(f: &str) -> String {
    #[cfg(windows)]
    if !f.is_ascii() {
        extern "system" { fn NormalizeString(forma: i32, de: *const u16, n: i32, a: *mut u16, na: i32) -> i32; }
        let (de, mut a) = (f.encode_utf16().chain([0]).collect::<Vec<_>>(), vec![0u16; 32768]);
        let n = unsafe { NormalizeString(1, de.as_ptr(), -1, a.as_mut_ptr(), a.len() as i32) };
        if n > 1 { return String::from_utf16_lossy(&a[..n as usize - 1]) }
    }
    f.to_string()
}
/// `MoveFileW`; el error es el de Windows.
fn renombra(a: &str, b: &str) -> Result<(), i32> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" { fn MoveFileW(de: *const u16, a: *const u16) -> i32; }
        let ancho = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        let (a, b) = (ancho(a), ancho(b));
        // SAFETY: las dos cadenas acaban en cero y viven durante la llamada.
        if unsafe { MoveFileW(a.as_ptr(), b.as_ptr()) } != 0 { return Ok(()); }
        Err(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
    }
    #[cfg(not(windows))]
    std::fs::rename(a, b).map_err(|e| e.raw_os_error().unwrap_or(0))
}
/// Comillas de Praat para un argumento: `\"` por comilla y doble barra ante comilla o al final.
fn entrecomilla(a: &str) -> String {
    let (c, mut r) = (a.chars().collect::<Vec<_>>(), String::from("\""));
    for (i, &k) in c.iter().enumerate() {
        match k { '"' => r += "\\\"", '\\' => { let q = c[i..].iter().find(|&&x| x != '\\'); r += if matches!(q, None | Some('"')) { "\\\\" } else { "\\" } } k => r.push(k) }
    }
    r + "\""
}
/// runAny_STR (melder_sysenv.cpp), rama de Windows.
fn ejecuta(quien: &str, programa: &str, args: &str, salida: bool) -> R<String> {
    let mut c = Command::new(programa);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.raw_arg(args).creation_flags(0x0800_0000); }
    #[cfg(not(windows))]
    c.arg(args);
    if !salida { c.stdout(std::process::Stdio::inherit()); }
    let Ok(o) = c.output() else { return throw(format!("{quien}: cannot start subprocess <<{programa}>>.")) };
    let texto = |b: &[u8]| String::from_utf8_lossy(b).replace('\r', "");
    if !o.status.success() { return throw(format!("{}.\n{quien}: subprocess exited with error {}", texto(&o.stderr), o.status.code().unwrap_or(-1))); }
    Ok(texto(&o.stdout))
}
fn fin_de_windows(texto: &str) -> String { texto.replace('\n', "\r\n") }
/// El mensaje de Melder_fopen, con su pista según errno.
pub fn no_abre(que: &str, f: &str, e: &std::io::Error) -> String {
    let win = e.raw_os_error().unwrap_or(0);
    let mut s = format!("{} {que} file “{f}”.", if win == 5 { "No permission to" } else { "Cannot" });
    s += &match win { 2 | 3 => format!("\nHint: one of the folders{} in this file path does not exist.", if que == "open" { " or files" } else { "" }), 5 | 32 => format!("\nNot-so-useful hint: unexpected error 13 ({win})."), _ => format!("\nNot-so-useful hint: unexpected error 22 ({win}).") };
    let raro = |c: Option<char>| matches!(c, Some(' ' | '\t'));
    if f.is_empty() { s += "\nHint: empty file name."; } else if raro(f.chars().next()) { s += "\nHint: file name starts with a space or tab."; }
    else if raro(f.chars().last()) { s += "\nHint: file name ends in a space or tab."; } else if f.contains('\n') { s += "\nHint: file name contains a newline symbol."; }
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;
    struct Mudo;
    impl Anfitrion for Mudo { fn escribe_info(&self, _: &str) {} fn aviso(&self, _: &str) {} }
    #[test]
    fn lanza_sin_esperar() {
        let antes = std::time::Instant::now();
        Mudo.lanza("ping -n 6 127.0.0.1", None).unwrap();
        assert!(antes.elapsed().as_secs() < 3);
        assert!(Mudo.lanza("nada-no-existe", Some(&[])).is_err());
    }
    #[test]
    fn escribe_y_anexa() {
        let f = std::env::temp_dir().join(format!("nada-{}.txt", std::process::id()));
        let f = f.to_str().unwrap();
        Mudo.escribe_texto(f, "á\n").unwrap();
        Mudo.anexa_texto(f, "b\n").unwrap();
        assert_eq!(std::fs::read(f).unwrap(), "á\r\nb\r\n".as_bytes());
        std::fs::write(f, [0xff, 0xfe]).unwrap();
        Mudo.anexa_texto(f, "a").unwrap();
        assert_eq!(std::fs::read(f).unwrap(), [0xff, 0xfe, b'a', 0]);
        Mudo.borra_archivo(f).unwrap();
        assert!(!Mudo.archivo_legible(f));
    }
    #[test]
    fn renombrar_no_pisa() {
        let d = std::env::temp_dir();
        let [a, b] = ["a", "b"].map(|x| d.join(format!("nada-mueve-{}-{x}", std::process::id())).to_string_lossy().into_owned());
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        assert_eq!(Mudo.mueve_archivo(&a, &b).unwrap_err().0, format!("Unknown error 17.\nCould not rename “{a}” to “{b}”."));
        assert_eq!(std::fs::read(&b).unwrap(), b"b");
        std::fs::remove_file(&b).unwrap();
        Mudo.mueve_archivo(&a, &b).unwrap();
        assert_eq!(std::fs::read(&b).unwrap(), b"a");
        assert!(Mudo.mueve_archivo(&a, &b).unwrap_err().0.starts_with("A folder or file in the path does not exist.\n"));
        assert!(Mudo.mueve_archivo(&b, &format!("{a}?")).unwrap_err().0.starts_with("Invalid path (recursive? dots?).\n"));
        std::fs::remove_file(&b).unwrap();
    }
    #[test]
    fn comillas_como_praat() { assert_eq!(entrecomilla(r#"a\b "c\"#), r#""a\b \"c\\""#); }
}
