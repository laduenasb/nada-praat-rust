// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/KlattTable.cpp: el sintetizador de Klatt por tabla (Jon Iles y Nick Ing-Simmons, `klatt.c` 3.0; adaptado por David Weenink, 2008-2020).
//! Praat guarda parte del estado en variables estáticas que pasan de una síntesis a la siguiente, y toma el ruido de rand():
//! aquí están en `ESTADO`, uno por hilo, que empieza como el proceso de Praat; `KlattTable_reiniciar` vuelve a ese comienzo.
use crate::comun::*;
use crate::dwtools::Resonator::*;
use crate::fon::Sound_createSimple;
use crate::tabla::*;
use praat_numeros::*;
use praat_objetos::clases::*;
use std::cell::RefCell;

pub const KlattTable_NPAR: usize = 40;
const MAX_SAM: integer = 20000;
const theColumnNames: [&str; KlattTable_NPAR] = ["f0", "av", "f1", "b1", "f2", "b2", "f3", "b3", "f4", "b4", "f5", "b5", "f6", "b6", "fnz", "bnz", "fnp", "bnp", "ah", "kopen", "aturb", "tilt", "af", "skew",
    "a1", "b1p", "a2", "b2p", "a3", "b3p", "a4", "b4p", "a5", "b5p", "a6", "b6p", "anp", "ab", "avp", "gain"];
const amptable: [f64; 88] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 13.0,
    14.0, 16.0, 18.0, 20.0, 22.0, 25.0, 28.0, 32.0, 35.0, 40.0, 45.0, 51.0, 57.0, 64.0, 71.0, 80.0, 90.0, 101.0, 114.0, 128.0,
    142.0, 159.0, 179.0, 202.0, 227.0, 256.0, 284.0, 318.0, 359.0, 405.0, 455.0, 512.0, 568.0, 638.0, 719.0, 811.0, 911.0, 1024.0, 1137.0, 1276.0,
    1438.0, 1622.0, 1823.0, 2048.0, 2273.0, 2552.0, 2875.0, 3244.0, 3645.0, 4096.0, 4547.0, 5104.0, 5751.0, 6488.0, 7291.0, 8192.0, 9093.0, 10207.0, 11502.0, 12976.0,
    14582.0, 16384.0, 18350.0, 20644.0, 23429.0, 26214.0, 29491.0, 32767.0,
];
const natural_samples: [i64; 100] = [
    -310, -400, 530, 356, 224, 89, 23, -10, -58, -16, 461, 599, 536, 701, 770, 605, 497, 461, 560, 404,
    110, 224, 131, 104, -97, 155, 278, -154, -1165, -598, 737, 125, -592, 41, 11, -247, -10, 65, 92, 80,
    -304, 71, 167, -1, 122, 233, 161, -43, 278, 479, 485, 407, 266, 650, 134, 80, 236, 68, 260, 269,
    179, 53, 140, 275, 293, 296, 104, 257, 152, 311, 182, 263, 245, 125, 314, 140, 44, 203, 230, -235,
    -286, 23, 107, 92, -91, 38, 464, 443, 176, 98, -784, -2449, -1891, -1045, -1600, -1462, -1384, -1261, -949, -730,
];
const B0: [i64; 224] = [
    1200, 1142, 1088, 1038, 991, 948, 907, 869, 833, 799, 768, 738, 710, 683, 658, 634, 612, 590, 570, 551,
    533, 515, 499, 483, 468, 454, 440, 427, 415, 403, 391, 380, 370, 360, 350, 341, 332, 323, 315, 307,
    300, 292, 285, 278, 272, 265, 259, 253, 247, 242, 237, 231, 226, 221, 217, 212, 208, 204, 199, 195,
    192, 188, 184, 180, 177, 174, 170, 167, 164, 161, 158, 155, 153, 150, 147, 145, 142, 140, 137, 135,
    133, 131, 128, 126, 124, 122, 120, 119, 117, 115, 113, 111, 110, 108, 106, 105, 103, 102, 100, 99,
    97, 96, 95, 93, 92, 91, 90, 88, 87, 86, 85, 84, 83, 82, 80, 79, 78, 77, 76, 75,
    75, 74, 73, 72, 71, 70, 69, 68, 68, 67, 66, 65, 64, 64, 63, 62, 61, 61, 60, 59,
    59, 58, 57, 57, 56, 56, 55, 55, 54, 54, 53, 53, 52, 52, 51, 51, 50, 50, 49, 49,
    48, 48, 47, 47, 46, 46, 45, 45, 44, 44, 43, 43, 42, 42, 41, 41, 41, 41, 40, 40,
    39, 39, 38, 38, 38, 38, 37, 37, 36, 36, 36, 36, 35, 35, 35, 35, 34, 34, 33, 33,
    33, 33, 32, 32, 32, 32, 31, 31, 31, 31, 30, 30, 30, 30, 29, 29, 29, 29, 28, 28,
    28, 28, 27, 27,
];
#[derive(Clone)]
struct Estado { rand: u32, time_count: integer, nlast: f64, vwave: f64, skew: integer, vlast: f64, glotlast: f64 }
const INICIO: Estado = Estado { rand: 1, time_count: 0, nlast: 0.0, vwave: 0.0, skew: 0, vlast: 0.0, glotlast: 0.0 };
thread_local! { static ESTADO: RefCell<Estado> = const { RefCell::new(INICIO) } }
pub fn KlattTable_reiniciar() { ESTADO.with(|e| *e.borrow_mut() = INICIO) }
impl Estado {
    /// rand() de la biblioteca de C de Windows.
    fn rand(&mut self) -> i64 { self.rand = self.rand.wrapping_mul(214013).wrapping_add(2531011); (self.rand >> 16 & 0x7fff) as i64 }
}
fn DBtoLIN(dB: integer) -> f64 { if !(0..=87).contains(&dB) { 0.0 } else { amptable[dB as usize] * 0.001 } }
/// Los índices de `rc` y `rp` empiezan en 1, como en Praat.
struct KlattGlobal {
    synthesis_model: i32, outsl: i32, samrate: integer, nfcascade: integer, glsource: i32, f0_flutter: integer, nspfr: integer, nper: integer, ns: integer, T0: integer, nopen: integer, nmod: integer,
    Kopen: integer, Kskew: integer, TLTdb: f64, nrand: integer, pulse_shape_a: f64, pulse_shape_b: f64, onemd: f64, decay: f64, amp_bypas: f64, AVdb: f64, amp_voice: f64, par_amp_voice: f64,
    amp_aspir: f64, amp_frica: f64, Aturb: f64, amp_breth: f64, amp_gain0: f64, F0hz10: integer, original_f0: integer,
    rp: Vec<Filter>, rc: Vec<Filter>, rnpp: Filter, rnpc: Filter, rgl: Filter, rlp: Filter, rout: Filter, rnz: Filter,
}
fn KlattGlobal_create(samplingFrequency: f64, synthesisModel: i32, numberOfFormants: integer, glottalSource: i32, frameDuration: f64, flutter: integer, outputType: i32) -> R<KlattGlobal> {
    let samrate = ifloor(samplingFrequency)?;
    let dT = 1.0 / samrate as f64;
    let r = || Resonator_create(dT, true);
    let mut rlp = r();
    Filter_setCoefficients(&mut rlp, ifloor(0.0950 * samrate as f64)? as f64, ifloor(0.0630 * samrate as f64)? as f64);
    Ok(KlattGlobal { synthesis_model: synthesisModel, outsl: outputType, samrate, nfcascade: numberOfFormants, glsource: glottalSource, f0_flutter: flutter, nspfr: ifloor(samrate as f64 * frameDuration)?,
        nper: 0, ns: 0, T0: 0, nopen: 0, nmod: 0, Kopen: 0, Kskew: 0, TLTdb: 0.0, nrand: 0, pulse_shape_a: 0.0, pulse_shape_b: 0.0, onemd: 0.0, decay: 0.0, amp_bypas: 0.0, AVdb: 0.0, amp_voice: 0.0, par_amp_voice: 0.0,
        amp_aspir: 0.0, amp_frica: 0.0, Aturb: 0.0, amp_breth: 0.0, amp_gain0: 0.0, F0hz10: 0, original_f0: 0,
        rp: vec![r(); 7], rc: vec![r(); 9], rnpp: r(), rnpc: r(), rgl: r(), rlp, rout: r(), rnz: AntiResonator_create(dT) })
}
/// `par`: la fila de la tabla, con los valores ya truncados a enteros.
fn KlattGlobal_getFrame(me: &mut KlattGlobal, par: &[integer; KlattTable_NPAR]) {
    let amp_parF = [0.4, 0.15, 0.06, 0.04, 0.022, 0.03];
    me.F0hz10 = par[0];
    me.original_f0 = me.F0hz10 / 10;
    me.AVdb = par[1] as f64 - 7.0;
    if me.AVdb < 0.0 { me.AVdb = 0.0 }
    (me.Kopen, me.Aturb, me.TLTdb, me.Kskew) = (par[19], par[20] as f64, par[21] as f64, par[23]);
    me.amp_aspir = DBtoLIN(par[18]) * 0.05;
    me.amp_frica = DBtoLIN(par[22]) * 0.25;
    me.par_amp_voice = DBtoLIN(par[38]);
    let amp_parFNP = DBtoLIN(par[36]) * 0.6;
    me.amp_bypas = DBtoLIN(par[37]) * 0.05;
    let mut gain0 = par[39] - 3;
    if gain0 <= 0 { gain0 = 57 }
    me.amp_gain0 = DBtoLIN(gain0);
    let formante = |i: usize| match i { 7 => (6500.0, 600.0), 8 => (7500.0, 600.0), _ => (par[2 * i] as f64, par[2 * i + 1] as f64) };
    for i in 1..=8 { if me.nfcascade >= i as integer { let (f, b) = formante(i); Filter_setCoefficients(&mut me.rc[i], f, b) } }
    Filter_setCoefficients(&mut me.rnpc, par[16] as f64, par[17] as f64);
    Filter_setCoefficients(&mut me.rnz, par[14] as f64, par[15] as f64);
    for i in 1..=6 {
        Filter_setCoefficients(&mut me.rp[i], par[2 * i] as f64, par[23 + 2 * i] as f64);
        me.rp[i].a *= amp_parF[i - 1] * DBtoLIN(par[22 + 2 * i]);
    }
    Filter_setCoefficients(&mut me.rnpp, par[16] as f64, par[17] as f64);
    me.rnpp.a *= amp_parFNP;
    Filter_setCoefficients(&mut me.rout, 0.0, (me.samrate / 2) as f64);
}
fn KlattFrame_flutter(me: &mut KlattGlobal, e: &mut Estado) {
    let fla = me.f0_flutter as f64 / 50.0;
    let flb = me.original_f0 as f64 / 100.0;
    let t = e.time_count as f64;
    let (flc, fld, fle) = (sin(2.0 * NUMpi * 12.7 * t), sin(2.0 * NUMpi * 7.1 * t), sin(2.0 * NUMpi * 4.7 * t));
    let delta_f0 = fla * flb * (flc + fld + fle) * 10.0;
    me.F0hz10 += delta_f0 as integer;
    e.time_count += 1;
}
fn KlattGlobal_gen_noise(me: &mut KlattGlobal, e: &mut Estado) -> f64 {
    me.nrand = e.rand() % 16383 - 8191;
    e.nlast = fma(0.75, e.nlast, me.nrand as f64);
    e.nlast
}
/// En Praat el impulso es una variable estática que solo toma valor la primera vez (cero): esta fuente no suena nunca.
fn KlattGlobal_impulsive_source(me: &mut KlattGlobal) -> f64 { Filter_getOutput(&mut me.rgl, 0.0) }
fn KlattGlobal_natural_source(me: &mut KlattGlobal, e: &mut Estado) -> f64 {
    if me.nper < me.nopen {
        me.pulse_shape_a -= me.pulse_shape_b;
        e.vwave += me.pulse_shape_a;
        e.vwave * 0.028
    } else { e.vwave = 0.0; 0.0 }
}
fn KlattGlobal_sampled_source(me: &KlattGlobal) -> R<f64> {
    if me.T0 == 0 { return Ok(0.0) }
    let ftemp = me.nper as f64 * (100 / me.T0) as f64;
    let itemp = ifloor(ftemp)?;
    let m = |i: integer| natural_samples.get(i as usize).copied();
    let (Some(actual), Some(siguiente)) = (m(itemp), m(itemp + 1)) else { return throw("KlattTable: sampled glottal pulse out of range.") };   // Praat lee fuera
    let diff_value = (siguiente - actual) as f64 * (ftemp - itemp as f64);
    Ok((actual as f64 + diff_value) * 0.00001f32 as f64)
}
fn KlattGlobal_pitch_synch_par_reset(me: &mut KlattGlobal, e: &mut Estado) -> R<()> {
    if me.F0hz10 > 0 {
        me.T0 = 40 * me.samrate / me.F0hz10;
        me.amp_voice = DBtoLIN(ifloor(me.AVdb)?);
        me.nmod = me.T0;
        if me.AVdb > 0.0 { me.nmod >>= 1 }
        me.amp_breth = DBtoLIN(ifloor(me.Aturb)?) * 0.1;
        me.nopen = 4 * me.Kopen;
        if me.glsource == 1 && me.nopen > 263 { me.nopen = 263 }
        if me.nopen >= me.T0 - 1 { me.nopen = me.T0 - 2 }   // Praat avisa aquí
        if me.nopen < 40 { me.nopen = 40 }   // y aquí
        let Some(b) = B0.get(me.nopen as usize - 40) else { return throw("KlattTable: glottal open period out of range.") };   // Praat lee fuera
        me.pulse_shape_b = *b as f64;
        me.pulse_shape_a = me.pulse_shape_b * me.nopen as f64 * 0.333;
        Filter_setCoefficients(&mut me.rgl, 0.0, (me.samrate / me.nopen) as f64);
        let temp1 = me.nopen as f64 * 0.00833;
        me.rgl.a *= temp1 * temp1;
        let temp = me.T0 - me.nopen;
        if me.Kskew > temp { me.Kskew = temp }
        e.skew = if e.skew >= 0 { me.Kskew } else { -me.Kskew };
        me.T0 += e.skew;
        e.skew = -e.skew;
    } else {
        me.T0 = 4;
        me.amp_voice = 0.0;
        me.nmod = me.T0;
        me.amp_breth = 0.0;
        me.pulse_shape_a = 0.0;
        me.pulse_shape_b = 0.0;
    }
    if me.T0 != 4 || me.ns == 0 {
        me.decay = 0.033 * me.TLTdb;
        me.onemd = if me.decay > 0.0 { 1.0 - me.decay } else { 1.0 };
    }
    Ok(())
}
fn KlattGlobal_synthesizeFrame(me: &mut KlattGlobal, e: &mut Estado, output: &mut [f64]) -> R<()> {
    KlattFrame_flutter(me, e);
    for salida in output.iter_mut() {
        let mut voice = 0.0;
        let mut noise = KlattGlobal_gen_noise(me, e);
        if me.nper > me.nmod { noise *= 0.5 }
        let frics = me.amp_frica * noise;
        for _ in 0..4 {
            match me.glsource {
                1 => voice = KlattGlobal_impulsive_source(me),
                2 => voice = KlattGlobal_natural_source(me, e),
                3 => voice = KlattGlobal_sampled_source(me)?,
                _ => {}
            }
            if me.nper >= me.T0 { me.nper = 0; KlattGlobal_pitch_synch_par_reset(me, e)? }
            voice = Filter_getOutput(&mut me.rlp, voice);
            me.nper += 1;
        }
        voice = fma(voice, me.onemd, e.vlast * me.decay);
        e.vlast = voice;
        if me.nper < me.nopen { voice = fma(me.amp_breth, me.nrand as f64, voice) }
        let mut glotout = me.amp_voice * voice;
        let mut par_glotout = me.par_amp_voice * voice;
        let aspiration = me.amp_aspir * noise;
        glotout += aspiration;
        par_glotout += aspiration;
        let mut out = 0.0;
        if me.synthesis_model != 2 {
            out = Filter_getOutput(&mut me.rnz, glotout);
            out = Filter_getOutput(&mut me.rnpc, out);
            for i in (1..=8).rev() { if me.nfcascade >= i as integer { out = Filter_getOutput(&mut me.rc[i], out) } }
        }
        out += Filter_getOutput(&mut me.rp[1], par_glotout);
        let sourc = frics + par_glotout - e.glotlast;
        e.glotlast = par_glotout;
        out += Filter_getOutput(&mut me.rnpp, sourc);
        for i in (2..=6).rev() { if me.nfcascade >= i as integer { out = Filter_getOutput(&mut me.rp[i], sourc) - out } }
        let outbypas = me.amp_bypas * sourc;
        out = fma(me.amp_bypas, sourc, -out);
        out = match me.outsl { 1 => voice, 2 => aspiration, 3 => frics, 4 => glotout, 5 => par_glotout, 6 => outbypas, 7 => sourc, _ => out };
        out = Filter_getOutput(&mut me.rout, out);
        *salida = clip(-32768.0, out * me.amp_gain0, 32767.0).trunc();
    }
    me.ns = me.nspfr;
    Ok(())
}
/// Praat escribe en Info cuántos valores se salen de los límites recomendados; aquí se devuelven: (columna, por debajo, por encima).
pub fn KlattTable_checkLimits(me: &KlattTable) -> R<Vec<(&'static str, integer, integer)>> {
    const lower: [i64; 40] = [10, 0, 200, 40, 550, 40, 1200, 40, 1200, 40, 1200, 40, 1200, 40, 248, 40, 248, 40, 0, 0, 0, 0, 0, 0, 0, 40, 0, 40, 0, 40, 0, 40, 0, 40, 0, 40, 0, 0, 0, 0];
    const upper: [i64; 40] = [10000, 70, 1300, 1000, 3000, 1000, 4999, 1000, 4999, 1000, 6999, 1000, 7000, 1000, 528, 1000, 528, 1000, 70, 60, 80, 24, 80, 40, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 1000, 80, 80, 70, 80];
    let (mut fuera, mut t) = (vec![], numerable(me));
    for j in 0..KlattTable_NPAR {
        let (mut bajo, mut alto) = (0, 0);
        for i in 1..=me.rows.at.len() {
            let val = Table_getNumericValue_a(&mut t, i as integer, j as integer + 1) as i64;
            if val < lower[j] { bajo += 1 } else if val > upper[j] { alto += 1 }
        }
        if bajo + alto > 0 { fuera.push((theColumnNames[j], bajo, alto)) }
    }
    Ok(fuera)
}
/// synthesisModel: 1 cascada, 2 paralelo; glottalSource: 1 impulsos, 2 natural, 3 muestras; outputType: 0 sonido, 1 a 7 señales internas.
#[allow(clippy::too_many_arguments)]
pub fn KlattTable_to_Sound(me: &KlattTable, samplingFrequency: f64, synthesisModel: i32, numberOfFormants: integer, frameDuration: f64, glottalSource: i32, flutter: f64, outputType: i32) -> R<Sound> {
    (|| {
        let mut thee = KlattGlobal_create(samplingFrequency, synthesisModel, numberOfFormants, glottalSource, frameDuration, ifloor(flutter)?, outputType)?;
        require(thee.nspfr <= MAX_SAM, || "Too many samples in a frame.".into())?;   // Praat escribe fuera
        let mut him = Sound_createSimple(1, frameDuration * me.rows.at.len() as f64, samplingFrequency)?;
        let (n, mut t) = (thee.nspfr.max(0) as usize, numerable(me));
        ESTADO.with(|e| {
            let e = &mut *e.borrow_mut();
            for irow in 0..me.rows.at.len() {
                let mut par = [0; KlattTable_NPAR];
                for (j, p) in par.iter_mut().enumerate() { *p = Table_getNumericValue_a(&mut t, irow as integer + 1, j as integer + 1) as integer }
                KlattGlobal_getFrame(&mut thee, &par);
                let mut iwave = vec![0.0; n];
                KlattGlobal_synthesizeFrame(&mut thee, e, &mut iwave)?;
                for (i, x) in iwave.iter().enumerate() { if let Some(z) = him.z.cells.get_mut(irow * n + i) { *z = x / 32768.0 } }
            }
            Ok(())
        })?;
        Ok(him)
    })().context(|| format!("{}: no Sound created.", messageName(me)))
}
fn de_tabla(t: Table) -> KlattTable { let mut thee = KlattTable { base: t }; thee.name = None; thee }
pub fn KlattTable_create(frameDuration: f64, totalDuration: f64) -> R<KlattTable> { Ok(de_tabla(Table_createWithColumnNames(ifloor(totalDuration / frameDuration)? + 1, &theColumnNames))) }
fn llena(filas: usize, valor: impl Fn(usize, usize) -> f64, ancho: impl Fn(usize, usize) -> f64) -> KlattTable {
    let mut me = de_tabla(Table_createWithColumnNames(filas as integer, &theColumnNames));
    for i in 0..filas {
        for j in 1..=KlattTable_NPAR {
            let mut val = valor(i, j);
            if j > 3 && j < 13 && j % 2 == 0 && val <= 0.0 { val = ancho(i, j) }
            Table_setNumericValue(&mut me, i as integer + 1, j as integer, val);
        }
    }
    me
}
/// El archivo de texto lo lee Matrix_readFromRawTextFile, de fon/.
pub fn KlattTable_readFromRawTextFile(matriz: &Matrix) -> R<KlattTable> {
    require(matriz.nx == KlattTable_NPAR as integer, || format!("A KlattTable needs {KlattTable_NPAR} columns.")).context(|| "KlattTable not read from file.".into())?;
    Ok(llena(matriz.ny as usize, |i, j| matriz.z[(i + 1, j)], |i, j| matriz.z[(i + 1, j - 1)] / 10.0))
}
pub fn KlattTable_createExample() -> KlattTable {
    let datos: Vec<Vec<i32>> = include_str!("KlattTable_ejemplo.txt").lines().map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect()).collect();
    // Praat toma aquí la columna siguiente, no la anterior.
    llena(datos.len(), |i, j| datos[i][j - 1] as f64, |i, j| (datos[i][j] / 10) as f64)
}
pub fn Table_to_KlattTable(me: &Table) -> R<KlattTable> {
    require(me.numberOfColumns == KlattTable_NPAR as integer, || format!("A KlattTable needs {KlattTable_NPAR} columns.")).context(|| "KlattTable not created from Table.".into())?;
    Ok(de_tabla(me.clone()))
}
pub fn KlattTable_to_Table(me: &KlattTable) -> Table { copia(&me.base) }
