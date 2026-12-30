// SPDX-License-Identifier: GPL-3.0-or-later
//! Los métodos v1_info de las clases de fon/ y stat/ y de Thing, Daata y Strings (Paul Boersma, David Weenink): lo que escribe la orden Info.
use super::*;
/// Thing::v1_info. Daata no añade nada.
thread_local! { /// La clase del objeto entero: cada v1_info llama a la de su madre con solo esa parte.
    pub static CLASE_INFO: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") }; }
pub fn info_Daata(me: &dyn Data) {
    MelderInfo_writeLine(&format!("Object type: {}", CLASE_INFO.get()));
    MelderInfo_writeLine(&format!("Object name: {}", me.thing().name.as_deref().unwrap_or("<no name>")));
    MelderInfo_writeLine(&format!("Date: {}\n", crate::a_mano::fecha()));
}
pub fn info_Strings(me: &Strings) {
    info_Daata(me);
    let v: Vec<String> = me.strings.iter().map(|x| s(x).to_string()).collect();
    MelderInfo_writeLine(&format!("Number of strings: {}", me.numberOfStrings));
    MelderInfo_writeLine(&format!("Total length: {} characters", d(NUMtotalLength(&v))));
    MelderInfo_writeLine(&format!("Shortest string: {} characters", d(NUMminimumLength(&v))));
    MelderInfo_writeLine(&format!("Longest string: {} characters", d(NUMmaximumLength(&v))));
}
pub fn info_DurationTier(me: &DurationTier) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total original duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&format!("Number of points: {}", me.points.at.len() as i64));
    MelderInfo_writeLine(&format!("Minimum relative duration value: {}", d(RealTier_getMinimumValue(me))));
    MelderInfo_writeLine(&format!("Maximum relative duration value: {}", d(RealTier_getMaximumValue(me))));
}
pub fn info_Excitation(me: &Excitation) {
    info_Daata(me);
    let y = me.z.row(1 as usize);
    let mut numberOfMaxima = 0;
    MelderInfo_writeLine(&format!("Loudness: {} sones", ftoa::half(Excitation_getLoudness(me))));
    for i in 2..me.nx {
        if y[u(i)] > y[u(i - 1)] && y[u(i)] >= y[u(i + 1)] {
            if { numberOfMaxima += 1; numberOfMaxima } > 15 {
                break;
            }
            let mut i_real = 0.0;
            let strength = NUMimproveMaximum(y, i, NUM_PEAK_INTERPOLATE_SINC70, &mut i_real);
            let formant_bark = fma((i_real - 1.0), me.dx, me.x1);
            MelderInfo_write(&format!("Peak at {} Bark", ftoa::single(formant_bark)));
            MelderInfo_write(&format!(", {} Hz", NUMbarkToHertz(formant_bark) as i64));
            MelderInfo_writeLine(&format!(", {} phon.", ftoa::half(strength)));
        }
    }
}
pub fn info_Formant(me: &Formant) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of frames: {}", me.nx));
    MelderInfo_writeLine(&format!("   Time step: {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   First frame centred at: {} seconds", d(me.x1)));
}
pub fn info_Function(me: &Function) {
    info_Daata(me);
    MelderInfo_writeLine(&"Domain:");
    MelderInfo_writeLine(&format!("   xmin: {}", d(me.xmin)));
    MelderInfo_writeLine(&format!("   xmax: {}", d(me.xmax)));
}
pub fn info_Harmonicity(me: &Harmonicity) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    let mut soundingValues = Harmonicity_getSoundingValues(me, 0.0, 0.0);
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of frames: {} ({} sounding)", me.nx, soundingValues.len() as i64));
    MelderInfo_writeLine(&format!("   Time step: {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   First frame centred at: {} seconds", d(me.x1)));
    if soundingValues.len() as i64 > 0 {
        MelderInfo_writeLine(&"Periodicity-to-noise ratios of sounding frames:");
        sort_e_VEC_inout(&mut soundingValues);
        MelderInfo_writeLine(&format!("   Median {} dB", ftoa::single(NUMquantile(&soundingValues, 0.50))));
        MelderInfo_writeLine(&format!("   10 % = {} dB   90 %% = {} dB", ftoa::single(NUMquantile(&soundingValues, 0.10)), ftoa::single(NUMquantile(&soundingValues, 0.90))));
        MelderInfo_writeLine(&format!("   16 % = {} dB   84 %% = {} dB", ftoa::single(NUMquantile(&soundingValues, 0.16)), ftoa::single(NUMquantile(&soundingValues, 0.84))));
        MelderInfo_writeLine(&format!("   25 % = {} dB   75 %% = {} dB", ftoa::single(NUMquantile(&soundingValues, 0.25)), ftoa::single(NUMquantile(&soundingValues, 0.75))));
        MelderInfo_writeLine(&format!("Minimum: {} dB", ftoa::single(soundingValues[u(1)])));
        MelderInfo_writeLine(&format!("Maximum: {} dB", ftoa::single(soundingValues[u(soundingValues.len() as i64)])));
        let stats = &NUMmeanStdev(&soundingValues);
        MelderInfo_writeLine(&format!("Average: {} dB", ftoa::single(stats.mean)));
        if soundingValues.len() as i64 > 1 {
            MelderInfo_writeLine(&format!("Standard deviation: {} dB", ftoa::single(stats.stdev)));
        }
    }
}
pub fn info_Intensity(me: &Intensity) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of frames: {}", me.nx));
    MelderInfo_writeLine(&format!("   Time step: {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   First frame centred at: {} seconds", d(me.x1)));
}
pub fn info_Ltas(me: &Ltas) -> R<()> {
    info_Daata(me);
    MelderInfo_writeLine(&"Frequency domain:");
    MelderInfo_writeLine(&format!("   Lowest frequency: {} Hz", d(me.xmin)));
    MelderInfo_writeLine(&format!("   Highest frequency: {} Hz", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total frequency domain: {} Hz", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Frequency sampling:");
    MelderInfo_writeLine(&format!("   Number of frequency bands: {}", me.nx));
    MelderInfo_writeLine(&format!("   Width of each band: {} Hz", d(me.dx)));
    MelderInfo_writeLine(&format!("   First band centred at: {} Hz", d(me.x1)));
    let meanPowerDensity = Sampled_getMean(me, me.xmin, me.xmax, 0, 1, false)?;
    MelderInfo_writeLine(&format!("Total SPL: {} dB", ftoa::single(10.0 * log10(meanPowerDensity * (me.xmax - me.xmin)))));
    Ok(())
}
pub fn info_Matrix(me: &Matrix) {
    info_Daata(me);
    let mut minimum = 0.0;
    let mut maximum = 0.0;
    Matrix_getWindowExtrema(me, 1, me.nx, 1, me.ny, &mut minimum, &mut maximum);
    MelderInfo_writeLine(&format!("xmin: {}", d(me.xmin)));
    MelderInfo_writeLine(&format!("xmax: {}", d(me.xmax)));
    MelderInfo_writeLine(&format!("Number of columns: {}", me.nx));
    MelderInfo_writeLine(&format!("dx: {} (-> sampling rate {} )", d(me.dx), d(1.0 / me.dx)));
    MelderInfo_writeLine(&format!("x1: {}", d(me.x1)));
    MelderInfo_writeLine(&format!("ymin: {}", d(me.ymin)));
    MelderInfo_writeLine(&format!("ymax: {}", d(me.ymax)));
    MelderInfo_writeLine(&format!("Number of rows: {}", me.ny));
    MelderInfo_writeLine(&format!("dy: {} (-> sampling rate {} )", d(me.dy), d(1.0 / me.dy)));
    MelderInfo_writeLine(&format!("y1: {}", d(me.y1)));
    MelderInfo_writeLine(&format!("Minimum value: {}", d(minimum)));
    MelderInfo_writeLine(&format!("Maximum value: {}", d(maximum)));
}
pub fn info_ParamCurve(me: &ParamCurve) {
    info_Daata(me);
    MelderInfo_writeLine(&"Domain:");
    MelderInfo_writeLine(&format!("   tmin: {}", d(me.xmin)));
    MelderInfo_writeLine(&format!("   tmax: {}", d(me.xmax)));
    MelderInfo_writeLine(&"x sampling:");
    MelderInfo_writeLine(&format!("   Number of values of t in x: {}", me.x.as_ref().unwrap().nx));
    MelderInfo_writeLine(&format!("   t step in x: {} (sampling rate {})", d(me.x.as_ref().unwrap().dx), d(1.0 / me.x.as_ref().unwrap().dx)));
    MelderInfo_writeLine(&format!("   First t in x: {}", d(me.x.as_ref().unwrap().x1)));
    MelderInfo_writeLine(&"x values:");
    let xextrema = NUMextrema_u(me.x.as_ref().unwrap().z.row(1 as usize));
    MelderInfo_writeLine(&format!("   Minimum x: {}", d(xextrema.min)));
    MelderInfo_writeLine(&format!("   Maximum x: {}", d(xextrema.max)));
    MelderInfo_writeLine(&"y sampling:");
    MelderInfo_writeLine(&format!("   Number of values of t in y: {}", me.y.as_ref().unwrap().nx));
    MelderInfo_writeLine(&format!("   t step in y: {} (sampling rate {})", d(me.y.as_ref().unwrap().dx), d(1.0 / me.y.as_ref().unwrap().dx)));
    MelderInfo_writeLine(&format!("   First t in y: {}", d(me.y.as_ref().unwrap().x1)));
    MelderInfo_writeLine(&"y values:");
    let yextrema = NUMextrema_u(me.y.as_ref().unwrap().z.row(1 as usize));
    MelderInfo_writeLine(&format!("   Minimum y: {}", d(yextrema.min)));
    MelderInfo_writeLine(&format!("   Maximum y: {}", d(yextrema.max)));
}
pub fn info_Photo(me: &Photo) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("xmin: {}", d(me.xmin)));
    MelderInfo_writeLine(&format!("xmax: {}", d(me.xmax)));
    MelderInfo_writeLine(&format!("Number of columns: {}", me.nx));
    MelderInfo_writeLine(&format!("dx: {} (-> sampling rate {} )", d(me.dx), d(1.0 / me.dx)));
    MelderInfo_writeLine(&format!("x1: {}", d(me.x1)));
    MelderInfo_writeLine(&format!("ymin: {}", d(me.ymin)));
    MelderInfo_writeLine(&format!("ymax: {}", d(me.ymax)));
    MelderInfo_writeLine(&format!("Number of rows: {}", me.ny));
    MelderInfo_writeLine(&format!("dy: {} (-> sampling rate {} )", d(me.dy), d(1.0 / me.dy)));
    MelderInfo_writeLine(&format!("y1: {}", d(me.y1)));
}
pub fn info_Pitch(me: &Pitch) -> R<()> {
    info_Daata(me);
    let frequencies = Sampled_getSortedValues(me, 0.0, 0.0, Pitch_LEVEL_FREQUENCY, kPitch_unit::HERTZ.0 as i64);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of frames: {} ({} voiced)", me.nx, frequencies.len() as i64));
    MelderInfo_writeLine(&format!("   Time step: {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   First frame centred at: {} seconds", d(me.x1)));
    MelderInfo_writeLine(&format!("Ceiling at: {} Hz", d(me.ceiling)));
    if frequencies.len() as i64 > 0 {
        let quantile10 = NUMquantile(&frequencies, 0.10);
        let quantile16 = NUMquantile(&frequencies, 0.16);
        let quantile50 = NUMquantile(&frequencies, 0.50);
        let quantile84 = NUMquantile(&frequencies, 0.84);
        let quantile90 = NUMquantile(&frequencies, 0.90);
        MelderInfo_writeLine(&"\nEstimated quantiles:");
        MelderInfo_writeLine(&format!("   10% = {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(quantile10), ftoa::single(NUMhertzToMel(quantile10)), ftoa::single(NUMhertzToSemitones(quantile10)), ftoa::single(NUMhertzToErb(quantile10))));
        MelderInfo_writeLine(&format!("   16% = {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(quantile16), ftoa::single(NUMhertzToMel(quantile16)), ftoa::single(NUMhertzToSemitones(quantile16)), ftoa::single(NUMhertzToErb(quantile16))));
        MelderInfo_writeLine(&format!("   50% = {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(quantile50), ftoa::single(NUMhertzToMel(quantile50)), ftoa::single(NUMhertzToSemitones(quantile50)), ftoa::single(NUMhertzToErb(quantile50))));
        MelderInfo_writeLine(&format!("   84% = {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(quantile84), ftoa::single(NUMhertzToMel(quantile84)), ftoa::single(NUMhertzToSemitones(quantile84)), ftoa::single(NUMhertzToErb(quantile84))));
        MelderInfo_write(&format!("   90% = {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(quantile90), ftoa::single(NUMhertzToMel(quantile90)), ftoa::single(NUMhertzToSemitones(quantile90)), ftoa::single(NUMhertzToErb(quantile90))));
        if frequencies.len() as i64 > 1 {
            let correction = sqrt((frequencies.len() as i64) as f64 / ((frequencies.len() as i64) as f64 - 1.0));
            MelderInfo_writeLine(&"\nEstimated spreading:");
            MelderInfo_writeLine(&format!("   84%-median = {} Hz = {} Mel = {} semitones = {} ERB", ftoa::half((quantile84 - quantile50) * correction), ftoa::half((NUMhertzToMel(quantile84) - NUMhertzToMel(quantile50)) * correction), ftoa::half((NUMhertzToSemitones(quantile84) - NUMhertzToSemitones(quantile50)) * correction), ftoa::half((NUMhertzToErb(quantile84) - NUMhertzToErb(quantile50)) * correction)));
            MelderInfo_writeLine(&format!("   median-16% = {} Hz = {} Mel = {} semitones = {} ERB", ftoa::half((quantile50 - quantile16) * correction), ftoa::half((NUMhertzToMel(quantile50) - NUMhertzToMel(quantile16)) * correction), ftoa::half((NUMhertzToSemitones(quantile50) - NUMhertzToSemitones(quantile16)) * correction), ftoa::half((NUMhertzToErb(quantile50) - NUMhertzToErb(quantile16)) * correction)));
            MelderInfo_writeLine(&format!("   90%-10% = {} Hz = {} Mel = {} semitones = {} ERB", ftoa::half((quantile90 - quantile10) * correction), ftoa::half((NUMhertzToMel(quantile90) - NUMhertzToMel(quantile10)) * correction), ftoa::half((NUMhertzToSemitones(quantile90) - NUMhertzToSemitones(quantile10)) * correction), ftoa::half((NUMhertzToErb(quantile90) - NUMhertzToErb(quantile10)) * correction)));
        }
    }
    if frequencies.len() as i64 > 0 {
        let minimum = Pitch_getMinimum(me, me.xmin, me.xmax, kPitch_unit::HERTZ, false)?;
        let maximum = Pitch_getMaximum(me, me.xmin, me.xmax, kPitch_unit::HERTZ, false)?;
        MelderInfo_writeLine(&format!("\nMinimum {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(minimum), ftoa::single(NUMhertzToMel(minimum)), ftoa::single(NUMhertzToSemitones(minimum)), ftoa::single(NUMhertzToErb(minimum))));
        MelderInfo_writeLine(&format!("Maximum {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(maximum), ftoa::single(NUMhertzToMel(maximum)), ftoa::single(NUMhertzToSemitones(maximum)), ftoa::single(NUMhertzToErb(maximum))));
        MelderInfo_writeLine(&format!("Range {} Hz = {} Mel = {} semitones = {} ERB", ftoa::half(maximum - minimum), ftoa::single(NUMhertzToMel(maximum) - NUMhertzToMel(minimum)), ftoa::half(NUMhertzToSemitones(maximum) - NUMhertzToSemitones(minimum)), ftoa::half(NUMhertzToErb(maximum) - NUMhertzToErb(minimum))));
        let meanHertz = Pitch_getMean(me, 0.0, 0.0, kPitch_unit::HERTZ)?;
        let meanMel = Pitch_getMean(me, 0.0, 0.0, kPitch_unit::MEL)?;
        let meanSemitones = Pitch_getMean(me, 0.0, 0.0, kPitch_unit::SEMITONES_100)?;
        let meanErb = Pitch_getMean(me, 0.0, 0.0, kPitch_unit::ERB)?;
        MelderInfo_writeLine(&format!("Average: {} Hz = {} Mel = {} semitones above 100 Hz = {} ERB", ftoa::single(meanHertz), ftoa::single(meanMel), ftoa::single(meanSemitones), ftoa::single(meanErb)));
        if frequencies.len() as i64 > 1 {
            let stdevHertz = Pitch_getStandardDeviation(me, 0.0, 0.0, kPitch_unit::HERTZ)?;
            let stdevMel = Pitch_getStandardDeviation(me, 0.0, 0.0, kPitch_unit::MEL)?;
            let stdevSemitones = Pitch_getStandardDeviation(me, 0.0, 0.0, kPitch_unit::SEMITONES_100)?;
            let stdevErb = Pitch_getStandardDeviation(me, 0.0, 0.0, kPitch_unit::ERB)?;
            MelderInfo_writeLine(&format!("Standard deviation: {} Hz = {} Mel = {} semitones = {} ERB", ftoa::half(stdevHertz), ftoa::half(stdevMel), ftoa::half(stdevSemitones), ftoa::half(stdevErb)));
        }
    }
    if frequencies.len() as i64 > 0 {
        let mut slopeHertz = 0.0;
        let mut slopeMel = 0.0;
        let mut slopeSemitones = 0.0;
        let mut slopeErb = 0.0;
        let mut slopeWithoutOctaveJumps = 0.0;
        Pitch_getMeanAbsoluteSlope(me, Some(&mut slopeHertz), Some(&mut slopeMel), Some(&mut slopeSemitones), Some(&mut slopeErb), Some(&mut slopeWithoutOctaveJumps));
        MelderInfo_writeLine(&format!("\nMean absolute slope: {} Hz/s = {} Mel/s = {} semitones/s = {} ERB/s", ftoa::half(slopeHertz), ftoa::half(slopeMel), ftoa::half(slopeSemitones), ftoa::half(slopeErb)));
        MelderInfo_writeLine(&format!("Mean absolute slope without octave jumps: {} semitones/s", ftoa::half(slopeWithoutOctaveJumps)));
    }
    Ok(())
}
pub fn info_PitchTier(me: &PitchTier) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&format!("Number of points: {}", me.points.at.len() as i64));
    MelderInfo_writeLine(&format!("Minimum pitch value: {} Hz", d(RealTier_getMinimumValue(me))));
    MelderInfo_writeLine(&format!("Maximum pitch value: {} Hz", d(RealTier_getMaximumValue(me))));
}
pub fn info_PointProcess(me: &PointProcess) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&format!("Number of times: {}", me.nt));
    if me.nt != 0 {
        MelderInfo_writeLine(&format!("First time: {} seconds", d(me.t[u(1)])));
        MelderInfo_writeLine(&format!("Last time: {} seconds", d(me.t[u(me.nt)])));
    }
    MelderInfo_writeLine(&"Periods between 0.1 ms and 20 ms (pitch between 50 and 10000 Hz),");
    MelderInfo_writeLine(&"with a maximum \"period factor\" of 1.3:");
    infoPeriods(me, 1e-4, 20e-3, 1.3, 3);
    MelderInfo_writeLine(&"All periods:");
    infoPeriods(me, 0.0, 0.0, 1e308, 6);
}
pub fn info_Polygon(me: &Polygon) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of points: {}", me.numberOfPoints));
    MelderInfo_writeLine(&format!("Perimeter: {}", ftoa::single(Polygon_perimeter(me))));
}
pub fn info_RealTier(me: &RealTier) {
    info_Function(me);
    MelderInfo_writeLine(&format!("Number of points: {}", me.points.at.len() as i64));
    MelderInfo_writeLine(&format!("Minimum value: {}", d(RealTier_getMinimumValue(me))));
    MelderInfo_writeLine(&format!("Maximum value: {}", d(RealTier_getMaximumValue(me))));
}
pub fn info_Sound(me: &Sound) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of channels: {}{}", me.ny, if me.ny == 1 { " (mono)" } else { if me.ny == 2 { " (stereo)" } else { "" } }));
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of samples: {}", me.nx));
    MelderInfo_writeLine(&format!("   Sampling period: {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   Sampling frequency: {} Hz", ftoa::single(1.0 / me.dx)));
    MelderInfo_writeLine(&format!("   First sample centred at: {} seconds", d(me.x1)));
    let numberOfCells = me.nx * me.ny;
    let thereAreEnoughObservationsToComputeFirstOrderOverallStatistics = (numberOfCells >= 1);
    if thereAreEnoughObservationsToComputeFirstOrderOverallStatistics {
        let mut minimum_Pa = me.z[p(1, 1)];
        let mut maximum_Pa = minimum_Pa;
        let mut sum_Pa = Largo::from(0.0);
        let mut sumOfSquares_Pa2 = Largo::from(0.0);
        for channel in 1..=me.ny {
            let waveform_Pa = me.z.row(channel as usize);
            for i in 1..=me.nx {
                let value_Pa = waveform_Pa[u(i)];
                sum_Pa += Largo::from(value_Pa);
                sumOfSquares_Pa2 += Largo::from(value_Pa * value_Pa);
                if value_Pa < minimum_Pa {
                    minimum_Pa = value_Pa;
                }
                if value_Pa > maximum_Pa {
                    maximum_Pa = value_Pa;
                }
            }
        }
        MelderInfo_writeLine(&"Amplitude:");
        MelderInfo_writeLine(&format!("   Minimum: {} Pascal", ftoa::single(minimum_Pa)));
        MelderInfo_writeLine(&format!("   Maximum: {} Pascal", ftoa::single(maximum_Pa)));
        let mean_Pa = sum_Pa.f64() / numberOfCells as f64;
        MelderInfo_writeLine(&format!("   Mean: {} Pascal", ftoa::single(mean_Pa)));
        let meanSquare_Pa2 = sumOfSquares_Pa2.f64() / numberOfCells as f64;
        let rootMeanSquare_Pa = sqrt(meanSquare_Pa2);
        MelderInfo_writeLine(&format!("   Root-mean-square: {} Pascal", ftoa::single(rootMeanSquare_Pa)));
        let energy_Pa2s = sumOfSquares_Pa2.f64() * me.dx / me.ny as f64;
        MelderInfo_write(&format!("Total energy: {} Pascal² sec", ftoa::single(energy_Pa2s)));
        let rho_c = 400.0;
        let energy_J_m2 = energy_Pa2s / rho_c;
        MelderInfo_writeLine(&format!(" (energy in air: {} Joule/m²)", ftoa::single(energy_J_m2)));
        let physicalDuration_s = me.dx * me.nx as f64;
        let power_W_m2 = energy_J_m2 / physicalDuration_s;
        MelderInfo_write(&format!("Mean power (intensity) in air: {} Watt/m²", ftoa::single(power_W_m2)));
        if power_W_m2 != 0.0 {
            let referencePower_W_m2 = 1.0e-12;
            let power_dB = 10.0 * log10(power_W_m2 / referencePower_W_m2);
            MelderInfo_writeLine(&format!(" = {} dB", ftoa::half(power_dB)));
        } else {
            MelderInfo_writeLine(&"");
        }
    }
    let thereAreEnoughObservationsToComputeSecondOrderChannelStatistics = (me.nx >= 2);
    if thereAreEnoughObservationsToComputeSecondOrderChannelStatistics {
        for channel in 1..=me.ny {
            let stdev = NUMstdev(me.z.row(channel as usize));
            MelderInfo_writeLine(&format!("Standard deviation in channel {}: {} Pascal", channel, ftoa::single(stdev)));
        }
    }
}
pub fn info_Spectrogram(me: &Spectrogram) {
    info_Daata(me);
    MelderInfo_writeLine(&"Time domain:");
    MelderInfo_writeLine(&format!("   Start time: {} seconds", d(me.xmin)));
    MelderInfo_writeLine(&format!("   End time: {} seconds", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total duration: {} seconds", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Time sampling:");
    MelderInfo_writeLine(&format!("   Number of time slices (frames): {}", me.nx));
    MelderInfo_writeLine(&format!("   Time step (frame distance): {} seconds", d(me.dx)));
    MelderInfo_writeLine(&format!("   First time slice (frame centre) at: {} seconds", d(me.x1)));
    MelderInfo_writeLine(&"Frequency domain:");
    MelderInfo_writeLine(&format!("   Lowest frequency: {} Hz", d(me.ymin)));
    MelderInfo_writeLine(&format!("   Highest frequency: {} Hz", d(me.ymax)));
    MelderInfo_writeLine(&format!("   Total bandwidth: {} Hz", d(me.ymax - me.ymin)));
    MelderInfo_writeLine(&"Frequency sampling:");
    MelderInfo_writeLine(&format!("   Number of frequency bands (bins): {}", me.ny));
    MelderInfo_writeLine(&format!("   Frequency step (bin width): {} Hz", d(me.dy)));
    MelderInfo_writeLine(&format!("   First frequency band around (bin centre at): {} Hz", d(me.y1)));
}
pub fn info_Spectrum(me: &Spectrum) -> R<()> {
    info_Daata(me);
    MelderInfo_writeLine(&"Frequency domain:");
    MelderInfo_writeLine(&format!("   Lowest frequency: {} Hz", d(me.xmin)));
    MelderInfo_writeLine(&format!("   Highest frequency: {} Hz", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total bandwidth: {} Hz", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&"Frequency sampling:");
    MelderInfo_writeLine(&format!("   Number of frequency bands (bins): {}", me.nx));
    MelderInfo_writeLine(&format!("   Frequency step (bin width): {} Hz", d(me.dx)));
    MelderInfo_writeLine(&format!("   First frequency band around (bin centre at): {} Hz", d(me.x1)));
    MelderInfo_writeLine(&format!("Total energy: {} Pa2 sec", ftoa::single(Spectrum_getBandEnergy(me, 0.0, 0.0)?)));
    Ok(())
}
pub fn info_SpectrumTier(me: &SpectrumTier) {
    info_Daata(me);
    MelderInfo_writeLine(&"Frequency domain:");
    MelderInfo_writeLine(&format!("   Lowest frequency: {} Hz", d(me.xmin)));
    MelderInfo_writeLine(&format!("   Highest frequency: {} Hz", d(me.xmax)));
    MelderInfo_writeLine(&format!("   Total bandwidth: {} Hz", d(me.xmax - me.xmin)));
    MelderInfo_writeLine(&format!("Number of points: {}", me.points.at.len() as i64));
    MelderInfo_writeLine(&format!("Minimum power value: {} dB/Hz", d(RealTier_getMinimumValue(me))));
    MelderInfo_writeLine(&format!("Maximum power value: {} dB/Hz", d(RealTier_getMaximumValue(me))));
}
// REVISAR: campo o:Function.classInfo; función info_Daata; nombre classIntervalTier
pub fn info_TextGrid(me: &TextGrid) {
    info_Daata(me);
    let mut intervalTierCount = 0;
    let mut pointTierCount = 0;
    let mut intervalCount = 0;
    let mut pointCount = 0;
    for itier in 1..=me.tiers.as_ref().unwrap().items.len() as i64 {
        let anyTier = &*me.tiers.as_ref().unwrap().items[u(itier)];
        if isa(anyTier, "IntervalTier") {
            let intervalTier = anyTier.as_any().downcast_ref::<IntervalTier>().unwrap();
            intervalTierCount += 1;
            intervalCount += intervalTier.intervals.at.len() as i64;
        } else {
            let textTier = anyTier.as_any().downcast_ref::<TextTier>().unwrap();
            pointTierCount += 1;
            pointCount += textTier.points.at.len() as i64;
        }
    }
    MelderInfo_writeLine(&format!("Number of interval tiers: {}", intervalTierCount));
    MelderInfo_writeLine(&format!("Number of point tiers: {}", pointTierCount));
    MelderInfo_writeLine(&format!("Number of intervals: {}", intervalCount));
    MelderInfo_writeLine(&format!("Number of points: {}", pointCount));
}
pub fn info_Transition(me: &Transition) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of states: {}", me.numberOfStates));
}
pub fn info_VocalTract(me: &VocalTract) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Vocal tract length: {} metres", ftoa::single(me.xmax)));
    MelderInfo_writeLine(&format!("Number of sections: {}", me.nx));
    MelderInfo_writeLine(&format!("Section length: {} metres", ftoa::single(me.dx)));
}
// REVISAR: función WordList_count; función info_Daata
pub fn info_WordList(me: &WordList) {
    info_Daata(me);
    let texto = s(&me.string); let n = texto.matches('\n').count() as i64;
    let length = if me.length == 0 { texto.chars().count() as i64 } else { me.length };
    MelderInfo_writeLine(&format!("Number of words: {}", n));
    MelderInfo_writeLine(&format!("Number of characters: {}", length - n));
}
pub fn info_Distributions(me: &Distributions) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of distributions: {}", me.numberOfColumns));
    MelderInfo_writeLine(&format!("Number of values: {}", me.numberOfRows));
}
// REVISAR: nombre "≈"
pub fn info_LogisticRegression(me: &LogisticRegression) {
    info_Regression(me);
    MelderInfo_writeLine(&format!("Dependent 1: {}", s(&me.dependent1)));
    MelderInfo_writeLine(&format!("Dependent 2: {}", s(&me.dependent2)));
    MelderInfo_writeLine(&"Interpretation:");
    MelderInfo_write(&format!("   ln (P({})/P({})) {} {}", s(&me.dependent2), s(&me.dependent1), "≈", ftoa::fixed(me.intercept, 6)));
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_write(&format!("{}{} * {}", if parm.value < 0.0 { " - " } else { " + " }, ftoa::fixed(fabs(parm.value), 6), s(&parm.label)));
    }
    MelderInfo_writeLine(&"");
    MelderInfo_writeLine(&"Log odds ratios:");
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_writeLine(&format!("   Log odds ratio of factor {}: {}", s(&parm.label), ftoa::fixed((parm.maximum - parm.minimum) * parm.value, 6)));
    }
    MelderInfo_writeLine(&"Odds ratios:");
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_writeLine(&format!("   Odds ratio of factor {}: {}", s(&parm.label), d(exp((parm.maximum - parm.minimum) * parm.value))));
    }
}
pub fn info_PairDistribution(me: &PairDistribution) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of pairs: {}", me.pairs.at.len() as i64));
}
pub fn info_Regression(me: &Regression) {
    info_Daata(me);
    MelderInfo_writeLine(&"Factors:");
    MelderInfo_writeLine(&format!("   Number of factors: {}", me.parameters.at.len() as i64));
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_writeLine(&format!("   Factor {}: {}", ivar, s(&parm.label)));
    }
    MelderInfo_writeLine(&"Fitted coefficients:");
    MelderInfo_writeLine(&format!("   Intercept: {}", d(me.intercept)));
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_writeLine(&format!("   Coefficient of factor {}: {}", s(&parm.label), d(parm.value)));
    }
    MelderInfo_writeLine(&"Ranges of values:");
    for ivar in 1..=me.parameters.at.len() as i64 {
        let parm = &me.parameters.at[u(ivar)];
        MelderInfo_writeLine(&format!("   Range of factor {}: minimum {}, maximum {}", s(&parm.label), d(parm.minimum), d(parm.maximum)));
    }
}
pub fn info_Table(me: &Table) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of rows: {}", me.rows.at.len() as i64));
    MelderInfo_writeLine(&format!("Number of columns: {}", me.numberOfColumns));
}
pub fn info_TableOfReal(me: &TableOfReal) {
    info_Daata(me);
    MelderInfo_writeLine(&format!("Number of rows: {}", me.numberOfRows));
    MelderInfo_writeLine(&format!("Number of columns: {}", me.numberOfColumns));
}

