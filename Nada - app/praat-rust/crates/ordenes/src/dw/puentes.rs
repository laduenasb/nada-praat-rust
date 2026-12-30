// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/, dwsys/ y gram/ (David Weenink, Paul Boersma): puentes entre las órdenes y praat-algoritmos, con los argumentos del original y los textos que allí no se escriben.
use crate::comun::*;
use super::alg;
use praat_algoritmos::comun::require;
use crate::comun::{MelderInfo_writeLine, Melder_warning};
use praat_numeros::*;
use praat_objetos::{clases::*, enums::*};
pub use crate::a_mano::klattgrid::{KlattGrid_to_Sound, KlattTable_to_Sound};
pub const DTW_START: i64 = 3;
pub const DTW_XANDY: i64 = 2;
pub const DTW_X: i64 = 4;
pub const DTW_Y: i64 = 6;
pub const Polygon_INSIDE: i32 = -1;
pub const Polygon_OUTSIDE: i32 = 0;
pub const Polygon_EDGE: i32 = 3;
/// melder/melder_ftoa.cpp
pub fn Melder_bigInteger(x: i64) -> String {
    let c = x.unsigned_abs().to_string(); let mut r = String::new();
    for (i, k) in c.chars().enumerate() { if i > 0 && (c.len() - i) % 3 == 0 { r.push(',') } r.push(k) }
    if x < 0 { r.insert(0, '-') } r
}
pub fn Melder_naturalLogarithm(ln: f64) -> String { praat_melder::ftoa::natural_logarithm(ln) }
/// dwtools/praat_David_init.cpp
pub fn Sound_create_checkCommonFields(startTime: f64, endTime: f64, samplingFrequency: f64) -> R<()> {
    let n = ((endTime - startTime) * samplingFrequency).round();
    if endTime <= startTime {
        let a = if endTime == startTime { "A Sound cannot have a duration of zero." } else { "A Sound cannot have a duration less than zero." };
        return throw(a);
    }
    if samplingFrequency <= 0.0 { return throw("A Sound cannot have a negative sampling frequency.\nPlease set the sampling frequency to something greater than zero, e.g. 44100 Hz.") }
    if n < 1.0 { return throw(format!("A Sound cannot have zero samples.\n{}", if startTime == 0.0 { "Please raise the finishing time." } else { "Please lower the starting time or raise the finishing time." })) }
    if n > INT54_MAX as f64 { return throw(format!("A Sound cannot have {} samples; the maximum is {} samples.", d(n), Melder_bigInteger(INT54_MAX as i64))) }
    Ok(())
}
const INT54_MAX: i64 = 9007199254740991;
pub fn Strings_to_Permutation(me: &Strings, sorting: kStrings_sorting) -> Permutation { alg::Strings_to_Permutation(me, alg::kStrings_sorting(sorting.0)) }
pub fn Spectrum_unwrap(me: &Spectrum) -> R<Matrix> {
    let (r, n, iphase) = alg::Spectrum_unwrap(me)?;
    MelderInfo_writeLine(&format!("Number of spectral values: {n}")); MelderInfo_writeLine(&format!(" iphase = {iphase}"));
    Ok(r)
}
/// La sobrecarga de dwtools/Matrix_extensions.cpp con dos matrices.
pub fn Matrix_solveMatrixEquation(me: &Matrix, thee: &Matrix, tolerance: f64) -> R<Matrix> {
    (|| {
        require(me.ny == thee.ny, || "The number of rows must be equal.".into())?;
        if me.ny < me.nx { Melder_warning("Solution is not unique (there are fewer equations than unknowns).") }
        let mut him = Matrix_create(0.5, 0.5 + thee.nx as f64, thee.nx, 1.0, 1.0, 0.5, 0.5 + me.nx as f64, me.nx, 1.0, 1.0)?;
        let mut a = svd::SVD_createFromGeneralMatrix(&me.z)?;
        svd::SVD_zeroSmallSingularValues(&mut a, tolerance);
        for j in 1..=thee.nx as usize {
            let b: Vec<f64> = (1..=thee.ny as usize).map(|i| thee.z[(i, j)]).collect();
            for (i, x) in svd::SVD_solve(&a, &b)?.into_iter().enumerate() { him.z[(i + 1, j)] = x }
        }
        Ok(him)
    })().context(|| format!("{}: matrix equation not solved.", messageName(me)))
}
use crate::fon::Matrix_create;
pub fn OTGrammar_tabulateAllCorrectRankings(me: &OTGrammar, inputs: &Strings, partialOutputs: &Strings) -> R<Table> {
    let r = alg::OTGrammar_tabulateAllCorrectRankings(me, inputs, partialOutputs)?;
    let n = me.numberOfConstraints; let total: i64 = (1..=n).product();
    let mut posibles = total;
    if me.numberOfFixedRankings > 0 {
        // La misma cuenta que en el original, con el puesto de la última restricción sin anotar.
        posibles = 0; let mut puestos = vec![0i64; n as usize];
        for iperm in 0..total {
            let mut orden: Vec<i64> = (1..=n).collect(); let (mut fac, mut q) = (total, iperm);
            for i in 0..n.max(1) as usize - 1 { fac /= n - i as i64; orden.swap(i, i + (q / fac) as usize); q %= fac }
            for rank in 1..n { puestos[orden[u(rank)] as usize - 1] = rank }
            if !me.fixedRankings.iter().any(|f| puestos[u(f.higher)] > puestos[u(f.lower)]) { posibles += 1 }
        }
    }
    Melder_casual(&format!("Number of correct rankings: {}", Melder_bigInteger(r.rows.at.len() as i64)));
    Melder_casual(&format!("Number of possible rankings: {}", Melder_bigInteger(posibles)));
    Melder_casual(&format!("Number of permutations: {}", Melder_bigInteger(total)));
    Ok(r)
}
/// ScalarProductList_Configuration_Salience_indscal (dwtools/MDS.cpp) con el informe: se repite vuelta a vuelta para saber cuántas han hecho falta.
pub fn DistanceList_Configuration_Salience_indscal(distances: &[&Distance], c: &Configuration, w: &Salience, normalizeScalarProducts: bool, tolerance: f64, numberOfIterations: i64, informa: bool) -> R<(Configuration, Salience, f64)> {
    let r = alg::DistanceList_Configuration_Salience_indscal(distances, c, w, normalizeScalarProducts, tolerance, numberOfIterations)?;
    if informa {
        let sp = alg::DistanceList_to_ScalarProductList(distances, normalizeScalarProducts)?;
        let (mut a, mut b, mut antes, mut iter) = (c.clone(), w.clone(), 0.0, 1);
        while iter <= numberOfIterations {
            let (x, y, v) = alg::ScalarProductList_Configuration_Salience_indscal(&sp, &a, &b, 0.0, 1)?; a = x; b = y;
            if v > 1.0 - 1e-6 || (v - antes).abs() / antes < tolerance { break }
            antes = v; iter += 1;
        }
        MelderInfo_writeLine(&format!("**************** INDSCAL results on Distances *******************\n\nScalarProductListnumber of objects: {}", distances.len()));
        for x in &sp { MelderInfo_writeLine(&format!("  {}", s(&x.name))) }
        let ceros = r.1.data.cells.iter().filter(|x| **x == 0.0).count();
        if ceros > 0 { MelderInfo_writeLine(&format!("WARNING: {ceros} zero weight{}!", if ceros > 1 { "s" } else { "" })) }
        MelderInfo_writeLine(&format!("\n\nVariance Accounted For = {}\nThe optimal configuration was reached in {} iterations.", d(r.2), iter.min(numberOfIterations)));
    }
    Ok(r)
}
/// Lo que Minimizer_minimize escribe en la consola al llegar al mínimo.
pub fn minimo(m: &alg::Minimizer) { Melder_casual(&format!("Minimizer_minimize: minimum {} reached \nafter {} iterations and {} function calls.", d(m.minimum), m.iteration, m.numberOfFunctionCalls)) }
/// Dissimilarity_Configuration_kruskal (dwtools/MDS.cpp) con lo que escriben Minimizer_minimize y Minimizer_minimizeManyTimes.
pub fn Dissimilarity_Configuration_kruskal(me: &Dissimilarity, him: &Configuration, ties: kMDS_TiesHandling, stress: kMDS_KruskalStress, tolerance: f64, numberOfIterations: i64, numberOfRepetitions: i64) -> R<Configuration> {
    (|| {
        let n = me.numberOfRows * him.numberOfColumns;
        require(n - him.numberOfColumns - 1 <= me.numberOfRows * (me.numberOfRows - 1) / 2, || "The number of parameters should not exceed the number of data.".into())?;
        let mut k = alg::Kruskal_create(me.numberOfRows, him.numberOfColumns)?;
        alg::TableOfReal_copyLabels(me, &mut k.configuration, 1, 0)?;
        k.vec = alg::Dissimilarity_to_MDSVec(me); k.stress_formula = stress; k.tiesHandling = ties;
        let mut m = alg::VDSmagtMinimizer_create(n as usize); m.p.copy_from_slice(&him.data.cells);
        alg::Configuration_setMetric(&mut k.configuration, him.metric);
        let mut fopt = m.minimum; let popt = m.p.clone();
        for i in 1..=numberOfRepetitions {
            alg::Minimizer_minimize(&mut m, &mut k, numberOfIterations, tolerance);
            if m.success { minimo(&m) }
            Melder_casual(&format!("Current {i}: minimum = {}", d(m.minimum)));
            if m.minimum < fopt { m.p.copy_from_slice(&popt); fopt = m.minimum }   // al revés, como en Praat
            alg::Minimizer_reset(&mut m, &[]);
        }
        alg::Minimizer_reset(&mut m, &popt);
        alg::Funcion::func(&mut k, &m.p)?;
        Ok(k.configuration)
    })().context(|| format!("{}: no Configuration created.", messageName(me)))
}
pub fn Dissimilarity_to_Configuration_kruskal(me: &Dissimilarity, numberOfDimensions: i64, ties: kMDS_TiesHandling, stress: kMDS_KruskalStress, tolerance: f64, numberOfIterations: i64, numberOfRepetitions: i64) -> R<Configuration> {
    (|| {
        let mut c = alg::Distance_to_Configuration_torsca(&alg::Dissimilarity_to_Distance(me, kMDS_AnalysisScale::ORDINAL)?, numberOfDimensions)?;
        alg::Configuration_normalize(&mut c, 1.0, false);
        Dissimilarity_Configuration_kruskal(me, &c, ties, stress, tolerance, numberOfIterations, numberOfRepetitions)
    })().context(|| format!("{}: no Configuration created (kruskal method).", messageName(me)))
}
fn muestras(t1: f64, t2: f64, fs: f64) -> R<()> { crate::comun::hay_sitio(((t2 - t1) * fs).round() as i64).context(|| "Sound not created.".into()) }
pub fn Sound_createGammaTone(t1: f64, t2: f64, fs: f64, gamma: f64, frequency: f64, bandwidth: f64, initialPhase: f64, addition: f64, scaleAmplitudes: bool) -> R<Sound> {
    muestras(t1, t2, fs).context(|| "Sound not created from gammatone function.".into())?; alg::Sound_createGammaTone(t1, t2, fs, gamma, frequency, bandwidth, initialPhase, addition, scaleAmplitudes)
}
pub fn Sound_createShepardToneComplex(t1: f64, t2: f64, fs: f64, minimumFrequency: f64, numberOfComponents: i64, frequencyChange: f64, amplitudeRange: f64, octaveShiftFraction: f64) -> R<Sound> {
    muestras(t1, t2, fs).context(|| "Sound not created from Shepard tone complex.".into())?; alg::Sound_createShepardToneComplex(t1, t2, fs, minimumFrequency, numberOfComponents, frequencyChange, amplitudeRange, octaveShiftFraction)
}
/// melder/MAT.cpp y dwsys/NUM2.cpp, con la matriz de destino.
pub fn mul_MAT_out(r: &mut MAT, x: &MAT, y: &MAT) { *r = mul_MAT(x, y) }
pub fn MATpseudoInverse(r: &mut MAT, m: &MAT, tolerance: f64) -> R<()> { *r = newMATpseudoInverse(m, tolerance)?; Ok(()) }
/// Interpreter_numericExpression con un número suelto; los nombres y las cuentas se dejan al intérprete en `a_mano`.
pub fn numero(x: &str) -> f64 { Melder_atof(x) }
pub fn tramos(me: &mut TextGrid, i: i64) -> &mut IntervalTier { me.tiers.as_mut().unwrap().items[u(i)].as_any_mut().downcast_mut().expect("IntervalTier") }
pub fn SampledXY_init(me: &mut SampledXY, xmin: f64, xmax: f64, nx: i64, dx: f64, x1: f64, ymin: f64, ymax: f64, ny: i64, dy: f64, y1: f64) { crate::fon::Sampled_init(me, xmin, xmax, nx, dx, x1); me.ymin = ymin; me.ymax = ymax; me.ny = ny; me.dy = dy; me.y1 = y1; }
pub fn tramo(me: &TextGrid, i: i64) -> &IntervalTier { me.tiers.as_ref().unwrap().items[u(i)].as_any().downcast_ref().expect("IntervalTier") }
/// addItem_move de un SortedSetOfDouble: por xmin, y nada si ya hay uno igual.
pub fn inserta_tramo(me: &mut IntervalTier, x: TextInterval) { let i = me.intervals.at.partition_point(|t| t.xmin < x.xmin); if me.intervals.at.get(i).map_or(true, |t| t.xmin != x.xmin) { me.intervals.at.insert(i, x) } }
/// std::log10 (long double).
pub fn log10l(x: Largo) -> Largo { x.logl() / Largo::from(10.0).logl() }
