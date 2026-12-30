// SPDX-License-Identifier: GPL-3.0-or-later
//! std::sort de libc++ 21 (la biblioteca con la que está hecho Praat.exe; algoritmo de __algorithm/sort.h, LLVM, Apache-2.0 con excepción LLVM):
//! no es estable, y el sitio de los elementos iguales depende de estos pasos. Sin las ramas para tipos aritméticos, donde da igual.

/// Ordena índices y después coloca los elementos.
pub fn std_sort<T>(a: &mut [T], menor: impl Fn(&T, &T) -> bool) {
    let mut p: Vec<usize> = (0..a.len()).collect();
    { let b = &*a; let n = b.len() as isize; Orden { m: &|x: usize, y: usize| menor(&b[x], &b[y]), a: &mut p }.introsort(0, n, 2 * (n.max(1) as u64).ilog2() as i32, true); }
    // p[i] es el sitio de origen del que va en i.
    for i in 0..p.len() { let mut j = p[i]; while j < i { j = p[j] } a.swap(i, j) }
}
struct Orden<'a> { m: &'a dyn Fn(usize, usize) -> bool, a: &'a mut Vec<usize> }
impl Orden<'_> {
    fn c(&self, i: isize, j: isize) -> bool { (self.m)(self.a[i as usize], self.a[j as usize]) }
    /// Comparación con un valor sacado de la lista.
    fn cv(&self, i: isize, v: usize) -> bool { (self.m)(self.a[i as usize], v) }
    fn vc(&self, v: usize, i: isize) -> bool { (self.m)(v, self.a[i as usize]) }
    fn s(&mut self, i: isize, j: isize) { self.a.swap(i as usize, j as usize) }
    fn pon(&mut self, i: isize, j: isize) { self.a[i as usize] = self.a[j as usize] }
    fn sort3(&mut self, x: isize, y: isize, z: isize) {
        if !self.c(y, x) { if !self.c(z, y) { return } self.s(y, z); if self.c(y, x) { self.s(x, y) } return }
        if self.c(z, y) { self.s(x, z); return }
        self.s(x, y); if self.c(z, y) { self.s(y, z) }
    }
    fn sort4(&mut self, x: [isize; 4]) { self.sort3(x[0], x[1], x[2]); for k in (0..3).rev() { if !self.c(x[k + 1], x[k]) { return } self.s(x[k], x[k + 1]) } }
    fn pocos(&mut self, f: isize, l: isize) -> bool {
        match l - f {
            0 | 1 => {}
            2 => if self.c(l - 1, f) { self.s(f, l - 1) },
            3 => self.sort3(f, f + 1, l - 1),
            4 => self.sort4([f, f + 1, f + 2, l - 1]),
            5 => { self.sort4([f, f + 1, f + 2, f + 3]); for k in (0..4).rev() { if !self.c(f + k + 1, f + k) { break } self.s(f + k, f + k + 1) } }
            _ => return false,
        }
        true
    }
    fn insercion(&mut self, f: isize, l: isize) {
        for i in f + 1..l { let v = self.a[i as usize]; let mut j = i; while j > f && self.vc(v, j - 1) { self.pon(j, j - 1); j -= 1 } self.a[j as usize] = v }
    }
    /// __insertion_sort_incomplete: lo deja a los ocho movimientos.
    fn incompleta(&mut self, f: isize, l: isize) -> bool {
        if self.pocos(f, l) { return true }
        self.sort3(f, f + 1, f + 2);
        let mut cuenta = 0;
        for i in f + 3..l {
            if self.c(i, i - 1) {
                let v = self.a[i as usize]; let mut j = i;
                loop { self.pon(j, j - 1); j -= 1; if j == f || !self.vc(v, j - 1) { break } }
                self.a[j as usize] = v; cuenta += 1;
                if cuenta == 8 { return i + 1 == l }
            }
        }
        true
    }
    fn iguales_a_la_izquierda(&mut self, b: isize, l: isize) -> isize {
        let v = self.a[b as usize]; let (mut i, mut j) = (b, l);
        if self.vc(v, l - 1) { loop { i += 1; if self.vc(v, i) { break } } } else { loop { i += 1; if i >= l || self.vc(v, i) { break } } }
        if i < j { loop { j -= 1; if !self.vc(v, j) { break } } }
        while i < j { self.s(i, j); loop { i += 1; if self.vc(v, i) { break } } loop { j -= 1; if !self.vc(v, j) { break } } }
        self.pon(b, i - 1); self.a[i as usize - 1] = v;
        i
    }
    fn iguales_a_la_derecha(&mut self, b: isize, l: isize) -> (isize, bool) {
        let v = self.a[b as usize]; let (mut i, mut j) = (b, l);
        loop { i += 1; if !self.cv(i, v) { break } }
        if i - 1 == b { while i < j { j -= 1; if self.cv(j, v) { break } } } else { loop { j -= 1; if self.cv(j, v) { break } } }
        let ya = i >= j;
        while i < j { self.s(i, j); loop { i += 1; if !self.cv(i, v) { break } } loop { j -= 1; if self.cv(j, v) { break } } }
        self.pon(b, i - 1); self.a[i as usize - 1] = v;
        (i - 1, ya)
    }
    fn hunde(&mut self, f: isize, n: isize, mut k: isize) {
        if n < 2 || (n - 2) / 2 < k { return }
        let v = self.a[(f + k) as usize]; let mut h = 2 * k + 1;
        if h + 1 < n && self.c(f + h, f + h + 1) { h += 1 }
        if self.cv(f + h, v) { return }
        loop {
            self.pon(f + k, f + h); k = h;
            if (n - 2) / 2 < h { break }
            h = 2 * h + 1; if h + 1 < n && self.c(f + h, f + h + 1) { h += 1 }
            if self.cv(f + h, v) { break }
        }
        self.a[(f + k) as usize] = v;
    }
    fn monticulo(&mut self, f: isize, l: isize) {
        let mut n = l - f;
        for k in (0..=(n - 2) / 2).rev() { self.hunde(f, n, k) }
        while n > 1 {
            let cima = self.a[f as usize]; let mut k = 0;
            loop { let mut h = 2 * k + 1; if h + 1 < n && self.c(f + h, f + h + 1) { h += 1 } self.pon(f + k, f + h); k = h; if k > (n - 2) / 2 { break } }
            let fin = f + n - 1;
            if f + k == fin { self.a[fin as usize] = cima } else {
                self.pon(f + k, fin); self.a[fin as usize] = cima;
                let v = self.a[(f + k) as usize]; while k > 0 && self.cv(f + (k - 1) / 2, v) { self.pon(f + k, f + (k - 1) / 2); k = (k - 1) / 2 } self.a[(f + k) as usize] = v;
            }
            n -= 1;
        }
    }
    fn introsort(&mut self, mut f: isize, mut l: isize, mut hondo: i32, mut primero: bool) {
        loop {
            let n = l - f;
            if self.pocos(f, l) { return }
            if n < 24 { return self.insercion(f, l) }
            if hondo == 0 { return self.monticulo(f, l) }
            hondo -= 1;
            let m = n / 2;
            if n > 128 { self.sort3(f, f + m, l - 1); self.sort3(f + 1, f + m - 1, l - 2); self.sort3(f + 2, f + m + 1, l - 3); self.sort3(f + m - 1, f + m, f + m + 1); self.s(f, f + m) } else { self.sort3(f + m, f, l - 1) }
            if !primero && !self.c(f - 1, f) { f = self.iguales_a_la_izquierda(f, l); continue }
            let (i, ya) = self.iguales_a_la_derecha(f, l);
            if ya {
                let izq = self.incompleta(f, i);
                if self.incompleta(i + 1, l) { if izq { return } l = i; continue }
                if izq { f = i + 1; continue }
            }
            self.introsort(f, i, hondo, primero);
            primero = false; f = i + 1;
        }
    }
}
#[test]
fn ordena() {
    let mut x = 7u32;
    for n in 0..400 {
        for k in [3, 50, 100000] {
            let mut v: Vec<(u32, usize)> = (0..n).map(|i| { x = x.wrapping_mul(1103515245).wrapping_add(12345); ((x >> 8) % k, i) }).collect();
            let mut w = v.clone(); std_sort(&mut v, |a, b| a.0 < b.0);
            assert!(v.windows(2).all(|p| p[0].0 <= p[1].0)); v.sort(); w.sort(); assert_eq!(v, w);
        }
    }
    let mut v: Vec<usize> = (0..999).map(|i| i * 7919 % 1000).collect(); let mut p: Vec<usize> = (0..999).collect(); let b = v.clone();
    Orden { m: &|x, y| b[x] < b[y], a: &mut p }.monticulo(0, 999); assert!(p.windows(2).all(|q| b[q[0]] <= b[q[1]])); std_sort(&mut v, |a, b| a < b); assert!(v.is_sorted());
}
