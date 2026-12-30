// SPDX-License-Identifier: GPL-3.0-or-later
//! Puente hacia praat-numeros: una función por cada función de Praat (melder/NUM*, VEC, MAT, STR, STRVEC, melder_sort, dwsys/NUM2, melder_time…).
//! Nombre de Praat; las versiones para otro tipo del mismo nombre llevan los sufijos _MAT, _STR o _STRVEC.
#![allow(non_snake_case, unused_variables)]
use praat_melder::{tensor::Mat, throw, R};

pub type VEC = Vec<f64>;
pub type MAT = Mat<f64>;
pub type STRVEC = Vec<String>;

macro_rules! pendiente {
    ($($(#[$m:meta])* fn $f:ident ($($a:ident : $t:ty),*) -> $r:ty;)*) => {
        $($(#[$m])* pub fn $f($($a: $t),*) -> R<$r> { throw(concat!("Pendiente: ", stringify!($f))) })*
    };
}
/// Funciones de praat-numeros que siempre dan resultado (directas) o que pueden dar error (falibles).
macro_rules! enlaza {
    (directas; $($(#[$m:meta])* fn $f:ident ($($a:ident : $t:ty),*) -> $r:ty;)*) => { $($(#[$m])* pub fn $f($($a: $t),*) -> R<$r> { Ok(praat_numeros::$f($($a),*)) })* };
    (falibles; $($(#[$m:meta])* fn $f:ident ($($a:ident : $t:ty),*) -> $r:ty;)*) => { $($(#[$m])* pub fn $f($($a: $t),*) -> R<$r> { praat_numeros::$f($($a),*) })* };
}

// Funciones de la biblioteca de C que usa Formula.cpp.
enlaza! { directas;
    fn fabs(x: f64) -> f64;
    fn sqrt(x: f64) -> f64;
    fn sin(x: f64) -> f64;
    fn cos(x: f64) -> f64;
    fn tan(x: f64) -> f64;
    fn asin(x: f64) -> f64;
    fn acos(x: f64) -> f64;
    fn atan(x: f64) -> f64;
    fn exp(x: f64) -> f64;
    fn sinh(x: f64) -> f64;
    fn cosh(x: f64) -> f64;
    fn tanh(x: f64) -> f64;
    fn asinh(x: f64) -> f64;
    fn acosh(x: f64) -> f64;
    fn atanh(x: f64) -> f64;
    fn log(x: f64) -> f64;
    fn log10(x: f64) -> f64;
    fn pow(x: f64, y: f64) -> f64;
    fn atan2(y: f64, x: f64) -> f64;
}

// Funciones especiales y escalas (melder/NUMspecfunc, melder/NUMear, dwsys/NUM2).
enlaza! { directas;
    fn NUMsinc(x: f64) -> f64;
    fn NUMsincpi(x: f64) -> f64;
    fn NUMsigmoid(x: f64) -> f64;
    fn NUMinvSigmoid(x: f64) -> f64;
    fn NUMerfcc(x: f64) -> f64;
    fn NUMgaussP(x: f64) -> f64;
    fn NUMgaussQ(x: f64) -> f64;
    fn NUMinvGaussQ(x: f64) -> f64;
    fn NUMlnGamma(x: f64) -> f64;
    fn NUMhertzToBark(x: f64) -> f64;
    fn NUMbarkToHertz(x: f64) -> f64;
    fn NUMphonToDifferenceLimens(x: f64) -> f64;
    fn NUMdifferenceLimensToPhon(x: f64) -> f64;
    fn NUMhertzToMel(x: f64) -> f64;
    fn NUMmelToHertz(x: f64) -> f64;
    fn NUMhertzToSemitones(x: f64) -> f64;
    fn NUMsemitonesToHertz(x: f64) -> f64;
    fn NUMerb(x: f64) -> f64;
    fn NUMhertzToErb(x: f64) -> f64;
    fn NUMerbToHertz(x: f64) -> f64;
    fn NUMchiSquareP(chiSquare: f64, degreesOfFreedom: f64) -> f64;
    fn NUMchiSquareQ(chiSquare: f64, degreesOfFreedom: f64) -> f64;
    fn NUMincompleteGammaP(a: f64, x: f64) -> f64;
    fn NUMbeta(a: f64, b: f64) -> f64;
    fn NUMbeta2(a: f64, b: f64) -> f64;
    fn NUMlnBeta(a: f64, b: f64) -> f64;
    fn NUMbesselI(n: i64, x: f64) -> f64;
    fn NUMbesselK(n: i64, x: f64) -> f64;
    fn NUMsoundPressureToPhon(soundPressure: f64, bark: f64) -> f64;
    fn NUMfisherQ(f: f64, df1: f64, df2: f64) -> f64;
}
enlaza! { falibles;
    fn NUMinvChiSquareQ(p: f64, degreesOfFreedom: f64) -> f64;
    fn NUMstudentP(t: f64, df: f64) -> f64;
    fn NUMstudentQ(t: f64, df: f64) -> f64;
    fn NUMinvStudentQ(p: f64, df: f64) -> f64;
    fn NUMfisherP(f: f64, df1: f64, df2: f64) -> f64;
    fn NUMinvFisherQ(p: f64, df1: f64, df2: f64) -> f64;
    fn NUMbinomialP(p: f64, k: f64, n: f64) -> f64;
    fn NUMbinomialQ(p: f64, k: f64, n: f64) -> f64;
    fn NUMincompleteBeta(a: f64, b: f64, x: f64) -> f64;
    fn NUMinvBinomialP(p: f64, k: f64, n: f64) -> f64;
    fn NUMinvBinomialQ(p: f64, k: f64, n: f64) -> f64;
}

// Azar (melder/NUMrandom, dwsys/NUM2).
enlaza! { directas;
    fn NUMrandomBernoulli_real(probability: f64) -> f64;
    fn NUMrandomPoisson(mean: f64) -> f64;
    fn NUMrandomUniform(lowest: f64, highest: f64) -> f64;
    fn NUMrandomInteger(lowest: i64, highest: i64) -> i64;
    fn NUMrandomGauss(mean: f64, standardDeviation: f64) -> f64;
    fn NUMrandomBinomial_real(p: f64, n: i64) -> f64;
    fn NUMrandom_initializeWithSeedUnsafelyButPredictably(seed: u64) -> ();
    fn NUMrandom_initializeSafelyAndUnpredictably() -> ();
    fn NUMhashString(string: &str) -> u32;
    fn shuffle_VEC(x: &[f64]) -> VEC;
    fn shuffle_STRVEC(x: &[String]) -> STRVEC;
}
enlaza! { falibles;
    fn NUMrandomGamma(alpha: f64, beta: f64) -> f64;
    fn NUMrandomImax(vec: &[f64]) -> i64;
}

// Con el coprocesador, que da lo mismo que numeros y mucho antes.
#[cfg(target_arch = "x86_64")]
mod sumas {
    use crate::x87; use praat_melder::R;
    pub fn NUMsum(x: &[f64]) -> R<f64> { Ok(x87::suma(x)) }
    pub fn NUMmean(x: &[f64]) -> R<f64> { Ok(x87::media(x)) }
    pub fn NUMstdev(x: &[f64]) -> R<f64> { Ok(x87::desviacion(x)) }
    pub fn NUMinner(x: &[f64], y: &[f64]) -> R<f64> { Ok(x87::interior(x, y)) }
}
#[cfg(target_arch = "x86_64")]
pub use sumas::*;
#[cfg(not(target_arch = "x86_64"))]
enlaza! { directas;
    fn NUMsum(x: &[f64]) -> f64;
    fn NUMmean(x: &[f64]) -> f64;
    fn NUMstdev(x: &[f64]) -> f64;
    fn NUMinner(x: &[f64], y: &[f64]) -> f64;
}
// Estadística y búsqueda en vectores y matrices (melder/NUM, melder/melder_sort).
enlaza! { directas;
    fn NUMsum_MAT(x: &MAT) -> f64;
    fn NUMmean_MAT(x: &MAT) -> f64;
    fn NUMstdev_MAT(x: &MAT) -> f64;
    fn NUMcenterOfGravity(x: &[f64]) -> f64;
    fn NUMcorrelation(x: &[f64], y: &[f64]) -> f64;
    fn NUMnorm(x: &[f64], power: f64) -> f64;
    fn NUMnorm_MAT(x: &MAT, power: f64) -> f64;
    fn NUMquantile(a: &[f64], factor: f64) -> f64;
    fn NUMmin_u(x: &[f64]) -> f64;
    fn NUMmin_removeUndefined_u(x: &[f64]) -> f64;
    fn NUMmax_u(x: &[f64]) -> f64;
    fn NUMmax_removeUndefined_u(x: &[f64]) -> f64;
    /// Índice desde 1; 0 si no está.
    fn NUMfindFirst(strvec: &[String], string: &str) -> i64;
    fn NUMfindFirst_caseInsensitive(strvec: &[String], string: &str) -> i64;
    fn NUMfindLast(strvec: &[String], string: &str) -> i64;
    fn NUMfindLast_caseInsensitive(strvec: &[String], string: &str) -> i64;
}
enlaza! { falibles;
    fn NUMmin_e(x: &[f64]) -> f64;
    fn NUMmax_e(x: &[f64]) -> f64;
}

// Vectores (melder/VEC, melder/melder_sort, dwsys/NUM2).
enlaza! { directas;
    fn sort_removeUndefined_VEC(x: &[f64]) -> VEC;
    /// Con la suma en 80 bits de do_softmax_VEC (Formula.cpp).
    fn softmax_VEC(x: &[f64]) -> VEC;
    fn mul_VEC_vm(x: &[f64], y: &MAT) -> VEC;
    fn mul_VEC_mv(x: &MAT, y: &[f64]) -> VEC;
    fn rowSums_VEC(x: &MAT) -> VEC;
    fn columnSums_VEC(x: &MAT) -> VEC;
    fn rowInners_VEC(x: &MAT, y: &MAT) -> VEC;
    fn blake3_VEC(x: &[f64]) -> VEC;
    fn blake3_VEC_MAT(x: &MAT) -> VEC;
    fn blake3_VEC_STR(x: &str) -> VEC;
    fn splitByWhitespace_VEC(string: &str) -> VEC;
}
enlaza! { falibles;
    fn power_VEC(vec: &[f64], power: f64) -> VEC;
    fn to_VEC(to: f64) -> VEC;
    fn from_to_VEC(from: f64, to: f64) -> VEC;
    fn from_to_by_VEC(from: f64, to: f64, by: f64) -> VEC;
    fn from_to_count_VEC(from: f64, to: f64, count: i64) -> VEC;
    fn between_by_VEC(from: f64, to: f64, by: f64) -> VEC;
    fn between_count_VEC(from: f64, to: f64, count: i64) -> VEC;
    fn sort_e_VEC(x: &[f64]) -> VEC;
}
enlaza! { directas;
    fn solveNonnegativeLeastSquaresRegression_VEC(a: &MAT, y: &[f64], itermax: i64, tol: f64, infoLevel: i64) -> VEC;
    fn VECsolveNonnegativeLeastSquaresRegression(x: &mut [f64], a: &MAT, y: &[f64], itermax: i64, tol: f64, infoLevel: i64) -> ();
}
enlaza! { falibles;
    fn solve_VEC(a: &MAT, b: &[f64], tol: f64) -> VEC;
    fn solveWeaklyConstrainedLinearRegression_VEC(a: &MAT, y: &[f64], alpha: f64, delta: f64) -> VEC;
    fn solveSparse_IHT_VEC(d: &MAT, y: &[f64], numberOfNonZeros: i64, maximumNumberOfIterations: i64, tolerance: f64, infoLevel: i64) -> VEC;
    /// `x` es el valor inicial y el resultado.
    fn VECsolveSparse_IHT(x: &mut [f64], d: &MAT, y: &[f64], numberOfNonZeros: i64, maximumNumberOfIterations: i64, tolerance: f64, infoLevel: i64) -> ();
}

// Matrices (melder/MAT, dwsys/NUM2).
enlaza! { directas;
    fn outer_MAT(x: &[f64], y: &[f64]) -> MAT;
    /// mul##
    fn _mul_allowAllocation_MAT_out(x: &MAT, y: &MAT) -> MAT;
    /// mul_tn##, mul_nt##, mul_tt##: las matrices llegan ya transpuestas.
    fn mul_allowAllocation_MAT(x: &MAT, y: &MAT) -> MAT;
    fn mul_fast_MAT(x: &MAT, y: &MAT) -> MAT;
    fn MATmul_forceMetal_(x: &MAT, y: &MAT) -> MAT;
    fn peaks_MAT(x: &[f64], includeEdges: bool, interpolate: i64, sortByHeight: bool) -> MAT;
}
enlaza! { falibles;
    fn power_MAT(x: &MAT, power: f64) -> MAT;
    fn splitByLinesAndWhitespace_MAT(string: &str) -> MAT;
}
enlaza! { falibles;
    fn solve_MAT(a: &MAT, b: &MAT, tol: f64) -> MAT;
}

// Textos (melder/STR, melder/STRVEC, melder/melder_search, kar/longchar, melder_time).
enlaza! { directas;
    fn hex_STR(str: &str, key: u64) -> String;
    fn horizontal_STR(value: &[String]) -> String;
    fn vertical_STR(value: &[String]) -> String;
    fn left_STR(str: &str, newLength: i64) -> String;
    fn right_STR(str: &str, newLength: i64) -> String;
    fn mid_STR(str: &str, startingPosition_1: i64, numberOfCharacters: i64) -> String;
    fn lowerCase_STR(str: &str) -> String;
    fn lowerCamelCase_STR(str: &str) -> String;
    fn lowerSnakeCase_STR(str: &str) -> String;
    fn upperCase_STR(str: &str) -> String;
    fn upperCamelCase_STR(str: &str) -> String;
    fn upperSnakeCase_STR(str: &str) -> String;
    fn replace_STR(str: &str, search: &str, replace: &str, maximumNumberOfReplaces: i64) -> String;
    /// CompileRE (search) + replace_regex_STR; el error de compilación, tal cual, sin prefijo, en el primer nivel.
    fn replace_regex_STR(str: &str, search: &str, replace: &str, maximumNumberOfReplaces: i64) -> Result<String, String>;
    /// CompileRE + ExecRE de do_index_regex: posición desde 1 (en caracteres) o 0; Err = mensaje de CompileRE.
    fn index_regex(str: &str, search: &str, backward: bool) -> Result<i64, String>;
    fn Longchar_genericize(str: &str) -> String;
    fn Longchar_nativize(str: &str, educateQuotes: bool) -> String;
    /// Melder_stringMatchesCriterion con STARTS_WITH o ENDS_WITH.
    fn startsWith(value: &str, criterion: &str, caseSensitive: bool) -> bool;
    fn endsWith(value: &str, criterion: &str, caseSensitive: bool) -> bool;
    /// str32str_caseInsensitive: posición desde 0 (en caracteres) o None.
    fn str32str_caseInsensitive(string: &str, find: &str) -> Option<usize>;
    fn sort_STRVEC(x: &[String]) -> STRVEC;
    fn sort_numberAware_STRVEC(x: &[String]) -> STRVEC;
    fn splitByWhitespace_STRVEC(string: &str) -> STRVEC;
    fn date_STR() -> String;
    fn date_utc_STR() -> String;
    fn date_iso_STR() -> String;
    fn date_utc_iso_STR() -> String;
    fn date_VEC() -> VEC;
    fn date_utc_VEC() -> VEC;
}
enlaza! { falibles;
    fn unhex_STR(str: &str, key: u64) -> String;
    fn padLeft_STR(str: &str, width: i64, pad: &str) -> String;
    fn padRight_STR(str: &str, width: i64, pad: &str) -> String;
    fn truncateLeft_STR(str: &str, width: i64) -> String;
    fn truncateRight_STR(str: &str, width: i64) -> String;
    fn padOrTruncateLeft_STR(str: &str, width: i64, pad: &str) -> String;
    fn padOrTruncateRight_STR(str: &str, width: i64, pad: &str) -> String;
    fn splitBy_STRVEC(string: &str, separator: &str) -> STRVEC;
    /// Rutas ya absolutas, con el patrón (*) en la última parte.
    fn fileNames_STRVEC(path: &str) -> STRVEC;
    fn folderNames_STRVEC(path: &str) -> STRVEC;
    fn fileNames_caseInsensitive_STRVEC(path: &str) -> STRVEC;
    fn folderNames_caseInsensitive_STRVEC(path: &str) -> STRVEC;
}
