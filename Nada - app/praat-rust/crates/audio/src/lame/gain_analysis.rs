// external/lame/gain_analysis.c (Praat 7.0.04)
/*
 *  ReplayGainAnalysis - analyzes input samples and give the recommended dB change
 *  Copyright (C) 2001 David Robinson and Glen Sawyer
 *  Improvements and optimizations added by Frank Klemm, and by Marcel Muller 
 *
 *  This library is free software; you can redistribute it and/or
 *  modify it under the terms of the GNU Lesser General Public
 *  License as published by the Free Software Foundation; either
 *  version 2.1 of the License, or (at your option) any later version.
 *
 *  This library is distributed in the hope that it will be useful,
 *  but WITHOUT ANY WARRANTY; without even the implied warranty of
 *  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 *  Lesser General Public License for more details.
 *
 *  You should have received a copy of the GNU Lesser General Public
 *  License along with this library; if not, write to the Free Software
 *  Foundation, Inc., 59 Temple Place, Suite 330, Boston, MA  02111-1307  USA
 *
 *  concept and filter values by David Robinson (David@Robinson.org)
 *    -- blame him if you think the idea is flawed
 *  original coding by Glen Sawyer (mp3gain@hotmail.com)
 *    -- blame him if you think this runs too slowly, or the coding is otherwise flawed
 *
 *  lots of code improvements by Frank Klemm ( http://www.uni-jena.de/~pfk/mpp/ )
 *    -- credit him for all the _good_ programming ;)
 *
 *
 *  For an explanation of the concepts and the basic algorithms involved, go to:
 *    http://www.replaygain.org/
 */
//! Las tablas de los filtros salen de gain_analysis.c con un script.
#![allow(non_snake_case, non_upper_case_globals, clippy::excessive_precision)]
use super::tipos::*;

pub const GAIN_NOT_ENOUGH_SAMPLES: i32 = -24601;
pub const GAIN_ANALYSIS_ERROR: i32 = 0;
pub const GAIN_ANALYSIS_OK: i32 = 1;
pub const INIT_GAIN_ANALYSIS_ERROR: i32 = 0;
pub const INIT_GAIN_ANALYSIS_OK: i32 = 1;
/// calibration value for 89dB
const PINK_REF: f64 = 64.82;
/// percentile which is louder than the proposed level
const RMS_PERCENTILE: f64 = 0.95;

#[rustfmt::skip]
static ABYule: [[Float_t; 21]; 9] = [
    [0.00288463683916, 0.00012025322027, 0.00306428023191, 0.00594298065125, -0.02074045215285, 0.02161526843274, -0.01655260341619, -0.00009291677959, -0.00123395316851, -0.02160367184185, 0.03857599435200, 0.13919314567432, -0.86984376593551, 2.75465861874613, -5.87257861775999, 9.48293806319790, -12.28759895145294, 13.05504219327545, -11.34170355132042, 7.81501653005538, -3.84664617118067],
    [-0.00187763777362, 0.00674613682247, -0.00240879051584, 0.01624864962975, -0.02596338512915, 0.02245293253339, -0.00834990904936, -0.00851165645469, -0.00848709379851, -0.02911007808948, 0.05418656406430, 0.13149317958808, -0.75104302451432, 2.19611684890774, -4.39470996079559, 6.85401540936998, -8.81498681370155, 9.47693607801280, -8.54751527471874, 6.36317777566148, -3.47845948550071],
    [-0.00881362733839, 0.00651420667831, -0.01390589421898, 0.03174092540049, 0.00222312597743, 0.04781476674921, -0.05588393329856, 0.02163541888798, -0.06247880153653, -0.09331049056315, 0.15457299681924, 0.02347897407020, -0.05032077717131, 0.16378164858596, -0.45953458054983, 1.00595954808547, -1.67148153367602, 2.23697657451713, -2.64577170229825, 2.84868151156327, -2.37898834973084],
    [-0.02950134983287, 0.00205861885564, -0.00000828086748, 0.06276101321749, -0.00584456039913, -0.02364141202522, -0.00915702933434, 0.03282930172664, -0.08587323730772, -0.22613988682123, 0.30296907319327, 0.00302439095741, 0.02005851806501, 0.04500235387352, -0.22138138954925, 0.39120800788284, -0.22638893773906, -0.16276719120440, -0.25656257754070, 1.07977492259970, -1.61273165137247],
    [-0.01760176568150, -0.01635381384540, 0.00832043980773, 0.05724228140351, -0.00589500224440, -0.00469977914380, -0.07834489609479, 0.11921148675203, -0.11828570177555, -0.25572241425570, 0.33642304856132, 0.02977207319925, -0.04237348025746, 0.08333755284107, -0.04067510197014, -0.12453458140019, 0.47854794562326, -0.80774944671438, 0.12205022308084, 0.87350271418188, -1.49858979367799],
    [0.00541907748707, -0.03193428438915, -0.01863887810927, 0.10478503600251, 0.04097565135648, -0.12398163381748, 0.04078262797139, -0.01419140100551, -0.22784394429749, -0.14351757464547, 0.44915256608450, 0.03222754072173, 0.05784820375801, 0.06747620744683, 0.00613424350682, 0.22199650564824, -0.42029820170918, 0.00213767857124, -0.37256372942400, 0.29661783706366, -0.62820619233671],
    [-0.00588215443421, -0.03788984554840, 0.08647503780351, 0.00647310677246, -0.27562961986224, 0.30931782841830, -0.18901604199609, 0.16744243493672, 0.16242137742230, -0.75464456939302, 0.56619470757641, 0.01807364323573, 0.01639907836189, -0.04784254229033, 0.06739368333110, -0.33032403314006, 0.45054734505008, 0.00819999645858, -0.26806001042947, 0.29156311971249, -1.04800335126349],
    [-0.00749618797172, -0.03721611395801, 0.06920467763959, 0.01628462406333, -0.25344790059353, 0.15558449135573, 0.02377945217615, 0.17520704835522, -0.14289799034253, -0.53174909058578, 0.58100494960553, 0.01818801111503, 0.02442357316099, -0.02505961724053, -0.05246019024463, -0.23313271880868, 0.38952639978999, 0.14728154134330, -0.20256413484477, -0.31863563325245, -0.51035327095184],
    [-0.02217936801134, 0.04788665548180, -0.04060034127000, -0.11202315195388, -0.02459864859345, 0.14590772289388, -0.10214864179676, 0.04267842219415, -0.00275953611929, -0.42163034350696, 0.53648789255105, 0.04704409688120, 0.05477720428674, -0.18823009262115, -0.17556493366449, 0.15113130533216, 0.26408300200955, -0.04678328784242, -0.03424681017675, -0.43193942311114, -0.25049871956020],
];
#[rustfmt::skip]
static ABButter: [[Float_t; 5]; 9] = [
    [0.98621192462708, 0.97261396931306, -1.97242384925416, -1.97223372919527, 0.98621192462708],
    [0.98500175787242, 0.97022847566350, -1.97000351574484, -1.96977855582618, 0.98500175787242],
    [0.97938932735214, 0.95920349965459, -1.95877865470428, -1.95835380975398, 0.97938932735214],
    [0.97531843204928, 0.95124613669835, -1.95063686409857, -1.95002759149878, 0.97531843204928],
    [0.97316523498161, 0.94705070426118, -1.94633046996323, -1.94561023566527, 0.97316523498161],
    [0.96454515552826, 0.93034775234268, -1.92909031105652, -1.92783286977036, 0.96454515552826],
    [0.96009142950541, 0.92177618768381, -1.92018285901082, -1.91858953033784, 0.96009142950541],
    [0.95856916599601, 0.91885558323625, -1.91713833199203, -1.91542108074780, 0.95856916599601],
    [0.94597685600279, 0.89487434461664, -1.89195371200558, -1.88903307939452, 0.94597685600279],
];

/// input[e..] y output[s..] son los punteros de C; los dos leen hacia atrás.
fn filterYule(input: &[Float_t], e: usize, output: &mut [Float_t], s: usize, nSamples: usize, kernel: &[Float_t; 21]) {
    for n in 0..nSamples {
        let (i, o) = (&input[e + n - 10..], s + n - 10);
        let s00 = i[0] * kernel[0] + i[1] * kernel[1] + i[2] * kernel[2] + i[3] * kernel[3];
        let s01 = i[4] * kernel[4] + i[5] * kernel[5] + i[6] * kernel[6] + i[7] * kernel[7];
        let yG = i[8] * kernel[8] + i[9] * kernel[9];
        let yK = i[10] * kernel[10];
        let s1 = s00 + s01 + yG + yK;
        let x1 = output[o] * kernel[11] + output[o + 1] * kernel[12];
        let x5 = output[o + 2] * kernel[13] + output[o + 3] * kernel[14];
        let x9 = output[o + 4] * kernel[15] + output[o + 5] * kernel[16];
        let xD = output[o + 6] * kernel[17] + output[o + 7] * kernel[18];
        let xH = output[o + 8] * kernel[19] + output[o + 9] * kernel[20];
        let s2 = x1 + x5 + x9 + xD + xH;
        output[s + n] = s1 - s2;
    }
}
fn filterButter(input: &[Float_t], output: &mut [Float_t], s: usize, nSamples: usize, kernel: &[Float_t; 5]) {
    for n in s..s + nSamples {
        let s1 = input[n - 2] * kernel[0] + input[n - 1] * kernel[2] + input[n] * kernel[4];
        let s2 = output[n - 2] * kernel[1] + output[n - 1] * kernel[3];
        output[n] = s1 - s2;
    }
}

/// returns a INIT_GAIN_ANALYSIS_OK if successful, INIT_GAIN_ANALYSIS_ERROR if not
fn ResetSampleFrequency(rgData: &mut replaygain_t, samplefreq: i32) -> i32 {
    // zero out initial values, only first MAX_ORDER values
    rgData.linprebuf[..MAX_ORDER].fill(0.0);
    rgData.rinprebuf[..MAX_ORDER].fill(0.0);
    rgData.lstepbuf[..MAX_ORDER].fill(0.0);
    rgData.rstepbuf[..MAX_ORDER].fill(0.0);
    rgData.loutbuf[..MAX_ORDER].fill(0.0);
    rgData.routbuf[..MAX_ORDER].fill(0.0);
    let Some(k) = [48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000].iter().position(|&f| f == samplefreq) else { return INIT_GAIN_ANALYSIS_ERROR };
    rgData.freqindex = k as i32;
    rgData.sampleWindow = (samplefreq * RMS_WINDOW_TIME_NUMERATOR as i32 + RMS_WINDOW_TIME_DENOMINATOR as i32 - 1) / RMS_WINDOW_TIME_DENOMINATOR as i32;
    rgData.lsum = 0.0;
    rgData.rsum = 0.0;
    rgData.totsamp = 0;
    rgData.A.fill(0);
    INIT_GAIN_ANALYSIS_OK
}
pub fn InitGainAnalysis(rgData: &mut replaygain_t, samplefreq: i32) -> i32 {
    if ResetSampleFrequency(rgData, samplefreq) != INIT_GAIN_ANALYSIS_OK { return INIT_GAIN_ANALYSIS_ERROR; }
    rgData.linpre = MAX_ORDER; rgData.rinpre = MAX_ORDER;
    rgData.lstep = MAX_ORDER; rgData.rstep = MAX_ORDER;
    rgData.lout = MAX_ORDER; rgData.rout = MAX_ORDER;
    rgData.B.fill(0);
    INIT_GAIN_ANALYSIS_OK
}

/// La suma de cuadrados de C: primero el resto de dividir entre 4 y luego de cuatro en cuatro.
fn cuadrados(x: &[Float_t]) -> Float_t {
    let mut sum: Float_t = 0.0;
    let (resto, cuatros) = x.split_at(x.len() & 0x03);
    for &l in resto { sum += l * l; }
    for c in cuatros.chunks_exact(4) { sum += c[0] * c[0] + c[1] * c[1] + c[2] * c[2] + c[3] * c[3]; }
    sum
}

/// returns GAIN_ANALYSIS_OK if successful, GAIN_ANALYSIS_ERROR if not
pub fn AnalyzeSamples(rgData: &mut replaygain_t, left_samples: &[Float_t], right_samples: &[Float_t], num_samples: usize, num_channels: i32) -> i32 {
    if num_samples == 0 { return GAIN_ANALYSIS_OK; }
    let right_samples = match num_channels { 1 => left_samples, 2 => right_samples, _ => return GAIN_ANALYSIS_ERROR };
    let mut cursamplepos = 0usize;
    let mut batchsamples = num_samples as i64;
    let n = num_samples.min(MAX_ORDER);
    rgData.linprebuf[MAX_ORDER..MAX_ORDER + n].copy_from_slice(&left_samples[..n]);
    rgData.rinprebuf[MAX_ORDER..MAX_ORDER + n].copy_from_slice(&right_samples[..n]);
    let k = rgData.freqindex as usize;
    while batchsamples > 0 {
        let mut cursamples = batchsamples.min((rgData.sampleWindow - rgData.totsamp) as i64);
        let previas = cursamplepos < MAX_ORDER;
        if previas { cursamples = cursamples.min((MAX_ORDER - cursamplepos) as i64); }
        let (nc, t) = (cursamples as usize, rgData.totsamp as usize);
        {
            let (izq, der, e) = if previas { (&rgData.linprebuf[..], &rgData.rinprebuf[..], rgData.linpre + cursamplepos) } else { (left_samples, right_samples, cursamplepos) };
            filterYule(izq, e, &mut rgData.lstepbuf[..], rgData.lstep + t, nc, &ABYule[k]);
            filterYule(der, e, &mut rgData.rstepbuf[..], rgData.rstep + t, nc, &ABYule[k]);
        }
        filterButter(&rgData.lstepbuf[..], &mut rgData.loutbuf[..], rgData.lout + t, nc, &ABButter[k]);
        filterButter(&rgData.rstepbuf[..], &mut rgData.routbuf[..], rgData.rout + t, nc, &ABButter[k]);
        rgData.lsum += cuadrados(&rgData.loutbuf[rgData.lout + t..][..nc]) as f64;   // Get the squared values
        rgData.rsum += cuadrados(&rgData.routbuf[rgData.rout + t..][..nc]) as f64;
        batchsamples -= cursamples;
        cursamplepos += nc;
        rgData.totsamp += cursamples as i32;
        if rgData.totsamp == rgData.sampleWindow {   // Get the Root Mean Square (RMS) for this set of samples
            let val = STEPS_per_dB as f64 * 10.0 * ((rgData.lsum + rgData.rsum) / rgData.totsamp as f64 * 0.5 + 1.0e-37).log10();
            let ival = if val <= 0.0 { 0 } else { val as usize }.min(rgData.A.len() - 1);
            rgData.A[ival] += 1;
            rgData.lsum = 0.0; rgData.rsum = 0.0;
            let t = rgData.totsamp as usize;
            rgData.loutbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.routbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.lstepbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.rstepbuf.copy_within(t..t + MAX_ORDER, 0);
            rgData.totsamp = 0;
        }
        if rgData.totsamp > rgData.sampleWindow { return GAIN_ANALYSIS_ERROR; }   // somehow I really screwed up: Error in programming! Contact author about totsamp > sampleWindow
    }
    if num_samples < MAX_ORDER {
        rgData.linprebuf.copy_within(num_samples..MAX_ORDER, 0);
        rgData.rinprebuf.copy_within(num_samples..MAX_ORDER, 0);
        rgData.linprebuf[MAX_ORDER - num_samples..MAX_ORDER].copy_from_slice(&left_samples[..num_samples]);
        rgData.rinprebuf[MAX_ORDER - num_samples..MAX_ORDER].copy_from_slice(&right_samples[..num_samples]);
    } else {
        rgData.linprebuf[..MAX_ORDER].copy_from_slice(&left_samples[num_samples - MAX_ORDER..num_samples]);
        rgData.rinprebuf[..MAX_ORDER].copy_from_slice(&right_samples[num_samples - MAX_ORDER..num_samples]);
    }
    GAIN_ANALYSIS_OK
}

fn analyzeResult(Array: &[u32]) -> Float_t {
    let elems = Array.iter().fold(0u32, |s, &x| s.wrapping_add(x));
    if elems == 0 { return GAIN_NOT_ENOUGH_SAMPLES as Float_t; }
    let upper = (elems as f64 * (1.0 - RMS_PERCENTILE)).ceil() as u32;
    let mut sum = 0u32;
    let mut i = Array.len();
    while i > 0 {
        i -= 1;
        sum = sum.wrapping_add(Array[i]);
        if sum >= upper { break; }
    }
    PINK_REF as Float_t - i as Float_t / STEPS_per_dB as Float_t
}
pub fn GetTitleGain(rgData: &mut replaygain_t) -> Float_t {
    let retval = analyzeResult(&rgData.A[..]);
    for i in 0..rgData.A.len() {
        rgData.B[i] = rgData.B[i].wrapping_add(rgData.A[i]);
        rgData.A[i] = 0;
    }
    rgData.linprebuf[..MAX_ORDER].fill(0.0); rgData.lstepbuf[..MAX_ORDER].fill(0.0); rgData.loutbuf[..MAX_ORDER].fill(0.0);
    rgData.rinprebuf[..MAX_ORDER].fill(0.0); rgData.rstepbuf[..MAX_ORDER].fill(0.0); rgData.routbuf[..MAX_ORDER].fill(0.0);
    rgData.totsamp = 0;
    rgData.lsum = 0.0; rgData.rsum = 0.0;
    retval
}
