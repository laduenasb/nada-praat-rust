// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_to_Formant.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función VECburg; función norm
pub fn burg(samples: &[f64], coefficients: &mut [f64], frame: &mut Formant_Frame, nyquistFrequency: f64, safetyMargin: f64) -> R<()> {
    let a0 = VECburg(coefficients, samples);
    let mut polynomial = alg::Polynomial_create(-1.0, 1.0, coefficients.len() as i64);
    for i in 1..=coefficients.len() as i64 {
        polynomial.coefficients[u(i)] = -coefficients[u(coefficients.len() as i64 - i + 1)];
    }
    polynomial.coefficients[u(coefficients.len() as i64 + 1)] = 1.0;
    let mut roots = alg::Polynomial_to_Roots(&polynomial)?;
    alg::Roots_fixIntoUnitCircle(&mut roots);
    for iroot in 1..=roots.numberOfRoots {
        if roots.roots[u(iroot)].1 >= 0.0 {
            let mut f = fabs(atan2(roots.roots[u(iroot)].1, roots.roots[u(iroot)].0)) * nyquistFrequency / NUMpi;
            if f >= safetyMargin && f <= nyquistFrequency - safetyMargin {
                frame.numberOfFormants += 1;
            }
        }
    }
    if frame.numberOfFormants > 0 {
        frame.formant = vec![Default::default(); frame.numberOfFormants as usize];
    }
    let mut iformant = 0;
    for iroot in 1..=roots.numberOfRoots {
        if roots.roots[u(iroot)].1 >= 0.0 {
            let f = fabs(atan2(roots.roots[u(iroot)].1, roots.roots[u(iroot)].0)) * nyquistFrequency / NUMpi;
            if f >= safetyMargin && f <= nyquistFrequency - safetyMargin {
                let formant = &mut frame.formant[{ iformant += 1; u(iformant) }];
                formant.frequency = f;
                formant.bandwidth = -log({ let z = roots.roots[u(iroot)]; fma(z.0, z.0, z.1 * z.1) }) * nyquistFrequency / NUMpi;
            }
        }
    }
    Ok(())
}
pub fn findOneZero(ijt: i64, vcx: &[f64], mut a: f64, mut b: f64, zero: &mut f64) -> i64 {
    let mut fa = 0.0;
    let mut fb = 0.0;
    for k in (0..=ijt).rev() {
        fa = fma(a, fa, vcx[k as usize]);
        fb = fma(b, fb, vcx[k as usize]);
    }
    if fa * fb >= 0.0 {
        use praat_melder::ftoa::single;
        Melder_casual(&format!("There is no zero between ,{} and {}.\n    The function values are {} and {}, respectively.", single(a), single(b), single(fa), single(fb)));
        return 0;
    }
    let mut x = 0.0;
    let mut fx = 0.0;
    loop {
        x = 0.5 * (a + b);
        fx = 0.0;
        for k in (0..=ijt).rev() {
            fx = fma(x, fx, vcx[k as usize]);
        }
        if fa * fx > 0.0 {
            a = x;
            fa = fx;
        } else {
            b = x;
        }
        if !(fabs(fx) > 1e-5) { break }
    }
    *zero = x;
    1
}
// REVISAR: instrucción: esperaba ; y hay: static double cosa [ 7 ] [ 7 ] = { { 1 ,; nombre cosa
pub fn findNewZeroes(ijt: i64, ppORIG: &[f64], degree: i64, zeroes: &mut [f64]) -> i64 {
    static cosa: [[f64; 7]; 7] = [ [ 1.0 , 0.0 , 0.0 , 0.0 , 0.0 , 0.0 , 0.0 ] , [ 0.0 , 2.0 , 0.0 , 0.0 , 0.0 , 0.0 , 0.0 ] , [ -2.0 , 0.0 , 4.0 , 0.0 , 0.0 , 0.0 , 0.0 ] , [ 0.0 , -6.0 , 0.0 , 8.0 , 0.0 , 0.0 , 0.0 ] , [ 2.0 , 0.0 , -16.0 , 0.0 , 16.0 , 0.0 , 0.0 ] , [ 0.0 , 10.0 , 0.0 , -40.0 , 0.0 , 32.0 , 0.0 ] , [ -2.0 , 0.0 , 36.0 , 0.0 , -96.0 , 0.0 , 64.0 ] ];
    let mut pp: Vec<f64> = vec![Default::default(); (33) as usize];
    let mut newZeroes: Vec<f64> = vec![Default::default(); (33) as usize];
    let mut px: Vec<f64> = vec![Default::default(); (33) as usize];
    let half_degree = (degree + 1) / 2;
    for vt in 0..=half_degree {
        pp[(vt) as usize] = ppORIG[(vt) as usize];
    }
    if !((degree & 1) != 0) {
        for vt in 1..=half_degree {
            pp[(vt) as usize] -= pp[(vt - 1) as usize];
        }
    }
    for i in 0..=half_degree {
        px[(i) as usize] = cosa[half_degree as usize][i as usize];
    }
    for pt in (0..=half_degree - 1).rev() {
        for vt in 0..=half_degree {
            px[(vt) as usize] = fma(pp[(half_degree - pt) as usize], cosa[pt as usize][vt as usize], px[(vt) as usize]);
        }
    }
    newZeroes[(0) as usize] = 1.0;
    for i in 1..=half_degree {
        if !(findOneZero(ijt, &px, zeroes[(i - 1) as usize], zeroes[(i) as usize], &mut newZeroes[(i) as usize]) != 0) {
            Melder_casual(&format!("Degree {degree} not completed."));
            return 0;
        }
    }
    newZeroes[(half_degree + 1) as usize] = -1.0;
    for i in 0..=half_degree + 1 {
        zeroes[(i) as usize] = newZeroes[(i) as usize];
    }
    1
}
// REVISAR: instrucción: esperaba ; y hay: ] ; } } } loopEnd : for ( integer i = 1 ;; instrucción: esperaba ; y hay: { result = 0 ; goto loopEnd ; } for ( integer i =; nombre goto; nombre loopEnd
pub fn splitLevinson(samples: &[f64], ncof: i64, frame: &mut Formant_Frame, nyquistFrequency: f64) -> i64 {
    let mut result = 1;
    let mut rx: Vec<f64> = vec![Default::default(); (100) as usize];
    let mut zeroes: Vec<f64> = vec![Default::default(); (33) as usize];
    for i in 0..=32 {
        zeroes[(i) as usize] = 0.0;
    }
    for i in 0..ncof {
        rx[(i) as usize] = 0.0;
        for j in 1..=samples.len() as i64 - i {
            rx[(i) as usize] = fma(samples[u(j)], samples[u(j + i)], rx[(i) as usize]);
        }
    }
    for i in 1..ncof {
        rx[(i) as usize] /= rx[(0) as usize];
    }
    rx[(0) as usize] = 1.0;
    {
        let mut tau = 0.5 * rx[(0) as usize];
        let mut pnu: Vec<f64> = vec![Default::default(); (33) as usize];
        let mut pk: Vec<f64> = vec![Default::default(); (33) as usize];
        let mut pkz: Vec<f64> = vec![Default::default(); (33) as usize];
        for i in 0..=32 {
            pk[(i) as usize] = 0.0;
            pkz[(i) as usize] = pk[(i) as usize];
        }
        pkz[(0) as usize] = 1.0;
        pk[(0) as usize] = 1.0;
        pk[(1) as usize] = 1.0;
        'grados: for degree in 1..ncof {
            let t = degree / 2;
            let mut tauk = rx[(0) as usize] + rx[(degree) as usize];
            let mut alfak = 0.0;
            for it in 1..=t {
                tauk = fma(pk[(it) as usize], (if 2 * it == degree { rx[(it) as usize] } else { rx[(it) as usize] + rx[(degree - it) as usize] }), tauk);
            }
            alfak = tauk / tau;
            tau = tauk;
            pnu[(0) as usize] = 1.0;
            let ijt = (degree + 1) / 2;
            for it in (0 + 1..=ijt).rev() {
                pnu[(it) as usize] = fma(-alfak, pkz[(it - 1) as usize], pk[(it) as usize] + pk[(it - 1) as usize]);
            }
            if 2 * ijt == degree {
                pnu[(ijt + 1) as usize] = pnu[(ijt) as usize];
            }
            if degree == 1 {
            } else if degree == 2 {
                zeroes[(0) as usize] = 1.0;
                zeroes[(1) as usize] = fma(-0.5, pnu[(1) as usize], 0.5);
                zeroes[(2) as usize] = -1.0;
            } else if !(findNewZeroes(ijt, &pnu, degree, &mut zeroes) != 0) {
                result = 0;
                break 'grados;
            }
            for i in 0..=32 {
                pkz[(i) as usize] = pk[(i) as usize];
                pk[(i) as usize] = pnu[(i) as usize];
            }
        }
    }
    for i in 1..=ncof / 2 {
        if zeroes[i as usize] == 0.0 || zeroes[i as usize] == -1.0 { break; }
        frame.numberOfFormants += 1;
    }
    if frame.numberOfFormants > 0 {
        frame.formant = vec![Default::default(); frame.numberOfFormants as usize];
    }
    let mut iformant = 0;
    for i in 1..=ncof / 2 {
        if zeroes[(i) as usize] == 0.0 || zeroes[(i) as usize] == -1.0 {
            break;
        }
        iformant += 1;
        let formant = &mut frame.formant[u(iformant)];
        formant.frequency = acos(zeroes[(i) as usize]) * nyquistFrequency / NUMpi;
        formant.bandwidth = 50.0;
    }
    result
}
pub fn Formant_sort(me: &mut Formant) {
    for iframe in 1..=me.nx {
        let frame = &mut me.frames[u(iframe)];
        let n = frame.numberOfFormants;
        for i in 1..n {
            let mut min = frame.formant[u(i)].frequency;
            let mut imin = i;
            for j in i + 1..=n {
                if frame.formant[u(j)].frequency < min {
                    min = frame.formant[u(j)].frequency;
                    imin = j;
                }
            }
            if imin != i {
                let min_bandwidth = frame.formant[u(imin)].bandwidth;
                frame.formant[u(imin)].frequency = frame.formant[u(i)].frequency;
                frame.formant[u(imin)].bandwidth = frame.formant[u(i)].bandwidth;
                frame.formant[u(i)].frequency = min;
                frame.formant[u(i)].bandwidth = min_bandwidth;
            }
        }
    }
}
// REVISAR: función Melder_clearError; nombre Sound_LEVEL_MONO
pub fn Sound_to_Formant_any_inplace(me: &mut Sound, dt_in: f64, numberOfPoles: i64, halfdt_window: f64, which: i64, preemphasisFrequency: f64, safetyMargin: f64) -> R<Formant> {
    let dt = (if dt_in > 0.0 { dt_in } else { halfdt_window / 4.0 });
    let physicalDuration = me.nx as f64 * me.dx;
    let mut dt_window = 2.0 * halfdt_window;
    let mut numberOfFrames = 1 + Melder_ifloor((physicalDuration - dt_window) / dt)?;
    let mut nsamp_window = Melder_ifloor(dt_window / me.dx)?;
    let halfnsamp_window = nsamp_window / 2;
    if nsamp_window < numberOfPoles + 1 {
        return throw("Window too short.");
    }
    let mut t1 = fma(0.5, fma(-((numberOfFrames - 1) as f64), dt, physicalDuration - me.dx), me.x1);
    if numberOfFrames < 1 {
        numberOfFrames = 1;
        t1 = fma(0.5, physicalDuration, me.x1);
        dt_window = physicalDuration;
        nsamp_window = me.nx;
    }
    let mut thee = Formant_create(me.xmin, me.xmax, numberOfFrames, dt, t1, (numberOfPoles + 1) / 2)?;
    Sound_preEmphasize_inplace(me, preemphasisFrequency);
    let mut window = vec![0.0; (nsamp_window) as usize];
    for i in 1..=nsamp_window {
        let imid = 0.5 * (nsamp_window + 1) as f64;
        let edge = exp(-12.0);
        window[u(i)] = (exp(-48.0 * (i as f64 - imid) * (i as f64 - imid) / (nsamp_window + 1) as f64 / (nsamp_window + 1) as f64) - edge) / (1.0 - edge);
    }
    let maximumFrameLength = nsamp_window;
    let _progreso = praat_melder::progreso::Progreso::nuevo("Sound to Formant...")?;
    let (x1, dx) = (thee.x1, thee.dx);
    praat_algoritmos::comun::por_cuadros(&mut thee.frames, 3,
        || Ok((vec![0.0; maximumFrameLength as usize], vec![0.0; numberOfPoles as usize])),
        |(frameBuffer, coefficients), iframe, formantFrame| {
            let t = fma((iframe - 1) as f64, dx, x1);
            let leftSample = Sampled_xToLowIndex(me, t)?;
            let rightSample = leftSample + 1;
            let mut startSample = rightSample - halfnsamp_window;
            let mut endSample = leftSample + halfnsamp_window;
            let mut maximumIntensity = 0.0;
            Melder_clipLeft(1, &mut startSample);
            Melder_clipRight(&mut endSample, me.nx);
            for i in startSample..=endSample {
                let value = Sampled_getValueAtSample(me, i, Sound_LEVEL_MONO, 0);
                if value * value > maximumIntensity {
                    maximumIntensity = value * value;
                }
            }
            formantFrame.intensity = maximumIntensity;
            if maximumIntensity == 0.0 {
                return Ok(());
            }
            let actualFrameLength = endSample - startSample + 1;
            let frame = part_mut(frameBuffer, 1, actualFrameLength);
            let offset = startSample - 1;
            for isamp in 1..=actualFrameLength {
                frame[u(isamp)] = Sampled_getValueAtSample(me, offset + isamp, Sound_LEVEL_MONO, 0) * window[u(isamp)];
            }
            if which == 1 {
                burg(frame, coefficients, formantFrame, 0.5 / me.dx, safetyMargin)?;
            } else if which == 2 {
                if splitLevinson(frame, numberOfPoles, formantFrame, 0.5 / me.dx) == 0 {
                    Melder_casual(&format!("(Sound_to_Formant:) Analysis results of frame {iframe} will be wrong."));
                }
            }
            praat_melder::progreso::analizados("Sound to Formant", numberOfFrames, 0.1, 0.8)
        },
    )?;
    Formant_sort(&mut thee);
    Ok(thee)
}
pub fn Sound_to_Formant_any(me: &Sound, dt: f64, numberOfPoles: i64, maximumFrequency: f64, halfdt_window: f64, which: i64, preemphasisFrequency: f64, safetyMargin: f64) -> R<Formant> {
    let nyquist = 0.5 / me.dx;
    let mut sound: Sound = Default::default();
    if maximumFrequency <= 0.0 || fabs(maximumFrequency / nyquist - 1.0) < 1.0e-12 {
        sound = copia(me);
    } else {
        sound = Sound_resample(me, maximumFrequency * 2.0, 50)?;
    }
    Ok(Sound_to_Formant_any_inplace(&mut sound, dt, numberOfPoles, halfdt_window, which, preemphasisFrequency, safetyMargin)?)
}
pub fn Sound_to_Formant_burg(me: &Sound, dt: f64, nFormants: f64, maximumFrequency: f64, halfdt_window: f64, preemphasisFrequency: f64) -> R<Formant> {
    (|| -> R<Formant> {
        Ok(Sound_to_Formant_any(me, dt, Melder_iround(2.0 * nFormants)?, maximumFrequency, halfdt_window, 1, preemphasisFrequency, 50.0)?)
    })().context(|| format!("{}: formant analysis (Burg) not performed.", messageName(me)))
}
pub fn Sound_to_Formant_keepAll(me: &Sound, dt: f64, nFormants: f64, maximumFrequency: f64, halfdt_window: f64, preemphasisFrequency: f64) -> R<Formant> {
    (|| -> R<Formant> {
        Ok(Sound_to_Formant_any(me, dt, Melder_iround(2.0 * nFormants)?, maximumFrequency, halfdt_window, 1, preemphasisFrequency, 0.0)?)
    })().context(|| format!("{}: formant analysis (keep all) not performed.", messageName(me)))
}
pub fn Sound_to_Formant_willems(me: &Sound, dt: f64, nFormants: f64, maximumFrequency: f64, halfdt_window: f64, preemphasisFrequency: f64) -> R<Formant> {
    (|| -> R<Formant> {
        Ok(Sound_to_Formant_any(me, dt, Melder_iround(2.0 * nFormants)?, maximumFrequency, halfdt_window, 2, preemphasisFrequency, 50.0)?)
    })().context(|| format!("{}: formant analysis (Willems) not performed.", messageName(me)))
}

