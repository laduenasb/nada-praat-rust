// SPDX-License-Identifier: GPL-3.0-or-later
//! sys/Graphics_grey.cpp. Copyright (C) 1992-2005,2011,2015-2020 Paul Boersma. Contornos rellenos de gris.
//! Las variables estáticas de C++ van en `Grises`; las filas y columnas cuentan desde 1.
#![allow(non_snake_case, non_upper_case_globals)]
use crate::{comun::*, Point};
const MAXGREYSIDE: i64 = 1000;
struct EdgeContour { begin: i64, end: i64, lowerGrey: i64, upperGrey: i64, p: Vec<Point> }
struct ClosedContour { grey: i64, drawn: bool, xmin: f64, xmax: f64, ymin: f64, ymax: f64, x: Vec<f64>, y: Vec<f64> }
#[derive(Clone, Copy)]
struct EdgePoint { ori: i64, iContour: i64, start: bool, usedAsEntry: bool, grey: i64, val: f64 }
struct Grises<'a> {
    z: &'a [&'a [f64]], row1: i64, row2: i64, col1: i64, col2: i64, border: f64, iBorder: i64, numberOfBorders: i64,
    right: Vec<bool>, below: Vec<bool>, ancho: i64, dx: f64, dy: f64, xoff: f64, yoff: f64, p: Vec<Point>,
    abiertos: Vec<EdgeContour>, cerrados: Vec<ClosedContour>,
}
impl Grises<'_> {
    fn d(&self, r: i64, c: i64) -> f64 { self.z[u(r)][u(c)] }
    fn k(&self, r: i64, c: i64) -> usize { ((r - self.row1) * self.ancho + c - self.col1) as usize }
    fn arista(r: i64, c: i64, ori: i64) -> (i64, i64, i64) { match ori { 3 => (r + 1, c, 1), 2 => (r, c + 1, 4), _ => (r, c, ori) } }
    fn empty(&self, r: i64, c: i64, ori: i64) -> bool {
        let (r, c, ori) = Self::arista(r, c, ori); let b = self.border;
        if ori == 1 { ((self.d(r, c) < b) != (self.d(r, c + 1) < b)) && !self.right[self.k(r, c)] } else { ((self.d(r, c) < b) != (self.d(r + 1, c) < b)) && !self.below[self.k(r, c)] }
    }
    fn note(&mut self, r: i64, c: i64, ori: i64) {
        let (r, c, ori) = Self::arista(r, c, ori); let (k, b) = (self.k(r, c), self.border);
        assert!((self.p.len() as i64) < 2 * MAXGREYSIDE * (MAXGREYSIDE - 1) + 2);
        self.p.push(if ori == 1 {
            self.right[k] = true;
            [fma(c as f64 + (b - self.d(r, c)) / (self.d(r, c + 1) - self.d(r, c)), self.dx, self.xoff), fma(r as f64, self.dy, self.yoff)]
        } else {
            self.below[k] = true;
            [fma(c as f64, self.dx, self.xoff), fma(r as f64 + (b - self.d(r, c)) / (self.d(r + 1, c) - self.d(r, c)), self.dy, self.yoff)]
        });
    }
    /// Se prefieren los contornos perpendiculares a x == y.
    fn sigue(&self, r: i64, c: i64, mut ori: i64) -> i64 {
        let clockwise = ori & 1 == 0;
        loop { ori = (if clockwise { ori } else { ori + 2 }) % 4 + 1; if self.empty(r, c, ori) { return ori } }
    }
    fn pasa(r: &mut i64, c: &mut i64, ori: &mut i64) { match *ori { 1 => *r -= 1, 2 => *c += 1, 3 => *r += 1, _ => *c -= 1 } *ori = (*ori + 1) % 4 + 1; }
    fn makeEdgeContour(&mut self, row0: i64, col0: i64, ori0: i64) {
        self.p.clear(); let (mut row, mut col, mut ori) = (row0, col0, ori0);
        self.note(row0, col0, ori0);
        loop {
            ori = self.sigue(row, col, ori);
            let edge = match ori { 1 => row == self.row1, 2 => col == self.col2 - 1, 3 => row == self.row2 - 1, _ => col == self.col1 };
            if !edge { Self::pasa(&mut row, &mut col, &mut ori); }
            self.note(row, col, ori);
            if edge { break }
        }
        let (r, c) = (row0, col0);
        let up = match ori0 { 1 => self.d(r, c + 1) > self.d(r, c), 2 => self.d(r + 1, c + 1) > self.d(r, c + 1), 3 => self.d(r + 1, c) > self.d(r + 1, c + 1), _ => self.d(r, c) > self.d(r + 1, c) };
        let i = self.iBorder; let (lowerGrey, upperGrey) = if up { (i, i + 1) } else { (i + 1, i) };
        self.abiertos.push(EdgeContour { begin: ori0, end: ori, lowerGrey, upperGrey, p: self.p.clone() });
    }
    fn makeClosedContour(&mut self, row0: i64, col0: i64, ori0: i64) {
        self.p.clear(); let (mut row, mut col, mut ori) = (row0, col0, ori0);
        loop {
            ori = self.sigue(row, col, ori); Self::pasa(&mut row, &mut col, &mut ori);
            self.note(row, col, ori);
            if row == row0 && col == col0 && ori == ori0 { break }
        }
        // Un punto un poco dentro o fuera del contorno, y si está por encima o por debajo.
        let [mut x1, mut y1] = *self.p.last().unwrap(); let (dx, dy) = (self.dx, self.dy);
        let (r, c, ori) = Self::arista(row, col, ori);
        let mut up = if ori == 1 {
            x1 += (if x1 > fma(c as f64 + 0.5, dx, self.xoff) { -0.01 } else { 0.01 }) * dx;
            fma((x1 - self.xoff) / dx - c as f64, self.d(r, c + 1) - self.d(r, c), self.d(r, c)) > self.border
        } else {
            y1 += (if y1 > fma(r as f64 + 0.5, dy, self.yoff) { -0.01 } else { 0.01 }) * dy;
            fma((y1 - self.yoff) / dy - r as f64, self.d(r + 1, c) - self.d(r, c), self.d(r, c)) > self.border
        };
        let (x, y): (Vec<f64>, Vec<f64>) = self.p.iter().map(|q| (q[0], q[1])).unzip();
        if NUMrotationsPointInPolygon(x1, y1, &x, &y) == 0 { up = !up }
        let ext = |v: &[f64]| v.iter().fold((1e308, -1e308), |(a, b), &x| (if x < a { x } else { a }, if x > b { x } else { b }));
        let ((xmin, xmax), (ymin, ymax)) = (ext(&x), ext(&y));
        self.cerrados.push(ClosedContour { grey: if up { self.iBorder + 1 } else { self.iBorder }, drawn: false, xmin, xmax, ymin, ymax, x, y });
    }
    /// igrey entre 1 y numberOfBorders + 1.
    fn fillGrey(&self, g: &mut Graphics, x: &[f64], y: &[f64], igrey: i64) -> Res { g.Graphics_setGrey(1.0 - (igrey as f64 - 1.0) / self.numberOfBorders as f64); g.Graphics_fillArea(x.len(), x, y) }
    fn smallGrey(&mut self, g: &mut Graphics, borders: &[f64]) -> Res {
        let (row1, row2, col1, col2) = (self.row1, self.row2, self.col1, self.col2);
        self.abiertos.clear(); self.cerrados.clear();
        for ib in 1..=self.numberOfBorders {
            self.iBorder = ib; self.border = borders[u(ib)]; self.right.fill(false); self.below.fill(false);
            for c in col1..col2 { if self.empty(row1, c, 1) { self.makeEdgeContour(row1, c, 1) } }
            for r in row1..row2 { if self.empty(r, col2 - 1, 2) { self.makeEdgeContour(r, col2 - 1, 2) } }
            for c in (col1..col2).rev() { if self.empty(row2 - 1, c, 3) { self.makeEdgeContour(row2 - 1, c, 3) } }
            for r in (row1..row2).rev() { if self.empty(r, col1, 4) { self.makeEdgeContour(r, col1, 4) } }
            for r in row1 + 1..row2 { for c in col1..col2 { if self.empty(r, c, 1) { self.makeClosedContour(r, c, 1) } } }
            for c in col1 + 1..col2 { for r in row1..row2 { if self.empty(r, c, 4) { self.makeClosedContour(r, c, 4) } } }
        }
        // Todos los puntos del borde: las cuatro esquinas y los extremos de los contornos abiertos.
        let mut e: Vec<EdgePoint> = (1..=4).map(|ori| EdgePoint { ori, val: 0.0, iContour: 0, start: false, usedAsEntry: false, grey: -1 }).collect();
        let val = |ori: i64, q: Point| match ori {
            1 => fma(-(col1 as f64), self.dx, q[0] - self.xoff), 2 => fma(-(row1 as f64), self.dy, q[1] - self.yoff),
            3 => fma(col2 as f64, self.dx, self.xoff) - q[0], _ => fma(row2 as f64, self.dy, self.yoff) - q[1] };
        for (i, c) in self.abiertos.iter().enumerate() {
            let iContour = i as i64 + 1;
            // En C++ el segundo punto de un contorno cae en i + i + 4: uno detrás del primero.
            e.push(EdgePoint { ori: c.begin, val: val(c.begin, c.p[0]), iContour, start: true, usedAsEntry: false, grey: c.lowerGrey });
            e.push(EdgePoint { ori: c.end, val: val(c.end, *c.p.last().unwrap()), iContour, start: false, usedAsEntry: false, grey: c.upperGrey });
        }
        let n = e.len();
        for i in 0..n - 1 {
            let mut m = i;
            for j in i + 1..n { if e[j].ori < e[m].ori || e[j].ori == e[m].ori && e[j].val < e[m].val { m = j } }
            e.swap(i, m);
        }
        let esquina = |ori: i64| -> Point { let (c, r) = match ori { 1 => (col1, row1), 2 => (col2, row1), 3 => (col2, row2), _ => (col1, row2) }; [fma(c as f64, self.dx, self.xoff), fma(r as f64, self.dy, self.yoff)] };
        for edge0 in 0..n {
            if e[edge0].grey == -1 || e[edge0].usedAsEntry { continue }
            let (mut x, mut y) = (vec![], vec![]); let mut edge1 = edge0; let mut darkness;
            loop {
                let q = e[edge1]; darkness = q.grey; e[edge1].usedAsEntry = true;
                let c = &self.abiertos[u(q.iContour)];
                if q.start {
                    for w in &c.p { x.push(w[0]); y.push(w[1]) }
                    for i in edge1 + 1..n { if e[i].iContour == q.iContour { edge1 = i } }
                } else {
                    for w in c.p.iter().rev() { x.push(w[0]); y.push(w[1]) }
                    for i in 0..edge1 { if e[i].iContour == q.iContour { edge1 = i } }
                }
                edge1 = (edge1 + 1) % n;
                while e[edge1].grey == -1 { let w = esquina(e[edge1].ori); x.push(w[0]); y.push(w[1]); edge1 = (edge1 + 1) % n; }
                if edge1 == edge0 { break }
            }
            self.fillGrey(g, &x, &y, darkness)?;
        }
        if self.abiertos.is_empty() {
            let i = borders[..self.numberOfBorders as usize].iter().take_while(|&&b| b < self.d(row1, col1)).count() as i64 + 1;
            let q: Vec<Point> = (1..=4).map(esquina).collect();
            self.fillGrey(g, &[q[0][0], q[1][0], q[2][0], q[3][0]], &[q[0][1], q[1][1], q[2][1], q[3][1]], i)?;
        }
        // Los contornos cerrados que no están dentro de otro se rellenan antes.
        loop {
            let mut found = false;
            for i in 0..self.cerrados.len() {
                let a = &self.cerrados[i]; if a.drawn { continue }
                let enclosed = self.cerrados.iter().enumerate().any(|(j, b)| !b.drawn && j != i && a.xmin > b.xmin && a.xmax < b.xmax && a.ymin > b.ymin && a.ymax < b.ymax && NUMrotationsPointInPolygon(a.x[0], a.y[0], &b.x, &b.y) != 0);
                if !enclosed { found = true; self.fillGrey(g, &a.x, &a.y, a.grey)?; self.cerrados[i].drawn = true; }
            }
            if !found { break }
        }
        g.Graphics_setGrey(0.0); Ok(())
    }
}
impl Graphics {
    /// Graphics_grey (g, z, x1, x2, y1, y2, numberOfBorders, borders)
    pub fn Graphics_grey(&mut self, z: &[&[f64]], x1WC: f64, x2WC: f64, y1WC: f64, y2WC: f64, numberOfBorders: i64, borders: &[f64]) -> Res {
        let (nrow, ncol) = (z.len() as i64, z.first().map_or(0, |f| f.len()) as i64);
        if nrow <= 1 || ncol <= 1 { return Ok(()) }
        let (dx, dy) = ((x2WC - x1WC) / (ncol - 1) as f64, (y2WC - y1WC) / (nrow - 1) as f64);
        let mut row1 = 1;
        while row1 < nrow {
            let row2 = min(row1 + MAXGREYSIDE - 1, nrow); let mut col1 = 1;
            while col1 < ncol {
                let col2 = min(col1 + MAXGREYSIDE - 1, ncol); let ancho = col2 - col1 + 1; let n = (ancho * (row2 - row1 + 1)) as usize;
                Grises { z, row1, row2, col1, col2, border: 0.0, iBorder: 0, numberOfBorders, right: vec![false; n], below: vec![false; n], ancho, dx, dy, xoff: x1WC - dx, yoff: y1WC - dy, p: vec![], abiertos: vec![], cerrados: vec![] }.smallGrey(self, borders)?;
                col1 += MAXGREYSIDE - 1;
            }
            row1 += MAXGREYSIDE - 1;
        }
        Ok(())
    }
}
