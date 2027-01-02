// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/FileInMemory.cpp (David Weenink, Paul Boersma): archivos en memoria con las funciones de stdio, y su prueba.
//! El FILE de referencia se abre en binario con std::fs::File.
//! Incluye los recuentos disponibles del informe de sys/praat_statistics.cpp.
use super::*;
use crate::fon::Strings_createAsFileList;

pub fn apunta(t: &mut Tabla) {
    // sys/praat_statistics.cpp (Paul Boersma, David Weenink).
    t.insert("INFO_NONE__reportMemoryUse", |c| {
        use praat_melder::ftoa::big_integer;

        let objetos = big_integer(c.h.lista.borrow().len() as i64);
        let cosas = praat_objetos::thing::total_things();
        let widgets = c.h.cuenta_widgets.get().map_or_else(String::new, |cuenta| {
            format!("   Motif widgets: {}\n", big_integer(cuenta()))
        });
        let menus = big_integer(c.h.menus.borrow().len() as i64);
        let acciones = big_integer(c.h.acciones.borrow().len() as i64);
        let mut historial = match praat_melder::alloc::history() {
            Some(h) => format!(
                "Memory history of this session (Rust global allocator):\n   Total created: {} ({} bytes)\n   Total deleted: {}\n   Reallocations: {} moving, {} in situ\n",
                big_integer(h.created), big_integer(h.bytes), big_integer(h.deleted),
                big_integer(h.moving), big_integer(h.in_situ),
            ),
            None => "Allocation counts and sizes, memory history of this session,\nand history of all sessions are unavailable in this edition.\n".to_owned(),
        };
        if let (Some(stats), Some(h)) = (crate::estadisticas::statistics(), praat_melder::alloc::history()) {
            historial.push_str(&format!(
                "\nHistory of all sessions from {} until today:\n   Sessions: {} interactive, {} batch\n   Total memory use: {} bytes\n",
                stats.dateOfFirstSession, big_integer(stats.interactiveSessions),
                big_integer(stats.batchSessions), big_integer((stats.memory as i64).saturating_add(h.bytes)),
            ));
        }
        c.informa(&format!(
            "Memory use by Praat:\n\n\
             Currently in use:\n\
             \x20  Things: {cosas} (objects in list: {objetos})\n{widgets}\n\
             {historial}\n\
             Number of fixed menu commands: {menus}\n\
             Number of dynamic menu commands: {acciones}\n"
        ));
        Ok(())
    });
}

#[cfg(test)]
mod pruebas_informe {
    use crate::anfitrion::Ventana;
    use praat_interprete::Praat;
    use praat_melder::ftoa::big_integer;
    use std::rc::Rc;

    #[test]
    fn informe_de_memoria_cuenta_las_listas_activas() {
        let ventana = Rc::new(Ventana::new());
        let mut praat = Praat::new(ventana.clone());
        let menus = ventana.menus.borrow().len() as i64;
        let acciones = ventana.acciones.borrow().len() as i64;

        ventana.ejecuta_de_ventana(
            &mut praat, false, "INFO_NONE__reportMemoryUse", "Report memory use", &[],
        ).unwrap();
        let informe = praat.Melder_getInfo();
        assert!(informe.starts_with("Memory use by Praat:\n\nCurrently in use:\n"));
        assert!(informe.contains("(objects in list: 0)"));
        assert!(informe.contains("Allocation counts and sizes, memory history of this session,\n"));
        assert!(informe.ends_with(&format!(
            "Number of fixed menu commands: {}\nNumber of dynamic menu commands: {}\n",
            big_integer(menus), big_integer(acciones),
        )));

        praat.praat_executeScriptFromText(concat!(
            "Create simple Matrix: \"m\", 2, 2, \"0\"\n",
            "Create simple Matrix: \"n\", 2, 2, \"0\"\n",
            "Add menu command: \"Objects\", \"New\", \"Prueba informe\", \"\", 0, \"\"\n",
            "Add action command: \"Matrix\", 0, \"\", 0, \"\", 0, \"Prueba informe\", \"\", 0, \"\"\n",
            "informe$ = Report memory use\n",
            "assert index (informe$, \"(objects in list: 2)\") > 0\n",
            "Remove\n",
            "Report memory use\n",
        )).unwrap();
        let informe = praat.Melder_getInfo();
        assert!(informe.contains("(objects in list: 1)"));
        assert!(informe.ends_with(&format!(
            "Number of fixed menu commands: {}\nNumber of dynamic menu commands: {}\n",
            big_integer(menus + 1), big_integer(acciones + 1),
        )));
    }
}

pub struct FileInMemory { pub ruta: String, datos: Vec<u8>, posicion: i64, eof: bool, devuelto: Option<u8> }
pub enum Origen { Principio, Actual, Fin }
impl FileInMemory {
    pub fn rewind(&mut self) { self.posicion = 0; self.eof = false; self.devuelto = None }
    pub fn fclose(&mut self) { self.rewind() }
    pub fn feof(&self) -> bool { self.eof }
    pub fn ftell(&self) -> i64 { self.posicion }
    pub fn fseek(&mut self, d: i64, o: Origen) -> i32 {
        let p = d + match o { Origen::Principio => 0, Origen::Actual => self.posicion, Origen::Fin => self.datos.len() as i64 };
        if p < 0 { return -1; }
        self.posicion = p; self.devuelto = None; self.eof = false;
        0
    }
    /// La línea con su salto, sin el nulo final; `None` al acabarse el archivo.
    pub fn fgets(&mut self, tamano: usize) -> Option<Vec<u8>> {
        if tamano == 0 { return None; }
        if tamano == 1 { return Some(vec![]); }
        if self.eof { return None; }
        let p = self.posicion as usize;
        if p >= self.datos.len() { self.eof = true; return None; }
        let n = (tamano - 1).min(self.datos.len() - p);
        let mut v = vec![self.devuelto.take().unwrap_or(self.datos[p])];
        while v.len() < n && *v.last().unwrap() != b'\n' { v.push(self.datos[p + v.len()]); }
        self.eof = *v.last().unwrap() != b'\n';
        self.posicion += v.len() as i64;
        Some(v)
    }
    /// Elementos enteros leídos; los bytes de un último elemento incompleto también se copian, como en C.
    pub fn fread(&mut self, d: &mut Vec<u8>, tamano: usize, cuantos: usize) -> usize {
        let pedidos = tamano.saturating_mul(cuantos);
        if pedidos == 0 { return 0; }
        let quedan = self.datos.len() as i64 - self.posicion;
        if quedan <= 0 { self.eof = true; return 0; }
        let enteros = cuantos.min(quedan as usize / tamano);
        if enteros < cuantos { self.eof = true; }
        let (p, n) = (self.posicion as usize, pedidos.min(quedan as usize));
        d.clear(); d.extend(&self.datos[p..p + n]);
        if let Some(x) = self.devuelto.take() { d[0] = x; }
        self.posicion += n as i64;
        enteros
    }
    pub fn fgetc(&mut self) -> i32 { let mut v = vec![]; self.fread(&mut v, 1, 1); if self.eof { -1 } else { v[0].into() } }
    pub fn ungetc(&mut self, x: u8) { self.posicion -= 1; self.devuelto = Some(x) }
}
pub struct FileInMemorySet(Vec<FileInMemory>);
impl FileInMemorySet {
    pub fn createFromDirectoryContents(dirpath: &str, globo: &str) -> R<Self> {
        (|| {
            let l = Strings_createAsFileList(&format!("{dirpath}/{globo}"))?;
            if l.strings.is_empty() { return throw("No files found."); }
            // La ruta se queda relativa y con sus barras.
            l.strings.iter().flatten().map(|x| {
                let ruta = format!("{dirpath}/{x}");
                let datos = std::fs::read(&ruta).or_else(|_| throw(format!("File is not readable.\nFileInMemory not created from file “{ruta}”.")))?;
                Ok(FileInMemory { ruta, datos, posicion: 0, eof: false, devuelto: None })
            }).collect::<R<Vec<_>>>().map(FileInMemorySet)
        })().context(|| format!("FileInMemorySet not created from directory \"{dirpath}\" for files that match \"{globo}\"."))
    }
    /// `None` es ENOENT.
    pub fn fopen(&mut self, ruta: &str) -> Option<&mut FileInMemory> { self.0.iter_mut().find(|x| x.ruta == ruta) }
}

const CARPETA: &str = "examples/FileInMemory";
fn exige(si: bool, que: &str) -> R<()> { if si { Ok(()) } else { throw(que) } }
fn testOneFile(c: &Ctx, s: &mut FileInMemorySet, r: &mut String, nombre: &str, contenido: &[u8]) -> R<()> {
    use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
    fn io<T>(result: std::io::Result<T>) -> R<T> {
        result.or_else(|e| throw(format!("File I/O: {e}")))
    }
    let lineas: Vec<&[u8]> = contenido.split_inclusive(|b| *b == b'\n').collect();
    let n = contenido.len();
    let relativa = format!("{CARPETA}/{nombre}");
    let completa = c.p.relativePathToFile(&relativa)?;
    *r += &format!("Testing file \"{nombre}\" with {} lines and {n} bytes.\nTesting fopen...\n\tTrying to open file-in-memory via full path:\n\t\t\"{completa}\"...\n", lineas.len());
    exige(s.fopen(&completa).is_none(), "FileInMemory should have been null.")?;
    *r += &format!("\t\t\t... not opened\n\tTrying to open file-in-memory via raw file name:\n\t\t\"{nombre}\"...\n");
    exige(s.fopen(nombre).is_none(), "FileInMemory should still have been null.")?;
    *r += &format!("\t\t\t... not opened\n\tTrying to open file-in-memory via relative path:\n\t\t\"{relativa}\"...\n");
    let mut disco = io(std::fs::File::open(&completa))?;
    let Some(f) = s.fopen(&relativa) else { return throw("FileInMemory should exist.") };
    *r += "\t\t\t... opened\nTesting fseek, ftell, feof...\n";
    f.fseek(0, Origen::Fin);
    let length = io(disco.seek(SeekFrom::End(0)))?;
    exige(length == n as u64, &format!("The file should have {n} bytes, not {length}."))?;
    io(disco.rewind())?;
    let mut lector = BufReader::new(&mut disco);
    exige(f.ftell() == n as i64, &format!("The file-in-memory should have {n} bytes, not {}", f.ftell()))?;
    *r += "Testing fgets, rewind, ftell, feof...\n";
    f.rewind();
    let mut posicion = 0;
    for (i, l) in lineas.iter().enumerate() {
        let k = i + 1;
        let mut linea = Vec::new();
        io(lector.by_ref().take(199).read_until(b'\n', &mut linea))?;
        exige(linea == *l, &format!("Unexpected contents of file line {k}."))?;
        let x = f.fgets(200).map_or_else(|| throw(format!("Fim-line {k} should exist.")), Ok)?;
        exige(x == *l, &format!("Fim-line {k} (\"{}\") should have been \"{}\".", String::from_utf8_lossy(&x), String::from_utf8_lossy(l)))?;
        posicion += l.len() as i64;
        exige(io(lector.stream_position())? == posicion as u64, &format!("Unexpected file position after line {k}."))?;
        exige(f.ftell() == posicion, &format!("After line {k} the file-in-memory should be at position {posicion}, not {}.", f.ftell()))?;
        if k == lineas.len() { exige(f.feof() != l.ends_with(b"\n"), "At the end of the file-in-memory, we haven't yet read beyond it.")?; }
    }
    exige(io(lector.fill_buf())?.is_empty(), "Expected end of file after the last line.")?;
    drop(lector);
    exige(f.fgets(200).is_none(), &format!("Fim-line {} should not exist.", lineas.len() + 1))?;
    exige(f.feof(), "Past the end of the file-in-memory, the end-of-file indicator should have been set.")?;
    *r += "Testing rewind, ftell, feof...\n";
    f.rewind();
    exige(f.ftell() == 0 && !f.feof(), "FileInMemory_rewind")?;
    io(disco.rewind())?;
    exige(io(disco.stream_position())? == 0, "File rewind failed.")?;
    *r += "Testing fread, ftell, feof...\n";
    let mut b = vec![];
    // Tamaño, cuántos, si se vuelve antes al principio y lo que se escribe tras los números.
    for (tamano, cuantos, vuelve, sangria) in [(1, 14, true, "\t"), (1, 195, false, ""), (1, n, true, ""), (7, 2, true, "")] {
        if vuelve { f.rewind(); io(disco.rewind())?; }
        let antes = f.ftell() as usize;
        let mut bytes = Vec::new();
        io(disco.by_ref().take((tamano * cuantos) as u64).read_to_end(&mut bytes))?;
        let leidos = bytes.len() / tamano;
        b.clear();
        let k = f.fread(&mut b, tamano, cuantos);
        let entero = cuantos == n && tamano == 1 && vuelve && sangria.is_empty();
        *r += &if entero { format!("Read {leidos} and {k} bytes\n") } else { format!("{sangria}Read {leidos} and {k} elements of size {tamano}.\n") };
        exige(leidos == k && bytes == b, "File and file-in-memory differ in fread.")?;
        exige(io(disco.stream_position())? == f.ftell() as u64, "File positions differ after fread.")?;
        let espera = cuantos.min((n - antes) / tamano);
        exige(k == espera, &format!("Expected to read {espera} elements from file-in-memory, not {k}."))?;
        let p = antes + (cuantos * tamano).min(n - antes);
        exige(f.ftell() == p as i64, &format!("Expected file-in-memory position {p}, not {}.", f.ftell()))?;
        exige(f.feof() == (espera < cuantos), &format!("FileInMemory_fread should {}have its end-of-file indicator set (size {tamano}, count {cuantos}).", if f.feof() { "not " } else { "" }))?;
    }
    *r += "Testing fgetc...\n";
    f.rewind();
    io(disco.rewind())?;
    let mut byte = [0u8];
    for (i, x) in contenido.iter().enumerate() {
        io(disco.read_exact(&mut byte))?;
        exige(byte[0] == *x, &format!("Unexpected file character #{}.", i + 1))?;
        let y = f.fgetc();
        exige(y == *x as i32, &format!("FileInMemory_fgetc: character #{} should be {x} but is {y}.", i + 1))?;
        exige(!f.feof(), "FileInMemory_fgetc: we should not be past the end yet.")?;
    }
    exige(io(disco.read(&mut byte))? == 0, "File character should be EOF.")?;
    let y = f.fgetc();
    exige(y == -1, &format!("FIM_fgetc: character should be EOF (-1) but is {y}."))?;
    exige(f.feof(), "FIM_fgetc: we should not be past the end yet.")?;
    *r += "Testing fseek, ftell...\n";
    for (p, bien, donde) in [(0, 0, 0), (n as i64, 0, n as i64), (14, 0, 14), (1000, 0, 1000), (-1000, -1, 1000), (-1, -1, 1000)] {
        // SeekFrom::Start sólo admite posiciones positivas. Para un destino
        // negativo, pedir el desplazamiento equivalente desde la posición actual.
        let destino = if p < 0 { SeekFrom::Current(p - io(disco.stream_position())? as i64) } else { SeekFrom::Start(p as u64) };
        exige(disco.seek(destino).is_ok() == (bien == 0) && io(disco.stream_position())? == donde as u64,
            &format!("File seek to position {p} failed to leave position {donde}."))?;
        exige(f.fseek(p, Origen::Principio) == bien && f.ftell() == donde, &format!("FileInMemory_fseek to position {p}: position is at {} instead of {donde}.", f.ftell()))?;
    }
    f.fclose();
    *r += &format!("File \"{nombre}\" was handled correctly\n\n");
    Ok(())
}
pub fn test_FileInMemory_io(c: &Ctx, r: &mut String) -> R<()> {
    (|| {
        let mut s = FileInMemorySet::createFromDirectoryContents(CARPETA, "*")?;
        for (n, x) in [("threeLinesWithFinalNewline", "abcd\nef\nghijk\n"), ("threeLinesWithoutFinalNewline", "lmno\n\npqrstuvwxyz"), ("threeLinesWithThreeNulls", "lmn\0\n\npqrst\0vwx\0z"), ("threeEmptyLines", "\n\n\n"),
            ("oneLineWithFinalNewline", "abcdefghijk\n"), ("oneLineWithoutFinalNewline", "abcdefghijk"), ("oneEmptyLine", "\n"), ("emptyFile", "")] {
            let n = format!("{n}.txt");
            testOneFile(c, &mut s, r, &n, x.as_bytes()).context(|| format!("Test on file \"{n}\" failed."))?;
        }
        *r += "test_FileInMemory_io: OK\n";
        Ok(())
    })().context(|| "FileInMemory test failed.".into())
}
