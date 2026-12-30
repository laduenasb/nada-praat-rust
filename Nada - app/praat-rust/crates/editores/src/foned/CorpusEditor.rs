// SPDX-License-Identifier: GPL-3.0-or-later
//! foned/CorpusEditor.h y foned/CorpusEditor.cpp: las grabaciones de un Corpus; al pinchar una se abre con su TextGrid.
//! Copyright (C) 2026 Paul Boersma
use crate::*;
use praat_graficos::stat::Table_getStringValue_a;
use praat_objetos::clases::{Corpus, Sound};

editor! { structCorpusEditor as CorpusEditor : structTableEditor => structTableEditor, structEditor, structDataGui ; { corpus: Option<Obj> = None } }
/// Data_readFromFile, con el intérprete y la lista de objetos del programa.
pub(crate) fn Data_readFromFile(f: &str) -> R<Option<Box<dyn Data>>> {
    let c = conector();
    let funcion = praat_ordenes::registro::registro().funciones.get("READMANY_Data_readFromFile").expect("registro");
    c.con_praat(|p| praat_ordenes::archivos::Data_readFromFile(&mut praat_ordenes::contexto::Ctx { p, h: &c.anfitrion.ventana, a: Default::default(), f: funcion, titulo: "" }, f))
}
fn abre(me: CorpusEditor) -> R<()> {
    let (obj, table) = (me.corpus.clone().expect("corpus"), me.table());
    let mut corpus: Yo<Corpus> = Daata::de_obj(&obj).hijo();
    let celda = |columna: i64| Table_getStringValue_a(&table, me.selectedRow, columna).to_string();
    let rowTitle = celda(3);
    let mut soundFile = conector().con_praat(|p| p.relativePathToFolder(corpus.folderWithSoundFiles.as_deref().unwrap_or("")))?;
    for i in 1..=3 { if !soundFile.ends_with('\\') { soundFile.push('\\') } soundFile += &celda(i) }
    let sound = Data_readFromFile(&soundFile)?;
    let clase = sound.as_ref().map_or("(null)", |x| x.class_info().name);
    let Some(sound) = sound.filter(|x| x.as_any().is::<Sound>()) else { return throw(cat!("File “", soundFile, "” contains a ", clase, " instead of a sound.")) };
    let o = programa().objetos().into_iter().find(|o| programa().objeto(o.id).is_some_and(|x| std::rc::Rc::ptr_eq(&x, &obj))).expect("el corpus está en la lista");
    let Some(textGrid) = corpus.textGrids.at.get_mut(me.selectedRow as usize - 1) else { return throw("Assertion failed: el corpus tiene menos TextGrids que grabaciones.") }; // aquí Praat se cierra
    let textgridEditor = TextGridEditor_create(&cat!(o.conId(), "  –  ", rowTitle), Daata::de(textGrid), Some(&*sound), Yo::NULO, None)?;
    ordenes::praat_instala(textgridEditor, &[o.id])
}
pub fn CorpusEditor_create(title: &str, corpus: Obj) -> R<CorpusEditor> {
    let mut me: CorpusEditor = Thing_new(&cCorpusEditor);
    (|| {
        let mut c: Yo<Corpus> = Daata::de_obj(&corpus).hijo();
        let Some(recordings) = c.recordings.as_deref_mut() else { return throw("The corpus has no recordings.") };
        TableEditor_init(me, title, Daata::de(recordings))
    })().context(|| "CorpusEditor not created.".into())?;
    me.corpus = Some(corpus);
    Ok(me)
}
pub struct claseCorpusEditor; pub const cCorpusEditor: claseCorpusEditor = claseCorpusEditor;
impl Clase for claseCorpusEditor {
    fn nombre(&self) -> &'static str { "CorpusEditor" }
    fn madre(&self) -> &'static dyn Clase { &cTableEditor }
    fn v_clickCell(&self, dg: DataGui, row: i64, column: i64, shiftKeyPressed: bool) -> R<bool> {
        cTableEditor.v_clickCell(dg, row, column, shiftKeyPressed)?;
        if column == 3 { abre(dg.como())? }
        Ok(true)
    }
}
