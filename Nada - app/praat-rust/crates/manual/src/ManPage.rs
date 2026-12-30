// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/ManPage.cpp, sys/ManPage.h y sys/ManPage_enums.h. Copyright (C) 1996-2025 Paul Boersma.
use praat_melder::{throw, MelderError, R};
use std::path::Path;

macro_rules! tipos { ($($n:literal $t:ident $s:literal $($alt:literal)?;)*) => {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(i32)]
    pub enum kManPage_type { $($t = $n,)* }
    impl kManPage_type {
        pub const TODOS: &'static [Self] = &[$(Self::$t,)*];
        pub fn getText(self) -> &'static str { match self { $(Self::$t => $s,)* } }
        pub fn nombre(self) -> &'static str { match self { $(Self::$t => stringify!($t),)* } }
        /// -1 si no existe; «\t» es el valor por defecto y «\n» el último.
        pub fn getValue(texto: &str) -> i32 {
            use praat_numeros::str32::Melder_equ_firstCharacterCaseInsensitive as igual;
            $(if igual(texto, $s) $(|| igual(texto, $alt))? { return $n })*
            match texto { "\t" => 3, "\n" => 31, _ => -1 }
        }
    }
} }
tipos! {
    1 INTRO "intro"; 2 ENTRY "entry"; 3 NORMAL "normal"; 4 LIST_ITEM "list_item"; 5 TERM "term" "tag"; 6 DEFINITION "definition";
    7 CODE "code"; 8 PROTOTYPE "prototype"; 9 EQUATION "formula"; 10 PICTURE "picture"; 11 SCRIPT "script";
    12 LIST_ITEM1 "list_item1"; 13 LIST_ITEM2 "list_item2"; 14 LIST_ITEM3 "list_item3";
    15 TERM1 "term1" "tag1"; 16 TERM2 "term2" "tag2"; 17 TERM3 "term3" "tag3";
    18 DEFINITION1 "definition1"; 19 DEFINITION2 "definition2"; 20 DEFINITION3 "definition3";
    21 CODE1 "code1"; 22 CODE2 "code2"; 23 CODE3 "code3"; 24 CODE4 "code4"; 25 CODE5 "code5";
    26 CAPTION "caption"; 27 QUOTE "quote"; 28 QUOTE1 "quote1"; 29 QUOTE2 "quote2"; 30 QUOTE3 "quote3"; 31 SUBHEADER "subheader";
}
use kManPage_type as T;
impl T {
    pub fn de(n: i32) -> Option<T> { Self::TODOS.get((n - 1) as usize).copied() }
    pub fn esTerm(self) -> bool { self == T::TERM || (T::TERM1..=T::TERM3).contains(&self) }
    pub fn esCode(self) -> bool { self == T::CODE || (T::CODE1..=T::CODE5).contains(&self) }
    pub fn esListItem(self) -> bool { self == T::LIST_ITEM || (T::LIST_ITEM1..=T::LIST_ITEM3).contains(&self) }
    pub fn esDefinition(self) -> bool { self == T::DEFINITION || (T::DEFINITION1..=T::DEFINITION3).contains(&self) }
}

#[derive(Clone, Debug)]
pub struct ManPage_Paragraph {
    pub tipo: kManPage_type,
    pub text: Option<String>,
    /// Pulgadas, para PICTURE y SCRIPT. Una altura de 0.001 quiere decir «sin dibujo».
    pub width: f64, pub height: f64,
    /// Nombre de la función de C++ que hace el dibujo (PICTURE).
    pub draw: Option<String>,
    /// Lo que escribió el trozo al ejecutarse; None: todavía no se ha ejecutado.
    pub cacheInfo: Option<String>,
}
impl ManPage_Paragraph {
    pub fn new(tipo: kManPage_type, text: String) -> Self { Self { tipo, text: Some(text), width: 0.0, height: 0.0, draw: None, cacheInfo: None } }
    pub fn couldVerbatim(&self) -> bool { self.tipo == T::SCRIPT || self.tipo.esCode() }
}
#[derive(Clone, Debug, Default)]
pub struct ManPage {
    /// Grabaciones de los párrafos SCRIPT. El intérprete proporciona el tipo
    /// concreto para que el manual no dependa de la biblioteca gráfica.
    pub cacheGraphics: std::cell::OnceCell<std::rc::Rc<dyn std::any::Any>>,
    pub title: String, pub signature: String,
    pub paragraphs: Vec<ManPage_Paragraph>,
    /// Índices desde 0 en `ManPages::pages`.
    pub linksHither: Vec<usize>, pub linksThither: Vec<usize>,
    pub recordingTime: f64,
    pub verbatimAware: bool,
}
impl ManPage {
    pub fn invalidateCache(&mut self) {
        self.cacheGraphics.take();
        for p in &mut self.paragraphs { p.cacheInfo = None }
    }
}

/// Quien ejecuta los trozos de guion: `../ordenes` con una lista de objetos y una ventana de dibujo propias, vacías al empezar la página.
pub trait Interprete {
    /// Antes del primer trozo de la página: objetos nuevos, numerados desde 1.
    fn empieza(&mut self) {}
    /// `trozo`: índice del párrafo, para guardar su dibujo. Lo escrito en la ventana Info se añade a `info`, también si acaba en error.
    /// `siguen`: el trozo ve las variables de los anteriores.
    fn runDown(&mut self, trozo: usize, programa: &str, siguen: bool, carpeta: Option<&Path>, info: &mut String) -> R<()>;
    /// Al acabar la página: quitar los objetos.
    fn acaba(&mut self) {}
}
/// Sin intérprete: si la página tiene trozos, es un error, no una página incompleta.
pub struct SinInterprete;

/// El programa que se ejecuta para el trozo `ipar`: su texto y los de los demás trozos que son un procedimiento entero.
pub fn programa(page: &ManPage, ipar: usize) -> String {
    let texto = |p: &ManPage_Paragraph| p.text.clone().unwrap_or_default();
    let mut s = texto(&page.paragraphs[ipar]);
    for (j, p) in page.paragraphs.iter().enumerate() {
        if j != ipar && p.tipo == T::SCRIPT {
            let t = texto(p);
            if t.starts_with("\tprocedure ") && t.ends_with("\tendproc\n") { s += &t }
        }
    }
    s
}
/// Ejecuta una vez todos los trozos y guarda lo que escriben. Devuelve el mensaje que Praat enseña en un aviso si alguno falla.
pub fn ManPage_runAllChunksToCache(me: &mut ManPage, interprete: Option<&mut dyn Interprete>, rootDirectory: Option<&Path>) -> R<Option<String>> {
    let trozos: Vec<usize> = (0..me.paragraphs.len()).filter(|&i| me.paragraphs[i].tipo == T::SCRIPT).collect();
    if trozos.is_empty() || me.paragraphs[trozos[0]].cacheInfo.is_some() { return Ok(None) }
    let Some(interprete) = interprete else {
        return throw(format!("Page “{}” contains script chunks, which cannot be run here.", me.title));
    };
    let mut fallo: Option<(usize, String)> = None;
    interprete.empieza();
    for (n, &ipar) in trozos.iter().enumerate() {
        let mut info = String::new();
        if fallo.is_some() {
            info += "\\#{**ERROR** This code chunk was not run,}\n    because an error occurred in an earlier chunk.\n";
        } else if let Err(MelderError(e)) = interprete.runDown(ipar, &programa(me, ipar), n > 0, rootDirectory, &mut info) {
            // El texto de Melder_getError acaba en un salto de línea.
            let e = if e.ends_with('\n') { e } else { e + "\n" };
            info += &format!("\\#{{**AN ERROR OCCURRED IN THIS CODE CHUNK:**\n{e}\n");
            fallo = Some((n + 1, e));
        }
        me.paragraphs[ipar].cacheInfo = Some(info);
    }
    interprete.acaba();
    Ok(fallo.map(|(n, e)| format!("Error in code chunk {n}.\n{e}")))
}
