// SPDX-License-Identifier: GPL-3.0-or-later
//! Info, los informes del sistema (sys/praat_statistics.cpp), ajustes de sys/praat_objectMenus.cpp y otras órdenes sueltas (Paul Boersma, David Weenink).
use super::*;
use crate::clases::Clase;
/// Las clases con v1_info propio que aún no está traducido: Info no debe dar el de su madre como si valiera.
const SIN_INFO: &str = " CrossCorrelationTables ";
pub fn info(x: &dyn Data) -> R<()> {
    let mut k = Some(x.class_info());
    CLASE_INFO.set(x.class_info().name);
    // structCollection::v1_info.
    if let Some(y) = x.as_any().downcast_ref::<Movie>() {   // fon/Movie.cpp
        info_Daata(x);
        for l in [format!("Start time: {} seconds", d(y.xmin)), format!("End time: {} seconds", d(y.xmax)), format!("Total duration: {} seconds", d(y.xmax - y.xmin)), "Time sampling:".into(), format!("   Number of frames: {}", y.nx),
            format!("   Frame duration: {} seconds", d(y.dx)), format!("   Frame rate: {} frames per second", praat_melder::ftoa::single(1.0 / y.dx)), format!("   First frame centred at: {} seconds", d(y.x1))] { MelderInfo_writeLine(&l) }
        return Ok(())
    }
    if matches!(x.class_info().name, "EMA" | "EMArawData") { info_Daata(x); return Ok(()) }   // sensors: solo structDaata
    if x.class_info().name == "FormantModelerList" { return Ok(()) }   // LPC/FormantModelerList.cpp: no escribe nada
    if let Some(y) = x.as_any().downcast_ref() { info_LongSound(y); return Ok(()) }
    if let Some(y) = x.as_any().downcast_ref() { voz::info_SpeechSynthesizer(y); return Ok(()) }
    if let Some(y) = x.as_any().downcast_ref() { voz::info_SpeechRecognizer(y); return Ok(()) }
    // dwtools/ICA.cpp
    if let Some(y) = x.as_any().downcast_ref::<CrossCorrelationTableList>() {
        let l: Vec<&CrossCorrelationTable> = y.items.iter().map(|x| x.as_any().downcast_ref().expect("CrossCorrelationTable")).collect();
        info_Daata(x);
        MelderInfo_writeLine(&format!("Contains {} CrossCorrelationTable objects", l.len()));
        MelderInfo_writeLine(&format!("Number of rows and columns: {} in each CrossCorrelationTable", l[0].numberOfRows));
        for (i, t) in l.iter().enumerate() { MelderInfo_writeLine(&format!("  Diagonality measure for item {}: {}", i + 1, d(CrossCorrelationTable_getDiagonalityMeasure(t)))) }
        return Ok(())
    }
    macro_rules! monton { ($($c:ident)*) => { $(if let Some(y) = x.as_any().downcast_ref::<$c>() { MelderInfo_writeLine(&format!("{} items", y.items.len())); return Ok(()) })* } }
    monton!(SoundList SoundSet StringSet StringList ExcitationList CovarianceList SSCPList ConfusionList DissimilarityList DistanceList ConfigurationList SpectrogramList TableOfRealList ScalarProductList Label);
    // El constructor de Tier ya mete un Autosegment, y la lectura añade los suyos detrás.
    if let Some(y) = x.as_any().downcast_ref::<Tier>() { MelderInfo_writeLine(&format!("{} items", y.items.len() + 1)); return Ok(()) }
    if SIN_INFO.contains(&format!(" {} ", x.class_info().name)) { return throw(format!("Pendiente de traducir: Info de {}", x.class_info().name)) }
    macro_rules! mira { ($k:expr, $($c:ident $f:ident)*) => { match $k { $(stringify!($c) => { $f(<$c>::de(x).unwrap()); return Ok(()) })* _ => {} } } }
    while let Some(c) = k {
        if SIN_INFO.contains(&format!(" {} ", c.name)) { return throw(format!("Pendiente de traducir: Info de {}", x.class_info().name)) }
        if let Some(r) = crate::dw::info::info_dw(c.name, x) { return r }
        mira!(c.name, DurationTier info_DurationTier Excitation info_Excitation Formant info_Formant Function info_Function Harmonicity info_Harmonicity Intensity info_Intensity Ltas info_Ltas Matrix info_Matrix
            ParamCurve info_ParamCurve Photo info_Photo Pitch info_Pitch PitchTier info_PitchTier PointProcess info_PointProcess Polygon info_Polygon RealTier info_RealTier Sound info_Sound Spectrogram info_Spectrogram
            Spectrum info_Spectrum SpectrumTier info_SpectrumTier TextGrid info_TextGrid Transition info_Transition VocalTract info_VocalTract WordList info_WordList Distributions info_Distributions
            LogisticRegression info_LogisticRegression PairDistribution info_PairDistribution Regression info_Regression Table info_Table TableOfReal info_TableOfReal Strings info_Strings);
        k = c.parent;
    }
    info_Daata(x);
    Ok(())
}
/// ctime
pub fn fecha() -> String { praat_numeros::date_STR() }
fn escribe(c: &mut Ctx, l: &[String]) -> R<()> { c.informa(&(l.join("\n") + "\n")); Ok(()) }
#[cfg(windows)]
fn GetSystemMetrics_(i: i32) -> i32 {
    #[link(name = "user32")] extern "system" { fn GetSystemMetrics(i: i32) -> i32; }
    // SAFETY: solo lee un ajuste de Windows.
    unsafe { GetSystemMetrics(i) }
}
pub fn apunta(t: &mut Tabla) {
    t.insert("INFO_praat_library_createC", super::biblioteca_c::crear);
    // dwtools/praat_David_init.cpp:2215. Acción oculta de Eigen y Discriminant.
    t.insert("WARNING__Eigen_drawEigenvalues_scree", |c| {
        c.p.Melder_warning("The command \"Draw eigenvalues (scree)...\" has been removed.\n To get a scree plot, use \"Draw eigenvalues...\" with the arguments\n 'Fraction of eigenvalues summed' and 'Cumulative' unchecked.");
        Ok(())
    });
    t.insert("INFO_Info", |c| {
        if c.h.seleccion().is_empty() { return throw("Selection changed!\nNo object selected. Cannot query.") }
        if c.h.seleccion().len() > 1 { return throw("Selection changed!\nCannot query more than one object at a time.") }
        let (i, o, _) = c.h.seleccion()[0].clone();
        let (id, f) = c.h.id_y_archivo(i);
        MelderInfo_open();
        MelderInfo_writeLine(&format!("Object id: {id}"));
        if let Some(f) = f { MelderInfo_writeLine(&format!("Associated file: {f}")) }
        info(&**o.borrow())?;
        c.informa(&info_escrita()); Ok(())
    });
    t.insert("INFO_NONE__reportFontProperties", |c| escribe(c, &["Font replacement on this computer:\n".into()]));   // el resto, solo con cairo
    t.insert("INFO_NONE__reportIntegerProperties", |c| escribe(c, &["Integer properties of this edition of Praat on this computer:\n", "A boolean is 8 bits.", "A \"short integer\" is 16 bits.", "An \"integer\" is 32 bits.",
        if cfg!(windows) { "A \"long integer\" is 32 bits." } else { "A \"long integer\" is 64 bits." }, "A \"long long integer\" is 64 bits.", "An indexing integer is 64 bits.", "A pointer is 64 bits.", "A memory object size is 64 bits.", "A file offset is 64 bits."].map(String::from)));
    t.insert("INFO_NONE__reportFloatingPointProperties", |c| escribe(c, &["Double precision floating point properties of this machine,".into(), "as calculated by algorithms from the Binary Linear Algebra System (BLAS)".into(),
        "\nRadix: 2".into(), format!("Number of digits in mantissa: {}", f64::MANTISSA_DIGITS), format!("Smallest exponent before (gradual) underflow (expmin): {}", f64::MIN_EXP), format!("Largest exponent before overflow (expmax): {}", f64::MAX_EXP),
        "Does rounding occur in addition: yes".into(), format!("Quantization step (d): {}", d(f64::EPSILON)), format!("Quantization error (eps = d/2): {}", d(f64::EPSILON / 2.0)), format!("Underflow threshold (= radix ^ (expmin - 1)): {}", d(f64::MIN_POSITIVE)),
        format!("Safe minimum (such that its inverse does not overflow): {}", d(f64::MIN_POSITIVE)), format!("Overflow threshold (= (1 - eps) * radix ^ expmax): {}", d(f64::MAX)), "\nA long double is 16 bytes".into(), "A longdouble is 16 bytes".into()]));
    t.insert("INFO_NONE__reportTextProperties", |c| escribe(c, &["Text properties of this edition of Praat on this computer:\n", "Locale: C", "A \"char\" is 8 bits.", "A \"char\" is signed.", "A \"char16_t\" is 16 bits.", "A \"wchar_t\" is 16 bits.", "A \"wchar_t\" is unsigned.", "A \"char32_t\" is 32 bits."].map(String::from)));
    t.insert("INFO_NONE__reportAppProperties", |c| {
        use praat_melder::app::*;
        escribe(c, &[format!("Upper-case app name: {}", Melder_upperCaseAppName()), format!("Lower-case app name: {}", Melder_lowerCaseAppName()), format!("App version (as a number): {}", Melder_appVersion()),
            format!("App version (as text): {}", Melder_appVersionSTR()), format!("App year: {}", Melder_appYear()), format!("App month (as a number): {}", Melder_appMonth()), format!("App month (as text): {}", Melder_appMonthSTR()),
            format!("App day: {}", Melder_appDay()), format!("App contact address: {}", Melder_appContactAddress())])
    });
    #[cfg(windows)]
    t.insert("INFO_NONE__reportSystemProperties", |c| {
        let mut l: Vec<String> = ["System properties of this edition of Praat on this computer:\n", "_WIN32 is \"1\".", "WINVER is \"0x603\".", "_WIN32_WINNT is \"0x603\".", "_WIN32_IE is \"0x0a00\".", "UNICODE is \"1\".", "_FILE_OFFSET_BITS is \"64\"."].map(String::from).into();
        l.push(format!("Maximum number of concurrent threads: {}.", std::thread::available_parallelism().map_or(1, |x| x.get())));
        l.extend(["Built for processor type: intel64", "__ARM_ARCH: undefined", "__ARM_NEON: undefined"].map(String::from));
        l.push(format!("Home folder: {}", praat_interprete::directorio_personal()));
        for (n, i) in [("SM_CXFIXEDFRAME", 7), ("SM_CYFIXEDFRAME", 8), ("SM_CXSIZEFRAME", 32), ("SM_CYSIZEFRAME", 33), ("SM_CYCAPTION", 4), ("SM_CYMENU", 15)] { l.push(format!("{n}: {}", GetSystemMetrics_(i))) }
        escribe(c, &l)
    });
    t.insert("INFO_reportDifferenceOfTwoProportions", |c| {
        let q = ["a_int", "b_int", "c_int", "d_int"].map(|n| c.a.i(n));
        let [mut a, mut b, mut k, mut e] = q.map(|x| x as f64);
        let mut n = a + b + k + e;
        if a < 0.0 || b < 0.0 || k < 0.0 || e < 0.0 { return throw("The numbers should not be negative.") }
        if a + b <= 0.0 || k + e <= 0.0 { return throw("The row totals should be positive.") }
        if a + k <= 0.0 || b + e <= 0.0 { return throw("The column totals should be positive.") }
        let (ax, bx, cx, dx) = ((a + b) * (a + k) / n, (a + b) * (b + e) / n, (a + k) * (k + e) / n, (b + e) * (k + e) / n);
        let mut l = vec![format!("Observed row 1 =    {}    {}", q[0], q[1]), format!("Observed row 2 =    {}    {}", q[2], q[3]), format!("\nExpected row 1 =    {}    {}", d(ax), d(bx)), format!("Expected row 2 =    {}    {}", d(cx), d(dx))];
        for (x, a) in [(&mut a, ax), (&mut b, bx), (&mut k, cx), (&mut e, dx)] { if *x < a { *x = (*x + 0.5).min(a) } else if *x > a { *x = (*x - 0.5).max(a) } }
        l.push(format!("\nCorrected observed row 1 =    {}    {}", d(a), d(b))); l.push(format!("Corrected observed row 2 =    {}    {}", d(k), d(e)));
        n = a + b + k + e;
        let cruz = fma(a, e, -(b * k));
        let x2 = n * cruz * cruz / (a + b) / (k + e) / (a + k) / (b + e);
        l.push(format!("\nChi-square =    {}", d(x2))); l.push(format!("Two-tailed p =    {}", d(NUMchiSquareQ(x2, 1.0))));
        escribe(c, &l)
    });
    // sys/praat_objectMenus.cpp, preferencias de la sesión.
    t.insert("SETTINGS__debug", |c| { c.h.depura.set(c.a.i("debugOption")); praat_interprete::gsl_fdistinv::MELDER_DEBUG.set(c.a.i("debugOption")); Ok(()) });
    t.insert("SETTINGS__DebugMultithreading", |c| {
        praat_melder::hilos::MelderThread_debugMultithreading(
            c.a.b("useMultithreading"),
            c.a.i("maximumNumberOfConcurrentThreads"),
            c.a.i("minimumNumberOfElementsPerThread"),
            c.a.b("traceThreads"),
        );
        Ok(())
    });
    t.insert("SETTINGS__TextReadingSettings", |c| {
        use praat_melder::readtext::{InputEncoding, Melder_setInputEncoding};
        let Some(modo) = InputEncoding::from_number(c.a.i("encodingOf8BitTextFiles") as i32)
            else { return praat_melder::throw("Unknown input encoding."); };
        Melder_setInputEncoding(modo);
        Ok(())
    });
    t.insert("SETTINGS__TextWritingSettings", |c| crate::guarda::fija_codificacion_texto_por_indice(c.a.i("outputEncoding")));
    t.insert("QUERY_ONE_FOR_REAL__Table_getValue", |c| {
        let o = c.uno::<Table>().0;
        let x = { let me = &*ver::<Table>(&o); let i = c.a.i("rowNumber"); Table_checkSpecifiedRowNumberWithinRange(me, i)?; let j = Table_columnNameToNumber_e(me, c.a.s("columnName"))?; s(&me.rows.at[u(i)].cells[u(j)].string).to_string() };
        c.devuelve(ReturnType::REAL_); c.p.Melder_information(&x); Ok(())
    });
    for n in ["STRING_TableOfReal_getColumnLabel", "STRING_TableOfReal_getRowLabel"] { t.insert(n, |c| {
        let fila = c.f.nombre.contains("Row"); let o = c.uno::<TableOfReal>().0;
        let x = { let me = &*ver::<TableOfReal>(&o); let i = c.a.i(if fila { "rowNumber" } else { "columnNumber" });
            let (n, v, que) = if fila { (me.numberOfRows, &me.rowLabels, "row") } else { (me.numberOfColumns, &me.columnLabels, "column") };
            if i > n { return throw(format!("{}: your {que} number should not be greater than the number of {que}s.", messageName(me))) }
            v.get(u(i)).map_or("", |x| s(x)).to_string() };
        c.informa(&x); Ok(())
    }); }
    t.insert("REAL_Pitch_getMeanAbsoluteSlope", |c| {
        let o = c.uno::<Pitch>().0; let k = c.a.i("unit") as usize; let mut x = 0.0;
        let f = [Pitch_getMeanAbsSlope_hertz, Pitch_getMeanAbsSlope_mel, Pitch_getMeanAbsSlope_semitones, Pitch_getMeanAbsSlope_erb][k - 1];
        let n = f(&ver::<Pitch>(&o), &mut x);
        c.real(if n < 2 { undefined } else { x }, &format!(" {}/s", ["Hz", "mel", "semitones", "ERB"][k - 1])); Ok(())
    });
    t.insert("BOOLEAN_Strings_equal", |c| { let (a, b) = c.dos::<Strings>(); let si = praat_objetos::thing::data_equal(&**a.0.borrow(), &**b.0.borrow()); c.real(si as i64 as f64, if si { " (equal)" } else { " (unequal)" }); Ok(()) });
    t.insert("NEW1_Matrix_appendRows", |c| { let (a, b) = c.dos::<Matrix>(); let x = Matrix_appendRows(&ver(&a.0), &ver(&b.0), Matrix::default)?; c.nuevo(x, &format!("{}_{}", a.1, b.1)) });
        // Thing_newFromClass (my classInfo): el resultado es de la clase de la primera.
    t.insert("NEW1_TablesOfReal_append", |c| {
        let os = c.todos::<TableOfReal>(); let clase = os[0].0.borrow().class_info().name;
        let r = { let rs: Vec<_> = os.iter().map(|o| ver::<TableOfReal>(&o.0)).collect(); TablesOfReal_appendMany(&rs.iter().map(|r| &**r).collect::<Vec<_>>())? };
        let (mut x, _) = praat_objetos::thing::new_from_class_name(clase)?;
        *TableOfReal::de_mut(&mut *x).unwrap() = r;
        c.nuevo_caja(x, "appended")
    });
    t.insert("COMBINE_ALL_TO_ONE__Sounds_combineIntoSoundList", |c| { let mut l = SoundList::default(); for (o, _) in c.todos::<Sound>() { l.items.push(o.borrow().data_copy()) } c.nuevo(l, "list") });
    t.insert("COMBINE_ALL_TO_ONE__Sounds_combineIntoSoundSet", |c| { let mut l = SoundSet::default(); for (o, _) in c.todos::<Sound>() { l.items.push(o.borrow().data_copy()) } c.nuevo(l, "ensemble") });
    t.insert("QUERY_ONE_FOR_REAL__old_Sound_getNearestZeroCrossing", |c| {
        let o = c.uno::<Sound>().0;
        if ver::<Sound>(&o).ny > 1 { let n = messageName(&**o.borrow()); c.p.Melder_warning_once(&format!("(Sound: Get nearest zero crossing:) {n} is a stereo sound. We’ll look for a zero crossing only in the first channel.\nThis message will not be repeated during this Praat session.")) }
        let x = Sound_getNearestZeroCrossing(&ver(&o), c.a.r("time"), 1)?; c.real(x, " seconds"); Ok(())
    });
    t.insert("CONVERT_ALL_TO_MULTIPLE__Sounds_concatenateRecoverably", |c| {
        let v = c.todos::<Sound>(); let (mut canales, mut nx, mut dx) = (0, 0, 0.0);
        for (o, _) in &v { let me = ver::<Sound>(o);
            if canales == 0 { canales = me.ny } else if me.ny != canales { return throw("To concatenate sounds, their numbers of channels (mono, stereo) should be equal.") }
            if dx == 0.0 { dx = me.dx } else if me.dx != dx { return throw("To concatenate sounds, their sampling frequencies should be equal.\nYou could resample one or more of the sounds before concatenating.") }
            nx += me.nx; }
        let mut thee = Sound_create(canales, 0.0, nx as f64 * dx, nx, dx, 0.5 * dx)?;
        let mut him = TextGrid_create(0.0, nx as f64 * dx, "labels", "")?;
        let (mut antes, mut tmin) = (0usize, 0.0);
        for (i, (o, n)) in v.iter().enumerate() { let me = ver::<Sound>(o); let m = me.nx as usize; let tmax = fma(me.nx as f64, dx, tmin);
            for k in 1..=canales as usize { thee.z.row_mut(k)[antes..antes + m].copy_from_slice(me.z.row(k)) }
            if i > 0 { TextGrid_insertBoundary(&mut him, 1, tmin)? }
            TextGrid_setIntervalText(&mut him, 1, i as i64 + 1, n)?;
            antes += m; tmin = tmax; }
        c.nuevo(thee, "chain")?; c.nuevo(him, "chain")
    });
    // De fon/praat_Matrix.cpp, praat_TextGrid_init.cpp, praat_Sound.cpp y stat/praat_Stat.cpp.
    for n in ["NEW1_Photo_create", "NEW1_Photo_createSimple"] { t.insert(n, |c| {
        let a = std::mem::take(&mut c.a);
        let mut x = if c.f.nombre.ends_with("Simple") { Photo_createSimple(a.i("numberOfRows"), a.i("numberOfColumns"))? } else {
            let (x0, x1, y0, y1) = (a.r("xmin"), a.r("xmax"), a.r("ymin"), a.r("ymax"));
            if x1 < x0 { return throw(format!("Your xmax ({}) should not be less than your xmin ({}).", ftoa::single(x1), ftoa::single(x0))) }
            if y1 < y0 { return throw(format!("Your ymax ({}) should not be less than your ymin ({}).", ftoa::single(y1), ftoa::single(y0))) }
            Photo_create(x0, x1, a.i("numberOfColumns"), a.r("dx"), a.r("x1"), y0, y1, a.i("numberOfRows"), a.r("dy"), a.r("y1"))? };
        con_formula(c, &mut **x.d_red.as_mut().unwrap(), a.s("redFormula"))?; con_formula(c, &mut **x.d_green.as_mut().unwrap(), a.s("greenFormula"))?; con_formula(c, &mut **x.d_blue.as_mut().unwrap(), a.s("blueFormula"))?;
        c.nuevo(x, a.s("name"))
    }); }
    t.insert("NEW1_Pitch_TextTier_to_PitchTier", |c| { let (a, b) = (c.uno::<Pitch>(), c.uno::<TextTier>().0); let x = Pitch_AnyTier_to_PitchTier(&ver(&a.0), &*ver::<TextTier>(&b), c.a.i("unvoicedStrategy"))?; c.nuevo(x, &a.1) });
    t.insert("STRING_SpellingChecker_nextNotAllowedWord", |c| {
        let o = c.uno::<SpellingChecker>().0; let mut i = c.a.i("startingCharacter"); let f = c.a.s("sentence").to_string();
        if i < 0 { return throw("Your starting character should be 0 or positive.") }
        if i > f.chars().count() as i64 { return throw("Your starting character should not exceed the end of the sentence.") }
        let x = SpellingChecker_nextNotAllowedWord(&ver(&o), &f, &mut i); c.informa(&x.unwrap_or_default()); Ok(())
    });
    t.insert("COMBINE_ALL_TO_ONE__Distributionses_add", |c| {
        let v = c.todos::<Distributions>(); let v: Vec<_> = v.iter().map(|o| ver::<Distributions>(&o.0)).collect(); let l: Vec<&TableOfReal> = v.iter().map(|x| &x.base).collect();
        let x = Distributions_addMany(&l)?; drop(v); c.nuevo(x, "added")
    });
    t.insert("CONVERT_EACH_TO_ONE__Table_extractRowsWhereColumn_number", |c| {
        for (o, n) in c.todos::<Table>() {
            let (x, m) = { let me = &mut *cambia::<Table>(&o); let j = Table_columnNameToNumber_e(me, c.a.s("extractAllRowsWhereColumn___"))?; let y = c.a.r("___theNumber");
                (Table_extractRowsWhereColumn_number(me, j, kMelder_number(c.a.i("___is___") as i32), y)?, format!("{n}_{}_{}", Table_messageColumn(me, j), if y.is_finite() { Melder_iround(y)?.to_string() } else { "undefined".into() })) };
            c.nuevo(x, &m)?;
        }
        Ok(())
    });
    t.insert("READ_MULTIPLE__Sound_readSeparateChannelsFromSoundFile", |c| {
        use praat_interprete::anfitrion::Anfitrion;
        let f = c.a.s("file").to_string(); let x = crate::etiquetas::sonido(c, &f)?;
        let n = f.rsplit(['\\', '/']).next().unwrap_or(""); let n: String = n.chars().take(299).collect(); let n = n.rfind('.').map_or(&n[..], |i| &n[..i]);
        for i in 1..=x.ny { c.nuevo(Sound_extractChannel(&x, i)?, &format!("{n}_ch{i}"))? }
        Ok(())
    });
}
