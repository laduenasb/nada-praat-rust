// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/PermutationInversionCounter.cpp (David Weenink 2025).
use crate::comun::*;
use praat_objetos::clases::Permutation;

/// Mezcla ordenada que apunta las inversiones pedidas, en el mismo orden que Praat.
#[derive(Default)]
struct Contador<'a> { p: Vec<integer>, data: &'a [integer], otra: Option<&'a [integer]>, enIntervalo: integer, pendientes: usize, pos: usize, elegidas: &'a [integer], salida: Vec<(integer, integer)> }
impl Contador<'_> {
    fn mezcla(&mut self, left: usize, mid: usize, right: usize) -> integer {
        let (pl, pr) = (self.p[left..=mid].to_vec(), self.p[mid + 1..=right].to_vec());
        let (mut i, mut j, mut k, mut n) = (0, 0, left, 0);
        while i < pl.len() && j < pr.len() {
            let (izq, der) = (self.data[pl[i] as usize - 1], self.data[pr[j] as usize - 1]);
            if izq < der { self.p[k] = pl[i]; i += 1 } else {
                n += (pl.len() - i) as integer;
                if self.pendientes > 0 {
                    for l in &pl[i..] {
                        let izq = self.data[*l as usize - 1];
                        if self.otra.is_some_and(|o| o[izq as usize - 1] < o[der as usize - 1]) { continue }
                        self.enIntervalo += 1;
                        while self.pendientes > 0 && self.enIntervalo == self.elegidas[self.pos] {
                            self.salida.push((der, izq));
                            self.pendientes -= 1;
                            if self.pendientes == 0 { break }
                            self.pos += 1;
                        }
                    }
                }
                self.p[k] = pr[j];
                j += 1;
            }
            k += 1;
        }
        for x in pl[i..].iter().chain(&pr[j..]) { self.p[k] = *x; k += 1 }
        n
    }
    fn ordena(&mut self, left: usize, right: usize) -> integer {
        if left >= right { return 0 }
        // Los índices de Praat empiezan en 1: el punto medio se calcula con ellos.
        let mid = (left + right + 2) / 2 - 1;
        self.ordena(left, mid) + self.ordena(mid + 1, right) + self.mezcla(left, mid, right)
    }
}
pub fn getNumberOfInversions(p: &Permutation) -> integer {
    let mut bit = vec![0; p.p.len() + 1];
    let mut n = 0;
    for x in p.p.iter().rev() {
        let mut i = *x as usize;
        while i >= 1 { n += bit[i]; i &= i - 1 }
        let mut i = *x as usize;
        while i < bit.len() { bit[i] += 1; i += i & i.wrapping_neg() }
    }
    n
}
/// Parejas (menor, mayor) con los números de inversión `elegidas`, que tienen que venir en orden.
pub fn getSelectedInversions(p: &Permutation, elegidas: &[integer]) -> Vec<(integer, integer)> { getSelectedInversionsNotInOther(p, None, elegidas) }
pub fn getSelectedInversionsNotInOther(p: &Permutation, otherInverse: Option<&Permutation>, elegidas: &[integer]) -> Vec<(integer, integer)> {
    let mut c = Contador { p: (1..=p.numberOfElements).collect(), data: &p.p, otra: otherInverse.map(|o| &o.p[..]), pendientes: elegidas.len(), elegidas, ..Default::default() };
    c.ordena(0, p.p.len() - 1);
    c.salida
}
pub fn getInversions(p: &Permutation) -> Vec<(integer, integer)> { getSelectedInversions(p, &(1..=getNumberOfInversions(p)).collect::<Vec<_>>()) }
