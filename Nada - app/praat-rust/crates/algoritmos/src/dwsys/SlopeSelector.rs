// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/SlopeSelector.cpp (David Weenink 2024-2026).
//! La pendiente k-ésima (Theil-Sen) se busca como en Praat, con el algoritmo aleatorio de Matoušek (1991), que gasta números al azar. Tras más de
//! 20 intentos Praat devuelve variables sin iniciar, o sea, lo que hubiera en la pila. En Praat.exe 7.0.04 para Windows es 0, salvo al restar la
//! tendencia de un PowerCepstrogram, donde la segunda conserva el valor del cuadro anterior del mismo hilo (`queda_en_la_pila`). Está medido, no se
//! deduce de la fuente. Si la cuenta de cruces no cuadra, Praat se cierra; aquí sale la pendiente de ordenarlas todas.
use crate::comun::*;
use crate::dwsys::PermutationInversionCounter::*;
use crate::opciones;
use praat_numeros::*;
use praat_objetos::clases::Permutation;

opciones!(kSlopeSelector_method, THEILSEN, 1 THEILSEN "Theil-Sen", 2 SIEGEL "Siegel", 3 LEAST_SQUARES "Least squares");
/// structExtendedCrossing
#[derive(Clone, Copy)]
struct Cruce { real: f64, low: integer, high: integer }
fn casi_iguales(a: f64, b: f64, precision: f64) -> bool {
    if a.abs() < precision || b.abs() < precision { return (a - b).abs() < precision }
    (a - b).abs() <= precision * a.abs().max(b.abs())
}
fn menor(a: &Cruce, b: &Cruce) -> bool { if !casi_iguales(a.real, b.real, 1e-12) { a.real < b.real } else if a.high != b.high { a.high > b.high } else { a.low < b.low } }
fn permutacion(p: &[integer]) -> Permutation { Permutation { numberOfElements: p.len() as integer, p: p.to_vec(), ..Default::default() } }
/// Los puntos, y las permutaciones de rectas que Praat guarda de una llamada a otra.
pub struct SlopeSelector { pub xp: VEC, pub yp: VEC, bajo: INTVEC, bajo_antes: INTVEC, inverso: INTVEC, alto: INTVEC, alto_antes: INTVEC, inversiones: Vec<(integer, integer)>, pub numberOfTries: integer, pub queda_en_la_pila: bool, kright: f64 }
pub fn SlopeSelector_create(x: &[f64], y: &[f64]) -> SlopeSelector {
    let n = x.len() as integer;
    let (sube, baja): (INTVEC, INTVEC) = ((1..=n).collect(), (1..=n).rev().collect());
    SlopeSelector { xp: x.to_vec(), yp: y.to_vec(), bajo: sube.clone(), bajo_antes: sube.clone(), inverso: sube, alto: baja.clone(), alto_antes: baja, inversiones: vec![(1, 2); 5 * n as usize], numberOfTries: 0, queda_en_la_pila: false, kright: 0.0 }
}
impl SlopeSelector {
    pub fn newDataPoints(&mut self, x: &[f64], y: &[f64]) { self.xp.copy_from_slice(x); self.yp.copy_from_slice(y) }
    fn getSlopes(&self, n: usize) -> R<Vec<Cruce>> {
        let puntos = self.xp.len();
        self.inversiones[..n].iter().map(|&(low, high)| {
            let (i, j) = (puntos - low as usize, puntos - high as usize);
            let real = (self.yp[i] - self.yp[j]) / (self.xp[i] - self.xp[j]);
            if isundef(real) { throw("One of the slopes is undefined.") } else { Ok(Cruce { real, low, high }) }
        }).collect()
    }
    /// El orden de las rectas en x, y cuántos cruces quedan a su izquierda.
    fn getPermutationAtX(&self, x: &Cruce) -> (INTVEC, integer) {
        let n = self.xp.len();
        let y: Vec<f64> = (0..n).map(|i| fma(x.real, self.xp[n - 1 - i], -self.yp[n - 1 - i])).collect();
        let mut p: INTVEC = (1..=n as integer).collect();
        std_sort::std_sort(&mut p, |&a, &b| {
            let (ya, yb) = (y[a as usize - 1], y[b as usize - 1]);
            if !casi_iguales(ya, yb, 1e-12) { ya < yb } else if a < b { x.high > b } else { x.high < a }
        });
        let q = permutacion(&p);
        (p, getNumberOfInversions(&q))
    }
    /// Pone las inversiones pedidas encima de las que había; dice cuántas encontró.
    fn elige(&mut self, codigos: &[integer]) -> usize {
        let v = getSelectedInversionsNotInOther(&permutacion(&self.alto), Some(&permutacion(&self.inverso)), codigos);
        self.inversiones[..v.len()].copy_from_slice(&v);
        v.len()
    }
    pub fn getSlopeAndIntercept_leastSquares(&self) -> (f64, f64) {
        let n = self.xp.len() as f64;
        let xsum = NUMsum(&self.xp);
        let xmean = xsum / n;
        let mut variance = Largo::from(0.0);
        let mut slope = 0.0;
        for (x, y) in self.xp.iter().zip(&self.yp) {
            let ti = x - xmean;
            variance += Largo::from(ti * ti);
            slope = fma(ti, *y, slope);
        }
        let slope: f64 = (Largo::from(slope) / variance).into();
        (slope, fma(-xsum, slope, NUMsum(&self.yp)) / n)
    }
    pub fn getIntercept(&self, slope: f64) -> R<f64> { NUMquantile_e(&mut self.xp.iter().zip(&self.yp).map(|(x, y)| fma(-slope, *x, *y)).collect::<Vec<_>>(), 0.5) }
    pub fn getSlope_Siegel(&self) -> R<f64> {
        let n = self.xp.len();
        let mut medians = Vec::with_capacity(n);
        for i in 0..n {
            let mut s: Vec<f64> = (0..n).filter(|&j| j != i).map(|j| (self.yp[i] - self.yp[j]) / (self.xp[i] - self.xp[j])).collect();
            medians.push(NUMquantile_e(&mut s, 0.5)?);
        }
        // Praat guarda n medianas en un trozo de n - 1: la última no cuenta.
        NUMquantile_e(&mut medians[..n - 1], 0.5)
    }
    /// Pendientes k-ésima y (k+1)-ésima, de menor a mayor.
    pub fn getKth_TheilSen(&mut self, k: integer) -> R<(f64, f64)> {
        let r = self.busca(k).context(|| "kth slope could not be selected.".into())?.map_or_else(|| self.ordenando(k), Ok)?;
        self.kright = r.1;
        Ok(r)
    }
    fn busca(&mut self, k: integer) -> R<Option<(f64, f64)>> {
        let n = self.xp.len();
        let muestra = n as integer;
        let maximo = muestra * (muestra - 1) / 2;
        let krt = sqrt(muestra as f64).floor() as integer;
        let mut quedan = maximo;
        let (mut nbajo, mut nbajo_antes, mut nalto, mut nalto_antes) = (0, 0, maximo, maximo);
        let mut kth = None;
        let mut bajo = Cruce { real: f64::NEG_INFINITY, low: 0, high: 0 };
        self.numberOfTries = 0;
        while quedan > (5 * muestra).min(maximo) {
            if self.numberOfTries == 0 {
                for i in 0..n {
                    let c = NUMrandomInteger(1, quedan);
                    let high = (0.5 + sqrt(0.25 + (2 * c) as f64)).ceil() as integer;
                    self.inversiones[i] = (c - (high - 2) * (high - 1) / 2, high);
                }
            } else {
                let mut c: INTVEC = (0..n).map(|_| NUMrandomInteger(1, quedan)).collect();
                c.sort();
                self.elige(&c);
            }
            let mut v = self.getSlopes(n)?;
            std_sort::std_sort(&mut v, menor);
            let esimo = |k: integer| v[k as usize - 1];
            let kappa = ((muestra as f64 / quedan as f64 * (k - nbajo) as f64).floor() as integer).max(1);
            let (kb, ke) = ((kappa - krt).max(1), (kappa + krt).min(muestra));
            let antes = bajo;
            bajo = esimo(kb);
            let mut alto = esimo(ke);
            if self.numberOfTries > 0 { nbajo_antes = nbajo; self.bajo_antes = self.bajo.clone() }
            (self.bajo, nbajo) = self.getPermutationAtX(&bajo);
            if k < nbajo {
                std::mem::swap(&mut self.alto, &mut self.bajo);
                nalto = nbajo;
                std::mem::swap(&mut self.bajo, &mut self.bajo_antes);
                nbajo = nbajo_antes;
                bajo = antes;
            } else if k == nbajo {
                kth = Some(bajo.real);
                if kb == muestra { return Ok(None) }
                alto = esimo(kb + 1);
                (self.alto, nalto) = self.getPermutationAtX(&alto);
            } else {
                if self.numberOfTries > 0 { nalto_antes = nalto; self.alto_antes = self.alto.clone() }
                (self.alto, nalto) = self.getPermutationAtX(&alto);
                if k < nalto {
                    if casi_iguales(bajo.real, alto.real, 1e-14) { return Ok(Some((bajo.real, bajo.real))) }
                } else if k == nalto {
                    kth = Some(alto.real);
                    if ke < muestra {
                        alto = esimo(ke + 1);
                        if kth == Some(alto.real) { return Ok(Some((alto.real, alto.real))) }
                    } else {
                        std::mem::swap(&mut self.bajo, &mut self.alto);
                        nbajo = nalto;
                    }
                    (self.alto, nalto) = self.getPermutationAtX(&alto);
                } else {
                    std::mem::swap(&mut self.bajo, &mut self.alto);
                    nbajo = nalto;
                    std::mem::swap(&mut self.alto, &mut self.alto_antes);
                    nalto = nalto_antes;
                }
                for (i, p) in self.bajo.iter().enumerate() { self.inverso[*p as usize - 1] = i as integer + 1 }
            }
            quedan = nalto - nbajo;
            self.numberOfTries += 1;
            if self.numberOfTries > 20 { return Ok(Some((kth.unwrap_or(0.0), if self.queda_en_la_pila { self.kright } else { 0.0 }))) }
        }
        if quedan <= 0 || self.elige(&(1..=quedan).collect::<Vec<_>>()) as integer != quedan { return Ok(None) }
        let mut v = self.getSlopes(quedan as usize)?;
        std_sort::std_sort(&mut v, menor);
        let kappa = k - nbajo;
        if kappa < 0 || kappa >= quedan { return Ok(None) }
        if kappa > 0 { kth = Some(v[kappa as usize - 1].real) }
        Ok(kth.map(|x| (x, v[kappa as usize..].iter().map(|x| x.real).fold(f64::INFINITY, f64::min))))
    }
    fn ordenando(&self, k: integer) -> R<(f64, f64)> {
        let n = self.xp.len();
        let mut s = Vec::with_capacity(n * (n - 1) / 2);
        for i in 0..n { for j in i + 1..n { s.push((self.yp[j] - self.yp[i]) / (self.xp[j] - self.xp[i])) } }
        if s.iter().any(|x| isundef(*x)) { return throw("One of the slopes is undefined.").context(|| "kth slope could not be selected.".into()) }
        let (_, kth, resto) = s.select_nth_unstable_by(k as usize - 1, |a, b| a.total_cmp(b));
        let kth = *kth;
        Ok((kth, resto.iter().copied().fold(f64::INFINITY, f64::min)))
    }
    /// Con todas las pendientes a la vez.
    pub fn slopeQuantile_orderNSquaredWithBuffer(&self, factor: f64) -> R<f64> {
        let n = self.xp.len();
        NUMquantile_e(&mut (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).map(|(i, j)| (self.yp[j] - self.yp[i]) / (self.xp[j] - self.xp[i])).collect::<Vec<_>>(), factor)
    }
    pub fn slopeQuantile_TheilSen(&mut self, factor: f64) -> R<f64> {
        let n = self.xp.len() as integer;
        let numberOfLines = n * (n - 1) / 2;
        let place = fma(factor, numberOfLines as f64, 0.5);
        let left = ifloor(place)?.clamp(1, numberOfLines);
        let (kleft, kright) = self.getKth_TheilSen(left)?;
        let dif = kright - kleft;
        Ok(if dif == 0.0 { kleft } else { fma(place - left as f64, dif, kleft) })
    }
}
pub fn SlopeSelector_getSlopeAndIntercept(me: &mut SlopeSelector, method: kSlopeSelector_method) -> R<(f64, f64)> {
    use kSlopeSelector_method as K;
    let slope = match method { K::LEAST_SQUARES => return Ok(me.getSlopeAndIntercept_leastSquares()), K::THEILSEN => me.slopeQuantile_TheilSen(0.5)?, _ => me.getSlope_Siegel()? };
    Ok((slope, me.getIntercept(slope)?))
}
