// SPDX-License-Identifier: GPL-3.0-or-later
//! Une los editores con la ventana de objetos: las órdenes «View & Edit» y las de guiones. praat_installEditor es de sys/praat.cpp, las órdenes
//! PRAAT__ de sys/praat_objectMenus.cpp, y las EDITOR_ y WINDOW_ de fon/praat_Sound.cpp, fon/praat_TextGrid_init.cpp, fon/praat_uvafon_init.cpp y
//! fon/praat_Tiers.cpp y fon/praat_Matrix.cpp. Copyright (C) 1992-2026 Paul Boersma.
use crate::*;
use praat_objetos::clases::{Artword, Sound, Speaker};
use std::cell::RefCell;
use std::rc::Rc;
#[path = "reproducir.rs"]
mod reproducir;

/// Un editor en la lista de objetos.
struct Puesto(Editor);
impl EditorDeObjeto for Puesto {
    fn dataChanged(&self, sender: Option<&Rc<dyn EditorDeObjeto>>) {
        let de = sender.and_then(|s| PUESTOS.with(|p| p.borrow().iter().find(|x| std::ptr::addr_eq(Rc::as_ptr(&x.1), Rc::as_ptr(s))).map(|x| x.0)));
        Editor_dataChanged(self.0, de.unwrap_or(Yo::NULO))
    }
    fn destruye(&self) { forget(self.0) }
    fn referencia_para_guion(&self) -> Option<(usize, String)> {
        if self.0.destruido { None } else { Some((self.0.dir(), self.0.name.clone())) }
    }
}
thread_local! { static PUESTOS: RefCell<Vec<(Editor, Rc<dyn EditorDeObjeto>)>> = RefCell::default(); }
fn puesto(me: Editor) -> Option<Rc<dyn EditorDeObjeto>> { PUESTOS.with(|p| p.borrow().iter().find(|x| x.0 == me).map(|x| x.1.clone())) }
/// praat_new y praat_updateSelection
fn publica(x: Box<dyn Data>) -> R<()> { let r = programa().publica(x); praat_updateSelection(); r }
/// cb_Editor_publication y las variantes que abren un SpectrumEditor.
pub(crate) fn publica_y_abre(x: Box<dyn Data>, espectro: fn(&dyn Data) -> bool) {
    let abre = espectro(&*x);
    if let Err(e) = publica(x).and_then(|_| if abre { orden("EDITOR_ONE_Spectrum_viewAndEdit", &[]).unwrap_or(Ok(())) } else { Ok(()) }) { Melder_flushError(&e, "") }
}
fn es_espectro(x: &dyn Data) -> bool { x.class_info().name == "Spectrum" }
/// praat_installEditor, 2, 3 y N. Si no cabe, el editor se destruye.
pub fn praat_instala(me: impl Into<Editor>, ids: &[i64]) -> R<()> {
    let me: Editor = me.into();
    let x: Rc<dyn EditorDeObjeto> = Rc::new(Puesto(me));
    if let Err(e) = praat_installEditor(&x, ids) { forget(me); return Err(e); }
    PUESTOS.with(|p| p.borrow_mut().push((me, x)));
    Editor_setDestructionCallback(me, Some(Rc::new(|me| if let Some(x) = puesto(me) { praat_Editor_destruction(&x); PUESTOS.with(|p| p.borrow_mut().retain(|x| x.0 != me)) })));
    Editor_setDataChangedCallback(me, Some(Rc::new(|me| if let Some(x) = puesto(me) { praat_Editor_dataChanged(&x) })));
    if me.d_publicationCallback.is_none() { Editor_setPublicationCallback(me, Some(Rc::new(|_, x| { publica_y_abre(x, |_| false); Ok(()) }))) }
    Ok(())
}
/// Un objeto seleccionado: ID_AND_FULL_NAME, su número y el objeto.
struct Elegido { title: String, id: i64, me: Obj }
/// FIND_ONE_WITH_IOBJECT
fn uno(clase: &str) -> R<Elegido> { de_clase(clase).into_iter().next().map_or_else(|| throw(format!("No {clase} selected.")), Ok) }
fn de_clase(clase: &str) -> Vec<Elegido> {
    programa().objetos().into_iter().filter(|o| o.seleccionado && o.clase == clase).filter_map(|o| Some(Elegido { title: o.conId(), id: o.id, me: programa().objeto(o.id)? })).collect()
}
fn con_sonido<T>(o: Option<&Elegido>, f: impl FnOnce(Option<&Sound>) -> T) -> T { match o { Some(o) => { let b = o.me.borrow(); f(b.as_any().downcast_ref::<Sound>()) } None => f(None) } }
/// TextGridEditor retiene al propietario mientras el área usa este puntero.
fn corrector_de(o: &Obj) -> Yo<praat_objetos::clases::SpellingChecker> {
    let mut b = o.borrow_mut();
    b.as_any_mut().downcast_mut::<praat_objetos::clases::SpellingChecker>().map_or(Yo::NULO, |x| Yo::de(x))
}
/// La orden `funcion`, si es de los editores.
pub fn orden(funcion: &str, v: &[(String, Valor)]) -> Option<R<()>> {
    if funcion == "PREFS__PowerCepstrum_CPPcompatibilitySettings" {
        use praat_algoritmos::lpc::PowerCepstrum::*;
        return Some(match v.iter().find(|x| x.0 == "compatibility") {
            Some((_, Valor::Opcion(n @ 1..=2, _))) => {
                PowerCepstrum_CPPcompatibilitySettings(kCepstrum_CPPcompatibility(*n as i32));
                Ok(())
            }
            _ => throw("Invalid CPP compatibility setting."),
        });
    }
    if let Some(resultado) = ajustes_audio::aplica(funcion, v) { return Some(resultado); }
    if let Some(resultado) = reproducir::ejecuta(funcion, v) { return Some(resultado); }
    let texto = |n: &str| v.iter().find(|x| x.0 == n).map_or("", |x| match &x.1 { Valor::Texto(s) => s.as_str(), _ => "" });
    Some(match funcion {
        "MOVIE_Matrix_playMovie" | "MOVIE_Cochleagram_playMovie" | "MOVIE_Spectrogram_playMovie" => (|| {
            let clase = funcion.split('_').nth(1).unwrap();
            let o = uno(clase)?;
            let datos = o.me.borrow();
            crate::pelicula::reproduce(clase, &**datos)
        })(),
        "MOVIE_Artword_Speaker_playMovie" | "MOVIE_Artword_Speaker_Sound_playMovie" => (|| {
            let artword = uno("Artword")?.me.borrow().as_any().downcast_ref::<Artword>().cloned();
            let speaker = uno("Speaker")?.me.borrow().as_any().downcast_ref::<Speaker>().cloned();
            let (Some(artword), Some(speaker)) = (artword, speaker) else {
                return throw("No Artword and Speaker selected.");
            };
            // Las copias quedan con el aviso incluso si se quitan los objetos de la lista.
            let sonido = (funcion == "MOVIE_Artword_Speaker_Sound_playMovie").then(|| uno("Sound")).transpose()?;
            con_sonido(sonido.as_ref(), |sound| crate::pelicula::reproduce_articulacion(artword, speaker, sound))
        })(),
        "PLAY_EACH__Sound_play" => (|| {
            // SoundList_play (fon/Sound_audio.cpp) concatena antes de reproducir.
            // Soltar los préstamos antes de que el altavoz notifique a otro editor.
            let cat = {
                let elegidos = de_clase("Sound");
                if elegidos.is_empty() { return throw("No Sound selected."); }
                let datos: Vec<_> = elegidos.iter().map(|o| o.me.borrow()).collect();
                let lista: Vec<_> = datos.iter().filter_map(|d| d.as_any().downcast_ref::<Sound>()).collect();
                praat_ordenes::fon::Sounds_concatenate(&lista, 0.0)?
            };
            Sound_play_seleccion(&cat, cat.xmin, cat.xmax, false)
        })(),
        "PLAY__stopPlayingSound" => { MelderAudio_stopPlaying(MelderAudio_IMPLICIT); Ok(()) },
        "PLAY_LongSound_playPart" => (|| {
            let tiempo = |n: &str| match v.iter().find(|(k, _)| k == n) {
                Some((_, Valor::Real(t))) => Ok(*t),
                _ => throw("Missing time range."),
            };
            let (desde, hasta) = (tiempo("fromTime")?, tiempo("toTime")?);
            let largos = de_clase("LongSound");
            let espera = largos.len() > 1;
            for o in largos {
                MelderAudio_stopPlaying(MelderAudio_IMPLICIT);
                let pcm = {
                    let mut datos = o.me.borrow_mut();
                    let Some(largo) = datos.as_any_mut().downcast_mut::<praat_objetos::longsound::LongSound>()
                        else { return throw("No LongSound selected."); };
                    prepara_ventana_larga(largo, desde, hasta)?
                };
                if let (Some(pcm), Some(a)) = (pcm, crate::melder::altavoz()) {
                    a.toca_pcm(pcm, None, espera).context(|| format!("{}: not played.", o.title))?;
                }
            }
            Ok(())
        })(),
        "PRAAT__Inspect" => (|| {
            let elegidos: Vec<_> = programa().objetos().into_iter().filter(|o| o.seleccionado).collect();
            if elegidos.is_empty() { return throw("Selection changed!\nNo object selected. Cannot inspect.") }
            for o in elegidos { if let Some(x) = programa().objeto(o.id) { praat_instala(DataEditor_create(&o.conId(), &x)?, &[o.id])? } }
            Ok(())
        })(),
        "PRAAT__newScript" => ScriptEditor_createFromText(Yo::NULO, None).map(|_| ()),
        "PRAAT__openScript" => ScriptEditor_createFromText(Yo::NULO, None).map(TextEditor_showOpen),
        "EDITOR_ONE__Sound_viewAndEdit" => (|| {
            let o = uno("Sound")?;
            let editor = SoundEditor_create(&o.title, o.me)?;
            Editor_setPublicationCallback(editor, Some(Rc::new(|_, x| { publica_y_abre(x, es_espectro); Ok(()) })));
            praat_instala(editor, &[o.id])
        })(),
        "EDITOR_ONE_WITH_ONE_TextGrid_viewAndEdit" => textGrid(None),
        "EDITOR_ONE_WITH_ONE_TextGrid_viewAndEditWithCallback" => textGrid(Some(texto("callbackText"))),
        "EDITOR_ONE__LongSound_view" => uno_solo("LongSound", |t, o| Ok(SoundEditor_create(t, o)?.into())),
        "WINDOW_TextGrid_LongSound_viewAndEdit" => (|| {
            let sonido = uno("LongSound")?;
            for o in de_clase("TextGrid") {
                let editor = TextGridEditor_create(&o.title, o.me, Some(&**sonido.me.borrow()), Yo::NULO, None)?;
                cb_TextGridEditor_publication(editor);
                praat_instala(editor, &[o.id])?;
            }
            Ok(())
        })(),
        "WINDOW_TextGrid_SpellingChecker_viewAndEdit" |
        "WINDOW_TextGrid_LongSound_SpellingChecker_viewAndEdit" => (|| {
            let corrector = uno("SpellingChecker")?;
            let largo = if funcion == "WINDOW_TextGrid_LongSound_SpellingChecker_viewAndEdit" {
                Some(uno("LongSound")?)
            } else { None };
            let sonido = de_clase("Sound").pop();
            for o in de_clase("TextGrid") {
                let mut editor = if let Some(largo) = &largo {
                    TextGridEditor_create(&o.title, o.me, Some(&**largo.me.borrow()), corrector_de(&corrector.me), None)?
                } else {
                    con_sonido(sonido.as_ref(), |s| TextGridEditor_create(&o.title, o.me, s.map(|s| s as &dyn Data), corrector_de(&corrector.me), None))?
                };
                editor.propietarioCorrector = Some(corrector.me.clone());
                praat_instala(editor, &[o.id, corrector.id])?;
            }
            Ok(())
        })(),
        "EDITOR_ONE_Pitch_viewAndEdit" => uno_solo("Pitch", |t, o| Ok(PitchEditor_create(t, o)?.into())),
        "EDITOR_ONE_Spectrogram_view" => uno_solo("Spectrogram", |t, o| Ok(SpectrogramEditor_create(t, o)?.into())),
        "EDITOR_ONE_Spectrum_viewAndEdit" => uno_solo("Spectrum", |t, o| Ok(SpectrumEditor_create(t, o)?.into())),
        "EDITOR_ONE_FormantGrid_edit" => uno_solo("FormantGrid", |t, o| con_nombre(FormantGridEditor_create(t, o)?, "fromFormantGridEditor")),
        "EDITOR_ONE_Manipulation_viewAndEdit" => uno_solo("Manipulation", |t, o| con_nombre(ManipulationEditor_create(t, o)?, "fromManipulationEditor")),
        "EDITOR_ONE_Movie_viewAndEdit" => uno_solo("Movie", |t, o| Ok(MovieWindow_create(t, o)?.into())),
        "EDITOR_ONE_WITH_ONE_PointProcess_viewAndEdit" => con_o_sin_sonido("PointProcess", |t, o, s| Ok(PointEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE_PitchTier_viewAndEdit" => con_o_sin_sonido("PitchTier", |t, o, s| Ok(PitchTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE_IntensityTier_viewAndEdit" => con_o_sin_sonido("IntensityTier", |t, o, s| Ok(IntensityTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE_AmplitudeTier_viewAndEdit" => con_o_sin_sonido("AmplitudeTier", |t, o, s| Ok(AmplitudeTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE_OptimalCeilingTier_edit" => con_o_sin_sonido("OptimalCeilingTier", |t, o, s| Ok(OptimalCeilingTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE__CubeGrid_viewAndEdit" => con_o_sin_sonido("CubeGrid", |t, o, s| Ok(CubeGridEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE__NoulliGrid_viewAndEdit" => con_o_sin_sonido("NoulliGrid", |t, o, s| Ok(NoulliGridEditor_create(t, o, s)?.into())),
        f if f.starts_with("EDITOR_ONE_KlattGrid_edit") => {
            let n = v.iter().find(|x| x.0 == "formantNumber").map_or(1, |x| if let Valor::Entero(n) = x.1 { n } else { 1 });
            uno_solo("KlattGrid", |t, o| KlattGrid_edita(&f["EDITOR_ONE_KlattGrid_edit".len()..], t, o, n))
        }
        "EDITOR_ONE_FormantPath_viewAndEditAlone" => formantPath(false, false),
        "EDITOR_ONE_WITH_ONE_Sound_FormantPath_createFormantPathEditor" => formantPath(true, false),
        "EDITOR_ONE_WITH_ONE_TextGrid_FormantPath_createFormantPathEditor" => formantPath(false, true),
        "EDITOR_ONE_WITH_ONE_AND_ONE__Sound_TextGrid_FormantPath_createFormantPathEditor" => formantPath(true, true),
        "EDITOR_ONE_EEG_viewAndEdit" => uno_solo("EEG", |t, o| {
            let editor = EEGWindow_create(t, o)?;
            Editor_setPublicationCallback(editor, Some(Rc::new(|_, x| { publica_y_abre(x, |x| es_espectro(x) && x.thing().name.as_deref() == Some("slice")); Ok(()) })));
            Ok(editor.into())
        }),
        "EDITOR_ONE_ERP_viewAndEdit" => uno_solo("ERP", |t, o| {
            let editor = ERPWindow_create(t, o)?;
            Editor_setPublicationCallback(editor, Some(Rc::new(|_, x| { publica_y_abre(x, |x| es_espectro(x) && x.thing().name.as_deref() == Some("slice")); Ok(()) })));
            Ok(editor.into())
        }),
        "EDITOR_ONE_WITH_ONE_DurationTier_edit" => con_o_sin_sonido("DurationTier", |t, o, s| Ok(DurationTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE_WITH_ONE_RealTier_viewAndEdit" => con_o_sin_sonido("RealTier", |t, o, s| Ok(RealTierEditor_create(t, o, s)?.into())),
        "EDITOR_ONE__OTGrammar_viewAndEdit" => uno_solo("OTGrammar", |t, o| Ok(OTGrammarEditor_create(t, o)?.into())),
        "EDITOR_ONE__OTMulti_viewAndEdit" => uno_solo("OTMulti", |t, o| Ok(OTMultiEditor_create(t, o)?.into())),
        "EDITOR_ONE_Artword_viewAndEdit" => uno_solo("Artword", |t, o| Ok(ArtwordEditor_create(t, o)?.into())),
        "EDITOR_ONE__Table_viewAndEdit" => uno_solo("Table", |t, o| Ok(TableEditor_create(t, o)?.into())),
        "EDITOR_ONE_Categories_edit" => uno_solo("Categories", |t, o| Ok(CategoriesEditor_create(t, o)?.into())),
        "EDITOR_ONE_Corpus_edit" => corpus("overview", |t, o| Ok(CorpusEditor_create(t, o)?.into())),
        "EDITOR_ONE_Corpus_editSpeakers" => corpus("speakers", |t, o| {
            let mut c: Yo<praat_objetos::clases::Corpus> = Daata::de_obj(&o).hijo();
            let Some(speakers) = c.speakers.as_deref_mut() else { return throw("The corpus has no speakers.") };
            Ok(TableEditor_create(t, Daata::de(speakers))?.into())
        }),
        "EDITOR_ONE_Strings_viewAndEdit" => uno_solo("Strings", |t, o| Ok(StringsEditor_create(t, o)?.into())),
        "WINDOW_ExperimentMFC_run" => (|| {
            let o = de_clase("ExperimentMFC");
            let ids: Vec<i64> = o.iter().map(|o| o.id).collect();
            praat_instala(RunnerMFC_create("listening experiments", o.into_iter().map(|o| o.me).collect())?, &ids)
        })(),
        "CREATION_WINDOW__VowelEditor_create" => (|| praat_instala(con_nombre(VowelEditor_create("VowelEditor")?, "")?, &[]))(),
        "RECORD_ONE__Sound_record_fixedTime" => (|| {
            let campo = |nombre: &str| v.iter().find(|x| x.0 == nombre).map(|x| &x.1);
            let hz = match campo("samplingFrequency") {
                Some(Valor::Opcion(_, s) | Valor::Texto(s)) => s.parse::<f64>().ok(),
                _ => None,
            };
            let Some(hz) = hz.filter(|f| f.is_finite() && *f > 0.0) else { return throw("Invalid sampling frequency."); };
            let Some(Valor::Real(segundos)) = campo("duration") else { return throw("Missing duration."); };
            let mut sonido = Sound_record_fixedTime(hz, *segundos)?;
            sonido.thing_mut().name = Some("untitled".into());
            publica(Box::new(sonido))
        })(),
        "SINGLETON_CREATION_WINDOW__Sound_recordMono" => do_Sound_record(1),
        "SINGLETON_CREATION_WINDOW__Sound_recordStereo" => do_Sound_record(2),
        "PRAAT__newNotebook" => NotebookEditor_createFromText(None).map(|_| ()),
        "PRAAT__openNotebook" => NotebookEditor_createFromText(None).map(TextEditor_showOpen),
        "PRAAT__editButtons" => PRAAT__editButtons(),
        "PRAAT__SearchManual" => abre_introduccion_del_manual().and_then(|m| Manual_search(m, texto("query"))),
        "PRAAT__GoToManualPage" => {
            // LIST entrega el número (desde 1) junto con el título de la página.
            let n = v.iter().find(|x| x.0 == "goToPageNumber").map_or(1, |x| match x.1 {
                Valor::Opcion(n, _) | Valor::Entero(n) => n,
                _ => 1,
            });
            abre_introduccion_del_manual().and_then(|m| HyperPage_goToPage_number(m, n))
        }
        "WINDOW_ManPages_view" => (|| {
            for o in de_clase("ManPages") {
                let p = o.me.borrow().as_any().downcast_ref::<praat_ordenes::manual::Paginas>().expect("ManPages").paginas.clone();
                praat_instala(Manual_de_archivo(p)?, &[o.id])?;
            }
            Ok(())
        })(),
        "READMANY_Data_readFromFile" => return abre_archivo(texto("file")),
        "HELP_SaveManualToHtmlFolder" => return None,
        f => match praat_manual::ayuda::de(f)? {
            praat_manual::ayuda::Ayuda::Pagina(t) => { helpProc(t); Ok(()) }
            praat_manual::ayuda::Ayuda::Busqueda => praat_llama(false, "PRAAT__SearchManual", "Search Praat manual...", false),
        },
    })
}
/// readFromFile, de sys/praat_objectMenus.cpp: los guiones, los cuadernos y los manuales abren su ventana en lugar de entrar en la lista.
fn abre_archivo(archivo: &str) -> Option<R<()>> {
    let f = std::path::Path::new(archivo);
    let mut d = vec![];
    std::io::Read::read_to_end(&mut std::io::Read::take(std::fs::File::open(f).ok()?, 16), &mut d).ok()?;
    let n = archivo.to_lowercase();
    if d.starts_with(b"ManPagesTextFile") {
        return Some((|| {
            let p = praat_manual::Paginas::lee(f)?; // sin efectos fuera: así los corre ya `Trozos`
            Manual_de_archivo(Rc::new(std::cell::RefCell::new(p))).map(|_| ())
        })());
    }
    if d.len() < 2 { return None; }
    // scriptRecognizer va antes que notebookRecognizer
    if d.starts_with(b"#!") || n.ends_with(".praat") || n.ends_with(".html") { return Some(ScriptEditor_createFromScript_canBeNull(Yo::NULO, f).map(|_| ())); }
    if n.ends_with(".praatnb") || n.ends_with(".cpp") { return Some(NotebookEditor_createFromNotebook_canBeNull(f).map(|_| ())); }
    None
}
/// Lo que publique el editor entra en la lista con ese nombre (praat_new (publication.move(), U"from…Editor")).
fn con_nombre(editor: impl Into<Editor>, nombre: &'static str) -> R<Editor> {
    let editor = editor.into();
    Editor_setPublicationCallback(editor, Some(Rc::new(move |_, mut x| { x.thing_mut().name = Some(nombre.into()); publica_y_abre(x, |_| false); Ok(()) })));
    Ok(editor)
}
/// EDITOR_ONE con un editor corriente.
fn uno_solo(clase: &str, crea: impl FnOnce(&str, Obj) -> R<Editor>) -> R<()> {
    let o = uno(clase)?;
    let editor = crea(&o.title, o.me)?;
    praat_instala(editor, &[o.id])
}
/// También los CGNCorpus y los TIMITCorpus.
fn corpus(cual: &str, crea: impl FnOnce(&str, Obj) -> R<Editor>) -> R<()> {
    let o = ["Corpus", "CGNCorpus", "TIMITCorpus"].iter().find_map(|c| uno(c).ok()).map_or_else(|| uno("Corpus"), Ok)?;
    praat_instala(crea(&cat!(o.title, "  –  ", cual), o.me)?, &[o.id])
}
/// EDITOR_ONE_WITH_ONE con un Sound que puede faltar.
fn con_o_sin_sonido(clase: &str, crea: impl FnOnce(&str, Obj, Option<&Sound>) -> R<Editor>) -> R<()> {
    let (o, sonido) = (uno(clase)?, uno("Sound").ok());
    let editor = con_sonido(sonido.as_ref(), |s| crea(&o.title, o.me, s))?;
    praat_instala(editor, &[o.id])
}
fn cb_TextGridEditor_publication(editor: TextGridEditor) {
    Editor_setPublicationCallback(editor, Some(Rc::new(|_, x| { publica_y_abre(x, |x| es_espectro(x) && x.thing().name.as_deref() == Some("slice")); Ok(()) })));
}
fn textGrid(callbackText: Option<&str>) -> R<()> {
    let (o, sonido) = (uno("TextGrid")?, uno("Sound").ok()); // Sound may be null
    let editor = con_sonido(sonido.as_ref(), |s| TextGridEditor_create(&o.title, o.me, s.map(|s| s as &dyn Data), Yo::NULO, callbackText))?;
    cb_TextGridEditor_publication(editor);
    praat_instala(editor, &[o.id])
}
fn formantPath(conSonido: bool, conTextGrid: bool) -> R<()> {
    let o = uno("FormantPath")?;
    let sonido = if conSonido { Some(uno("Sound")?) } else { None };
    let texto = if conTextGrid { Some(uno("TextGrid")?) } else { None };
    let editor = {
        let (s, t) = (sonido.as_ref().map(|x| x.me.borrow()), texto.as_ref().map(|x| x.me.borrow()));
        FormantPathEditor_create(&o.title, o.me, s.as_ref().map(|x| &***x), t.as_ref().map(|x| &***x))?
    };
    Editor_setPublicationCallback(editor, Some(Rc::new(|_, x| { publica_y_abre(x, |_| false); Ok(()) })));
    praat_instala(editor, &[o.id])
}
/// Lo que hace praat_init con los editores: la ventana Info, los guiones y las órdenes.
pub fn instala() {
    praat_pon_ajustes_editor(|funcion, dia| {
        if funcion == "PREFS__PowerCepstrum_CPPcompatibilitySettings" {
            let modelo = praat_algoritmos::lpc::PowerCepstrum::PowerCepstrum_getCPPcompatibility();
            UiForm_setOption(dia, "compatibility", modelo.0);
        } else {
            ajustes_audio::rellena(funcion, dia);
        }
    });
    InfoEditor_injectInformationProc();
    instala_demo();
    instala_entorno_de_editor();
    praat_pon_ordenes_de_editor(orden);
    pon_sinGuardar(Some(Rc::new(|| ScriptEditors_dirty() || NotebookEditors_dirty())));
    pon_nuevo_guion(|me, abre| ScriptEditor_createFromText(me, None).map(|e| if abre { TextEditor_showOpen(e) }));
    pon_guion(|me, _, script| praat_executeScriptFromEditorCommand_en(me, script));
    pon_ayuda(helpProc);
    pon_busca(|| { if let Err(e) = praat_llama(false, "PRAAT__SearchManual", "Search Praat manual...", false) { Melder_flushError(&e, "") } });
    pon_abre_cuaderno(|texto, archivo| cuaderno_en_marcha(texto, Some(archivo)).map(|_| ()));
    al_destruir(Rc::new(ScriptEditor_editorCerrado));
    al_cambiar_nombre(Rc::new(ScriptEditor_editorConNombreNuevo));
}
