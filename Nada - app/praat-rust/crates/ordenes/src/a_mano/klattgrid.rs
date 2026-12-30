// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/praat_KlattGrid_init.cpp (David Weenink): las que agrupan sus argumentos en las opciones de síntesis.
use super::*;
use praat_objetos::{clases::*, enums::kKlattGridFilterModel};
/// dwtools/KlattGrid.cpp (David Weenink). También al reconstruir desde disco.
pub fn KlattGrid_setNames(k: &mut KlattGrid) {
    macro_rules! nombres { ($m:ident: $($f:ident)*) => { $(
        if let Some(x) = $m.$f.as_mut() { x.thing_mut().name = Some(stringify!($f).into()); }
    )* } }
    nombres!(k: phonation vocalTract coupling frication gain);
    if let Some(p) = k.phonation.as_mut() {
        nombres!(p: pitch voicingAmplitude openPhase collisionPhase power1 power2 flutter doublePulsing spectralTilt aspirationAmplitude breathinessAmplitude);
    }
    if let Some(v) = k.vocalTract.as_mut() { nombres!(v: oral_formants nasal_formants nasal_antiformants); }
    if let Some(c) = k.coupling.as_mut() { nombres!(c: tracheal_formants tracheal_antiformants delta_formants glottis); }
    if let Some(f) = k.frication.as_mut() { nombres!(f: fricationAmplitude frication_formants bypass); }
}
/// dwtools/KlattTable.cpp (David Weenink), informe de KlattTable_checkLimits.
pub fn KlattTable_to_Sound(me: &KlattTable, fs: f64, model: i32, nf: i64, dt: f64, source: i32, flutter: f64, output: i32) -> R<Sound> {
    const theColumnNames: [&str; 40] = ["f0", "av", "f1", "b1", "f2", "b2", "f3", "b3", "f4", "b4", "f5", "b5", "f6", "b6", "fnz", "bnz", "fnp", "bnp", "ah", "kopen", "aturb", "tilt", "af", "skew",
    "a1", "b1p", "a2", "b2p", "a3", "b3p", "a4", "b4p", "a5", "b5p", "a6", "b6p", "anp", "ab", "avp", "gain"];
    const lower: [i64; 40] = [10, 0, 200, 40, 550, 40, 1200, 40, 1200, 40, 1200, 40, 1200, 40, 248, 40, 248, 40, 0, 0, 0, 0, 0, 0, 0, 40, 0, 40, 0, 40, 0, 40, 0, 40, 0, 40, 0, 0, 0, 0];
    const upper: [i64; 40] = [10000, 70, 1300, 1000, 3000, 1000, 4999, 1000, 4999, 1000, 6999, 1000, 7000, 1000, 528, 1000, 528, 1000, 70, 60, 80, 24, 80, 40, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 80, 70, 80];
    let fuera = alg::KlattTable_checkLimits(me)?;
    if !fuera.is_empty() {
        MelderInfo_writeLine(&format!("Diagnostics for KlattTable \"{}\":", s(&me.name)));
        MelderInfo_writeLine(&format!("Number of frames: {}", me.rows.at.len()));
        for (nombre, bajo, alto) in fuera {
            let j = theColumnNames.iter().position(|&x| x == nombre).unwrap();
            let mut linea = format!("{nombre}: ");
            if bajo > 0 {
                // El original imprime el recuento como m?nimo si se rebasan ambos l?mites.
                linea += &format!("{bajo} frame(s) < min = {}", if alto > 0 { bajo } else { lower[j] });
                if alto > 0 { linea += "; "; }
            }
            if alto > 0 { linea += &format!("{alto} frame(s) > max = {}", upper[j]); }
            MelderInfo_writeLine(&linea);
        }
        Melder_warning("Some values in the KlattTable are outside the limits; the resulting sound may sound weird.");
    }
    let duration = dt * me.rows.at.len() as f64;
    if (duration * fs).round() > i32::MAX as f64 {
        return Sound_createSimple(1, duration, fs).context(|| format!("{}: no Sound created.", messageName(me)));
    }
    let mut sound = alg::KlattTable_to_Sound(me, fs, model, nf, dt, source, flutter, output)?;
    // El original pasa por short iwave[] antes de convertir a double.
    for x in &mut sound.z.cells { if *x == 0.0 { *x = 0.0; } }
    Ok(sound)
}
/// KlattGrid.cpp, informe de Sound_VocalTractGrid_CouplingGrid_filter_cascade.
/// La síntesis ajusta los índices de las opciones a los formantes disponibles.
pub fn KlattGrid_to_Sound(me: &mut KlattGrid) -> R<Sound> {
    let sonido = alg::KlattGrid_to_Sound(me)?;
    let p = me.phonation.as_ref().unwrap().options.as_ref().unwrap();
    if p.voicing != 0 || p.aspiration != 0 { avisa(me) }
    Ok(sonido)
}
fn avisa(me: &KlattGrid) {
    let (v, c) = (me.vocalTract.as_ref().unwrap(), me.coupling.as_ref().unwrap());
    let (pv, pc) = (v.options.as_ref().unwrap(), c.options.as_ref().unwrap());
    if pv.filterModel == kKlattGridFilterModel::CASCADE {
        let mut aviso = String::new();
        for (g, a, b, nombre) in [
            (&v.nasal_formants, pv.startNasalFormant, pv.endNasalFormant, "Nasal formants"),
            (&v.nasal_antiformants, pv.startNasalAntiFormant, pv.endNasalAntiFormant, "Nasal antiformants"),
            (&c.tracheal_formants, pc.startTrachealFormant, pc.endTrachealFormant, "Tracheal formants"),
            (&c.tracheal_antiformants, pc.startTrachealAntiFormant, pc.endTrachealAntiFormant, "Tracheal antiformants"),
            (&v.oral_formants, pv.startOralFormant, pv.endOralFormant, "Oral formants"),
        ] {
            let g = g.as_ref().unwrap();
            if b > 0 && (a..=b).any(|i| [&g.formants, &g.bandwidths].iter().any(|t| t.at.get(u(i)).is_none_or(|r| r.points.at.is_empty()))) {
                aviso += &format!("\t{nombre}: one or more are missing.\n");
            }
        }
        if !aviso.is_empty() { MelderInfo_write(&format!("\nWarning:\n{aviso}")); }
    }
}
fn fonacion(a: &crate::ui::Args, me: &mut KlattGrid) {
    let b = |x: &str| a.b(x);
    alg::KlattGrid_PhonationGridPlayOptions(me, b("useVoicing"), b("useFlutter"), b("useDoublePulsing"), b("useCollisionPhase"), b("useSpectralTilt"), a.i("flowFunctionType"), b("useFlowDerivative"), b("useAspiration"), b("useBreathiness"));
}
/// Play special comparte los ajustes con To Sound (special), salvo la frecuencia.
pub fn opciones_especiales(me: &mut KlattGrid, a: &crate::ui::Args, convertir: bool) {
    let i = |x: &str| a.i(x);
    alg::KlattGrid_setDefaultPlayOptions(me);
    { let pk = me.options.as_mut().unwrap(); pk.scalePeak = a.b("scalePeak") as i32; pk.xmin = a.r("fromTime"); pk.xmax = a.r("toTime"); if convertir { pk.samplingFrequency = a.r("samplingFrequency"); } }
    fonacion(a, me);
    alg::KlattGrid_formantSelection_vocalTract(me, kKlattGridFilterModel(i("filtersStructure") as i32), ["fromOralFormant", "toOralFormant", "fromNasalFormant", "toNasalFormant", "fromNasalAntiFormant", "toNasalAntiFormant"].map(i));
    alg::KlattGrid_formantSelection_coupling(me, ["fromTrachealFormant", "toTrachealFormant", "fromTrachealAntiFormant", "toTrachealAntiFormant", "fromDeltaFormant", "toDeltaFormant", "fromDeltaBandwidth", "toDeltaBandwidth"].map(i));
    alg::KlattGrid_formantSelection_frication(me, i("fromFricationFormant"), i("toFricationFormant"), a.b("useFricationBypass"));
}
pub fn apunta(t: &mut Tabla) {
    t.insert("CONVERT_EACH_TO_ONE__KlattGrid_to_Sound_special", |c| {
        for (o, n) in c.todos::<KlattGrid>() {
            let r = { let me = &mut *cambia::<KlattGrid>(&o); opciones_especiales(me, &c.a, true);
                KlattGrid_to_Sound(me)? };
            c.nuevo(r, &n)?;
        }
        Ok(())
    });
    t.insert("CONVERT_EACH_TO_ONE__KlattGrid_to_Sound_phonation", |c| {
        for (o, n) in c.todos::<KlattGrid>() {
            let r = { let me = &mut *cambia::<KlattGrid>(&o); fonacion(&c.a, me); me.options.as_mut().unwrap().samplingFrequency = c.a.r("samplingFrequency"); alg::KlattGrid_to_Sound_phonation(me)? };
            c.nuevo(r, &format!("{n}_phonation"))?;
        }
        Ok(())
    });
    t.insert("CONVERT_ONE_AND_ONE_TO_ONE__Sound_KlattGrid_filterByVocalTract", |c| {
        let (a, b) = (c.uno::<Sound>(), c.uno::<KlattGrid>()); let k = kKlattGridFilterModel(c.a.i("filterModel") as i32);
        let r = alg::Sound_KlattGrid_filterByVocalTract(&ver::<Sound>(&a.0), &mut cambia::<KlattGrid>(&b.0), k)?; avisa(&ver::<KlattGrid>(&b.0));
        c.nuevo(r, &format!("{}_{}", a.1, b.1))
    });
}
