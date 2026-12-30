// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/FilterBank.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
fn HZTOMEL(x: f64) -> f64 { NUMhertzToMel2(x) }
fn MELTOHZ(x: f64) -> f64 { NUMmelToHertz2(x) }
const FilterBank_DBREF: f64 = 4e-10;
const FilterBank_DBFAC: f64 = 1.0;
const FilterBank_DBFLOOR: f64 = -20.0;
const FilterBank_HERTZ: i64 = 1;
const FilterBank_BARK: i64 = 2;
const FilterBank_MEL: i64 = 3;
// REVISAR: función HZTOMEL; función MELTOHZ; nombre FilterBank_BARK; nombre FilterBank_HERTZ; nombre FilterBank_MEL
pub fn scaleFrequency(mut f: f64, scale_from: i64, scale_to: i64) -> f64 {
    let mut fhz = undefined;
    if scale_from == scale_to {
        return f;
    }
    if scale_from == FilterBank_HERTZ {
        fhz = f;
    } else if scale_from == FilterBank_BARK {
        fhz = NUMbarkToHertz(f);
    } else if scale_from == FilterBank_MEL {
        fhz = MELTOHZ(f);
    }
    if scale_to == FilterBank_HERTZ || isundef(fhz) {
        return fhz;
    }
    if scale_to == FilterBank_BARK {
        f = NUMhertzToBark(fhz);
    } else if scale_to == FilterBank_MEL {
        f = HZTOMEL(fhz);
    } else {
        return undefined;
    }
    f
}
// REVISAR: nombre FilterBank_BARK; nombre FilterBank_HERTZ; nombre FilterBank_MEL
pub fn GetFreqScaleText(scale: i64) -> &'static str {
    let hertz = "Frequency (Hz)";
    let bark = "Frequency (Bark)";
    let mel = "Frequency (mel)";
    let error = "Frequency (undefined)";
    if scale == FilterBank_HERTZ {
        return hertz;
    } else if scale == FilterBank_BARK {
        return bark;
    } else if scale == FilterBank_MEL {
        return mel;
    }
    error
}
pub fn to_dB(mut a: f64, factor: f64, ref_dB: f64) -> f64 {
    if a <= 0.0 {
        return ref_dB;
    }
    a = factor * log10(a);
    if a < ref_dB {
        a = ref_dB;
    }
    a
}
pub fn BarkFilter_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: i64, df: f64, f1: f64) -> R<BarkFilter> {
    (|| -> R<BarkFilter> {
        let mut me = BarkFilter::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1)?;
        Ok(me)
    })().context(|| "BarkFilter not created.".into())
}
// REVISAR: nombre FilterBank_HERTZ
pub fn FilterBank_getFrequencyInHertz(_nada: &FilterBank, f: f64, scale_from: i64) -> f64 {
    scaleFrequency(f, scale_from, FilterBank_HERTZ)
}
// REVISAR: nombre FilterBank_BARK
pub fn FilterBank_getFrequencyInBark(_nada: &FilterBank, f: f64, scale_from: i64) -> f64 {
    scaleFrequency(f, scale_from, FilterBank_BARK)
}
// REVISAR: nombre FilterBank_MEL
pub fn FilterBank_getFrequencyInMel(_nada: &FilterBank, f: f64, scale_from: i64) -> f64 {
    scaleFrequency(f, scale_from, FilterBank_MEL)
}
pub fn FilterBank_getFrequencyScale(me: &FilterBank) -> i64 {
    { let x: &dyn Data = me; if isa(x, "MelFilter") { FilterBank_MEL } else if isa(x, "BarkFilter") { FilterBank_BARK } else { FilterBank_HERTZ } }
}
pub fn MelFilter_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: i64, df: f64, f1: f64) -> R<MelFilter> {
    (|| -> R<MelFilter> {
        let mut me = MelFilter::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1)?;
        Ok(me)
    })().context(|| "MelFilter not created.".into())
}
pub fn FilterBank_to_Matrix(me: &FilterBank) -> R<Matrix> {
    (|| -> R<Matrix> {
        let mut thee = Matrix_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to Matrix.", messageName(me)))
}
pub fn Matrix_to_BarkFilter(me: &Matrix) -> R<BarkFilter> {
    (|| -> R<BarkFilter> {
        let mut thee = BarkFilter_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to BarkFilter.", messageName(me)))
}
pub fn Matrix_to_MelFilter(me: &Matrix) -> R<MelFilter> {
    (|| -> R<MelFilter> {
        let mut thee = MelFilter_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to MelFilter.", messageName(me)))
}
pub fn FormantFilter_create(tmin: f64, tmax: f64, nt: i64, dt: f64, t1: f64, fmin: f64, fmax: f64, nf: i64, df: f64, f1: f64) -> R<FormantFilter> {
    (|| -> R<FormantFilter> {
        let mut me = FormantFilter::default();
        Matrix_init(&mut me, tmin, tmax, nt, dt, t1, fmin, fmax, nf, df, f1)?;
        Ok(me)
    })().context(|| "FormantFilter not created.".into())
}
pub fn Matrix_to_FormantFilter(me: &Matrix) -> R<FormantFilter> {
    (|| -> R<FormantFilter> {
        let mut thee = FormantFilter_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        thee.z = me.z.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to FormantFilter.", messageName(me)))
}
// REVISAR: nombre FilterBank_DBFAC; nombre FilterBank_DBREF
pub fn FormantFilter_to_Spectrum_slice(me: &FormantFilter, t: f64) -> R<Spectrum> {
    (|| -> R<Spectrum> {
        let sqrtref = sqrt(FilterBank_DBREF);
        let factor2 = 2.0 * 10.0 * FilterBank_DBFAC;
        let mut thee = Spectrum_create(me.ymax, me.ny)?;
        thee.xmin = me.ymin;
        thee.xmax = me.ymax;
        thee.x1 = me.y1;
        thee.dx = me.dy;
        let mut frame = Sampled_xToNearestIndex(me, t)?;
        if frame < 1 {
            frame = 1;
        }
        if frame > me.nx {
            frame = me.nx;
        }
        for i in 1..=me.ny {
            thee.z[p(1, i)] = sqrtref * pow(10.0, me.z[p(i, frame)] / factor2);
            thee.z[p(2, i)] = 0.0;
        }
        Ok(thee)
    })().context(|| format!("{}: Spectral slice not created.", messageName(me)))
}
// REVISAR: nombre FilterBank_DBREF
pub fn FilterBank_to_Intensity(me: &FilterBank) -> R<Intensity> {
    (|| -> R<Intensity> {
        let mut thee = Intensity_create(me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        let db_ref = 10.0 * log10(FilterBank_DBREF);
        for j in 1..=me.nx {
            let mut pot = Largo::from(0.0);
            for i in 1..=me.ny {
                pot += Largo::from(FilterBank_DBREF * exp(NUMln10 * me.z[p(i, j)] / 10.0));
            }
            thee.z[p(1, j)] = fma(10.0, log10(pot.f64()), -db_ref);
        }
        Ok(thee)
    })().context(|| format!("{}: Intensity not created.", messageName(me)))
}
// REVISAR: nombre FilterBank_DBREF
pub fn FilterBank_equalizeIntensities(me: &mut FilterBank, intensity_db: f64) {
    for j in 1..=me.nx {
        let mut pot = Largo::from(0.0);
        for i in 1..=me.ny {
            pot += Largo::from(FilterBank_DBREF * exp(NUMln10 * me.z[p(i, j)] / 10.0));
        }
        let delta_db = (Largo::from(intensity_db) - Largo::from(10.0) * log10l(pot / Largo::from(FilterBank_DBREF))).f64();
        for i in 1..=me.ny { me.z[p(i, j)] += delta_db }
    }
}
pub fn MelFilter_to_MelSpectrogram(me: &MelFilter) -> R<MelSpectrogram> {
    (|| -> R<MelSpectrogram> {
        let mut thee = alg::MelSpectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                thee.z[p(i, j)] = 4e-10 * pow(10.0, me.z[p(i, j)] / 10.0);
            }
        }
        Ok(thee)
    })().context(|| "MelSpectrogram not created.".into())
}
pub fn BarkFilter_to_BarkSpectrogram(me: &BarkFilter) -> R<BarkSpectrogram> {
    (|| -> R<BarkSpectrogram> {
        let mut thee = alg::BarkSpectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1);
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                thee.z[p(i, j)] = 4e-10 * pow(10.0, me.z[p(i, j)] / 10.0);
            }
        }
        Ok(thee)
    })().context(|| "BarkSpectrogram not created.".into())
}
pub fn FormantFilter_to_Spectrogram(me: &FormantFilter) -> R<Spectrogram> {
    (|| -> R<Spectrogram> {
        let mut thee = Spectrogram_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ymin, me.ymax, me.ny, me.dy, me.y1)?;
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                thee.z[p(i, j)] = 4e-10 * pow(10.0, me.z[p(i, j)] / 10.0);
            }
        }
        Ok(thee)
    })().context(|| "Spectrogram not created.".into())
}
// REVISAR: función VECcosineTransform_preallocated
pub fn MelFilter_to_MFCC(me: &MelFilter, mut numberOfCoefficients: i64) -> R<MFCC> {
    (|| -> R<MFCC> {
        let cosinesTable = MATcosinesTable(me.ny);
        let mut x = vec![0.0; (me.ny) as usize];
        numberOfCoefficients = (if numberOfCoefficients > me.ny - 1 { me.ny - 1 } else { numberOfCoefficients });
        let mut thee = alg::MFCC_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.ny - 1, me.ymin, me.ymax);
        for iframe in 1..=me.nx {
            let cf = &mut thee.frame[u(iframe)];
            asigna(&mut x, &columna(&me.z, iframe as usize).vec());
            let y = VECcosineTransform(&x, &cosinesTable);
            alg::CC_Frame_init(cf, numberOfCoefficients);
            for icoef in 1..=numberOfCoefficients {
                cf.c[u(icoef)] = y[u(icoef + 1)];
            }
            cf.c0 = y[u(1)];
        }
        Ok(thee)
    })().context(|| format!("{}: no MFCC created.", messageName(me)))
}
// REVISAR: función VECinverseCosineTransform_preallocated
pub fn MFCC_to_MelFilter(me: &MFCC, mut first: i64, mut last: i64) -> R<MelFilter> {
    (|| -> R<MelFilter> {
        let nf = me.maximumNumberOfCoefficients + 1;
        let cosinesTable = MATcosinesTable(nf);
        let mut x = vec![0.0; (nf) as usize];
        if first >= last {
            first = 0;
            last = nf - 1;
        }
        if !(first >= 0 && last <= nf) { return throw(format!("MFCC_to_MelFilter: coefficients should be in interval [0,{}].", me.maximumNumberOfCoefficients)); }
        let df = (me.fmax - me.fmin) / (nf + 1) as f64;
        let mut thee = MelFilter_create(me.xmin, me.xmax, me.nx, me.dx, me.x1, me.fmin, me.fmax, nf, df, df)?;
        for iframe in 1..=me.nx {
            let cf = &me.frame[u(iframe)];
            let iend = min(last, cf.numberOfCoefficients);
            x[u(1)] = (if first == 0 { cf.c0 } else { 0.0 });
            for icoef in 1..=me.maximumNumberOfCoefficients {
                x[u(icoef + 1)] = (if icoef < first || icoef > iend { 0.0 } else { cf.c[u(icoef)] });
            }
            let y = VECinverseCosineTransform(&x, &cosinesTable);
            for i in 1..=nf { thee.z[p(i, iframe)] = y[u(i)] }
        }
        Ok(thee)
    })().context(|| format!("{}: no MelFilter created.", messageName(me)))
}
pub fn gaussian_window_squared_correction(n: i64) -> f64 {
    let e12 = exp(-12.0);
    let denum = (e12 - 1.0) * (e12 - 1.0) * 24.0 * (n - 1) as f64;
    let sqrt3 = sqrt(3.0);
    let sqrt2 = sqrt(2.0);
    let sqrtpi = sqrt(NUMpi);
    let arg1 = 2.0 * sqrt3 * (n - 1) as f64 / (n + 1) as f64;
    let arg2 = arg1 * sqrt2;
    let p2 = sqrtpi * sqrt3 * sqrt2 * (1.0 - NUMerfcc(arg2)) * (n + 1) as f64;
    let p1 = 4.0 * sqrtpi * sqrt3 * e12 * (1.0 - NUMerfcc(arg1)) * (n + 1) as f64;
    fma(24.0 * (n - 1) as f64 * e12, e12, p2 - p1) / denum
}
pub fn Sound_to_spectralpower(me: &Sound) -> R<Matrix> {
    (|| -> R<Matrix> {
        let s = Sound_to_Spectrum(me, true)?;
        let mut thee = Matrix_create(s.xmin, s.xmax, s.nx, s.dx, s.x1, 1.0, 1.0, 1, 1.0, 1.0)?;
        let scale = 2.0 * s.dx / (me.xmax - me.xmin);
        let re = s.z.row(1 as usize);
        let im = s.z.row(2 as usize);
        for i in 1..=s.nx {
            thee.z[p(1, i)] = scale * fma(re[u(i)], re[u(i)], im[u(i)] * im[u(i)]);
        }
        thee.z[p(1, 1)] *= 0.5;
        thee.z[p(1, s.nx)] *= 0.5;
        Ok(thee)
    })().context(|| format!("{}: no Matrix with spectral power created.", messageName(me)))
}
pub fn Sound_into_BarkFilter_frame(me: &Sound, thee: &mut BarkFilter, frame: i64) -> R<i64> {
    let pv = Sound_to_spectralpower(me)?;
    let nf = pv.nx;
    let mut z = vec![0.0; (nf) as usize];
    for j in 1..=nf {
        z[u(j)] = NUMhertzToBark(fma((j - 1) as f64, pv.dx, pv.x1));
    }
    for i in 1..=thee.ny {
        let z0 = fma((i - 1) as f64, thee.dy, thee.y1);
        let pow = pv.z.row(1 as usize);
        let mut pot = Largo::from(0.0);
        for j in 1..=nf {
            let a = NUMsekeyhansonfilter_amplitude(z0, z[u(j)]);
            pot += Largo::from(a * pow[u(j)]);
        }
        thee.z[p(i, frame)] = pot.f64();
    }
    Ok(1)
}
// REVISAR: nombre FilterBank_DBFAC; nombre FilterBank_DBFLOOR; nombre FilterBank_DBREF
pub fn Sound_to_BarkFilter(me: &Sound, analysisWidth: f64, dt: f64, mut f1_bark: f64, mut fmax_bark: f64, mut df_bark: f64) -> R<BarkFilter> {
    (|| -> R<BarkFilter> {
        let nyquist = 0.5 / me.dx;
        let samplingFrequency = 2.0 * nyquist;
        let windowDuration = 2.0 * analysisWidth;
        let zmax = NUMhertzToBark(nyquist);
        let fmin_bark = 0.0;
        if f1_bark <= 0.0 {
            f1_bark = 1.0;
        }
        if fmax_bark <= 0.0 {
            fmax_bark = zmax;
        }
        if df_bark <= 0.0 {
            df_bark = 1.0;
        }
        Melder_clipRight(&mut fmax_bark, zmax);
        let nf = Melder_iround((fmax_bark - f1_bark) / df_bark)?;
        if !(nf > 0) { return throw("The combination of filter parameters is not valid."); }
        let mut t1 = 0.0;
        let mut numberOfFrames = 0;
        let mut frameErrorCount = 0;
        Sampled_shortTermAnalysis(me, windowDuration, dt, &mut numberOfFrames, &mut t1)?;
        let mut sframe = Sound_createSimple(1, windowDuration, samplingFrequency)?;
        let window = praat_algoritmos::fon3::Sound_createGaussian(windowDuration, samplingFrequency)?;
        let mut thee = BarkFilter_create(me.xmin, me.xmax, numberOfFrames, dt, t1, fmin_bark, fmax_bark, nf, df_bark, f1_bark)?;
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to BarkFilter...")?;
        for iframe in 1..=numberOfFrames {
            let t = Sampled_indexToX(&thee, iframe);
            praat_algoritmos::fon3::Sound_into_Sound(me, &mut sframe, t - windowDuration / 2.0)?;
            praat_algoritmos::fon3::Sounds_multiply(&mut sframe, &window);
            if !(Sound_into_BarkFilter_frame(&sframe, &mut thee, iframe)? != 0) {
                frameErrorCount += 1;
            }
            if iframe % 10 == 1 {
                praat_melder::progreso::avisa(iframe as f64 / numberOfFrames as f64,
                    &format!("BarkFilter analysis: frame {iframe} from {numberOfFrames}."))?;
            }
        }
        if frameErrorCount > 0 {
            Melder_warning(&format!("Analysis results of {} frame(s) out of {} will be suspect.", frameErrorCount, numberOfFrames));
        }
        let ref_ = FilterBank_DBREF * gaussian_window_squared_correction(window.nx);
        NUMdmatrix_to_dBs(&mut thee.z, ref_, FilterBank_DBFAC, FilterBank_DBFLOOR)?;
        Ok(thee)
    })().context(|| format!("{}: no BarkFilter created.", messageName(me)))
}
// REVISAR: función MELTOHZ
pub fn Sound_into_MelFilter_frame(me: &Sound, thee: &mut MelFilter, frame: i64) -> R<i64> {
    let pv = Sound_to_spectralpower(me)?;
    let z1 = pv.x1;
    let dz = pv.dx;
    let nf = pv.nx;
    let df = thee.dy;
    for i in 1..=thee.ny {
        let fc_mel = fma((i - 1) as f64, df, thee.y1);
        let fc_hz = MELTOHZ(fc_mel);
        let fl_hz = MELTOHZ(fc_mel - df);
        let fh_hz = MELTOHZ(fc_mel + df);
        let pow = pv.z.row(1 as usize);
        let mut pot = 0.0;
        for j in 1..=nf {
            let f = fma((j - 1) as f64, dz, z1);
            let a = NUMtriangularfilter_amplitude(fl_hz, fc_hz, fh_hz, f);
            pot = fma(a, pow[u(j)], pot);
        }
        thee.z[p(i, frame)] = pot;
    }
    Ok(1)
}
// REVISAR: función HZTOMEL; nombre FilterBank_DBFAC; nombre FilterBank_DBFLOOR; nombre FilterBank_DBREF
pub fn Sound_to_MelFilter(me: &Sound, analysisWidth: f64, dt: f64, mut f1_mel: f64, mut fmax_mel: f64, mut df_mel: f64) -> R<MelFilter> {
    (|| -> R<MelFilter> {
        let samplingFrequency = 1.0 / me.dx;
        let nyquist = 0.5 * samplingFrequency;
        let windowDuration = 2.0 * analysisWidth;
        let fmin_mel = 0.0;
        let fbottom = HZTOMEL(100.0);
        let fceiling = HZTOMEL(nyquist);
        if fmax_mel <= 0.0 || fmax_mel > fceiling {
            fmax_mel = fceiling;
        }
        if fmax_mel <= f1_mel {
            f1_mel = fbottom;
            fmax_mel = fceiling;
        }
        if f1_mel <= 0.0 {
            f1_mel = fbottom;
        }
        if df_mel <= 0.0 {
            df_mel = 100.0;
        }
        let nf = Melder_iround((fmax_mel - f1_mel) / df_mel)?;
        fmax_mel = fma(nf as f64, df_mel, f1_mel);
        let mut t1 = 0.0;
        let mut numberOfFrames = 0;
        let mut frameErrorCount = 0;
        Sampled_shortTermAnalysis(me, windowDuration, dt, &mut numberOfFrames, &mut t1)?;
        let mut sframe = Sound_createSimple(1, windowDuration, samplingFrequency)?;
        let window = praat_algoritmos::fon3::Sound_createGaussian(windowDuration, samplingFrequency)?;
        let mut thee = MelFilter_create(me.xmin, me.xmax, numberOfFrames, dt, t1, fmin_mel, fmax_mel, nf, df_mel, f1_mel)?;
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to MelFilter...")?;
        for iframe in 1..=numberOfFrames {
            let t = Sampled_indexToX(&thee, iframe);
            praat_algoritmos::fon3::Sound_into_Sound(me, &mut sframe, t - windowDuration / 2.0)?;
            praat_algoritmos::fon3::Sounds_multiply(&mut sframe, &window);
            if !(Sound_into_MelFilter_frame(&sframe, &mut thee, iframe)? != 0) {
                frameErrorCount += 1;
            }
            if iframe % 10 == 1 {
                praat_melder::progreso::avisa(iframe as f64 / numberOfFrames as f64,
                    &format!("Frame {iframe} out of {numberOfFrames}."))?;
            }
        }
        if frameErrorCount != 0 {
            Melder_warning(&format!("Analysis results of {} frame(s) out of {} will be suspect.", frameErrorCount, numberOfFrames));
        }
        let ref_ = FilterBank_DBREF * gaussian_window_squared_correction(window.nx);
        NUMdmatrix_to_dBs(&mut thee.z, ref_, FilterBank_DBFAC, FilterBank_DBFLOOR)?;
        Ok(thee)
    })().context(|| format!("{}: no MelFilter created.", messageName(me)))
}
pub fn Sound_into_FormantFilter_frame(me: &Sound, thee: &mut FormantFilter, frame: i64, bw: f64) -> R<i64> {
    let pv = Sound_to_spectralpower(me)?;
    let z1 = pv.x1;
    let dz = pv.dx;
    let nf = pv.nx;
    for i in 1..=thee.ny {
        let fc = fma((i - 1) as f64, thee.dy, thee.y1);
        let pow = pv.z.row(1 as usize);
        let mut pot = 0.0;
        for j in 1..=nf {
            let f = fma((j - 1) as f64, dz, z1);
            let a = NUMformantfilter_amplitude(fc, bw, f);
            pot = fma(a, pow[u(j)], pot);
        }
        thee.z[p(i, frame)] = pot;
    }
    Ok(1)
}
pub fn Sound_to_FormantFilter(me: &Sound, analysisWidth: f64, dt: f64, f1_hz: f64, fmax_hz: f64, df_hz: f64, relative_bw: f64, pitchFloor: f64, pitchCeiling: f64) -> R<FormantFilter> {
    (|| -> R<FormantFilter> {
        let thee = Sound_to_Pitch(me, dt, pitchFloor, pitchCeiling)?;
        Ok(Sound_Pitch_to_FormantFilter(me, &thee, analysisWidth, dt, f1_hz, fmax_hz, df_hz, relative_bw)?)
    })().context(|| format!("{}: no FormantFilter created.", messageName(me)))
}
// REVISAR: nombre FilterBank_DBFAC; nombre FilterBank_DBFLOOR; nombre FilterBank_DBREF
pub fn Sound_Pitch_to_FormantFilter(me: &Sound, thee: &Pitch, analysisWidth: f64, dt: f64, mut f1_hz: f64, mut fmax_hz: f64, mut df_hz: f64, mut relative_bw: f64) -> R<FormantFilter> {
    (|| -> R<FormantFilter> {
        let windowDuration = 2.0 * analysisWidth;
        let nyquist = 0.5 / me.dx;
        let samplingFrequency = 2.0 * nyquist;
        let fmin_hz = 0.0;
        if !(me.xmin >= thee.xmin && me.xmax <= thee.xmax) { return throw("The domain of the Sound should be included in the domain of the Pitch."); }
        let mut f0_median = Pitch_getQuantile(thee, thee.xmin, thee.xmax, 0.5, kPitch_unit::HERTZ)?;
        if isundef(f0_median) || f0_median == 0.0 {
            f0_median = 100.0;
            Melder_warning("Pitch values undefined. Bandwith fixed to 100 Hz. ");
        }
        if f1_hz <= 0.0 {
            f1_hz = 100.0;
        }
        if fmax_hz <= 0.0 {
            fmax_hz = nyquist;
        }
        if df_hz <= 0.0 {
            df_hz = f0_median / 2.0;
        }
        if relative_bw <= 0.0 {
            relative_bw = 1.1;
        }
        fmax_hz = min(fmax_hz, nyquist);
        let nf = Melder_iround((fmax_hz - f1_hz) / df_hz)?;
        let mut t1 = 0.0;
        let mut numberOfFrames = 0;
        Sampled_shortTermAnalysis(me, windowDuration, dt, &mut numberOfFrames, &mut t1)?;
        let mut him = FormantFilter_create(me.xmin, me.xmax, numberOfFrames, dt, t1, fmin_hz, fmax_hz, nf, df_hz, f1_hz)?;
        let mut sframe = Sound_createSimple(1, windowDuration, samplingFrequency)?;
        let window = praat_algoritmos::fon3::Sound_createGaussian(windowDuration, samplingFrequency)?;
        let _progreso = praat_melder::progreso::Progreso::nuevo("Sound & Pitch: To FormantFilter...")?;
        let mut numberOfUndefinedPitches = 0;
        for iframe in 1..=numberOfFrames {
            let t = Sampled_indexToX(&him, iframe);
            let mut bandwidth = 0.0;
            let mut f0 = Pitch_getValueAtTime(thee, t, kPitch_unit::HERTZ, 0 != 0)?;
            if isundef(f0) || f0 == 0.0 {
                numberOfUndefinedPitches += 1;
                f0 = f0_median;
            }
            bandwidth = relative_bw * f0;
            praat_algoritmos::fon3::Sound_into_Sound(me, &mut sframe, t - windowDuration / 2.0)?;
            praat_algoritmos::fon3::Sounds_multiply(&mut sframe, &window);
            Sound_into_FormantFilter_frame(&sframe, &mut him, iframe, bandwidth)?;
            if iframe % 10 == 1 {
                praat_melder::progreso::avisa(iframe as f64 / numberOfFrames as f64,
                    &format!("Frame {iframe} out of {numberOfFrames}."))?;
            }
        }
        let ref_ = FilterBank_DBREF * gaussian_window_squared_correction(window.nx);
        NUMdmatrix_to_dBs(&mut him.z, ref_, FilterBank_DBFAC, FilterBank_DBFLOOR)?;
        Ok(him)
    })().context(|| "FormantFilter not created from Pitch & FormantFilter.".into())
}
pub fn FilterBank_as_Sound(me: &FilterBank) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = Sound_create(me.ny, me.xmin, me.xmax, me.nx, me.dx, me.x1)?;
        for i in 1..=me.ny {
            for j in 1..=me.nx {
                thee.z[p(i, j)] = me.z[p(i, j)];
            }
        }
        Ok(thee)
    })().context(|| format!("{}: no Sound created.", messageName(me)))
}
pub fn FilterBanks_crossCorrelate(me: &FilterBank, thee: &FilterBank, scaling: kSounds_convolve_scaling, signalOutsideTimeDomain: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| -> R<Sound> {
        let r = Sounds_crossCorrelate(&FilterBank_as_Sound(me)?, &FilterBank_as_Sound(thee)?, scaling, signalOutsideTimeDomain)?;
        Ok(r)
    })().context(|| format!("{} and {} not cross-correlated.", messageName(me), messageName(thee)))
}
pub fn FilterBanks_convolve(me: &FilterBank, thee: &FilterBank, scaling: kSounds_convolve_scaling, signalOutsideTimeDomain: kSounds_convolve_signalOutsideTimeDomain) -> R<Sound> {
    (|| -> R<Sound> {
        let r = Sounds_convolve(&FilterBank_as_Sound(me)?, &FilterBank_as_Sound(thee)?, scaling, signalOutsideTimeDomain)?;
        Ok(r)
    })().context(|| format!("{} and {} not convolved.", messageName(me), messageName(thee)))
}
