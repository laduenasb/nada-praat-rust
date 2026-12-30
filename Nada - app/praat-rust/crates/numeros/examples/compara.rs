// SPDX-License-Identifier: GPL-3.0-or-later
//! Lee pruebas de pruebas/comparar.py (una por línea: función y argumentos separados por tabuladores) y escribe los resultados.
#![allow(non_snake_case)]
use praat_melder::{ftoa, tensor::Mat, R};
use praat_numeros as p;

type V = Vec<f64>;
type M = Mat<f64>;

fn num(s: &str) -> f64 { if s == "u" { f64::NAN } else { s.parse().unwrap() } }
fn vec_(s: &str) -> V { s.split(' ').filter(|x| !x.is_empty()).map(num).collect() }
fn mat(s: &str) -> M {
    let filas: Vec<V> = s.split(';').filter(|x| !x.is_empty()).map(vec_).collect();
    Mat { nrow: filas.len(), ncol: filas.first().map_or(0, |f| f.len()), cells: filas.concat() }
}
fn texto(s: &str) -> String {
    let mut r = String::new();
    let mut c = s.chars();
    while let Some(k) = c.next() {
        if k != '\\' { r.push(k); continue }
        r.push(match c.next().unwrap() { 'n' => '\n', 't' => '\t', 'r' => '\r', x => x });
    }
    r
}
fn strvec(s: &str) -> Vec<String> { if s.is_empty() { vec![] } else { s.split('\u{1}').map(texto).collect() } }

trait Sale { fn sale(self) -> String; }
impl Sale for f64 { fn sale(self) -> String { ftoa::double(self) } }
impl Sale for i64 { fn sale(self) -> String { self.to_string() } }
impl Sale for u32 { fn sale(self) -> String { self.to_string() } }
impl Sale for bool { fn sale(self) -> String { (self as u8).to_string() } }
impl Sale for String { fn sale(self) -> String { self } }
impl Sale for V { fn sale(self) -> String { self.iter().map(|x| ftoa::double(*x)).collect::<Vec<_>>().join(" ") } }
impl Sale for M { fn sale(self) -> String { (1..=self.nrow).map(|i| self.row(i).to_vec().sale()).collect::<Vec<_>>().join("\n") } }
impl Sale for Vec<String> { fn sale(self) -> String { self.join("\u{1}") } }
impl<T: Sale> Sale for R<T> { fn sale(self) -> String { match self { Ok(x) => x.sale(), Err(e) => format!("ERROR {e}") } } }
impl<T: Sale> Sale for Result<T, String> { fn sale(self) -> String { match self { Ok(x) => x.sale(), Err(e) => format!("ERROR {e}") } } }

fn main() {
    let pruebas = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut salida = String::new();
    for (i, linea) in pruebas.lines().enumerate() {
        let a: Vec<&str> = linea.split('\t').collect();
        salida += &format!("@@{i}\n{}\n", una(a[0], &a[1..]).unwrap_or_else(|| "¿?".into()));
    }
    print!("{salida}");
}
fn una(f: &str, a: &[&str]) -> Option<String> {
    macro_rules! tabla {
        (n: $($n1:ident)*; nn: $($n2:ident)*; nnn: $($n3:ident)*; v: $($v1:ident)*; m: $($m1:ident)*; vn: $($vn:ident)*; s: $($s1:ident)*; si: $($si:ident)*; sis: $($sis:ident)*; sv: $($sv:ident)*) => {
            match f {
                $(stringify!($n1) => return Some(p::$n1(num(a[0])).sale()),)*
                $(stringify!($n2) => return Some(p::$n2(num(a[0]), num(a[1])).sale()),)*
                $(stringify!($n3) => return Some(p::$n3(num(a[0]), num(a[1]), num(a[2])).sale()),)*
                $(stringify!($v1) => return Some(p::$v1(&vec_(a[0])).sale()),)*
                $(stringify!($m1) => return Some(p::$m1(&mat(a[0])).sale()),)*
                $(stringify!($vn) => return Some(p::$vn(&vec_(a[0]), num(a[1])).sale()),)*
                $(stringify!($s1) => return Some(p::$s1(&texto(a[0])).sale()),)*
                $(stringify!($si) => return Some(p::$si(&texto(a[0]), num(a[1]) as i64).sale()),)*
                $(stringify!($sis) => return Some(p::$sis(&texto(a[0]), num(a[1]) as i64, &texto(a[2])).sale()),)*
                $(stringify!($sv) => return Some(p::$sv(&strvec(a[0])).sale()),)*
                _ => {}
            }
        };
    }
    tabla! {
        n: sin cos tan asin acos atan exp sinh cosh tanh asinh acosh atanh log log10 NUMlog2 NUMsinc NUMsincpi NUMsigmoid NUMinvSigmoid
            NUMerfcc NUMgaussP NUMgaussQ NUMinvGaussQ NUMlnGamma NUMhertzToBark NUMbarkToHertz NUMphonToDifferenceLimens NUMdifferenceLimensToPhon
            NUMhertzToMel NUMmelToHertz NUMhertzToSemitones NUMsemitonesToHertz NUMerb NUMhertzToErb NUMerbToHertz to_VEC NUMrandomPoisson NUMrandomBernoulli_real;
        nn: pow atan2 NUMchiSquareP NUMchiSquareQ NUMincompleteGammaP NUMinvChiSquareQ NUMstudentP NUMstudentQ NUMinvStudentQ NUMbeta NUMbeta2 NUMlnBeta
            NUMsoundPressureToPhon from_to_VEC NUMrandomUniform NUMrandomGauss NUMrandomGamma;
        nnn: NUMfisherP NUMfisherQ NUMinvFisherQ NUMbinomialP NUMbinomialQ NUMincompleteBeta NUMinvBinomialP NUMinvBinomialQ from_to_by_VEC between_by_VEC;
        v: NUMsum NUMmean NUMstdev NUMcenterOfGravity NUMmin_u NUMmin_e NUMmin_removeUndefined_u NUMmax_u NUMmax_e NUMmax_removeUndefined_u
            sort_e_VEC sort_removeUndefined_VEC softmax_VEC blake3_VEC NUMrandomImax shuffle_VEC;
        m: NUMsum_MAT NUMmean_MAT NUMstdev_MAT rowSums_VEC columnSums_VEC blake3_VEC_MAT;
        vn: NUMnorm NUMquantile power_VEC;
        s: blake3_VEC_STR splitByWhitespace_VEC splitByLinesAndWhitespace_MAT NUMhashString lowerCase_STR lowerCamelCase_STR lowerSnakeCase_STR
            upperCase_STR upperCamelCase_STR upperSnakeCase_STR Longchar_genericize splitByWhitespace_STRVEC fileNames_STRVEC folderNames_STRVEC
            fileNames_caseInsensitive_STRVEC folderNames_caseInsensitive_STRVEC NUMlength;
        si: left_STR right_STR truncateLeft_STR truncateRight_STR;
        sis: padLeft_STR padRight_STR padOrTruncateLeft_STR padOrTruncateRight_STR;
        sv: sort_STRVEC sort_numberAware_STRVEC horizontal_STR vertical_STR shuffle_STRVEC
    }
    let n = |i: usize| num(a[i]);
    let e = |i: usize| num(a[i]) as i64;
    let s = |i: usize| texto(a[i]);
    Some(match f {
        "semilla" => { p::NUMrandom_initializeWithSeedUnsafelyButPredictably(e(0) as u64); String::new() }
        "from_to_count_VEC" => p::from_to_count_VEC(n(0), n(1), e(2)).sale(),
        "between_count_VEC" => p::between_count_VEC(n(0), n(1), e(2)).sale(),
        "NUMbesselI" => p::NUMbesselI(e(0), n(1)).sale(),
        "NUMbesselK" => p::NUMbesselK(e(0), n(1)).sale(),
        "NUMrandomInteger" => p::NUMrandomInteger(e(0), e(1)).sale(),
        "NUMrandomBinomial_real" => p::NUMrandomBinomial_real(n(0), e(1)).sale(),
        "NUMinner" => p::NUMinner(&vec_(a[0]), &vec_(a[1])).sale(),
        "NUMcorrelation" => p::NUMcorrelation(&vec_(a[0]), &vec_(a[1])).sale(),
        "outer_MAT" => p::outer_MAT(&vec_(a[0]), &vec_(a[1])).sale(),
        "NUMnorm_MAT" => p::NUMnorm_MAT(&mat(a[0]), n(1)).sale(),
        "solve_VEC" => p::solve_VEC(&mat(a[0]), &vec_(a[1]), n(2)).sale(),
        "solve_MAT" => p::solve_MAT(&mat(a[0]), &mat(a[1]), n(2)).sale(),
        "solveWeaklyConstrainedLinearRegression_VEC" => p::solveWeaklyConstrainedLinearRegression_VEC(&mat(a[0]), &vec_(a[1]), n(2), n(3)).sale(),
        "solveSparse_IHT_VEC" => p::solveSparse_IHT_VEC(&mat(a[0]), &vec_(a[1]), e(2), e(3), n(4), 0).sale(),
        "VECsolveSparse_IHT" => { let mut x = vec_(a[2]); p::VECsolveSparse_IHT(&mut x, &mat(a[0]), &vec_(a[1]), e(3), e(4), n(5), 0).map(|_| x).sale() }
        "solveNonnegativeLeastSquaresRegression_VEC" => p::solveNonnegativeLeastSquaresRegression_VEC(&mat(a[0]), &vec_(a[1]), e(2), n(3), 0).sale(),
        "VECsolveNonnegativeLeastSquaresRegression" => { let mut x = vec_(a[2]); p::VECsolveNonnegativeLeastSquaresRegression(&mut x, &mat(a[0]), &vec_(a[1]), e(3), n(4), 0); x.sale() }
        "nada" => String::new(),
        "NUMtukeyQ" => p::NUMtukeyQ(n(0), n(1), n(2), n(3)).sale(),
        "NUMinvTukeyQ" => p::NUMinvTukeyQ(n(0), n(1), n(2), n(3)).sale(),
        "NUMincompleteGammaFunction" => p::dcomplex_texto(p::NUMincompleteGammaFunction(p::dcomplex(n(0), n(1)), p::dcomplex(n(2), n(3)))),
        // Vector_getValueAtX con x1 = 0.5 y dx = 1; media de un solo canal.
        "NUM_interpolate_sinc" => p::NUM_interpolate_sinc(&vec_(a[0]), n(1) - 0.5 + 1.0, e(2)).sale(),
        // Vector_getMaximumAndX con todo el dominio: valor y tiempo.
        "NUMimproveMaximum" => {
            let y = vec_(a[0]);
            let (mut m, mut x) = if y[y.len() - 1] > y[0] { (y[y.len() - 1], y.len() as f64) } else { (y[0], 1.0) };
            for i in 1..y.len() - 1 {
                if y[i] > y[i - 1] && y[i] >= y[i + 1] {
                    let (v, r) = p::NUMimproveMaximum(&y, i as i64 + 1, e(1));
                    if v > m { m = v; x = r }
                }
            }
            vec![m, (0.5 + (x - 1.0)).clamp(0.0, y.len() as f64)].sale()
        }
        "NUMfft_forward" => {
            let mut d = vec_(a[0]);
            let k = d.len();
            p::NUMfft_forward(&p::NUMFourierTable_create(k as i64), &mut d);
            let mut r = vec![d[0], 0.0];
            r.extend(&d[1..]);
            if k % 2 == 0 { r.push(0.0) }
            r.sale()
        }
        "NUMstatistics_huber" => p::NUMstatistics_huber(&vec_(a[0]), None, None, n(1), n(2), e(3)).map(|(c, s)| vec![c, s]).sale(),
        "NUMmad" => p::NUMmad(&vec_(a[0]), None).map(|x| x.1).sale(),
        "NUMgetEntropies" => p::NUMgetEntropies(&mat(a[0])).map(|z| vec![z.h, z.hy, z.hx, z.hygx, z.hxgy, z.uygx, z.uxgy, z.uxy]).sale(),
        "NUMdeterminant_fromSymmetricMatrix" => p::NUMdeterminant_fromSymmetricMatrix(&mat(a[0])).sale(),
        "power_MAT" => p::power_MAT(&mat(a[0]), n(1)).sale(),
        "mul_VEC_vm" => p::mul_VEC_vm(&vec_(a[0]), &mat(a[1])).sale(),
        "mul_VEC_mv" => p::mul_VEC_mv(&mat(a[0]), &vec_(a[1])).sale(),
        "mul_MAT" => p::mul_MAT(&mat(a[0]), &mat(a[1])).sale(),
        "mul_fast_MAT" => p::mul_fast_MAT(&mat(a[0]), &mat(a[1])).sale(),
        "rowInners_VEC" => p::rowInners_VEC(&mat(a[0]), &mat(a[1])).sale(),
        "peaks_MAT" => p::peaks_MAT(&vec_(a[0]), n(1) != 0.0, e(2), n(3) != 0.0).sale(),
        "hex_STR" => p::hex_STR(&s(0), a[1].parse().unwrap()),
        "unhex_STR" => p::unhex_STR(&s(0), a[1].parse().unwrap()).sale(),
        "hexunhex" => { let k = a[1].parse().unwrap(); p::unhex_STR(&p::hex_STR(&s(0), k), k).sale() }
        "mid_STR" => p::mid_STR(&s(0), e(1), e(2)),
        "replace_STR" => p::replace_STR(&s(0), &s(1), &s(2), e(3)),
        "replace_regex_STR" => p::replace_regex_STR(&s(0), &s(1), &s(2), e(3)).sale(),
        "index_regex" => p::index_regex(&s(0), &s(1), n(2) != 0.0).sale(),
        "Longchar_nativize" => p::Longchar_nativize(&s(0), false),
        "startsWith" => p::startsWith(&s(0), &s(1), n(2) != 0.0).sale(),
        "endsWith" => p::endsWith(&s(0), &s(1), n(2) != 0.0).sale(),
        "str32str_caseInsensitive" => p::str32str_caseInsensitive(&s(0), &s(1)).map_or(0, |i| i as i64 + 1).sale(),
        "splitBy_STRVEC" => p::splitBy_STRVEC(&s(0), &s(1)).sale(),
        "NUMfindFirst" => p::NUMfindFirst(&strvec(a[0]), &s(1)).sale(),
        "NUMfindFirst_caseInsensitive" => p::NUMfindFirst_caseInsensitive(&strvec(a[0]), &s(1)).sale(),
        "NUMfindLast" => p::NUMfindLast(&strvec(a[0]), &s(1)).sale(),
        "NUMfindLast_caseInsensitive" => p::NUMfindLast_caseInsensitive(&strvec(a[0]), &s(1)).sale(),
        "fechas" => [p::date_STR(), p::date_utc_STR(), p::date_iso_STR(), p::date_utc_iso_STR(), p::date_VEC().sale(), p::date_utc_VEC().sale()].join("\n"),
        _ => return None,
    })
}
