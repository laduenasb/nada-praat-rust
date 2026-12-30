// SPDX-License-Identifier: GPL-3.0-or-later
//! El coprocesador (interprete/src/x87.rs) y su imitación (numeros/src/largo.rs) dan los mismos bits.
use praat_interprete::x87; use praat_numeros::num;
#[test]
fn como_la_imitacion() {
    let mut s = 88172645463325252u64;
    let mut azar = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / 1e15 - 4.0 };
    for n in (1..200).chain([1000, 4097]) {
        let (x, y): (Vec<f64>, Vec<f64>) = (0..n).map(|_| (azar() * 10f64.powf(azar()), azar())).unzip();
        assert_eq!(x87::suma(&x), num::NUMsum(&x)); assert_eq!(x87::media(&x), num::NUMmean(&x)); assert_eq!(x87::interior(&x, &y), num::NUMinner(&x, &y));
        if n > 1 { assert_eq!(x87::desviacion(&x), num::NUMstdev(&x)) }
    }
}
