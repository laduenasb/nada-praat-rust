// SPDX-License-Identifier: GPL-3.0-or-later
//! EEG/praat_EEG.cpp (Paul Boersma), dwtools/praat_BSS_init.cpp, praat_David_init.cpp, praat_MDS_init.cpp, praat_MultiSampledSpectrogram.cpp
//! y LPC/praat_LPC_init.cpp (David Weenink): funciones de C++ con dos firmas, fórmulas y clases con métodos virtuales.
use super::*;
use praat_objetos::enums::*;
use formulas::nombre;
use praat_objetos::clases::*;
fn es_log(o: &Obj) -> bool { isa(&**o.borrow(), "ConstantQLog2FSpectrogram") }
fn bin(o: &Obj, i: i64) -> Obj { let b = std::mem::take(&mut cambia::<MultiSampledSpectrogram>(o).frequencyBins.at[u(i)]); std::rc::Rc::new(std::cell::RefCell::new(Box::new(b) as Box<dyn praat_objetos::thing::Data>)) }
fn devuelve(o: &Obj, i: i64, b: &Obj) { let x = std::mem::take(&mut *cambia::<FrequencyBin>(b)); cambia::<MultiSampledSpectrogram>(o).frequencyBins.at[u(i)] = x }
fn multi_formula(c: &mut Ctx, o: &Obj, f: &str) -> R<()> {
    (|| {
        let nx = ver::<MultiSampledSpectrogram>(o).nx;
        for ifreq in 1..=nx {
            let b = bin(o, ifreq);
            let r = (|| -> R<()> {
                formulas::compila(c, Some(&b), f, formula::EXPRESSION_TYPE_NUMERIC)?;
                let (ny, nx) = { let m = ver::<FrequencyBin>(&b); (m.ny, m.nx) };
                for i in 1..=ny { for j in 1..=nx { let x = formulas::celda(c, i, j)?; cambia::<FrequencyBin>(&b).z[p(i, j)] = x } }
                Ok(())
            })().context(|| format!("{}: formula not completed.", nombre(&b)));
            devuelve(o, ifreq, &b); r?;
        }
        Ok(())
    })().context(|| format!("{}: formula not completed.", nombre(o)))
}
fn multi_formula_part(c: &mut Ctx, o: &Obj, f: &str) -> R<()> {
    let (t1, t2, mut f1, mut f2, log) = (c.a.r("fromTime"), c.a.r("toTime"), c.a.r("fromFrequency"), c.a.r("toFrequency"), es_log(o));
    (|| {
        let (mut a, mut b) = (0, 0);
        let n = { let me = ver::<MultiSampledSpectrogram>(o);
            let (fx1, fnyquist) = (a_hertz(log, me.x1), a_hertz(log, me.xmax));
            if f1 == f2 && f1 == 0.0 { f1 = fx1; f2 = fnyquist }
            if !(f2 >= fx1 && f1 <= f2 && f1 < fnyquist) { return throw(format!("At least one of the frequencies needs to be in the interval from {} to {} Hz.", d(fx1), d(fnyquist))) }
            Melder_clip(fx1, &mut f1, fnyquist); Melder_clip(fx1, &mut f2, fnyquist);
            Sampled_getWindowSamples(&me, de_hertz(log, f1), de_hertz(log, f2), &mut a, &mut b) };
        if n > 0 { for i in a..=b { let q = bin(o, i); let r = formulas::Matrix_formula_part(c, &q, t1, t2, 0.5, 2.5, f); devuelve(o, i, &q); r? } }
        Ok(())
    })().context(|| format!("{}: formula not completed on part.", nombre(o)))
}
/// praat_David_init.cpp: la celda más cercana, sin interpolar.
fn Matrix_getValueAtNearestColRow(me: &Matrix, x: f64, y: f64) -> f64 {
    if !(y >= me.ymin && y <= me.ymax && x >= me.xmin && x <= me.xmax) { return undefined }
    let j = Matrix_xToNearestColumn(me, x).unwrap_or(1).max(1).min(me.nx); let i = Matrix_yToNearestRow(me, y).unwrap_or(1).max(1).min(me.ny);
    me.z[p(i, j)]
}
fn Sound_to_KlattGrid_simple(c: &Ctx, me: &Sound) -> R<KlattGrid> {
    let a = |q: &str| c.a.r(q);
    (|| {
        let (dt, n) = (a("timeStep"), c.a.i("numberOfFormants"));
        let mut sound = copia(me);
        Vector_subtractMean(&mut sound);
        let formant = Sound_to_Formant_burg(&sound, dt, n as f64, a("formantCeiling"), a("windowLength"), a("preEmphasisFrequency"))?;
        let formantGrid = Formant_downto_FormantGrid(&formant)?;
        let pitch = Sound_to_Pitch(&sound, dt, a("pitchFloor"), a("pitchCeiling"))?;
        let pitchTier = Pitch_to_PitchTier(&pitch)?;
        let intensity = Sound_to_Intensity(&sound, a("pitchFloorForIntensity"), dt, c.a.b("subtractMean"))?;
        let intensityTier = Intensity_downto_IntensityTier(&intensity)?;
        let mut thee = alg::KlattGrid_create(me.xmin, me.xmax, n, 1, 1, 1, 1, n, 1);
        alg::KlattGrid_replacePitchTier(&mut thee, &pitchTier)?;
        alg::KlattGrid_replaceFormantGrid(&mut thee, kKlattGridFormantType::ORAL, &formantGrid)?;
        alg::KlattGrid_replaceVoicingAmplitudeTier(&mut thee, &intensityTier)?;
        Ok(thee)
    })().context(|| format!("{}: no simple KlattGrid created.", messageName(me)))
}
fn _Label_to_TextGrid(l: &Label, tmin: f64, tmax: f64) -> R<TextGrid> {
    let mut g = TextGrid_createWithoutTiers(tmin, tmax)?;
    for x in &l.items {
        let v = &x.as_any().downcast_ref::<Tier>().expect("Tier").items;
        let mut k = IntervalTier_create(tmin, tmax)?;
        if !v.is_empty() {
            k.intervals.at.clear();
            for (i, a) in v.iter().enumerate() {
                let nombre = a.thing().name.clone().unwrap_or_default();
                let a = a.as_any().downcast_ref::<Autosegment>().expect("Autosegment");
                k.intervals.at.push(TextInterval_create(if i == 0 { tmin } else { a.xmin }, if i + 1 == v.len() { tmax } else { a.xmax }, &nombre)?.into());
            }
        }
        g.tiers.as_mut().unwrap().items.push(Box::new(k));
    }
    Ok(g)
}
/// Ninguna orden la llama en Praat.
pub fn Label_to_TextGrid(me: &Label, duration: f64) -> R<TextGrid> {
    let (tmin, tmax) = if duration == 0.0 { praat_algoritmos::fon3::Label_suggestDomain(me) } else { (0.0, duration) };
    _Label_to_TextGrid(me, tmin, tmax).context(|| format!("{}: not converted to TextGrid.", messageName(me)))
}
macro_rules! metrica { ($t:ident $n:literal $f:ident) => { $t.insert($n, |c| {
    let k = kOTGrammar_createMetricsGrammar_initialRanking(c.a.i("initialRanking") as i32); let b = |q: &str| c.a.b(q);
    let r = alg::$f(k, c.a.i("trochaicityConstraint"), b("includeFootBimoraic"), b("includeFootBisyllabic"), b("includePeripheral"), c.a.i("nonfinalityConstraint"), b("overtFormsHaveSecondaryStress"), b("includeClashAndLapse"), b("includeCodas"))?;
    c.nuevo(r, k.text())
}); } }
pub fn apunta(t: &mut Tabla) {
    // fon/TextGrid.cpp: _Label_to_TextGrid usa `intervalTier` después de moverlo: con algún Tier, Praat se cierra siempre; aquí sale lo que pretende.
    t.insert("NEW1_Label_Sound_to_TextGrid", |c| {
        let ((l, _), (s, n)) = (c.uno::<Label>(), c.uno::<Sound>());
        let r = {
            let (l, s) = (ver::<Label>(&l), ver::<Sound>(&s));
            _Label_to_TextGrid(&l, s.xmin, s.xmax)?
        };
        c.nuevo(r, &n)
    });
    t.insert("QUERY_ONE_FOR_STRING__Polygon_getLocationOfPoint", |c| {
        let eps = c.a.r("eps"); if !(eps >= 0.0) { return throw("The precision cannot be negative.") }
        let (o, _) = c.uno::<Polygon>(); let x = alg::Polygon_getLocationOfPoint(&ver::<Polygon>(&o), c.a.r("x"), c.a.r("y"), eps) as i64;
        c.informa(if x == Polygon_INSIDE as i64 { "I" } else if x == alg::Polygon_OUTSIDE as i64 { "O" } else if x == alg::Polygon_EDGE as i64 { "E" } else { "V" }); Ok(())
    });
    t.insert("CONVERT_TWO_TO_ONE__TextGrids_to_Table_textAlignment", |c| {
        let ((a, n), (b, m)) = c.dos::<TextGrid>();
        let r = TextGrids_to_Table_textAlignment_o(&ver::<TextGrid>(&a), c.a.i("targetTierNumber"), &ver::<TextGrid>(&b), c.a.i("sourceTierNumber"), None)?; c.nuevo(r, &format!("{n}_{m}"))
    });
    t.insert("CONVERT_ONE_AND_ONE_TO_MULTIPLE__SoundSet_Table_getRandomizedPatterns", |c| {
        let ((a, _), (b, _)) = (c.uno::<SoundSet>(), c.uno::<Table>()); let (mut x, mut y) = (PatternList::default(), PatternList::default());
        SoundSet_Table_getRandomizedPatterns(&ver::<SoundSet>(&a), &mut cambia::<Table>(&b), c.a.s("columnName"), c.a.i("numberOfPatterns"), c.a.i("inputSize"), c.a.i("outputSize"), Some(&mut x), Some(&mut y))?;
        c.nuevo(x, "inputs")?; c.nuevo(y, "outputs")
    });
    metrica!(t "CREATE_ONE__Create_metrics_grammar" OTGrammar_create_metrics);
    metrica!(t "CREATE_ONE__Create_multi_level_metrics_grammar" OTMulti_create_metrics);
    t.insert("CREATE_ONE__Create_tongue_root_grammar", |c| {
        let k = kOTGrammar_createTongueRootGrammar_ranking(c.a.i("ranking") as i32);
        let r = alg::OTGrammar_create_tongueRoot_grammar(kOTGrammar_createTongueRootGrammar_constraintSet(c.a.i("constraintSet") as i32), k)?; c.nuevo(r, k.text())
    });
    for n in ["QUERY_ONE_FOR_REAL__FilterBank_getValueInCell", "QUERY_ONE_FOR_REAL__BandFilterSpectrogram_getValueInCell"] { t.insert(n, |c| {
        let (o, _) = c.uno::<Matrix>(); let x = Matrix_getValueAtNearestColRow(&ver::<Matrix>(&o), c.a.r("time"), c.a.r("frequency")); c.real(x, ""); Ok(())
    }); }
    t.insert("CONVERT_EACH_TO_ONE__Sound_to_KlattGrid_simple", |c| { for (o, n) in c.todos::<Sound>() { let r = Sound_to_KlattGrid_simple(c, &ver::<Sound>(&o))?; c.nuevo(r, &n)? } Ok(()) });
    crate::modifica!(t, "MODIFY_EACH__TextGridNavigator_findFirst", TextGridNavigator, |me, _a| {
        let x = me.xmin - 0.1;
        TextGridNavigator_findNextAfterTime(me, x)?;
    });
    crate::modifica!(t, "MODIFY_EACH__TextGridNavigator_findLast", TextGridNavigator, |me, _a| {
        let x = me.xmax + 0.1;
        TextGridNavigator_findPreviousBeforeTime(me, x)?;
    });
    t.insert("CONVERT_EACH_TO_ONE__MultiSampledSpectrogram_to_Sound_frequencyBin", |c| {
        let i = c.a.i("frequencyBinNumber");
        for (o, n) in c.todos::<MultiSampledSpectrogram>() {
            let r = { let me = ver::<MultiSampledSpectrogram>(&o);
                (|| { if !(i > 0 && i <= me.nx) { return throw(format!("The frequency bin number should be in the interval from 1 to {}.", me.nx)) } FrequencyBin_to_Sound(&me.frequencyBins.at[u(i)]) })()
                    .context(|| format!("{}: could not create Sound from frequency bin {i}.", nombre(&o)))? };
            c.nuevo(r, &format!("{n}_{i}"))?
        }
        Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__FileInMemorySet_removeFiles", |c| {
        for (o, n) in c.todos::<FileInMemorySet>() { let r = FileInMemorySet_removeFiles(&mut cambia::<FileInMemorySet>(&o), kMelder_string(c.a.i("which") as i32), c.a.s("criterion"))?; c.nuevo(r, &n)? } Ok(())
    });
    t.insert("MODIFY_FIRST_OF_ONE_AND_ONE__FileInMemorySet_addItemsToSet", |c| {
        let (conjunto, _) = c.uno::<FileInMemorySet>();
        // FIND_ONE_AND_ONE conserva el último archivo anterior al conjunto,
        // o el primero posterior si todavía no encontró ninguno.
        let mut archivo = None;
        let mut encontro_conjunto = false;
        for (_, objeto, _) in c.h.seleccion() {
            if std::rc::Rc::ptr_eq(&objeto, &conjunto) {
                encontro_conjunto = true;
            } else if objeto.borrow().as_any().is::<FileInMemory>() {
                archivo = Some(objeto);
            }
            if encontro_conjunto && archivo.is_some() {
                break;
            }
        }
        let archivo = archivo.expect("no hay FileInMemory seleccionado");
        FileInMemorySet_addItem(&mut cambia::<FileInMemorySet>(&conjunto), ver::<FileInMemory>(&archivo).clone());
        avisa_cambio(c, &conjunto);
        Ok(())
    });
    t.insert("CREATE_ONE__FileInMemorySet_createFromDirectoryContents", |c| {
        use praat_interprete::anfitrion::Anfitrion;
        let (dir, q) = (c.a.s("directory").to_string(), c.a.s("fileGlobber").to_string());
        let r = (|| {
            let l = Strings_createAsFileList(&format!("{dir}/{q}"))?;
            if l.numberOfStrings < 1 { return throw("No files found.") }
            let mut me = FileInMemorySet::default();
            for x in l.strings.iter().flatten() { let f = format!("{dir}/{x}"); let d = c.h.lee_archivo(&f)?; FileInMemorySet_addItem(&mut me, FileInMemory_deDatos(&d, &f)) }
            Ok(me)
        })().context(|| format!("FileInMemorySet not created from directory \"{dir}\" for files that match \"{q}\"."))?;
        let n = c.a.s("name").to_string(); c.nuevo(r, &n)
    });
    t.insert("MODIFY_EACH_WEAK__MultiSampledSpectrogram_formula", |c| formulas::cada::<MultiSampledSpectrogram>(c, multi_formula));
    t.insert("MODIFY_EACH_WEAK__MultiSampledSpectrogram_formula_part", |c| formulas::cada::<MultiSampledSpectrogram>(c, multi_formula_part));
    t.insert("CONVERT_EACH_TO_ONE__MultiSampledSpectrogram_to_Sound", |c| { for (o, n) in c.todos::<MultiSampledSpectrogram>() { let r = MultiSampledSpectrogram_to_Sound(&ver::<MultiSampledSpectrogram>(&o), es_log(&o))?; c.nuevo(r, &n)? } Ok(()) });
    t.insert("CONVERT_EACH_TO_ONE__MultiSampledSpectrogram_to_Spectrum", |c| { for (o, n) in c.todos::<MultiSampledSpectrogram>() { let r = MultiSampledSpectrogram_to_Spectrum(&ver::<MultiSampledSpectrogram>(&o), es_log(&o))?; c.nuevo(r, &n)? } Ok(()) });
    t.insert("MODIFY_ERP_formula", |c| formulas::cada::<ERP>(c, formulas::matriz));
    t.insert("MODIFY_ERP_formula_part", |c| { let (a, b, k, l) = (c.a.r("fromTime"), c.a.r("toTime"), c.a.i("fromChannel"), c.a.i("toChannel")); formulas::cada::<ERP>(c, |c, o, f| formulas::Matrix_formula_part(c, o, a, b, k as f64 - 0.5, l as f64 + 0.5, f)) });
    t.insert("MODIFY_DTW_formula_distances", |c| formulas::cada::<DTW>(c, |c, o, f| {
        formulas::matriz(c, o, f)?;
        if ver::<DTW>(o).z.cells.iter().any(|x| *x < 0.0) { return throw("Execution of the formula has made some distance(s) negative.") }
        Ok(())
    }));
    t.insert("CREATE_ONE__Configuration_create", |c| {
        let r = alg::Configuration_create(c.a.i("numberOfPoints"), c.a.i("numberOfDimensions"))?; let q = c.a.s("formula").to_string();
        let o: Obj = std::rc::Rc::new(std::cell::RefCell::new(Box::new(r) as Box<dyn praat_objetos::thing::Data>));
        formulas::TableOfReal_formula(c, &o, &q)?;
        let n = c.a.s("name").to_string(); let r = std::mem::take(&mut *cambia::<Configuration>(&o)); c.nuevo(r, &n)
    });
    t.insert("MODIFY_EACH_WEAK__Formant_formula", |c| {
        let (a, b, k, l, f) = (c.a.r("fromTime"), c.a.r("toTime"), c.a.i("fromFormant"), c.a.i("toFormant"), c.a.s("formula").to_string());
        c.modifica_cada::<Formant>(|c, o| alg::Formant_formula(&mut cambia::<Formant>(o), a, b, k, l, c.p, &f))
    });
    crate::modifica!(t, "MODIFY_EEG_setChannelToZero", EEG, |me, a| {
        EEG_setChannelToZero_bis(me, a.s("channel"))?;
    });
    t.insert("MODIFY_EEG_removeChannel", |c| {
        for (i, o, _) in c.h.seleccion() {
            if !o.borrow().as_any().is::<EEG>() {
                continue;
            }
            let (resultado, cambio) = {
                let mut eeg = cambia::<EEG>(&o);
                let canales = eeg.numberOfChannels;
                let resultado = EEG_removeChannel_bis(&mut eeg, c.a.s("channel"));
                (resultado, eeg.numberOfChannels != canales)
            };
            // MODIFY_EACH de Praat omite el aviso si falla Sound_removeChannel.
            // Aquí el inspector debe cerrar sus subventanas si el EEG ya perdió un canal.
            if resultado.is_ok() || cambio {
                if let Some(avisa) = c.h.datos_cambiados.get() {
                    avisa(c.h.id_y_archivo(i).0);
                }
            }
            resultado?;
        }
        Ok(())
    });
    t.insert("MODIFY_EEG_TextGrid_replaceTextGrid", |c| {
        let (eeg, _) = c.uno::<EEG>();
        let (textgrid, _) = c.uno::<TextGrid>();
        let anterior = EEG_replaceTextGrid(&mut cambia::<EEG>(&eeg), &ver::<TextGrid>(&textgrid))?;
        // Las subventanas del inspector pueden apuntar al TextGrid hasta recibir el aviso.
        avisa_cambio(c, &eeg);
        drop(anterior);
        Ok(())
    });
    t.insert("NEW_EEG_extractChannel", |c| { let q = c.a.s("channelName").to_string(); for (o, n) in c.todos::<EEG>() { let r = EEG_extractChannel_bis(&ver::<EEG>(&o), &q)?; c.nuevo(r, &format!("{n}_{q}"))? } Ok(()) });
    t.insert("REAL_ERPTier_getMean", |c| { let (o, _) = c.uno::<ERPTier>(); let x = ERPTier_getMean_bis(&ver::<ERPTier>(&o), c.a.i("pointNumber"), c.a.s("channelName"), c.a.r("fromTime"), c.a.r("toTime"))?; c.real(x, " Volt"); Ok(()) });
    t.insert("NEW_EEG_to_ERPTier_marker", |c| { let q = c.a.i("markerNumber"); for (o, n) in c.todos::<EEG>() { let r = EEG_to_ERPTier_marker(&ver::<EEG>(&o), c.a.r("fromTime"), c.a.r("toTime"), q as u16)?; c.nuevo(r, &format!("{n}_{q}"))? } Ok(()) });
    t.insert("NEW1_ERPTier_Table_extractEventsWhereColumn_number", |c| {
        let (o, n) = c.uno::<ERPTier>(); let (y, _) = c.uno::<Table>();
        let k = Table_columnNameToNumber_e(&ver::<Table>(&y), c.a.s("extractAllEventsWhereColumn___"))?;
        let r = ERPTier_extractEventsWhereColumn_number(&ver::<ERPTier>(&o), &mut cambia::<Table>(&y), k, kMelder_number(c.a.i("___is___") as i32), c.a.r("___theNumber"))?; c.nuevo(r, &n)
    });
    t.insert("QUERY_ONE_FOR_REAL__CrossCorrelationTableList_getDiagonalityMeasure", |c| {
        let (o, _) = c.uno::<CrossCorrelationTableList>(); let x = CrossCorrelationTableList_getDiagonalityMeasure(&ver::<CrossCorrelationTableList>(&o), None, c.a.i("fromTable"), c.a.i("toTable"));
        c.real(x, " (average sum of squared off-diagonal elements)"); Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__CrossCorrelationTableList_extractCrossCorrelationTable", |c| {
        let i = c.a.i("index");
        for (o, n) in c.todos::<CrossCorrelationTableList>() {
            let r = { let me = ver::<CrossCorrelationTableList>(&o); if i > me.items.len() as i64 { return throw(format!("\"Index\" should not exceed {}.", me.items.len())) }
                me.items[u(i)].as_any().downcast_ref::<CrossCorrelationTable>().expect("CrossCorrelationTable").clone() };
            c.nuevo(r, &format!("{n}_{i}"))?
        }
        Ok(())
    });
}
