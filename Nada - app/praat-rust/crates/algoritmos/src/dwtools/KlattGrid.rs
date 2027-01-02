// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/KlattGrid.cpp y KlattTable_to_KlattGrid (David Weenink 2008-2025), y las opciones de dwtools/praat_KlattGrid_init.cpp.
//! Con las piezas de fon/ que usa: FormantGrid.cpp, RealTier.cpp, AnyTier.cpp, PitchTier_to_PointProcess.cpp y PointProcess.cpp (Paul Boersma y David Weenink).
use crate::comun::*;
use crate::dwtools::{Resonator::*, Sound_extensions::Vector_scale};
use crate::fon::*;
use crate::fon2::*;
use crate::tabla::{Table_getNumericValue_a, numerable};
use praat_numeros::*;
use praat_objetos::clases::*;
use praat_objetos::enums::{kKlattGridFilterModel, kKlattGridFormantType};
use praat_objetos::thing::CollectionOf;

type K = kKlattGridFormantType;
type Amplitudes = CollectionOf<IntensityTier>;
const OPENPHASE_DEFAULT: f64 = 0.7;
const POWER1_DEFAULT: f64 = 3.0;
const POWER2_DEFAULT: f64 = 4.0;
fn DBSPL_to_A(x: f64) -> f64 { pow(10.0, x / 20.0) * 2.0e-5 }
fn DB_to_A(x: f64) -> f64 { pow(10.0, x / 20.0) }

// ---- fon/RealTier.cpp y fon/AnyTier.cpp
pub fn RealTier_getValueAtIndex(me: &RealTier, i: integer) -> f64 { if i < 1 { undefined } else { me.points.at.get(i as usize - 1).map_or(undefined, |p| p.value) } }
pub fn RealTier_getMinimumValue(me: &RealTier) -> f64 { me.points.at.iter().fold(undefined, |m, p| if m.is_nan() || p.value < m { p.value } else { m }) }
pub fn AnyTier_removePointsBetween(me: &mut RealTier, tmin: f64, tmax: f64) { me.points.at.retain(|p| p.number < tmin || p.number > tmax) }
fn IntensityTier_create(tmin: f64, tmax: f64) -> IntensityTier { IntensityTier { base: RealTier_create(tmin, tmax) } }
fn vacio(t: &RealTier) -> bool { t.points.at.is_empty() }
// ---- fon/PointProcess.cpp y fon/PitchTier_to_PointProcess.cpp
fn PointProcess_addPoint(me: &mut PointProcess, t: f64) -> R<()> {
    require(isdefined(t), || "Cannot add a point at an undefined time.".into())?;
    let i = me.t.partition_point(|x| *x <= t);
    // Al final se admite uno repetido; en medio, no.
    if i == me.t.len() || i == 0 || me.t[i - 1] != t { me.t.insert(i, t) }
    me.nt = me.t.len() as integer;
    Ok(())
}
fn PointProcess_create(tmin: f64, tmax: f64) -> PointProcess { let mut me = PointProcess::default(); me.xmin = tmin; me.xmax = tmax; me }
pub fn PitchTier_to_PointProcess(me: &PitchTier) -> R<PointProcess> {
    (|| {
        let mut thee = PointProcess_create(me.xmin, me.xmax);
        let mut area = 0.5;
        let p = &me.points.at;
        let size = p.len();
        if size == 0 { return Ok(thee) }
        for i in 0..=size {
            let t1 = if i == 0 { me.xmin } else { p[i - 1].number };
            let t2 = if i == size { me.xmax } else { p[i].number };
            let (a, b) = (i.max(1), (i + 1).min(size));
            let (f1, f2) = (p[a - 1].value, p[b - 1].value);
            require(isdefined(t1), || format!("Time of point {i} not defined."))?;
            require(isdefined(t2), || format!("Time of point {} not defined.", i + 1))?;
            require(isdefined(f1), || format!("Pitch of point {a} not defined."))?;
            require(isdefined(f2), || format!("Pitch of point {b} not defined."))?;
            area = fma((t2 - t1) * 0.5, f1 + f2, area);
            while area >= 1.0 {
                let slope = (f2 - f1) / (t2 - t1);
                area -= 1.0;
                let discriminant = fma(f2, f2, -(2.0 * area * slope));
                PointProcess_addPoint(&mut thee, t2 - 2.0 * area / (f2 + if discriminant <= 0.0 { 0.0 } else { discriminant.sqrt() }))?;
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not converted to PointProcess.", messageName(me)))
}
// ---- fon/FormantGrid.cpp
pub fn FormantGrid_createEmpty(tmin: f64, tmax: f64, numberOfFormants: integer) -> FormantGrid {
    let mut me = FormantGrid::default();
    me.xmin = tmin;
    me.xmax = tmax;
    for _ in 0..numberOfFormants { me.formants.at.push(RealTier_create(tmin, tmax)); me.bandwidths.at.push(RealTier_create(tmin, tmax)) }
    me
}
fn tier<T>(v: &[T], i: integer) -> Option<&T> { if i < 1 { None } else { v.get(i as usize - 1) } }
pub fn FormantGrid_addFormantPoint(me: &mut FormantGrid, iformant: integer, time: f64, value: f64) -> R<()> {
    if iformant < 1 || iformant > me.formants.at.len() as integer { return throw("No such formant number.").context(|| format!("{}: formant point not added.", messageName(me))) }
    RealTier_addPoint(&mut me.formants.at[iformant as usize - 1], time, value);
    Ok(())
}
pub fn FormantGrid_addBandwidthPoint(me: &mut FormantGrid, iformant: integer, time: f64, value: f64) -> R<()> {
    if iformant < 1 || iformant > me.formants.at.len() as integer { return throw("No such formant number.").context(|| format!("{}: bandwidth point not added.", messageName(me))) }
    RealTier_addPoint(&mut me.bandwidths.at[iformant as usize - 1], time, value);
    Ok(())
}
pub fn FormantGrid_getFormantAtTime(me: &FormantGrid, iformant: integer, time: f64) -> f64 { tier(&me.formants.at, iformant).map_or(undefined, |t| RealTier_getValueAtTime(t, time)) }
pub fn FormantGrid_getBandwidthAtTime(me: &FormantGrid, iformant: integer, time: f64) -> f64 { tier(&me.bandwidths.at, iformant).map_or(undefined, |t| RealTier_getValueAtTime(t, time)) }
pub fn FormantGrid_removeFormantPointsBetween(me: &mut FormantGrid, iformant: integer, tmin: f64, tmax: f64) {
    if iformant >= 1 && iformant <= me.formants.at.len() as integer { AnyTier_removePointsBetween(&mut me.formants.at[iformant as usize - 1], tmin, tmax) }
}
pub fn FormantGrid_removeBandwidthPointsBetween(me: &mut FormantGrid, iformant: integer, tmin: f64, tmax: f64) {
    if iformant >= 1 && iformant <= me.bandwidths.at.len() as integer { AnyTier_removePointsBetween(&mut me.bandwidths.at[iformant as usize - 1], tmin, tmax) }
}
/// dwtools/FormantGrid_extensions.cpp
pub fn FormantGrid_addFormantAndBandwidthTiers(me: &mut FormantGrid, position: integer) -> R<()> {
    let n = me.formants.at.len();
    require(n == me.bandwidths.at.len(), || "Number of formants and bandwidths should be equal.".into()).context(|| format!("{}: no ties added.", messageName(me)))?;
    let i = if position < 1 || position > n as integer { n } else { position as usize - 1 };
    let (a, b) = (me.xmin, me.xmax);
    me.formants.at.insert(i, RealTier_create(a, b));
    me.bandwidths.at.insert(i, RealTier_create(a, b));
    Ok(())
}
pub fn FormantGrid_removeFormantAndBandwidthTiers(me: &mut FormantGrid, position: integer) {
    if position >= 1 && position <= me.formants.at.len() as integer { me.formants.at.remove(position as usize - 1); }
    if position >= 1 && position <= me.bandwidths.at.len() as integer { me.bandwidths.at.remove(position as usize - 1); }
}

// ---- KlattGrid.cpp
pub fn KlattGrid_getFormantName(formantType: K) -> &'static str {
    match formantType {
        K::ORAL => "oral formant", K::NASAL => "nasal formant", K::FRICATION => "frication Formant", K::TRACHEAL => "tracheal formant",
        K::NASAL_ANTI => "nasal Antiformant", K::TRACHEAL_ANTI => "tracheal antiformant", K::DELTA => "delta formant", _ => "unknown formant",
    }
}
fn RealTier_valuesInRange(me: &RealTier, min: f64, max: f64) -> bool { !me.points.at.iter().any(|p| (isdefined(min) && p.value < min) || (isdefined(max) && p.value < max)) }
fn PointProcess_getPeriodAtIndex(me: &PointProcess, it: integer, maximumPeriod: f64) -> f64 {
    let t = &me.t;
    let i = it as usize;
    let mut period = undefined;
    if it >= 2 && it <= me.nt { period = t[i - 1] - t[i - 2]; if period > maximumPeriod { period = undefined } }
    // Praat, para el punto siguiente al último, lee una posición más allá: aquí sin definir.
    if isundef(period) && it < me.nt { period = t[i] - t[i - 1]; if period > maximumPeriod { period = undefined } }
    period
}
fn RealTier_updateWithDelta(me: &RealTier, delta: &RealTier, glottis: &PhonationTier, mut openglottis_fadeFraction: f64) -> R<RealTier> {
    let p = &me.points.at;
    if p.is_empty() { return throw("The tier is empty.").context(|| format!("{}: not updated with delta.", messageName(me))) }   // Praat lee fuera de la lista
    let mut thee = RealTier_create(me.xmin, me.xmax);
    let (mut myindex, mut mytime, mut myvalue, mut lasttime) = (0, p[0].number, p[0].value, me.xmin - 0.001);
    if openglottis_fadeFraction <= 0.0 { openglottis_fadeFraction = 0.0001 }
    if openglottis_fadeFraction >= 0.5 { openglottis_fadeFraction = 0.4999 }
    macro_rules! UPDATE_TIER { () => {
        RealTier_addPoint(&mut thee, mytime, myvalue);
        lasttime = mytime;
        myindex += 1;
        if let Some(q) = p.get(myindex) { mytime = q.number; myvalue = q.value } else { mytime = me.xmax }
    } }
    let en = |t: f64| RealTier_getValueAtTime(delta, t);
    for point in &glottis.points.at {
        let t4 = point.number;
        let openDuration = point.te;
        let t1 = t4 - openDuration;
        let t2 = fma(openglottis_fadeFraction, openDuration, t1);
        let t3 = fma(-openglottis_fadeFraction, openDuration, t4);
        while mytime > lasttime && mytime < t1 { UPDATE_TIER!(); }
        if t2 > t1 {
            RealTier_addPoint(&mut thee, t1, RealTier_getValueAtTime(me, t1));
            while mytime > lasttime && mytime < t2 {
                let dvalue = en(mytime);
                if isdefined(dvalue) { myvalue = fma(dvalue, (mytime - t1) / (openglottis_fadeFraction * openDuration), myvalue) }
                UPDATE_TIER!();
            }
        }
        let mut myvalue2 = RealTier_getValueAtTime(me, t2);
        let dvalue = en(t2);
        if isdefined(dvalue) { myvalue2 += dvalue }
        RealTier_addPoint(&mut thee, t2, myvalue2);
        while mytime > lasttime && mytime < t3 {
            let dvalue = en(mytime);
            if isdefined(dvalue) { myvalue += dvalue }
            UPDATE_TIER!();
        }
        let mut myvalue3 = RealTier_getValueAtTime(me, t3);
        let dvalue = en(t3);
        if isdefined(dvalue) { myvalue3 += dvalue }
        RealTier_addPoint(&mut thee, t3, myvalue3);
        if t4 > t3 {
            while mytime > lasttime && mytime < t4 {
                let dvalue = en(mytime);
                if isdefined(dvalue) { myvalue = fma(dvalue, 1.0 - (mytime - t3) / (openglottis_fadeFraction * openDuration), myvalue) }
                UPDATE_TIER!();
            }
            RealTier_addPoint(&mut thee, t4, RealTier_getValueAtTime(me, t4));
        }
    }
    Ok(thee)
}
fn FormantGrid_isFormantDefined(me: &FormantGrid, i: integer) -> bool { tier(&me.formants.at, i).is_some_and(|t| !vacio(t)) && tier(&me.bandwidths.at, i).is_some_and(|t| !vacio(t)) }
fn FormantGrid_Intensities_isFormantDefined(me: &FormantGrid, thee: &Amplitudes, i: integer) -> bool { FormantGrid_isFormantDefined(me, i) && tier(&thee.at, i).is_some_and(|t| !vacio(t)) }
fn check_formants(numberOfFormants: integer, ifb: &mut integer, ife: &mut integer) {
    if numberOfFormants <= 0 || *ifb > numberOfFormants || *ife < *ifb || *ife < 1 { *ife = 0; return }
    if *ifb <= 1 { *ifb = 1 }
    if *ife > numberOfFormants { *ife = numberOfFormants }
}
fn Sound_createEmptyMono(xmin: f64, xmax: f64, samplingFrequency: f64) -> R<Sound> {
    let nt = iceiling((xmax - xmin) * samplingFrequency)?;
    let dt = 1.0 / samplingFrequency;
    let tmid = (xmin + xmax) / 2.0;
    Ok(Sound_create(1, xmin, xmax, nt, dt, fma(-(0.5 * (nt - 1) as f64), dt, tmid)))
}
fn _Sounds_add_inplace(me: &mut Sound, thee: &Sound) { for (a, b) in me.z.row_mut(1).iter_mut().zip(thee.z.row(1)) { *a += b } }
fn _Sound_diff(me: &Sound) -> Sound {
    let mut thee = copia(me);
    let mayor = |v: &[f64]| v.iter().fold(-1.0e34, |m, x| if fabs(*x) > m { fabs(*x) } else { m });
    let z = thee.z.row_mut(1);
    let amax1 = mayor(z);
    let mut pval = 0.0;
    for x in z.iter_mut() { let val = *x; *x -= pval; pval = val }
    let k = amax1 / mayor(z);
    for x in z.iter_mut() { *x *= k }
    thee
}
fn _Sound_FormantGrid_filterWithOneFormant_inplace(me: &mut Sound, thee: &FormantGrid, iformant: integer, antiformant: bool) -> R<()> {
    let (Some(ftier), Some(btier)) = (tier(&thee.formants.at, iformant), tier(&thee.bandwidths.at, iformant)) else { return Ok(()) };
    if vacio(ftier) && vacio(btier) { return Ok(()) }
    require(!vacio(ftier) && !vacio(btier), || "Tier should not be empty,".into())?;
    let (dx, x1) = (me.dx, me.x1);
    let nyquist = 0.5 / dx;
    let mut r = if antiformant { AntiResonator_create(dx) } else { Resonator_create(dx, true) };
    for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
        let t = fma(i as f64, dx, x1);
        let (f, b) = (RealTier_getValueAtTime(ftier, t), RealTier_getValueAtTime(btier, t));
        if f <= nyquist && isdefined(b) { Filter_setCoefficients(&mut r, f, b) }
        *z = Filter_getOutput(&mut r, *z);
    }
    Ok(())
}
pub fn Sound_FormantGrid_filterWithOneAntiFormant_inplace(me: &mut Sound, thee: &FormantGrid, iformant: integer) -> R<()> { _Sound_FormantGrid_filterWithOneFormant_inplace(me, thee, iformant, true) }
pub fn Sound_FormantGrid_filterWithOneFormant_inplace(me: &mut Sound, thee: &FormantGrid, iformant: integer) -> R<()> { _Sound_FormantGrid_filterWithOneFormant_inplace(me, thee, iformant, false) }
pub fn Sound_FormantGrid_Intensities_filterWithOneFormant_inplace(me: &mut Sound, thee: &FormantGrid, amplitudes: &Amplitudes, iformant: integer) -> R<()> {
    let (Some(ftier), Some(btier)) = (tier(&thee.formants.at, iformant), tier(&thee.bandwidths.at, iformant)) else {
        return throw(format!("Formant {iformant} not defined.")).context(|| format!("{}: not filtered with one formant filter.", messageName(me)))
    };
    let Some(atier) = tier(&amplitudes.at, iformant) else { return Ok(()) };   // Praat lee fuera de la lista
    if vacio(ftier) || vacio(btier) || vacio(atier) { return Ok(()) }
    let (dx, x1) = (me.dx, me.x1);
    let nyquist = 0.5 / dx;
    let mut r = Resonator_create(dx, false);
    for (i, z) in me.z.row_mut(1).iter_mut().enumerate() {
        let t = fma(i as f64, dx, x1);
        let (f, b) = (RealTier_getValueAtTime(ftier, t), RealTier_getValueAtTime(btier, t));
        if f <= nyquist && isdefined(b) {
            Filter_setCoefficients(&mut r, f, b);
            let a = RealTier_getValueAtTime(atier, t);
            if isdefined(a) { r.a *= DB_to_A(a) }
        }
        *z = Filter_getOutput(&mut r, *z);
    }
    Ok(())
}
pub fn Sound_FormantGrid_Intensities_filter(me: &Sound, thee: &FormantGrid, amplitudes: &Amplitudes, mut iformantb: integer, mut iformante: integer, mut alternatingSign: i32) -> R<Sound> {
    (|| {
        let n = thee.formants.at.len() as integer;
        if iformantb > iformante { iformantb = 1; iformante = n }
        require(iformantb > 0 && iformantb <= n, || format!("From formant {iformantb} not defined."))?;
        require(iformante > 0 && iformante <= n, || format!("To formant {iformante} not defined."))?;
        let mut him = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1);
        for i in iformantb..=iformante {
            if !FormantGrid_Intensities_isFormantDefined(thee, amplitudes, i) { continue }
            let mut tmp = copia(me);
            Sound_FormantGrid_Intensities_filterWithOneFormant_inplace(&mut tmp, thee, amplitudes, i)?;
            for (h, t) in him.z.row_mut(1).iter_mut().zip(tmp.z.row(1)) { *h += if alternatingSign >= 0 { *t } else { -t } }
            alternatingSign = -alternatingSign;
        }
        Ok(him)
    })().context(|| format!("{}: not filtered.", messageName(me)))
}

// ---- opciones. Las clases leídas de un archivo las traen a cero, como en Praat.
fn op<T: Default>(x: &mut Option<Box<T>>) -> &mut T { x.get_or_insert_with(Default::default) }
fn re<T>(x: &Option<Box<T>>) -> &T { x.as_ref().expect("KlattGrid incompleto") }
/// La capa de tiempo-valor de cualquiera de las tres clases.
trait Capa { fn rt(&self) -> &RealTier; fn rt_mut(&mut self) -> &mut RealTier; }
impl Capa for RealTier { fn rt(&self) -> &RealTier { self } fn rt_mut(&mut self) -> &mut RealTier { self } }
impl Capa for PitchTier { fn rt(&self) -> &RealTier { self } fn rt_mut(&mut self) -> &mut RealTier { self } }
impl Capa for IntensityTier { fn rt(&self) -> &RealTier { self } fn rt_mut(&mut self) -> &mut RealTier { self } }
fn rt<T: Capa>(x: &Option<Box<T>>) -> &RealTier { re(x).rt() }
fn rtm<T: Capa>(x: &mut Option<Box<T>>) -> &mut RealTier { mu(x).rt_mut() }
fn mu<T>(x: &mut Option<Box<T>>) -> &mut T { x.as_mut().expect("KlattGrid incompleto") }
fn PhonationGridPlayOptions_setDefaults(me: &mut PhonationGridPlayOptions) {
    me.flowDerivative = 1; me.voicing = 1; me.aspiration = 1; me.breathiness = 1; me.flutter = 1; me.doublePulsing = 1; me.collisionPhase = 1; me.spectralTilt = 1;
    me.flowFunction = 1;
    me.maximumPeriod = 0.0;
}
fn VocalTractGrid_setDefaults(thee: &mut VocalTractGrid) {
    let n = |g: &Option<Box<FormantGrid>>| { let g = re(g); g.formants.at.len().min(g.bandwidths.at.len()) as integer };
    let (o, na, an) = (n(&thee.oral_formants), n(&thee.nasal_formants), n(&thee.nasal_antiformants));
    let me = op(&mut thee.options);
    me.filterModel = kKlattGridFilterModel::CASCADE;
    (me.startOralFormant, me.endOralFormant, me.startNasalFormant, me.endNasalFormant, me.startNasalAntiFormant, me.endNasalAntiFormant) = (1, o, 1, na, 1, an);
}
fn CouplingGrid_setDefaults(thee: &mut CouplingGrid) {
    let n = |g: &Option<Box<FormantGrid>>| { let g = re(g); g.formants.at.len().min(g.bandwidths.at.len()) as integer };
    let (t, a) = (n(&thee.tracheal_formants), n(&thee.tracheal_antiformants));
    let (df, db) = { let g = re(&thee.delta_formants); (g.formants.at.len() as integer, g.bandwidths.at.len() as integer) };
    let me = op(&mut thee.options);
    me.fadeFraction = 0.1;
    me.openglottis = 1;
    (me.startTrachealFormant, me.endTrachealFormant, me.startTrachealAntiFormant, me.endTrachealAntiFormant) = (1, t, 1, a);
    (me.startDeltaFormant, me.endDeltaFormant, me.startDeltaBandwidth, me.endDeltaBandwidth) = (1, df, 1, db);
}
fn FricationGrid_setDefaults(thee: &mut FricationGrid) {
    let n = { let g = re(&thee.frication_formants); g.formants.at.len().min(g.bandwidths.at.len()) as integer };
    let me = op(&mut thee.options);
    (me.startFricationFormant, me.endFricationFormant, me.bypass) = (2, n, 1);
}
pub fn KlattGrid_setDefaultPlayOptions(me: &mut KlattGrid) {
    let (a, b) = (me.xmin, me.xmax);
    let o = op(&mut me.options);
    (o.samplingFrequency, o.scalePeak, o.xmin, o.xmax) = (44100.0, 1, a, b);
    PhonationGridPlayOptions_setDefaults(op(&mut mu(&mut me.phonation).options));
    VocalTractGrid_setDefaults(mu(&mut me.vocalTract));
    CouplingGrid_setDefaults(mu(&mut me.coupling));
    FricationGrid_setDefaults(mu(&mut me.frication));
}
/// praat_KlattGrid_init.cpp
#[allow(clippy::too_many_arguments)]
pub fn KlattGrid_PhonationGridPlayOptions(me: &mut KlattGrid, useVoicing: bool, useFlutter: bool, useDoublePulsing: bool, useCollisionPhase: bool, useSpectralTilt: bool, flowFunctionType: integer, useFlowDerivative: bool, useAspiration: bool, useBreathiness: bool) {
    let pp = op(&mut mu(&mut me.phonation).options);
    pp.voicing = useVoicing as i32; pp.flutter = useFlutter as i32; pp.doublePulsing = useDoublePulsing as i32; pp.collisionPhase = useCollisionPhase as i32;
    pp.spectralTilt = useSpectralTilt as i32; pp.flowFunction = flowFunctionType as i32; pp.flowDerivative = useFlowDerivative as i32;
    pp.aspiration = useAspiration as i32; pp.breathiness = useBreathiness as i32;
}
/// `f`: los intervalos [desde, hasta] en el orden del formulario: orales, nasales, antinasales.
pub fn KlattGrid_formantSelection_vocalTract(me: &mut KlattGrid, filterModel: kKlattGridFilterModel, f: [integer; 6]) {
    let pv = op(&mut mu(&mut me.vocalTract).options);
    pv.filterModel = filterModel;
    [pv.startOralFormant, pv.endOralFormant, pv.startNasalFormant, pv.endNasalFormant, pv.startNasalAntiFormant, pv.endNasalAntiFormant] = f;
}
/// Traqueales, antitraqueales, formantes delta y anchos delta. El último valor va a parar a endDeltaFormant, como en Praat (nadie lo usa).
pub fn KlattGrid_formantSelection_coupling(me: &mut KlattGrid, f: [integer; 8]) {
    let pc = op(&mut mu(&mut me.coupling).options);
    [pc.startTrachealFormant, pc.endTrachealFormant, pc.startTrachealAntiFormant, pc.endTrachealAntiFormant, pc.startDeltaFormant, _, pc.startDeltaBandwidth, pc.endDeltaFormant] = f;
}
pub fn KlattGrid_formantSelection_frication(me: &mut KlattGrid, fromFricationFormant: integer, toFricationFormant: integer, useFricationBypass: bool) {
    let pf = op(&mut mu(&mut me.frication).options);
    (pf.startFricationFormant, pf.endFricationFormant, pf.bypass) = (fromFricationFormant, toFricationFormant, useFricationBypass as i32);
}

// ---- PhonationGrid
pub fn PhonationTier_create(tmin: f64, tmax: f64) -> PhonationTier { let mut me = PhonationTier::default(); me.xmin = tmin; me.xmax = tmax; me }
pub fn PhonationTier_to_PointProcess_closures(me: &PhonationTier) -> R<PointProcess> {
    let mut thee = PointProcess_create(me.xmin, me.xmax);
    for p in &me.points.at { PointProcess_addPoint(&mut thee, p.number).context(|| format!("{}: no PointProcess with closure times created.", messageName(me)))? }
    Ok(thee)
}
fn caja<T>(x: T) -> Option<Box<T>> { Some(Box::new(x)) }
pub fn PhonationGrid_create(tmin: f64, tmax: f64) -> PhonationGrid {
    let r = || caja(RealTier_create(tmin, tmax));
    let i = || caja(IntensityTier_create(tmin, tmax));
    let mut me = PhonationGrid { pitch: caja(PitchTier { base: RealTier_create(tmin, tmax) }), voicingAmplitude: i(), openPhase: r(), collisionPhase: r(), power1: r(), power2: r(), flutter: r(), doublePulsing: r(),
        spectralTilt: i(), aspirationAmplitude: i(), breathinessAmplitude: i(), options: caja(Default::default()), ..Default::default() };
    me.xmin = tmin;
    me.xmax = tmax;
    me
}
fn o_si_no(x: f64, defecto: f64) -> f64 { if isundef(x) { defecto } else { x } }
/// El último punto solo se comprueba si es el único, como en Praat.
fn PhonationGrid_checkFlowFunction(me: &PhonationGrid) -> R<()> {
    let (p1, p2) = (re(&me.power1), re(&me.power2));
    let falla = || "At all times a power1 value should be smaller than the corresponding power2 value.".into();
    let tiempo = |t: &RealTier, i: usize| t.points.at.get(i).map_or(0.5 * (me.xmin + me.xmax), |p| p.number);
    for i in 0..(p1.points.at.len().max(2) - 1) {
        let power1 = o_si_no(RealTier_getValueAtIndex(p1, i as integer + 1), POWER1_DEFAULT);
        require(power1 > 0.0, || "All power1 values should greater than zero.".into())?;
        require(power1 < o_si_no(RealTier_getValueAtTime(p2, tiempo(p1, i)), POWER2_DEFAULT), falla)?;
    }
    for i in 0..(p2.points.at.len().max(2) - 1) {
        let power2 = o_si_no(RealTier_getValueAtIndex(p2, i as integer + 1), POWER2_DEFAULT);
        require(o_si_no(RealTier_getValueAtTime(p1, tiempo(p2, i)), POWER1_DEFAULT) < power2, falla)?;
    }
    Ok(())
}
pub fn PhonationGrid_getMaximumPeriod(me: &PhonationGrid) -> f64 {
    let m = RealTier_getMinimumValue(rt(&me.pitch));
    2.0 / if isdefined(m) && m != 0.0 { m } else { me.xmax - me.xmin }
}
fn PitchTier_to_PointProcess_flutter(pitch: &PitchTier, flutter: Option<&RealTier>, maximumPeriod: f64) -> R<PointProcess> {
    let mut thee = PitchTier_to_PointProcess(pitch).context(|| format!("{}: no flutter PointProcess created.", messageName(pitch)))?;
    let Some(flutter) = flutter else { return Ok(thee) };
    let mut tsum = 0.0;
    for it in 1..thee.t.len() {
        let t = thee.t[it - 1];
        let period = thee.t[it] - t;
        if period < maximumPeriod && !vacio(flutter) {
            let fltr = RealTier_getValueAtTime(flutter, t);
            if isdefined(fltr) {
                let newPeriod = period / fma(fltr / 50.0, sin(NUM2pi * 12.7 * t) + sin(NUM2pi * 7.1 * t) + sin(NUM2pi * 4.7 * t), 1.0);
                tsum += newPeriod - period;
            }
        }
        thee.t[it] += tsum;
    }
    Ok(thee)
}
pub fn PhonationGrid_to_Sound_aspiration(me: &PhonationGrid, samplingFrequency: f64) -> R<Sound> {
    let mut thee = Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency).context(|| format!("{}: no aspiration Sound created.", messageName(me)))?;
    let amplitud = re(&me.aspirationAmplitude);
    if vacio(amplitud) { return Ok(thee) }
    let (dx, x1, mut lastval) = (thee.dx, thee.x1, 0.0);
    for (i, z) in thee.z.row_mut(1).iter_mut().enumerate() {
        let mut val = NUMrandomUniform(-1.0, 1.0);
        let a = DBSPL_to_A(RealTier_getValueAtTime(amplitud, fma(i as f64, dx, x1)));
        if isdefined(a) {
            lastval = fma(0.75, lastval, val);
            val = fma(0.75, lastval, val);   // el paso bajo se aplica dos veces, como en Praat
            lastval = val;
            *z = val * a;
        }
    }
    Ok(thee)
}
fn Sound_PhonationGrid_spectralTilt_inplace(thee: &mut Sound, me: &PhonationGrid) {
    let tilt = re(&me.spectralTilt);
    if vacio(tilt) { return }
    let (dx, x1, mut ynm1) = (thee.dx, thee.x1, 0.0);
    let cosf = cos(NUM2pi * 3000.0 * dx);
    for (i, z) in thee.z.row_mut(1).iter_mut().enumerate() {
        let tilt_db = RealTier_getValueAtTime(tilt, fma(i as f64, dx, x1));
        if tilt_db > 0.0 {
            let d = pow(10.0, -tilt_db / 10.0);
            let q = fma(-d, cosf, 1.0) / (1.0 - d);
            let b = q - fma(q, q, -1.0).sqrt();
            let a = 1.0 - b;
            *z = fma(a, *z, b * ynm1);
            ynm1 = *z;
        }
    }
}
fn get_collisionPoint_x(n: f64, m: f64, collisionPhase: f64) -> f64 {
    if collisionPhase <= 0.0 { return 1.0 }
    let a = 1.0 / collisionPhase;
    if m - n == 1.0 {
        let r = NUMsolveQuadraticEquation(a, m - a, -n);
        match r.len() { 2 => r[1], 1 => r[0], _ => undefined }
    } else {
        NUMnrbis(|x| {
            let mplusax = fma(a, x, m);
            let mminn = m - n;
            (pow(x, mminn) - fma(a, x, n) / mplusax, fma(mminn, pow(x, mminn - 1.0), -(a * mminn / (mplusax * mplusax))))
        }, pow(n / m, 1.0 / (m - n)), 1.0)
    }
}
pub fn PhonationGrid_to_PhonationTier(me: &mut PhonationGrid) -> R<PhonationTier> {
    let nombre = messageName(me);
    op(&mut me.options);
    (|| {
        PhonationGrid_checkFlowFunction(me)?;
        require(!vacio(rt(&me.pitch)), || "Pitch tier should not be empty.".into())?;
        if re(&me.options).maximumPeriod == 0.0 { mu(&mut me.options).maximumPeriod = PhonationGrid_getMaximumPeriod(me) }
        let me = &*me;
        let pp = re(&me.options);
        let mut diplophonicPulseIndex = 0;
        let point = PitchTier_to_PointProcess_flutter(re(&me.pitch), if pp.flutter != 0 { Some(re(&me.flutter)) } else { None }, pp.maximumPeriod)?;
        let mut thee = PhonationTier_create(me.xmin, me.xmax);
        for it in 1..=point.nt {
            let mut t = point.t[it as usize - 1];
            let (mut pulseDelay, mut pulseScale) = (0.0, 1.0);
            let mut period = PointProcess_getPeriodAtIndex(&point, it, pp.maximumPeriod);
            if isundef(period) { period = 0.5 * pp.maximumPeriod }
            let periodStart = t - period;
            let en = |x: &Option<Box<RealTier>>, t: f64| RealTier_getValueAtTime(rt(x), t);
            let collisionPhase = o_si_no(if pp.collisionPhase != 0 { en(&me.collisionPhase, periodStart) } else { 0.0 }, 0.0);
            let power1 = o_si_no(if pp.flowFunction == 1 { en(&me.power1, periodStart) } else { pp.flowFunction as f64 }, POWER1_DEFAULT);
            let power2 = o_si_no(if pp.flowFunction == 1 { en(&me.power2, periodStart) } else { (pp.flowFunction + 1) as f64 }, POWER2_DEFAULT);
            let re_ = get_collisionPoint_x(power1, power2, collisionPhase);
            let openPhase = o_si_no(en(&me.openPhase, periodStart), OPENPHASE_DEFAULT);
            let te = re_ * period * openPhase;
            let doublePulsing = o_si_no(if pp.doublePulsing != 0 { en(&me.doublePulsing, periodStart) } else { 0.0 }, 0.0);
            if doublePulsing > 0.0 {
                diplophonicPulseIndex += 1;
                if diplophonicPulseIndex % 2 == 1 {
                    let openPhase2 = if vacio(rt(&me.openPhase)) { OPENPHASE_DEFAULT } else { en(&me.openPhase, t) };
                    let maxDelay = period * (1.0 - openPhase2);
                    pulseDelay = maxDelay * doublePulsing;
                    pulseScale *= 1.0 - doublePulsing;
                }
            } else { diplophonicPulseIndex = 0 }
            t += pulseDelay;
            let mut p = PhonationPoint { period, openPhase, collisionPhase, te, power1, power2, pulseScale, ..Default::default() };
            p.number = t;
            thee.points.add_to_sorted_set(p, |p| p.number);
        }
        Ok(thee)
    })().context(|| format!("{nombre}: no PhonationTier created."))
}
fn PhonationGrid_PhonationTier_to_Sound_voiced(me: &PhonationGrid, thee: &PhonationTier, samplingFrequency: f64) -> R<Sound> {
    (|| {
        let p = re(&me.options);
        let mut lastVal = undefined;
        require(!vacio(rt(&me.voicingAmplitude)), || "Voicing amplitude tier should not be empty.".into())?;
        let mut him = Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency)?;
        let mut breathy = if p.breathiness != 0 && !vacio(rt(&me.breathinessAmplitude)) { Some(Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency)?) } else { None };
        let (dx, x1, nx) = (him.dx, him.x1, him.nx);
        for point in &thee.points.at {
            let (t, te, period, openPhase) = (point.number, point.te, point.period, point.openPhase);
            let (power1, power2) = (point.power1, point.power2);
            let amplitude = point.pulseScale / (pow(power1 / power2, 1.0 / (power2 / power1 - 1.0)) * (1.0 - power1 / power2));
            let mut midSample = Sampled_xToLowIndex(&him, t)?;
            let mut beginSample = midSample - ifloor(te / dx)?;
            if beginSample < 1 { beginSample = 0 }
            if midSample > nx { midSample = nx }
            for i in beginSample..=midSample {
                let tsamp = fma((i - 1) as f64, dx, x1);
                let phase = (tsamp - (t - te)) / (period * openPhase);
                if phase > 0.0 {
                    let flow = amplitude * (pow(phase, power1) - pow(phase, power2));
                    if i == 0 { lastVal = flow; continue }
                    him.z[(1, i as usize)] += flow;
                    if let Some(b) = &mut breathy {
                        let val = flow * NUMrandomUniform(-1.0, 1.0);
                        let a = RealTier_getValueAtTime(rt(&me.breathinessAmplitude), t);
                        b.z[(1, i as usize)] = fma(val, DBSPL_to_A(a), b.z[(1, i as usize)]);
                    }
                }
            }
            let phase = te / (period * openPhase);
            let flow = amplitude * (pow(phase, power1) - pow(phase, power2));
            if flow > 0.0 {
                let ta = point.collisionPhase * (period * openPhase);
                let factorPerSample = exp(-dx / ta);
                let mut value = flow * exp(-(fma(midSample as f64, dx, x1) - t) / ta);
                let endSample = (midSample + ifloor(20.0 * ta / dx)?).min(nx);
                for i in (midSample + 1).max(1)..=endSample { him.z[(1, i as usize)] += value; value *= factorPerSample }
            }
        }
        if p.flowDerivative != 0 {
            let ext = |maximo| fabs(Vector_getExtremumAndXAndChannel(&him, 0.0, 0.0, kVector_peakInterpolation::CUBIC, maximo).0);
            let extremum = max(ext(false), ext(true));
            if isundef(lastVal) { lastVal = 0.0 }
            for z in him.z.row_mut(1) { let val = *z; *z -= lastVal; lastVal = val }
            Vector_scale(&mut him, extremum)?;
        }
        for (i, z) in him.z.row_mut(1).iter_mut().enumerate() {
            *z *= DBSPL_to_A(RealTier_getValueAtTime(rt(&me.voicingAmplitude), fma(i as f64, dx, x1)));
            if let Some(b) = &breathy { *z += b.z.cells[i] }
        }
        Ok(him)
    })().context(|| format!("{}: no Sound created.", messageName(me)))
}
fn PhonationGrid_to_Sound(me: &mut PhonationGrid, him: Option<&CouplingGrid>, samplingFrequency: f64) -> R<Sound> {
    let nombre = messageName(me);
    op(&mut me.options);
    (|| {
        let mut thee = None;
        if re(&me.options).voicing != 0 {
            let mut s = match him.and_then(|h| h.glottis.as_ref()).filter(|g| !g.points.at.is_empty()) {
                Some(g) => PhonationGrid_PhonationTier_to_Sound_voiced(me, g, samplingFrequency)?,
                None => PhonationGrid_to_PhonationTier(me).and_then(|t| PhonationGrid_PhonationTier_to_Sound_voiced(me, &t, samplingFrequency)).context(|| format!("{nombre}: no voiced Sound created."))?,
            };
            if re(&me.options).spectralTilt != 0 { Sound_PhonationGrid_spectralTilt_inplace(&mut s, me) }
            thee = Some(s);
        }
        if re(&me.options).aspiration != 0 {
            let a = PhonationGrid_to_Sound_aspiration(me, samplingFrequency)?;
            suma(&mut thee, a);
        }
        match thee { Some(s) => Ok(s), None => Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency) }
    })().context(|| format!("{nombre}: no Sound created."))
}
fn suma(him: &mut Option<Sound>, x: Sound) { match him { Some(h) => _Sounds_add_inplace(h, &x), None => *him = Some(x) } }

// ---- VocalTractGrid y CouplingGrid
fn amplitudes_vacias(tmin: f64, tmax: f64, n: integer) -> Amplitudes { CollectionOf { at: (0..n).map(|_| IntensityTier_create(tmin, tmax)).collect() } }
pub fn VocalTractGrid_create(tmin: f64, tmax: f64, numberOfFormants: integer, numberOfNasalFormants: integer, numberOfNasalAntiFormants: integer) -> VocalTractGrid {
    let g = |n| caja(FormantGrid_createEmpty(tmin, tmax, n));
    let mut me = VocalTractGrid { oral_formants: g(numberOfFormants), nasal_formants: g(numberOfNasalFormants), nasal_antiformants: g(numberOfNasalAntiFormants),
        oral_formants_amplitudes: amplitudes_vacias(tmin, tmax, numberOfFormants), nasal_formants_amplitudes: amplitudes_vacias(tmin, tmax, numberOfNasalFormants), options: caja(Default::default()), ..Default::default() };
    me.xmin = tmin;
    me.xmax = tmax;
    me
}
pub fn CouplingGrid_setNames(me: &mut CouplingGrid) {
    use praat_objetos::thing::Data;
    mu(&mut me.tracheal_formants).thing_mut().name = Some("tracheal_formants".into());
    mu(&mut me.tracheal_antiformants).thing_mut().name = Some("tracheal_antiformants".into());
    mu(&mut me.delta_formants).thing_mut().name = Some("delta_formants".into());
    mu(&mut me.glottis).thing_mut().name = Some("glottis".into());
}
pub fn CouplingGrid_create(tmin: f64, tmax: f64, numberOfTrachealFormants: integer, numberOfTrachealAntiFormants: integer, numberOfDeltaFormants: integer) -> CouplingGrid {
    let g = |n| caja(FormantGrid_createEmpty(tmin, tmax, n));
    let mut me = CouplingGrid { tracheal_formants: g(numberOfTrachealFormants), tracheal_antiformants: g(numberOfTrachealAntiFormants), tracheal_formants_amplitudes: amplitudes_vacias(tmin, tmax, numberOfTrachealFormants),
        delta_formants: g(numberOfDeltaFormants), glottis: caja(PhonationTier_create(tmin, tmax)), options: caja(Default::default()), ..Default::default() };
    CouplingGrid_setNames(&mut me);
    me.xmin = tmin;
    me.xmax = tmax;
    me
}
pub fn FormantGrid_CouplingGrid_updateOpenPhases(me: &mut FormantGrid, thee: &CouplingGrid) -> R<()> {
    let nombre = messageName(me);
    (|| {
        let fade = thee.options.as_ref().map_or(0.0, |o| o.fadeFraction);
        let delta = re(&thee.delta_formants);
        let vacia = PhonationTier::default();
        let glottis = thee.glottis.as_deref().unwrap_or(&vacia);
        for i in 0..delta.formants.at.len() {
            if i < me.formants.at.len() && !vacio(&delta.formants.at[i]) {
                let rt = RealTier_updateWithDelta(&me.formants.at[i], &delta.formants.at[i], glottis, fade)?;
                require(RealTier_valuesInRange(&rt, 0.0, undefined), || format!("Formant {} coupling should not give negative values.", i + 1))?;
                me.formants.at[i] = rt;
            }
            if i < me.bandwidths.at.len() && delta.bandwidths.at.get(i).is_some_and(|t| !vacio(t)) {
                let rt = RealTier_updateWithDelta(&me.bandwidths.at[i], &delta.bandwidths.at[i], glottis, fade)?;
                require(RealTier_valuesInRange(&rt, 0.0, undefined), || format!("Bandwidth {} coupling gives negative values.", i + 1))?;
                me.bandwidths.at[i] = rt;
            }
        }
        Ok(())
    })().context(|| format!("{nombre}: not updated with open hase information."))
}
fn usa_glotis(c: &CouplingGrid) -> bool { re(&c.options).openglottis != 0 && c.glottis.as_ref().is_some_and(|g| !g.points.at.is_empty()) }
/// Praat escribe además en Info qué formantes faltan.
fn Sound_VocalTractGrid_CouplingGrid_filter_cascade(me: &Sound, thee: &mut VocalTractGrid, coupling: &mut CouplingGrid) -> R<Sound> {
    let n = |g: &Option<Box<FormantGrid>>| re(g).formants.at.len() as integer;
    let (no, nn, nna) = (n(&thee.oral_formants), n(&thee.nasal_formants), n(&thee.nasal_antiformants));
    let (nt, nta) = (n(&coupling.tracheal_formants), n(&coupling.tracheal_antiformants));
    let pv = op(&mut thee.options);
    check_formants(no, &mut pv.startOralFormant, &mut pv.endOralFormant);
    check_formants(nn, &mut pv.startNasalFormant, &mut pv.endNasalFormant);
    check_formants(nna, &mut pv.startNasalAntiFormant, &mut pv.endNasalAntiFormant);
    let pc = op(&mut coupling.options);
    check_formants(nt, &mut pc.startTrachealFormant, &mut pc.endTrachealFormant);
    check_formants(nta, &mut pc.startTrachealAntiFormant, &mut pc.endTrachealAntiFormant);
    let (pv, pc) = (re(&thee.options), re(&coupling.options));
    (|| {
        let mut him = copia(me);
        let mut formants = re(&thee.oral_formants).clone();
        if usa_glotis(coupling) { FormantGrid_CouplingGrid_updateOpenPhases(&mut formants, coupling)? }
        for (g, a, b, anti) in [
            (re(&thee.nasal_formants), pv.startNasalFormant, pv.endNasalFormant, false),
            (re(&thee.nasal_antiformants), pv.startNasalAntiFormant, pv.endNasalAntiFormant, true),
            (re(&coupling.tracheal_formants), pc.startTrachealFormant, pc.endTrachealFormant, false),
            (re(&coupling.tracheal_antiformants), pc.startTrachealAntiFormant, pc.endTrachealAntiFormant, true),
            (&formants, pv.startOralFormant, pv.endOralFormant, false),
        ] {
            if b > 0 { for i in a..=b { if FormantGrid_isFormantDefined(g, i) { _Sound_FormantGrid_filterWithOneFormant_inplace(&mut him, g, i, anti)? } } }
        }
        Ok(him)
    })().context(|| format!("{}: not filtered by vocaltract and coupling grid.", messageName(me)))
}
fn Sound_VocalTractGrid_CouplingGrid_filter_parallel(me: &Sound, thee: &mut VocalTractGrid, coupling: &mut CouplingGrid) -> R<Sound> {
    let n = |g: &Option<Box<FormantGrid>>| re(g).formants.at.len() as integer;
    let (no, nn, nt) = (n(&thee.oral_formants), n(&thee.nasal_formants), n(&coupling.tracheal_formants));
    let pv = op(&mut thee.options);
    check_formants(no, &mut pv.startOralFormant, &mut pv.endOralFormant);
    check_formants(nn, &mut pv.startNasalFormant, &mut pv.endNasalFormant);
    let pc = op(&mut coupling.options);
    check_formants(nt, &mut pc.startTrachealFormant, &mut pc.endTrachealFormant);
    let (pv, pc) = (re(&thee.options), re(&coupling.options));
    (|| {
        let mut him = None;
        let mut oral = re(&thee.oral_formants).clone();
        if usa_glotis(coupling) { FormantGrid_CouplingGrid_updateOpenPhases(&mut oral, coupling)? }
        if pv.endOralFormant > 0 && pv.startOralFormant == 1 {
            let mut h = copia(me);
            if !oral.formants.at.is_empty() { Sound_FormantGrid_Intensities_filterWithOneFormant_inplace(&mut h, &oral, &thee.oral_formants_amplitudes, 1)? }
            him = Some(h);
        }
        if pv.endNasalFormant > 0 { let s = Sound_FormantGrid_Intensities_filter(me, re(&thee.nasal_formants), &thee.nasal_formants_amplitudes, pv.startNasalFormant, pv.endNasalFormant, 0)?; suma(&mut him, s) }
        let me_diff = _Sound_diff(me);
        if pv.endOralFormant >= 2 {
            let a = pv.startOralFormant.max(2);
            if a <= oral.formants.at.len() as integer { let s = Sound_FormantGrid_Intensities_filter(&me_diff, &oral, &thee.oral_formants_amplitudes, a, pv.endOralFormant, if a % 2 == 0 { -1 } else { 1 })?; suma(&mut him, s) }
        }
        if pc.endTrachealFormant > 0 { let s = Sound_FormantGrid_Intensities_filter(&me_diff, re(&coupling.tracheal_formants), &coupling.tracheal_formants_amplitudes, pc.startTrachealFormant, pc.endTrachealFormant, 0)?; suma(&mut him, s) }
        Ok(him.unwrap_or_else(|| copia(me)))
    })().context(|| format!("{}: not filtered in parallel.", messageName(me)))
}
pub fn Sound_VocalTractGrid_CouplingGrid_filter(me: &Sound, thee: &mut VocalTractGrid, coupling: &mut CouplingGrid) -> R<Sound> {
    if op(&mut thee.options).filterModel == kKlattGridFilterModel::CASCADE { Sound_VocalTractGrid_CouplingGrid_filter_cascade(me, thee, coupling) } else { Sound_VocalTractGrid_CouplingGrid_filter_parallel(me, thee, coupling) }
}

// ---- FricationGrid
pub fn FricationGrid_create(tmin: f64, tmax: f64, numberOfFormants: integer) -> FricationGrid {
    let mut me = FricationGrid { fricationAmplitude: caja(IntensityTier_create(tmin, tmax)), frication_formants: caja(FormantGrid_createEmpty(tmin, tmax, numberOfFormants)), bypass: caja(IntensityTier_create(tmin, tmax)),
        frication_formants_amplitudes: amplitudes_vacias(tmin, tmax, numberOfFormants), options: caja(Default::default()), ..Default::default() };
    me.xmin = tmin;
    me.xmax = tmax;
    me
}
pub fn FricationGrid_to_Sound(me: &mut FricationGrid, samplingFrequency: f64) -> R<Sound> {
    let nombre = messageName(me);
    (|| {
        let mut thee = Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency)?;
        let (dx, x1, mut lastval) = (thee.dx, thee.x1, 0.0);
        for (i, z) in thee.z.row_mut(1).iter_mut().enumerate() {
            let val = NUMrandomUniform(-1.0, 1.0);
            let dba = RealTier_getValueAtTime(rt(&me.fricationAmplitude), fma(i as f64, dx, x1));
            let a = if isdefined(dba) { DBSPL_to_A(dba) } else { 0.0 };
            lastval = fma(0.75, lastval, val);
            *z = lastval * a;
        }
        Sound_FricationGrid_filter(&thee, me)
    })().context(|| format!("{nombre}: no frication Sound created."))
}
pub fn Sound_FricationGrid_filter(me: &Sound, thee: &mut FricationGrid) -> R<Sound> {
    let n = re(&thee.frication_formants).formants.at.len() as integer;
    let pf = op(&mut thee.options);
    check_formants(n, &mut pf.startFricationFormant, &mut pf.endFricationFormant);
    let pf = re(&thee.options);
    let mut him = if pf.endFricationFormant > 1 {
        let a = pf.startFricationFormant.max(2);
        Sound_FormantGrid_Intensities_filter(me, re(&thee.frication_formants), &thee.frication_formants_amplitudes, a, pf.endFricationFormant, if a % 2 == 0 { 1 } else { -1 })
            .context(|| format!("{}: not filtered by frication filter.", messageName(me)))?
    } else { copia(me) };
    if pf.bypass != 0 {
        let (dx, x1) = (him.dx, him.x1);
        for (i, (h, m)) in him.z.row_mut(1).iter_mut().zip(me.z.row(1)).enumerate() {
            let val = RealTier_getValueAtTime(rt(&thee.bypass), fma(i as f64, dx, x1));
            *h = fma(*m, if isundef(val) { 0.0 } else { DB_to_A(val) }, *h);
        }
    }
    Ok(him)
}

// ---- KlattGrid
#[allow(clippy::too_many_arguments)]
pub fn KlattGrid_create(tmin: f64, tmax: f64, numberOfFormants: integer, numberOfNasalFormants: integer, numberOfNasalAntiFormants: integer, numberOfTrachealFormants: integer, numberOfTrachealAntiFormants: integer, numberOfFricationFormants: integer, numberOfDeltaFormants: integer) -> KlattGrid {
    let mut me = KlattGrid { phonation: caja(PhonationGrid_create(tmin, tmax)), vocalTract: caja(VocalTractGrid_create(tmin, tmax, numberOfFormants, numberOfNasalFormants, numberOfNasalAntiFormants)),
        coupling: caja(CouplingGrid_create(tmin, tmax, numberOfTrachealFormants, numberOfTrachealAntiFormants, numberOfDeltaFormants)), frication: caja(FricationGrid_create(tmin, tmax, numberOfFricationFormants)),
        gain: caja(IntensityTier_create(tmin, tmax)), options: caja(Default::default()), ..Default::default() };
    me.xmin = tmin;
    me.xmax = tmax;
    KlattGrid_setDefaultPlayOptions(&mut me);
    me
}
macro_rules! capas {
    ($($parte:ident $campo:ident $tipo:ident $error:literal $get:ident $add:ident $remove:ident $extract:ident $replace:ident;)*) => { $(
        pub fn $get(me: &KlattGrid, t: f64) -> f64 { RealTier_getValueAtTime(rt(&re(&me.$parte).$campo), t) }
        pub fn $add(me: &mut KlattGrid, t: f64, value: f64) { RealTier_addPoint(rtm(&mut mu(&mut me.$parte).$campo), t, value) }
        pub fn $remove(me: &mut KlattGrid, t1: f64, t2: f64) { AnyTier_removePointsBetween(rtm(&mut mu(&mut me.$parte).$campo), t1, t2) }
        pub fn $extract(me: &KlattGrid) -> $tipo { re(&re(&me.$parte).$campo).clone() }
        pub fn $replace(me: &mut KlattGrid, thee: &$tipo) -> R<()> {
            require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "Domains should be equal".into()).context(|| format!(concat!("{}: ", $error), messageName(me)))?;
            mu(&mut me.$parte).$campo = caja(copia(thee));
            Ok(())
        }
    )* }
}
capas! {
    phonation pitch PitchTier "tier not replaced." KlattGrid_getPitchAtTime KlattGrid_addPitchPoint KlattGrid_removePitchPoints KlattGrid_extractPitchTier KlattGrid_replacePitchTier;
    phonation voicingAmplitude IntensityTier "tier not replaced." KlattGrid_getVoicingAmplitudeAtTime KlattGrid_addVoicingAmplitudePoint KlattGrid_removeVoicingAmplitudePoints KlattGrid_extractVoicingAmplitudeTier KlattGrid_replaceVoicingAmplitudeTier;
    phonation flutter RealTier "tier not replaced." KlattGrid_getFlutterAtTime KlattGrid_addFlutterPoint KlattGrid_removeFlutterPoints KlattGrid_extractFlutterTier KlattGrid_replaceFlutterTier;
    phonation power1 RealTier "tier not replaced." KlattGrid_getPower1AtTime KlattGrid_addPower1Point KlattGrid_removePower1Points KlattGrid_extractPower1Tier KlattGrid_replacePower1Tier;
    phonation power2 RealTier "tier not replaced." KlattGrid_getPower2AtTime KlattGrid_addPower2Point KlattGrid_removePower2Points KlattGrid_extractPower2Tier KlattGrid_replacePower2Tier;
    phonation openPhase RealTier "tier not replaced." KlattGrid_getOpenPhaseAtTime KlattGrid_addOpenPhasePoint KlattGrid_removeOpenPhasePoints KlattGrid_extractOpenPhaseTier KlattGrid_replaceOpenPhaseTier;
    phonation collisionPhase RealTier "tier not replaced." KlattGrid_getCollisionPhaseAtTime KlattGrid_addCollisionPhasePoint KlattGrid_removeCollisionPhasePoints KlattGrid_extractCollisionPhaseTier KlattGrid_replaceCollisionPhaseTier;
    phonation doublePulsing RealTier "tier not replaced." KlattGrid_getDoublePulsingAtTime KlattGrid_addDoublePulsingPoint KlattGrid_removeDoublePulsingPoints KlattGrid_extractDoublePulsingTier KlattGrid_replaceDoublePulsingTier;
    phonation spectralTilt IntensityTier "tier not replaced." KlattGrid_getSpectralTiltAtTime KlattGrid_addSpectralTiltPoint KlattGrid_removeSpectralTiltPoints KlattGrid_extractSpectralTiltTier KlattGrid_replaceSpectralTiltTier;
    phonation aspirationAmplitude IntensityTier "tier not replaced." KlattGrid_getAspirationAmplitudeAtTime KlattGrid_addAspirationAmplitudePoint KlattGrid_removeAspirationAmplitudePoints KlattGrid_extractAspirationAmplitudeTier KlattGrid_replaceAspirationAmplitudeTier;
    phonation breathinessAmplitude IntensityTier "tier not replaced." KlattGrid_getBreathinessAmplitudeAtTime KlattGrid_addBreathinessAmplitudePoint KlattGrid_removeBreathinessAmplitudePoints KlattGrid_extractBreathinessAmplitudeTier KlattGrid_replaceBreathinessAmplitudeTier;
    frication fricationAmplitude IntensityTier "no frication amplitude tier replaced." KlattGrid_getFricationAmplitudeAtTime KlattGrid_addFricationAmplitudePoint KlattGrid_removeFricationAmplitudePoints KlattGrid_extractFricationAmplitudeTier KlattGrid_replaceFricationAmplitudeTier;
    frication bypass IntensityTier "no frication bypass tier replaced." KlattGrid_getFricationBypassAtTime KlattGrid_addFricationBypassPoint KlattGrid_removeFricationBypassPoints KlattGrid_extractFricationBypassTier KlattGrid_replaceFricationBypassTier;
}
pub fn KlattGrid_getAddressOfFormantGrid(me: &KlattGrid, formantType: K) -> &FormantGrid {
    let (v, c) = (re(&me.vocalTract), re(&me.coupling));
    re(match formantType {
        K::ORAL => &v.oral_formants, K::NASAL => &v.nasal_formants, K::FRICATION => &re(&me.frication).frication_formants, K::TRACHEAL => &c.tracheal_formants,
        K::NASAL_ANTI => &v.nasal_antiformants, K::TRACHEAL_ANTI => &c.tracheal_antiformants, _ => &c.delta_formants,
    })
}
pub fn KlattGrid_getAddressOfFormantGrid_mut(me: &mut KlattGrid, formantType: K) -> &mut FormantGrid {
    let (v, c, f) = (mu(&mut me.vocalTract), mu(&mut me.coupling), mu(&mut me.frication));
    mu(match formantType {
        K::ORAL => &mut v.oral_formants, K::NASAL => &mut v.nasal_formants, K::FRICATION => &mut f.frication_formants, K::TRACHEAL => &mut c.tracheal_formants,
        K::NASAL_ANTI => &mut v.nasal_antiformants, K::TRACHEAL_ANTI => &mut c.tracheal_antiformants, _ => &mut c.delta_formants,
    })
}
pub fn KlattGrid_getAddressOfAmplitudes(me: &KlattGrid, formantType: K) -> Option<&Amplitudes> {
    match formantType {
        K::ORAL => Some(&re(&me.vocalTract).oral_formants_amplitudes), K::NASAL => Some(&re(&me.vocalTract).nasal_formants_amplitudes),
        K::FRICATION => Some(&re(&me.frication).frication_formants_amplitudes), K::TRACHEAL => Some(&re(&me.coupling).tracheal_formants_amplitudes), _ => None,
    }
}
pub fn KlattGrid_getAddressOfAmplitudes_mut(me: &mut KlattGrid, formantType: K) -> Option<&mut Amplitudes> {
    match formantType {
        K::ORAL => Some(&mut mu(&mut me.vocalTract).oral_formants_amplitudes), K::NASAL => Some(&mut mu(&mut me.vocalTract).nasal_formants_amplitudes),
        K::FRICATION => Some(&mut mu(&mut me.frication).frication_formants_amplitudes), K::TRACHEAL => Some(&mut mu(&mut me.coupling).tracheal_formants_amplitudes), _ => None,
    }
}
pub fn KlattGrid_getFormantAtTime(me: &KlattGrid, formantType: K, iformant: integer, t: f64) -> f64 { FormantGrid_getFormantAtTime(KlattGrid_getAddressOfFormantGrid(me, formantType), iformant, t) }
pub fn KlattGrid_getBandwidthAtTime(me: &KlattGrid, formantType: K, iformant: integer, t: f64) -> f64 { FormantGrid_getBandwidthAtTime(KlattGrid_getAddressOfFormantGrid(me, formantType), iformant, t) }
pub fn KlattGrid_addFormantPoint(me: &mut KlattGrid, formantType: K, iformant: integer, t: f64, value: f64) -> R<()> { FormantGrid_addFormantPoint(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), iformant, t, value) }
pub fn KlattGrid_addBandwidthPoint(me: &mut KlattGrid, formantType: K, iformant: integer, t: f64, value: f64) -> R<()> { FormantGrid_addBandwidthPoint(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), iformant, t, value) }
pub fn KlattGrid_removeFormantPoints(me: &mut KlattGrid, formantType: K, iformant: integer, t1: f64, t2: f64) { FormantGrid_removeFormantPointsBetween(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), iformant, t1, t2) }
pub fn KlattGrid_removeBandwidthPoints(me: &mut KlattGrid, formantType: K, iformant: integer, t1: f64, t2: f64) { FormantGrid_removeBandwidthPointsBetween(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), iformant, t1, t2) }
/// Sin amplitudes para ese tipo de formante (antiformantes y delta) Praat usa un puntero nulo: aquí, sin definir o error.
pub fn KlattGrid_getAmplitudeAtTime(me: &KlattGrid, formantType: K, iformant: integer, t: f64) -> f64 { KlattGrid_getAddressOfAmplitudes(me, formantType).and_then(|o| tier(&o.at, iformant)).map_or(undefined, |x| RealTier_getValueAtTime(x, t)) }
pub fn KlattGrid_addAmplitudePoint(me: &mut KlattGrid, formantType: K, iformant: integer, t: f64, value: f64) -> R<()> {
    let Some(o) = KlattGrid_getAddressOfAmplitudes_mut(me, formantType) else { return throw("This amplitude tier does not exist.") };
    require(iformant > 0 && iformant <= o.at.len() as integer, || format!("Formant amplitude tier {iformant}does not exist."))?;
    RealTier_addPoint(&mut o.at[iformant as usize - 1], t, value);
    Ok(())
}
pub fn KlattGrid_removeAmplitudePoints(me: &mut KlattGrid, formantType: K, iformant: integer, t1: f64, t2: f64) {
    if let Some(o) = KlattGrid_getAddressOfAmplitudes_mut(me, formantType) { if iformant > 0 && iformant <= o.at.len() as integer { AnyTier_removePointsBetween(&mut o.at[iformant as usize - 1], t1, t2) } }
}
pub fn KlattGrid_extractAmplitudeTier(me: &KlattGrid, formantType: K, iformant: integer) -> R<IntensityTier> {
    (|| {
        let Some(o) = KlattGrid_getAddressOfAmplitudes(me, formantType) else { return throw("This amplitude tier does not exist.") };
        match tier(&o.at, iformant) { Some(t) => Ok(t.clone()), None => throw(format!("Formant amplitude tier {iformant}does not exist.")) }
    })().context(|| format!("{}: no IntensityTier extracted.", messageName(me)))
}
pub fn KlattGrid_replaceAmplitudeTier(me: &mut KlattGrid, formantType: K, iformant: integer, thee: &IntensityTier) -> R<()> {
    let nombre = messageName(me);
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "Domains should be equal.".into())?;
        let Some(o) = KlattGrid_getAddressOfAmplitudes_mut(me, formantType) else { return throw("This amplitude tier does not exist.") };
        require(iformant > 0 && iformant <= o.at.len() as integer, || format!("Formant amplitude tier {iformant} does not exist."))?;
        o.at[iformant as usize - 1] = copia(thee);
        Ok(())
    })().context(|| format!("{nombre}: no ampitude tier replaced."))
}
pub fn KlattGrid_extractFormantGrid(me: &KlattGrid, formantType: K) -> R<FormantGrid> {
    let g = KlattGrid_getAddressOfFormantGrid(me, formantType);
    require(!g.formants.at.is_empty(), || format!("{}s are not defined.", KlattGrid_getFormantName(formantType))).context(|| format!("{}: no FormantGrid extracted.", messageName(me)))?;
    Ok(g.clone())
}
pub fn KlattGrid_replaceFormantGrid(me: &mut KlattGrid, formantType: K, thee: &FormantGrid) -> R<()> {
    require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "Domains should be equal".into()).context(|| format!("{}: no FormantGrid replaced.", messageName(me)))?;
    *KlattGrid_getAddressOfFormantGrid_mut(me, formantType) = copia(thee);
    Ok(())
}
fn sin_amplitudes(t: K) -> bool { t == K::NASAL_ANTI || t == K::TRACHEAL_ANTI || t == K::DELTA }
pub fn KlattGrid_addFormantAmplitudeTier(me: &mut KlattGrid, formantType: K, position: integer) -> R<()> {
    require(!sin_amplitudes(formantType), || "Cannot add amplitude tier to this formant type.".into()).context(|| format!("{}: no formant amplitude tier added.", messageName(me)))?;
    let nuevo = IntensityTier_create(me.xmin, me.xmax);
    let o = KlattGrid_getAddressOfAmplitudes_mut(me, formantType).unwrap();
    let n = o.at.len();
    o.at.insert(if position < 1 || position > n as integer { n } else { position as usize - 1 }, nuevo);
    Ok(())
}
pub fn KlattGrid_removeFormantAmplitudeTier(me: &mut KlattGrid, formantType: K, position: integer) -> R<()> {
    require(!sin_amplitudes(formantType), || "Cannot remove amplitude tier from this formant type.".into()).context(|| format!("{}: no formant amplitude tier removed.", messageName(me)))?;
    let o = KlattGrid_getAddressOfAmplitudes_mut(me, formantType).unwrap();
    if position > 0 && position <= o.at.len() as integer { o.at.remove(position as usize - 1); }
    Ok(())
}
pub fn KlattGrid_addFormant(me: &mut KlattGrid, formantType: K, mut position: integer) -> R<()> {
    let nombre = messageName(me);
    (|| {
        let nof = KlattGrid_getAddressOfFormantGrid(me, formantType).formants.at.len() as integer;
        if position > nof || position < 1 { position = nof + 1 }
        if !sin_amplitudes(formantType) {
            let noa = KlattGrid_getAddressOfAmplitudes(me, formantType).unwrap().at.len() as integer;
            require(nof == noa, || format!("The number of formants ({nof}) and the number of amplitudes ({noa}) should be equal."))?;
        }
        FormantGrid_addFormantAndBandwidthTiers(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), position)?;
        if !sin_amplitudes(formantType) { KlattGrid_addFormantAmplitudeTier(me, formantType, position)? }
        Ok(())
    })().context(|| format!("{nombre}: no formant added."))
}
/// Si los números de formantes y de amplitudes no coinciden, Praat avisa y no hace nada.
pub fn KlattGrid_removeFormant(me: &mut KlattGrid, formantType: K, position: integer) {
    let nof = KlattGrid_getAddressOfFormantGrid(me, formantType).formants.at.len() as integer;
    let noa = KlattGrid_getAddressOfAmplitudes(me, formantType).map_or(nof, |o| o.at.len() as integer);
    if position < 1 || position > nof || position > noa { return }
    FormantGrid_removeFormantAndBandwidthTiers(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), position);
    if let Some(o) = KlattGrid_getAddressOfAmplitudes_mut(me, formantType) { o.at.remove(position as usize - 1); }
}
pub fn KlattGrid_addFormantFrequencyAndBandwidthTiers(me: &mut KlattGrid, formantType: K, position: integer) -> R<()> { FormantGrid_addFormantAndBandwidthTiers(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), position) }
pub fn KlattGrid_removeFormantFrequencyAndBandwidthTiers(me: &mut KlattGrid, formantType: K, position: integer) { FormantGrid_removeFormantAndBandwidthTiers(KlattGrid_getAddressOfFormantGrid_mut(me, formantType), position) }
pub fn KlattGrid_getDeltaFormantAtTime(me: &KlattGrid, iformant: integer, t: f64) -> f64 { KlattGrid_getFormantAtTime(me, K::DELTA, iformant, t) }
pub fn KlattGrid_getDeltaBandwidthAtTime(me: &KlattGrid, iformant: integer, t: f64) -> f64 { KlattGrid_getBandwidthAtTime(me, K::DELTA, iformant, t) }
pub fn KlattGrid_addDeltaFormantPoint(me: &mut KlattGrid, iformant: integer, t: f64, value: f64) -> R<()> { KlattGrid_addFormantPoint(me, K::DELTA, iformant, t, value) }
pub fn KlattGrid_addDeltaBandwidthPoint(me: &mut KlattGrid, iformant: integer, t: f64, value: f64) -> R<()> { KlattGrid_addBandwidthPoint(me, K::DELTA, iformant, t, value) }
pub fn KlattGrid_removeDeltaFormantPoints(me: &mut KlattGrid, iformant: integer, t1: f64, t2: f64) { KlattGrid_removeFormantPoints(me, K::DELTA, iformant, t1, t2) }
pub fn KlattGrid_removeDeltaBandwidthPoints(me: &mut KlattGrid, iformant: integer, t1: f64, t2: f64) { KlattGrid_removeBandwidthPoints(me, K::DELTA, iformant, t1, t2) }
pub fn KlattGrid_extractDeltaFormantGrid(me: &KlattGrid) -> FormantGrid { KlattGrid_getAddressOfFormantGrid(me, K::DELTA).clone() }
pub fn KlattGrid_replaceDeltaFormantGrid(me: &mut KlattGrid, thee: &FormantGrid) -> R<()> {
    require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "Domains should be equal".into()).context(|| format!("{}: no delta FormantGrid replaced.", messageName(me)))?;
    KlattGrid_replaceFormantGrid(me, K::DELTA, thee)
}
pub fn KlattGrid_to_oralFormantGrid_openPhases(me: &mut KlattGrid, fadeFraction: f64) -> R<FormantGrid> {
    let nombre = messageName(me);
    (|| {
        { let g = KlattGrid_getAddressOfFormantGrid(me, K::ORAL); require(!g.formants.at.is_empty() || !g.bandwidths.at.is_empty(), || "Formant grid should not be empty.".into())?; }
        let fadeFraction = if fadeFraction < 0.0 { 0.0 } else { fadeFraction };
        require(fadeFraction < 0.5, || "Fade fraction should be smaller than 0.5".into())?;
        op(&mut mu(&mut me.coupling).options).fadeFraction = fadeFraction;
        let mut thee = copia(KlattGrid_getAddressOfFormantGrid(me, K::ORAL));
        KlattGrid_setGlottisCoupling(me)?;
        FormantGrid_CouplingGrid_updateOpenPhases(&mut thee, re(&me.coupling))?;
        Ok(thee)
    })().context(|| format!("{nombre}: no \"open phase\" oral FormantGrid created."))
}
pub fn KlattGrid_extractPointProcess_glottalClosures(me: &mut KlattGrid) -> R<PointProcess> {
    let nombre = messageName(me);
    PhonationGrid_to_PhonationTier(mu(&mut me.phonation)).and_then(|t| PhonationTier_to_PointProcess_closures(&t)).context(|| format!("{nombre}: no glottal closure points extracted."))
}
pub fn KlattGrid_setGlottisCoupling(me: &mut KlattGrid) -> R<()> {
    let nombre = messageName(me);
    let g = PhonationGrid_to_PhonationTier(mu(&mut me.phonation)).context(|| format!("{nombre}: no coupling could be set."))?;
    mu(&mut me.coupling).glottis = caja(g);
    Ok(())
}
pub fn KlattGrid_to_Sound_phonation(me: &mut KlattGrid) -> R<Sound> { let f = op(&mut me.options).samplingFrequency; PhonationGrid_to_Sound(mu(&mut me.phonation), None, f) }
pub fn KlattGrid_to_Sound(me: &mut KlattGrid) -> R<Sound> {
    let nombre = messageName(me);
    let (samplingFrequency, scalePeak) = { let o = op(&mut me.options); (o.samplingFrequency, o.scalePeak) };
    (|| {
        let mut thee = None;
        let (voicing, aspiration) = { let p = op(&mut mu(&mut me.phonation).options); (p.voicing != 0, p.aspiration != 0) };
        let pf = { let p = op(&mut mu(&mut me.frication).options); p.endFricationFormant > 0 || p.bypass != 0 };
        if voicing { KlattGrid_setGlottisCoupling(me)? }
        if aspiration || voicing {
            let source = PhonationGrid_to_Sound(mu(&mut me.phonation), me.coupling.as_deref(), samplingFrequency)?;
            thee = Some(Sound_VocalTractGrid_CouplingGrid_filter(&source, mu(&mut me.vocalTract), mu(&mut me.coupling))?);
        }
        if pf { let f = FricationGrid_to_Sound(mu(&mut me.frication), samplingFrequency)?; suma(&mut thee, f) }
        let mut thee = match thee { Some(s) => s, None => Sound_createEmptyMono(me.xmin, me.xmax, samplingFrequency)? };
        if scalePeak != 0 { Vector_scale(&mut thee, 0.99)? }
        Ok(thee)
    })().context(|| format!("{nombre}: no Sound created."))
}
pub fn Sound_KlattGrid_filter_frication(me: &Sound, thee: &mut KlattGrid) -> R<Sound> { Sound_FricationGrid_filter(me, mu(&mut thee.frication)) }
pub fn Sound_KlattGrid_filterByVocalTract(me: &Sound, thee: &mut KlattGrid, filterModel: kKlattGridFilterModel) -> R<Sound> {
    (|| {
        require(me.xmin == thee.xmin && me.xmax == thee.xmax, || "Domains should be equal.".into())?;
        KlattGrid_setDefaultPlayOptions(thee);
        op(&mut mu(&mut thee.coupling).options).openglottis = 0;
        op(&mut mu(&mut thee.vocalTract).options).filterModel = filterModel;
        Sound_VocalTractGrid_CouplingGrid_filter(me, mu(&mut thee.vocalTract), mu(&mut thee.coupling))
    })().context(|| format!("{}: not filtered by KlattGrid.", messageName(me)))
}
pub fn KlattTable_to_KlattGrid(me: &KlattTable, frameDuration: f64) -> R<KlattGrid> {
    (|| {
        let numberOfRows = me.rows.at.len();
        let dBNul = -300.0;
        let dB_offset = fma(-20.0, log10(2.0e-5), -87.0);
        let dB_offset_voicing = 20.0 * log10((320000 / 32767) as f64);   // la división entera es de Praat
        let dB_offset_noise = -20.0 * log10(32.767 / 8.192);
        let ap = [0.4, 0.15, 0.06, 0.04, 0.022, 0.03];
        let mut thee = KlattGrid_create(0.0, numberOfRows as f64 * frameDuration, 6, 1, 1, 0, 0, 6, 1);
        let mut tabla = numerable(me);
        let ganancia = |val: f64, k: f64, offset: f64| if val < 13.0 { dBNul } else { val + fma(20.0, log10(k), offset) };
        for irow in 1..=numberOfRows {
            let t = (irow - 1) as f64 * frameDuration;
            let mut icol = 0;
            let mut lee = || { icol += 1; Table_getNumericValue_a(&mut tabla, irow as integer, icol) };
            let KlattGrid { phonation, vocalTract, frication, gain, .. } = &mut thee;
            let (ph, vt, fr) = (mu(phonation), mu(vocalTract), mu(frication));
            let f0 = lee() / 10.0;
            RealTier_addPoint(rtm(&mut ph.pitch), t, f0);
            lee();   // AVdb no se usa
            for kf in 0..6 {
                let fk = lee();
                RealTier_addPoint(&mut mu(&mut vt.oral_formants).formants.at[kf], t, fk);
                RealTier_addPoint(&mut mu(&mut fr.frication_formants).formants.at[kf], t, fk);
                let mut val = lee();
                if val <= 0.0 { val = fk / 10.0 }
                RealTier_addPoint(&mut mu(&mut vt.oral_formants).bandwidths.at[kf], t, val);
            }
            RealTier_addPoint(&mut mu(&mut vt.nasal_antiformants).formants.at[0], t, lee());
            RealTier_addPoint(&mut mu(&mut vt.nasal_antiformants).bandwidths.at[0], t, lee());
            RealTier_addPoint(&mut mu(&mut vt.nasal_formants).formants.at[0], t, lee());
            RealTier_addPoint(&mut mu(&mut vt.nasal_formants).bandwidths.at[0], t, lee());
            RealTier_addPoint(rtm(&mut ph.aspirationAmplitude), t, ganancia(lee(), 0.05, dB_offset_noise));
            let val = lee();
            RealTier_addPoint(rtm(&mut ph.openPhase), t, if f0 > 0.0 { (val / 16000.0) * f0 } else { 0.7 });
            RealTier_addPoint(rtm(&mut ph.breathinessAmplitude), t, ganancia(lee(), 0.1, dB_offset_noise));
            RealTier_addPoint(rtm(&mut ph.spectralTilt), t, lee());
            RealTier_addPoint(rtm(&mut fr.fricationAmplitude), t, ganancia(lee(), 0.25, dB_offset_noise));
            lee();   // Kskew
            for kf in 0..6 {
                let val = ganancia(lee(), ap[kf], dB_offset);
                RealTier_addPoint(&mut vt.oral_formants_amplitudes.at[kf], t, val);
                RealTier_addPoint(&mut fr.frication_formants_amplitudes.at[kf], t, val);
                RealTier_addPoint(&mut mu(&mut fr.frication_formants).bandwidths.at[kf], t, lee());
            }
            RealTier_addPoint(&mut vt.nasal_formants_amplitudes.at[0], t, ganancia(lee(), 0.6, dB_offset));
            RealTier_addPoint(rtm(&mut fr.bypass), t, ganancia(lee(), 0.05, dB_offset_noise));
            RealTier_addPoint(rtm(&mut ph.voicingAmplitude), t, lee() + dB_offset_voicing);
            let mut val = lee() - 3.0;
            if val <= 0.0 { val = 57.0 }
            RealTier_addPoint(rtm(gain), t, val + dB_offset);
        }
        Ok(thee)
    })().context(|| format!("{}: no KlattGrid created.", messageName(me)))
}
#[allow(clippy::too_many_arguments)]
pub fn KlattGrid_createFromVowel(duration: f64, f0start: f64, f1: f64, b1: f64, f2: f64, b2: f64, f3: f64, b3: f64, f4: f64, bandWidthFraction: f64, formantFrequencyInterval: f64) -> R<KlattGrid> {
    let mut me = KlattGrid_create(0.0, duration, 15, 0, 0, 0, 0, 0, 0);
    KlattGrid_addPitchPoint(&mut me, 0.0, f0start);
    KlattGrid_addVoicingAmplitudePoint(&mut me, 0.0, 90.0);
    let mut pon = |i: usize, f: f64, b: f64| -> R<()> { KlattGrid_addFormantPoint(&mut me, K::ORAL, i as integer, 0.0, f)?; KlattGrid_addBandwidthPoint(&mut me, K::ORAL, i as integer, 0.0, b) };
    for (i, (f, b)) in [(f1, b1), (f2, b2), (f3, b3), (f4, f4 * bandWidthFraction)].into_iter().enumerate() { if f > 0.0 { pon(i + 1, f, b)? } }
    if formantFrequencyInterval > 0.0 {
        let startFrequency = max(max(f1, f2), max(f3, f4));
        for i in 5..=15 { let f = fma((i - 4) as f64, formantFrequencyInterval, startFrequency); pon(i, f, f * bandWidthFraction)? }
    }
    Ok(me)
}
pub fn KlattGrid_createExample() -> R<KlattGrid> { KlattTable_to_KlattGrid(&crate::dwtools::KlattTable::KlattTable_createExample(), 0.005).context(|| "KlattGrid example not created.".into()) }
