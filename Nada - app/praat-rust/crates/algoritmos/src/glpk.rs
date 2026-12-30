// SPDX-License-Identifier: GPL-3.0-or-later
//! external/glpk (GLPK, Andrew Makhorin 2000-2010; GPL-3.0-or-later): solo lo que usa NUMlinprog, el simplex primal con las opciones de fábrica
//! (glpapi01, glpapi06, glpapi12, glpluf, glpfhv, glpbfd y glpspx01). Mismo orden de operaciones que en C. Sin mensajes ni límites.
//! En LUF, las filas de V son los vectores 1..n y las columnas los n+1..n+n, como en su lista `sv_prev`/`sv_next`.
use crate::comun::fma;

pub const GLP_FR: u8 = 1; pub const GLP_LO: u8 = 2; pub const GLP_UP: u8 = 3; pub const GLP_DB: u8 = 4; pub const GLP_FX: u8 = 5;
const GLP_BS: u8 = 1; const GLP_NL: u8 = 2; const GLP_NU: u8 = 3; const GLP_NF: u8 = 4; const GLP_NS: u8 = 5;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estado { UNDEF, FEAS, INFEAS, NOFEAS, OPT, UNBND }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fallo { EBADB, ESING, ECOND, EBOUND, EFAIL }

const tol_bnd: f64 = 1e-7; const tol_dj: f64 = 1e-7; const tol_piv: f64 = 1e-10;

// ---------- glpluf.c
#[derive(Default)]
struct LUF {
    n: usize, valid: bool,
    fr_ptr: Vec<usize>, fr_len: Vec<usize>, fc_ptr: Vec<usize>, fc_len: Vec<usize>,
    v_ptr: Vec<usize>, v_len: Vec<usize>, v_cap: Vec<usize>, vr_piv: Vec<f64>,
    pp_row: Vec<usize>, pp_col: Vec<usize>, qq_row: Vec<usize>, qq_col: Vec<usize>,
    sv_size: usize, sv_beg: usize, sv_end: usize, sv_ind: Vec<usize>, sv_val: Vec<f64>,
    sv_head: usize, sv_tail: usize, sv_prev: Vec<usize>, sv_next: Vec<usize>,
    vr_max: Vec<f64>, rs_head: Vec<usize>, rs_prev: Vec<usize>, rs_next: Vec<usize>, cs_head: Vec<usize>, cs_prev: Vec<usize>, cs_next: Vec<usize>,
    flag: Vec<bool>, work: Vec<f64>, new_sva: usize, nnz_a: usize, nnz_f: usize, nnz_v: usize, max_a: f64, big_v: f64,
}
const piv_tol: f64 = 0.10; const piv_lim: usize = 4; const eps_tol: f64 = 1e-15; const max_gro: f64 = 1e+10; const upd_tol: f64 = 1e-6; const hh_max: usize = 100;

fn quita(cabeza: &mut usize, prev: &mut [usize], next: &mut [usize], i: usize) {
    if prev[i] == 0 { *cabeza = next[i] } else { next[prev[i]] = next[i] }
    if next[i] != 0 { prev[next[i]] = prev[i] }
}
fn pon(cabeza: &mut usize, prev: &mut [usize], next: &mut [usize], i: usize) {
    prev[i] = 0;
    next[i] = *cabeza;
    if next[i] != 0 { prev[next[i]] = i }
    *cabeza = i;
}
impl LUF {
    fn mueve(&mut self, k: usize, a: usize) {
        let r = self.v_ptr[k]..self.v_ptr[k] + self.v_len[k];
        self.sv_ind.copy_within(r.clone(), a);
        self.sv_val.copy_within(r, a);
        self.v_ptr[k] = a;
    }
    fn donde(&self, k: usize, x: usize) -> usize {
        let mut p = self.v_ptr[k];
        while self.sv_ind[p] != x { p += 1 }
        assert!(p < self.v_ptr[k] + self.v_len[k]);
        p
    }
    fn luf_defrag_sva(&mut self) {
        let mut beg = 1;
        let mut k = self.sv_head;
        while k != 0 && self.v_ptr[k] == beg {
            self.v_cap[k] = self.v_len[k];
            beg += self.v_cap[k];
            k = self.sv_next[k];
        }
        while k != 0 {
            self.mueve(k, beg);
            self.v_cap[k] = self.v_len[k];
            beg += self.v_cap[k];
            k = self.sv_next[k];
        }
        self.sv_beg = beg;
    }
    /// luf_enlarge_row (k <= n) y luf_enlarge_col (k = n + j); devuelve true si no cabe.
    fn luf_enlarge(&mut self, k: usize, cap: usize) -> bool {
        assert!(self.v_cap[k] < cap);
        if self.sv_end - self.sv_beg < cap {
            self.luf_defrag_sva();
            if self.sv_end - self.sv_beg < cap { return true }
        }
        let cur = self.v_cap[k];
        self.mueve(k, self.sv_beg);
        self.v_cap[k] = cap;
        self.sv_beg += cap;
        if self.sv_prev[k] != 0 { let kk = self.sv_prev[k]; self.v_cap[kk] += cur }
        self.saca(k);
        self.sv_prev[k] = self.sv_tail;
        self.sv_next[k] = 0;
        if self.sv_prev[k] == 0 { self.sv_head = k } else { let kk = self.sv_prev[k]; self.sv_next[kk] = k }
        self.sv_tail = k;
        false
    }
    fn saca(&mut self, k: usize) {
        let (a, b) = (self.sv_prev[k], self.sv_next[k]);
        if a == 0 { self.sv_head = b } else { self.sv_next[a] = b }
        if b == 0 { self.sv_tail = a } else { self.sv_prev[b] = a }
    }
    fn reallocate(&mut self, n: usize) {
        self.n = n;
        if self.vr_piv.len() > n { return }
        let c = n + 1;
        for v in [&mut self.fr_ptr, &mut self.fr_len, &mut self.fc_ptr, &mut self.fc_len, &mut self.pp_row, &mut self.pp_col, &mut self.qq_row, &mut self.qq_col,
            &mut self.rs_head, &mut self.rs_prev, &mut self.rs_next, &mut self.cs_head, &mut self.cs_prev, &mut self.cs_next] { *v = vec![0; c] }
        for v in [&mut self.v_ptr, &mut self.v_len, &mut self.v_cap, &mut self.sv_prev, &mut self.sv_next] { *v = vec![0; c + n] }
        for v in [&mut self.vr_piv, &mut self.vr_max, &mut self.work] { *v = vec![0.0; c] }
        self.flag = vec![false; c];
    }
    fn initialize(&mut self, col: &dyn Fn(usize) -> Vec<(usize, f64)>) -> bool {
        let n = self.n;
        let (mut beg, end) = (1, self.sv_size + 1);
        for j in 1..=n { self.fc_ptr[j] = end; self.fc_len[j] = 0; self.v_len[j] = 0; self.v_cap[j] = 0 }
        let (mut nnz, mut big) = (0, 0.0);
        for j in 1..=n {
            let c = col(j);
            if end - beg < c.len() { return true }
            self.v_ptr[n + j] = beg;
            self.v_len[n + j] = c.len();
            self.v_cap[n + j] = c.len();
            nnz += c.len();
            for (i, val) in c {
                assert!(val != 0.0);
                self.sv_ind[beg] = i;
                self.sv_val[beg] = val;
                beg += 1;
                if big < val.abs() { big = val.abs() }
                self.v_cap[i] += 1;
            }
        }
        for i in 1..=n {
            if end - beg < self.v_cap[i] { return true }
            self.v_ptr[i] = beg;
            beg += self.v_cap[i];
        }
        for j in 1..=n {
            for k in self.v_ptr[n + j]..self.v_ptr[n + j] + self.v_len[n + j] {
                let i = self.sv_ind[k];
                let p = self.v_ptr[i] + self.v_len[i];
                self.sv_ind[p] = j;
                self.sv_val[p] = self.sv_val[k];
                self.v_len[i] += 1;
            }
        }
        for k in 1..=n { self.pp_row[k] = k; self.pp_col[k] = k; self.qq_row[k] = k; self.qq_col[k] = k }
        self.sv_beg = beg;
        self.sv_end = end;
        self.sv_head = n + 1;
        self.sv_tail = n;
        for i in 1..=n { self.sv_prev[i] = i - 1; self.sv_next[i] = i + 1 }
        self.sv_prev[1] = n + n;
        self.sv_next[n] = 0;
        for j in 1..=n { self.sv_prev[n + j] = n + j - 1; self.sv_next[n + j] = n + j + 1 }
        self.sv_prev[n + 1] = 0;
        self.sv_next[n + n] = 1;
        for k in 1..=n { self.flag[k] = false; self.work[k] = 0.0; self.vr_max[k] = -1.0 }
        self.nnz_a = nnz;
        self.nnz_f = 0;
        self.nnz_v = nnz;
        self.max_a = big;
        self.big_v = big;
        self.rs_head.fill(0);
        self.cs_head.fill(0);
        for i in 1..=n { pon(&mut self.rs_head[self.v_len[i]], &mut self.rs_prev, &mut self.rs_next, i) }
        for j in 1..=n { pon(&mut self.cs_head[self.v_len[n + j]], &mut self.cs_prev, &mut self.cs_next, j) }
        false
    }
    fn mayor(&mut self, i: usize) -> f64 {
        if self.vr_max[i] < 0.0 {
            let mut big = self.vr_max[i];
            for p in self.v_ptr[i]..self.v_ptr[i] + self.v_len[i] { if big < self.sv_val[p].abs() { big = self.sv_val[p].abs() } }
            self.vr_max[i] = big;
        }
        self.vr_max[i]
    }
    fn find_pivot(&mut self) -> (usize, usize) {
        let n = self.n;
        let j = self.cs_head[1];
        if j != 0 { assert!(self.v_len[n + j] == 1); return (self.sv_ind[self.v_ptr[n + j]], j) }
        let i = self.rs_head[1];
        if i != 0 { assert!(self.v_len[i] == 1); return (i, self.sv_ind[self.v_ptr[i]]) }
        let (mut p, mut q, mut best, mut ncand) = (0, 0, f64::MAX, 0);
        for len in 2..=n {
            let mut j = self.cs_head[len];
            while j != 0 {
                let next_j = self.cs_next[j];
                let (mut min_p, mut min_len) = (0, usize::MAX);
                for jp in self.v_ptr[n + j]..self.v_ptr[n + j] + self.v_len[n + j] {
                    let i = self.sv_ind[jp];
                    if self.v_len[i] >= min_len { continue }
                    let big = self.mayor(i);
                    let temp = self.sv_val[self.donde(i, j)].abs();
                    if temp < piv_tol * big { continue }
                    min_p = i;
                    min_len = self.v_len[i];
                    if min_len <= len { return (min_p, j) }
                }
                if min_p != 0 {
                    ncand += 1;
                    let cost = (min_len - 1) as f64 * (len - 1) as f64;
                    if cost < best { p = min_p; q = j; best = cost }
                    if ncand == piv_lim { return (p, q) }
                } else { // Suhl
                    quita(&mut self.cs_head[len], &mut self.cs_prev, &mut self.cs_next, j);
                    self.cs_prev[j] = j;
                    self.cs_next[j] = j;
                }
                j = next_j;
            }
            let mut i = self.rs_head[len];
            while i != 0 {
                let big = self.mayor(i);
                let (mut min_q, mut min_len) = (0, usize::MAX);
                for ip in self.v_ptr[i]..self.v_ptr[i] + self.v_len[i] {
                    let j = self.sv_ind[ip];
                    if self.v_len[n + j] >= min_len { continue }
                    if self.sv_val[ip].abs() < piv_tol * big { continue }
                    min_q = j;
                    min_len = self.v_len[n + j];
                    if min_len <= len { return (i, min_q) }
                }
                assert!(min_q != 0);
                ncand += 1;
                let cost = (len - 1) as f64 * (min_len - 1) as f64;
                if cost < best { p = i; q = min_q; best = cost }
                if ncand == piv_lim { return (p, q) }
                i = self.rs_next[i];
            }
        }
        (p, q)
    }
    fn borra(&mut self, k: usize, p: usize, con_valor: bool) {
        let fin = self.v_ptr[k] + self.v_len[k] - 1;
        self.sv_ind[p] = self.sv_ind[fin];
        if con_valor { self.sv_val[p] = self.sv_val[fin] }
        self.v_len[k] -= 1;
    }
    fn eliminate(&mut self, p: usize, q: usize) -> bool {
        let n = self.n;
        quita(&mut self.rs_head[self.v_len[p]], &mut self.rs_prev, &mut self.rs_next, p);
        quita(&mut self.cs_head[self.v_len[n + q]], &mut self.cs_prev, &mut self.cs_next, q);
        let pp = self.donde(p, q);
        let vpq = self.sv_val[pp];
        self.vr_piv[p] = vpq;
        self.borra(p, pp, true);
        let qp = self.donde(n + q, p);
        self.borra(n + q, qp, false);
        for pp in self.v_ptr[p]..self.v_ptr[p] + self.v_len[p] {
            let j = self.sv_ind[pp];
            self.flag[j] = true;
            self.work[j] = self.sv_val[pp];
            quita(&mut self.cs_head[self.v_len[n + j]], &mut self.cs_prev, &mut self.cs_next, j);
            let jp = self.donde(n + j, p);
            self.borra(n + j, jp, false);
        }
        let mut ndx = Vec::new();
        while self.v_len[n + q] > 0 {
            let qb = self.v_ptr[n + q];
            let i = self.sv_ind[qb];
            quita(&mut self.rs_head[self.v_len[i]], &mut self.rs_prev, &mut self.rs_next, i);
            let ip = self.donde(i, q);
            let fip = self.sv_val[ip] / vpq;
            self.borra(i, ip, true);
            self.borra(n + q, qb, false);
            let mut fill = self.v_len[p];
            let mut ip = self.v_ptr[i];
            while ip < self.v_ptr[i] + self.v_len[i] {
                let j = self.sv_ind[ip];
                if self.flag[j] {
                    self.sv_val[ip] = fma(-fip, self.work[j], self.sv_val[ip]);
                    let temp = self.sv_val[ip].abs();
                    self.flag[j] = false;
                    fill -= 1;
                    if temp == 0.0 || temp < eps_tol {
                        self.borra(i, ip, true);
                        let jp = self.donde(n + j, i);
                        self.borra(n + j, jp, false);
                        continue;
                    } else if self.big_v < temp { self.big_v = temp }
                }
                ip += 1;
            }
            if self.v_len[i] + fill > self.v_cap[i] && self.luf_enlarge(i, self.v_len[i] + fill) { return true }
            ndx.clear();
            for pp in self.v_ptr[p]..self.v_ptr[p] + self.v_len[p] {
                let j = self.sv_ind[pp];
                if self.flag[j] {
                    let val = -fip * self.work[j];
                    let temp = val.abs();
                    if !(temp == 0.0 || temp < eps_tol) {
                        let ip = self.v_ptr[i] + self.v_len[i];
                        self.sv_ind[ip] = j;
                        self.sv_val[ip] = val;
                        self.v_len[i] += 1;
                        ndx.push(j);
                        if self.big_v < temp { self.big_v = temp }
                    }
                } else { self.flag[j] = true }
            }
            for &j in &ndx {
                if self.v_len[n + j] + 1 > self.v_cap[n + j] && self.luf_enlarge(n + j, self.v_len[n + j] + 10) { return true }
                let jp = self.v_ptr[n + j] + self.v_len[n + j];
                self.sv_ind[jp] = i;
                self.v_len[n + j] += 1;
            }
            pon(&mut self.rs_head[self.v_len[i]], &mut self.rs_prev, &mut self.rs_next, i);
            self.vr_max[i] = -1.0;
            if self.sv_end - self.sv_beg < 1 {
                self.luf_defrag_sva();
                if self.sv_end - self.sv_beg < 1 { return true }
            }
            self.sv_end -= 1;
            self.sv_ind[self.sv_end] = i;
            self.sv_val[self.sv_end] = fip;
            self.fc_len[p] += 1;
        }
        self.v_cap[n + q] = 0;
        self.saca(n + q);
        self.fc_ptr[p] = self.sv_end;
        for pp in self.v_ptr[p]..self.v_ptr[p] + self.v_len[p] {
            let j = self.sv_ind[pp];
            self.flag[j] = false;
            self.work[j] = 0.0;
            if !(self.v_len[n + j] != 1 && self.cs_prev[j] == j && self.cs_next[j] == j) {
                pon(&mut self.cs_head[self.v_len[n + j]], &mut self.cs_prev, &mut self.cs_next, j);
            }
        }
        false
    }
    fn build_v_cols(&mut self) -> bool {
        let n = self.n;
        let mut nnz = 0;
        for i in 1..=n {
            for ip in self.v_ptr[i]..self.v_ptr[i] + self.v_len[i] { self.v_cap[n + self.sv_ind[ip]] += 1 }
            nnz += self.v_len[i];
        }
        self.nnz_v = nnz;
        if self.sv_end - self.sv_beg < nnz { return true }
        for j in n + 1..=n + n { self.v_ptr[j] = self.sv_beg; self.sv_beg += self.v_cap[j] }
        for i in 1..=n {
            for ip in self.v_ptr[i]..self.v_ptr[i] + self.v_len[i] {
                let j = n + self.sv_ind[ip];
                let jp = self.v_ptr[j] + self.v_len[j];
                self.sv_ind[jp] = i;
                self.sv_val[jp] = self.sv_val[ip];
                self.v_len[j] += 1;
            }
        }
        for k in n + 1..=n + n { self.sv_prev[k] = k - 1; if k < n + n { self.sv_next[k] = k + 1 } }
        self.sv_prev[n + 1] = self.sv_tail;
        self.sv_next[self.sv_tail] = n + 1;
        self.sv_next[n + n] = 0;
        self.sv_tail = n + n;
        false
    }
    fn build_f_rows(&mut self) -> bool {
        let n = self.n;
        self.fr_len.fill(0);
        let mut nnz = 0;
        for j in 1..=n {
            for jp in self.fc_ptr[j]..self.fc_ptr[j] + self.fc_len[j] { self.fr_len[self.sv_ind[jp]] += 1 }
            nnz += self.fc_len[j];
        }
        self.nnz_f = nnz;
        if self.sv_end - self.sv_beg < nnz { return true }
        for i in 1..=n { self.fr_ptr[i] = self.sv_end; self.sv_end -= self.fr_len[i] }
        for j in 1..=n {
            for jp in self.fc_ptr[j]..self.fc_ptr[j] + self.fc_len[j] {
                let i = self.sv_ind[jp];
                self.fr_ptr[i] -= 1;
                let p = self.fr_ptr[i];
                self.sv_ind[p] = j;
                self.sv_val[p] = self.sv_val[jp];
            }
        }
        false
    }
    fn luf_factorize(&mut self, n: usize, col: &dyn Fn(usize) -> Vec<(usize, f64)>) -> Result<(), Fallo> {
        self.valid = false;
        self.reallocate(n);
        if self.sv_size == 0 && self.new_sva == 0 { self.new_sva = 5 * (n + 10) }
        'more: loop {
            if self.new_sva > 0 {
                self.sv_size = self.new_sva;
                self.sv_ind = vec![0; 1 + self.sv_size];
                self.sv_val = vec![0.0; 1 + self.sv_size];
                self.new_sva = 0;
            }
            if self.initialize(col) { self.new_sva = 2 * self.sv_size; continue 'more }
            for k in 1..=n {
                let (p, q) = self.find_pivot();
                if p == 0 { return Err(Fallo::ESING) }
                let (i, j) = (self.pp_col[p], self.qq_row[q]);
                let t = self.pp_row[k];
                self.pp_row[i] = t;
                self.pp_col[t] = i;
                self.pp_row[k] = p;
                self.pp_col[p] = k;
                let t = self.qq_col[k];
                self.qq_col[j] = t;
                self.qq_row[t] = j;
                self.qq_col[k] = q;
                self.qq_row[q] = k;
                if self.eliminate(p, q) { self.new_sva = 2 * self.sv_size; continue 'more }
                if self.big_v > max_gro * self.max_a { return Err(Fallo::ECOND) }
            }
            self.luf_defrag_sva();
            if self.build_v_cols() || self.build_f_rows() { self.new_sva = 2 * self.sv_size; continue 'more }
            break;
        }
        self.valid = true;
        let t = 3 * (n + self.nnz_v) + 2 * self.nnz_f;
        if self.sv_size < t {
            self.new_sva = self.sv_size;
            while self.new_sva < t { self.new_sva += self.new_sva }
        }
        Ok(())
    }
    fn luf_f_solve(&self, pp_row: &[usize], tr: bool, x: &mut [f64]) {
        let n = self.n;
        let mut paso = |k: usize, ptr: &[usize], len: &[usize]| {
            let xk = x[k];
            if xk != 0.0 { for p in ptr[k]..ptr[k] + len[k] { let i = self.sv_ind[p]; x[i] = fma(-self.sv_val[p], xk, x[i]) } }
        };
        if !tr { for j in 1..=n { paso(pp_row[j], &self.fc_ptr, &self.fc_len) } }
        else { for i in (1..=n).rev() { paso(pp_row[i], &self.fr_ptr, &self.fr_len) } }
    }
    fn luf_v_solve(&self, tr: bool, x: &mut [f64]) {
        let n = self.n;
        let mut b = x.to_vec();
        x[1..=n].fill(0.0);
        let mut paso = |de: usize, a: usize, i: usize, v: usize| {
            let mut temp = b[de];
            if temp != 0.0 {
                temp /= self.vr_piv[i];
                x[a] = temp;
                for p in self.v_ptr[v]..self.v_ptr[v] + self.v_len[v] { let r = self.sv_ind[p]; b[r] = fma(-self.sv_val[p], temp, b[r]) }
            }
        };
        if !tr { for k in (1..=n).rev() { let (i, j) = (self.pp_row[k], self.qq_col[k]); paso(i, j, i, n + j) } }
        else { for k in 1..=n { let (i, j) = (self.pp_row[k], self.qq_col[k]); paso(j, i, i, i) } }
    }
}

// ---------- glpfhv.c y glpbfd.c
#[derive(Default)]
struct FHV { valid: bool, luf: LUF, hh_ind: Vec<usize>, hh_ptr: Vec<usize>, hh_len: Vec<usize>, p0_row: Vec<usize> }
impl FHV {
    fn fhv_factorize(&mut self, m: usize, col: &dyn Fn(usize) -> Vec<(usize, f64)>) -> Result<(), Fallo> {
        self.valid = false;
        self.luf.luf_factorize(m, col)?;
        self.valid = true;
        self.hh_ind.clear();
        self.hh_ptr.clear();
        self.hh_len.clear();
        self.p0_row = self.luf.pp_row.clone();
        Ok(())
    }
    fn fhv_h_solve(&self, tr: bool, x: &mut [f64]) {
        let (ind, val) = (&self.luf.sv_ind, &self.luf.sv_val);
        if !tr {
            for k in 0..self.hh_ind.len() {
                let mut temp = x[self.hh_ind[k]];
                for p in self.hh_ptr[k]..self.hh_ptr[k] + self.hh_len[k] { temp = fma(-val[p], x[ind[p]], temp) }
                x[self.hh_ind[k]] = temp;
            }
        } else {
            for k in (0..self.hh_ind.len()).rev() {
                let temp = x[self.hh_ind[k]];
                if temp == 0.0 { continue }
                for p in self.hh_ptr[k]..self.hh_ptr[k] + self.hh_len[k] { x[ind[p]] = fma(-val[p], temp, x[ind[p]]) }
            }
        }
    }
    fn fhv_ftran(&self, x: &mut [f64]) {
        assert!(self.valid);
        self.luf.luf_f_solve(&self.p0_row, false, x);
        self.fhv_h_solve(false, x);
        self.luf.luf_v_solve(false, x);
    }
    fn fhv_btran(&self, x: &mut [f64]) {
        assert!(self.valid);
        self.luf.luf_v_solve(true, x);
        self.fhv_h_solve(true, x);
        self.luf.luf_f_solve(&self.p0_row, true, x);
    }
    fn no_cabe(&mut self) -> bool { self.valid = false; self.luf.new_sva = 2 * self.luf.sv_size; false }
    fn guarda(&mut self, k: usize, c: &[(usize, f64)]) -> bool {
        if self.luf.v_cap[k] < c.len() && self.luf.luf_enlarge(k, c.len()) { return self.no_cabe() }
        let p = self.luf.v_ptr[k];
        for (t, &(i, v)) in c.iter().enumerate() { self.luf.sv_ind[p + t] = i; self.luf.sv_val[p + t] = v }
        self.luf.v_len[k] = c.len();
        self.luf.nnz_v += c.len();
        true
    }
    /// Añade `a` con valor v a la lista k.
    fn anade(&mut self, k: usize, a: usize, v: f64) -> bool {
        if self.luf.v_len[k] + 1 > self.luf.v_cap[k] && self.luf.luf_enlarge(k, self.luf.v_len[k] + 10) { return self.no_cabe() }
        let p = self.luf.v_ptr[k] + self.luf.v_len[k];
        self.luf.sv_ind[p] = a;
        self.luf.sv_val[p] = v;
        self.luf.v_len[k] += 1;
        true
    }
    /// Devuelve true si se pudo actualizar.
    fn fhv_update_it(&mut self, j: usize, columna: &[(usize, f64)]) -> bool {
        assert!(self.valid);
        let m = self.luf.n;
        if self.hh_ind.len() == hh_max { self.valid = false; return false }
        let mut cc = vec![0.0; m + 1];
        for &(i, v) in columna { cc[i] = v }
        self.luf.luf_f_solve(&self.p0_row, false, &mut cc);
        self.fhv_h_solve(false, &mut cc);
        let c: Vec<(usize, f64)> = (1..=m).filter(|&i| !(cc[i] == 0.0 || cc[i].abs() < eps_tol)).map(|i| (i, cc[i])).collect();
        for jp in self.luf.v_ptr[m + j]..self.luf.v_ptr[m + j] + self.luf.v_len[m + j] {
            let i = self.luf.sv_ind[jp];
            let ip = self.luf.donde(i, j);
            self.luf.borra(i, ip, true);
        }
        self.luf.nnz_v -= self.luf.v_len[m + j];
        self.luf.v_len[m + j] = 0;
        let (k1, mut k2) = (self.luf.qq_row[j], 0);
        for &(i, v) in &c {
            if !self.anade(i, j, v) { return false }
            k2 = k2.max(self.luf.pp_col[i]);
        }
        if !self.guarda(m + j, &c) { return false }
        if k1 > k2 { self.valid = false; return false }
        let l = &mut self.luf;
        let (i, j) = (l.pp_row[k1], l.qq_col[k1]);
        for k in k1..k2 {
            l.pp_row[k] = l.pp_row[k + 1];
            l.pp_col[l.pp_row[k]] = k;
            l.qq_col[k] = l.qq_col[k + 1];
            l.qq_row[l.qq_col[k]] = k;
        }
        l.pp_row[k2] = i;
        l.pp_col[i] = k2;
        l.qq_col[k2] = j;
        l.qq_row[j] = k2;
        let mut work = vec![0.0; m + 1];
        for ip in l.v_ptr[i]..l.v_ptr[i] + l.v_len[i] {
            let j = l.sv_ind[ip];
            work[j] = l.sv_val[ip];
            let jp = l.donde(m + j, i);
            l.borra(m + j, jp, true);
        }
        l.nnz_v -= l.v_len[i];
        l.v_len[i] = 0;
        if l.sv_end - l.sv_beg < k2 - k1 {
            l.luf_defrag_sva();
            if l.sv_end - l.sv_beg < k2 - k1 { return self.no_cabe() }
        }
        let mut hechos = 0;
        for k in k1..k2 {
            let (p, q) = (l.pp_row[k], l.qq_col[k]);
            if work[q] == 0.0 { continue }
            let f = work[q] / l.vr_piv[p];
            for pp in l.v_ptr[p]..l.v_ptr[p] + l.v_len[p] { let r = l.sv_ind[pp]; work[r] = fma(-f, l.sv_val[pp], work[r]) }
            l.sv_end -= 1;
            l.sv_ind[l.sv_end] = p;
            l.sv_val[l.sv_end] = f;
            hechos += 1;
        }
        if hechos > 0 { self.hh_ind.push(i); self.hh_ptr.push(l.sv_end); self.hh_len.push(hechos) }
        l.vr_piv[i] = work[l.qq_col[k2]];
        let mut c = Vec::new();
        for k in k2 + 1..=m {
            let j = self.luf.qq_col[k];
            if work[j].abs() < eps_tol { continue }
            if !self.anade(m + j, i, work[j]) { return false }
            c.push((j, work[j]));
        }
        if !self.guarda(i, &c) { return false }
        let l = &self.luf;
        let mut temp = 0.0;
        for v in [i, m + j] { for p in l.v_ptr[v]..l.v_ptr[v] + l.v_len[v] { if temp < l.sv_val[p].abs() { temp = l.sv_val[p].abs() } } }
        if l.vr_piv[i].abs() < upd_tol * temp { self.valid = false; return false }
        true
    }
}

// ---------- glpapi01.c
#[derive(Clone)]
struct Lado { tipo: u8, lb: f64, ub: f64, coef: f64, stat: u8, prim: f64 }
#[derive(Default)]
pub struct glp_prob {
    pub maximiza: bool, c0: f64, row: Vec<Lado>, col: Vec<Lado>,
    /// por columnas, con la fila más reciente la primera, como las listas de GLPK
    aij: Vec<Vec<(usize, f64)>>,
    pbs_stat: Option<Estado>, dbs_stat: Option<Estado>,
}
fn limites(l: &mut Lado, tipo: u8, lb: f64, ub: f64) {
    l.tipo = tipo;
    (l.lb, l.ub) = match tipo { GLP_FR => (0.0, 0.0), GLP_LO => (lb, 0.0), GLP_UP => (0.0, ub), GLP_DB => (lb, ub), _ => (lb, lb) };
    if l.stat != GLP_BS {
        l.stat = match tipo { GLP_FR => GLP_NF, GLP_LO => GLP_NL, GLP_UP => GLP_NU, GLP_FX => GLP_NS, _ if l.stat == GLP_NL || l.stat == GLP_NU => l.stat, _ => if lb.abs() <= ub.abs() { GLP_NL } else { GLP_NU } };
    }
}
/// `bind` y `head` de glp_factorize.
impl glp_prob {
    pub fn glp_add_col(&mut self, tipo: u8, lb: f64, ub: f64) {
        self.col.push(Lado { tipo: GLP_FX, lb: 0.0, ub: 0.0, coef: 0.0, stat: GLP_NS, prim: 0.0 });
        limites(self.col.last_mut().unwrap(), tipo, lb, ub);
        self.aij.push(vec![]);
    }
    pub fn glp_add_row(&mut self, tipo: u8, lb: f64, ub: f64) {
        self.row.push(Lado { tipo: GLP_FR, lb: 0.0, ub: 0.0, coef: 0.0, stat: GLP_BS, prim: 0.0 });
        limites(self.row.last_mut().unwrap(), tipo, lb, ub);
    }
    pub fn glp_set_obj_coef(&mut self, j: usize, coef: f64) { if j == 0 { self.c0 = coef } else { self.col[j - 1].coef = coef } }
    /// La última fila, que aún no tiene coeficientes; val[0] es el de la columna 1.
    pub fn glp_set_mat_row(&mut self, val: &[f64]) {
        let i = self.row.len();
        for (j, &v) in val.iter().enumerate() { if v != 0.0 { self.aij[j].insert(0, (i, v)) } }
    }
    pub fn glp_get_col_prim(&self, j: usize) -> f64 { self.col[j - 1].prim }
    pub fn glp_get_status(&self) -> Estado {
        match (self.pbs_stat.unwrap_or(Estado::UNDEF), self.dbs_stat.unwrap_or(Estado::UNDEF)) {
            (Estado::FEAS, Estado::FEAS) => Estado::OPT,
            (Estado::FEAS, Estado::NOFEAS) => Estado::UNBND,
            (p, _) => p,
        }
    }
    fn trivial_lp(&mut self) {
        let (mut p, mut dd) = (Estado::FEAS, Estado::FEAS);
        for r in &mut self.row {
            r.stat = GLP_BS;
            r.prim = 0.0;
            if matches!(r.tipo, GLP_LO | GLP_DB | GLP_FX) && r.lb > tol_bnd { p = Estado::NOFEAS }
            if matches!(r.tipo, GLP_UP | GLP_DB | GLP_FX) && r.ub < -tol_bnd { p = Estado::NOFEAS }
        }
        let mut zeta = 1.0;
        for c in &self.col { if zeta < c.coef.abs() { zeta = c.coef.abs() } }
        zeta = (if self.maximiza { -1.0 } else { 1.0 }) / zeta;
        for c in &mut self.col {
            let bajo = zeta * c.coef > 0.0 || !(zeta * c.coef < 0.0) && c.lb.abs() <= c.ub.abs();
            (c.stat, c.prim) = match c.tipo {
                GLP_FR => (GLP_NF, 0.0), GLP_LO => (GLP_NL, c.lb), GLP_UP => (GLP_NU, c.ub), GLP_FX => (GLP_NS, c.lb),
                _ => if bajo { (GLP_NL, c.lb) } else { (GLP_NU, c.ub) },
            };
            if matches!(c.tipo, GLP_FR | GLP_LO) && zeta * c.coef < -tol_dj { dd = Estado::NOFEAS }
            if matches!(c.tipo, GLP_FR | GLP_UP) && zeta * c.coef > tol_dj { dd = Estado::NOFEAS }
        }
        self.pbs_stat = Some(p);
        self.dbs_stat = Some(dd);
    }
    pub fn glp_simplex(&mut self) -> Result<(), Fallo> {
        self.pbs_stat = None;
        self.dbs_stat = None;
        if self.row.iter().chain(&self.col).any(|l| l.tipo == GLP_DB && l.lb >= l.ub) { return Err(Fallo::EBOUND) }
        if self.aij.iter().all(|c| c.is_empty()) { self.trivial_lp(); return Ok(()) }
        // glp_factorize
        let m = self.row.len();
        let mut head = vec![0];
        head.extend(self.row.iter().chain(&self.col).enumerate().filter(|(_, l)| l.stat == GLP_BS).map(|(k, _)| k + 1));
        if head.len() != m + 1 { return Err(Fallo::EBADB) }
        self.spx_primal(head)
    }
}

// ---------- glpspx01.c
const kappa: f64 = 0.10;
struct csa {
    m: usize, n: usize, tipo: Vec<u8>, lb: Vec<f64>, ub: Vec<f64>, coef: Vec<f64>, obj: Vec<f64>, zeta: f64,
    A: Vec<Vec<(usize, f64)>>, head: Vec<usize>, stat: Vec<u8>, bfd: FHV, N: Vec<Vec<(usize, f64)>>,
    phase: u8, bbar: Vec<f64>, cbar: Vec<f64>, refct: usize, refsp: Vec<bool>, gamma: Vec<f64>,
    q: usize, tcol_ind: Vec<usize>, tcol_vec: Vec<f64>, tcol_max: f64, tcol_num: usize,
    p: isize, p_stat: u8, teta: f64, trow_ind: Vec<usize>, trow_vec: Vec<f64>,
}
impl csa {
    fn columna(&self, k: usize) -> Vec<(usize, f64)> { if k <= self.m { vec![(k, 1.0)] } else { self.A[k - self.m].iter().map(|&(i, v)| (i, -v)).collect() } }
    fn con_lb(&self, k: usize) -> bool { matches!(self.tipo[k], GLP_LO | GLP_DB | GLP_FX) }
    fn con_ub(&self, k: usize) -> bool { matches!(self.tipo[k], GLP_UP | GLP_DB | GLP_FX) }
    fn invert_B(&mut self) -> Result<(), Fallo> {
        let mut b = std::mem::take(&mut self.bfd);
        let r = b.fhv_factorize(self.m, &|i| self.columna(self.head[i]));
        self.bfd = b;
        r
    }
    fn update_B(&mut self, i: usize, k: usize) -> bool { let c = self.columna(k); self.bfd.fhv_update_it(i, &c) }
    fn refine_ftran(&self, h: &[f64], x: &mut [f64]) {
        let mut r = h.to_vec();
        for i in 1..=self.m {
            let temp = x[i];
            if temp == 0.0 { continue }
            let k = self.head[i];
            if k <= self.m { r[k] -= temp } else { for &(a, v) in &self.A[k - self.m] { r[a] = fma(v, temp, r[a]) } }
        }
        self.bfd.fhv_ftran(&mut r);
        for i in 1..=self.m { x[i] += r[i] }
    }
    fn refine_btran(&self, h: &[f64], x: &mut [f64]) {
        let mut r = vec![0.0; self.m + 1];
        for i in 1..=self.m {
            let k = self.head[i];
            let mut temp = h[i];
            if k <= self.m { temp -= x[k] } else { for &(a, v) in &self.A[k - self.m] { temp = fma(v, x[a], temp) } }
            r[i] = temp;
        }
        self.bfd.fhv_btran(&mut r);
        for i in 1..=self.m { x[i] += r[i] }
    }
    fn add_N_col(&mut self, j: usize, k: usize) { for (i, v) in self.columna(k) { self.N[i].push((j, v)) } }
    fn del_N_col(&mut self, j: usize, k: usize) {
        for (i, _) in self.columna(k) { let p = self.N[i].iter().position(|x| x.0 == j).unwrap(); self.N[i].swap_remove(p); }
    }
    fn get_xN(&self, j: usize) -> f64 {
        let k = self.head[self.m + j];
        match self.stat[j] { GLP_NU => self.ub[k], GLP_NF => 0.0, _ => self.lb[k] }
    }
    fn eval_bbar(&mut self) {
        let mut h = vec![0.0; self.m + 1];
        for j in 1..=self.n {
            let k = self.head[self.m + j];
            let xN = self.get_xN(j);
            if xN == 0.0 { continue }
            if k <= self.m { h[k] -= xN } else { for &(i, v) in &self.A[k - self.m] { h[i] = fma(xN, v, h[i]) } }
        }
        let mut beta = h.clone();
        self.bfd.fhv_ftran(&mut beta);
        self.refine_ftran(&h, &mut beta);
        self.bbar = beta;
    }
    fn eval_cbar(&mut self) {
        let mut cB = vec![0.0; self.m + 1];
        for i in 1..=self.m { cB[i] = self.coef[self.head[i]] }
        let mut pi = cB.clone();
        self.bfd.fhv_btran(&mut pi);
        self.refine_btran(&cB, &mut pi);
        for j in 1..=self.n {
            let k = self.head[self.m + j];
            let mut dj = self.coef[k];
            if k <= self.m { dj -= pi[k] } else { for &(i, v) in &self.A[k - self.m] { dj = fma(v, pi[i], dj) } }
            self.cbar[j] = dj;
        }
    }
    fn reset_refsp(&mut self) {
        self.refct = 1000;
        self.refsp.fill(false);
        for j in 1..=self.n { self.refsp[self.head[self.m + j]] = true; self.gamma[j] = 1.0 }
    }
    fn chuzc(&mut self) {
        let (mut q, mut best) = (0, 0.0);
        for j in 1..=self.n {
            let dj = self.cbar[j];
            if match self.stat[j] { GLP_NL => dj >= -tol_dj, GLP_NU => dj <= tol_dj, GLP_NF => -tol_dj <= dj && dj <= tol_dj, _ => true } { continue }
            let temp = (dj * dj) / self.gamma[j];
            if best < temp { q = j; best = temp }
        }
        self.q = q;
    }
    fn eval_tcol(&mut self, refina: bool) {
        let mut h = vec![0.0; self.m + 1];
        for (i, v) in self.columna(self.head[self.m + self.q]) { h[i] = -v }
        let mut t = h.clone();
        self.bfd.fhv_ftran(&mut t);
        if refina { self.refine_ftran(&h, &mut t) }
        self.tcol_ind = (0..=self.m).filter(|&i| i == 0 || t[i] != 0.0).collect();
        self.tcol_vec = t;
    }
    fn sort_tcol(&mut self) {
        let mut nnz = self.tcol_ind.len() - 1;
        let mut big = 0.0;
        for &i in &self.tcol_ind[1..] { if big < self.tcol_vec[i].abs() { big = self.tcol_vec[i].abs() } }
        self.tcol_max = big;
        let eps = tol_piv * fma(0.01, big, 1.0);
        let mut num = 0;
        while num < nnz {
            let i = self.tcol_ind[nnz];
            if self.tcol_vec[i].abs() < eps { nnz -= 1 } else {
                num += 1;
                self.tcol_ind[nnz] = self.tcol_ind[num];
                self.tcol_ind[num] = i;
            }
        }
        self.tcol_num = num;
    }
    fn chuzr(&mut self, rtol: f64) {
        let s = if self.cbar[self.q] > 0.0 { -1.0 } else { 1.0 };
        let k = self.head[self.m + self.q];
        // (paso, estado, |alfa|) de la variable básica i, con la holgura rtol
        let paso = |i: usize, rtol: Option<f64>| -> Option<(f64, u8, f64)> {
            let k = self.head[i];
            let alfa = s * self.tcol_vec[i];
            let (c1, c) = (self.phase == 1, self.coef[k]);
            let abajo = if alfa > 0.0 {
                if c1 && c < 0.0 { true } else if c1 && c > 0.0 { return None } else if self.con_ub(k) { false } else { return None }
            } else if c1 && c > 0.0 { false } else if c1 && c < 0.0 { return None } else if self.con_lb(k) { true } else { return None };
            let b = if abajo { self.lb[k] } else { self.ub[k] };
            let lim = match rtol { Some(r) => { let delta = r * fma(kappa, b.abs(), 1.0); if alfa > 0.0 { b + delta } else { b - delta } }, None => b };
            let t = (lim - self.bbar[i]) / alfa;
            Some((if t < 0.0 { 0.0 } else { t }, if abajo { GLP_NL } else { GLP_NU }, alfa.abs()))
        };
        let (mut p, mut p_stat, mut teta, mut big) = if self.tipo[k] == GLP_DB { (-1, 0, self.ub[k] - self.lb[k], 1.0) } else { (0, 0, f64::MAX, 0.0) };
        for &i in &self.tcol_ind[1..=self.tcol_num] {
            if let Some((t, st, a)) = paso(i, Some(rtol)) { if teta > t || teta == t && big < a { p = i as isize; p_stat = st; teta = t; big = a } }
        }
        if !(p <= 0 || teta == 0.0) {
            let tmax = teta;
            (p, p_stat, teta, big) = (0, 0, f64::MAX, 0.0);
            for &i in &self.tcol_ind[1..=self.tcol_num] {
                if let Some((t, st, a)) = paso(i, None) { if t <= tmax && big < a { p = i as isize; p_stat = st; teta = t; big = a } }
            }
            assert!(p != 0);
        }
        self.p = p;
        self.p_stat = if p > 0 && self.tipo[self.head[p as usize]] == GLP_FX { GLP_NS } else { p_stat };
        self.teta = s * teta;
    }
    fn eval_trow(&mut self, refina: bool) {
        let mut e = vec![0.0; self.m + 1];
        e[self.p as usize] = 1.0;
        let mut rho = e.clone();
        self.bfd.fhv_btran(&mut rho);
        if refina { self.refine_btran(&e, &mut rho) }
        let mut t = vec![0.0; self.n + 1];
        for i in 1..=self.m {
            if rho[i] == 0.0 { continue }
            for &(j, v) in &self.N[i] { t[j] = fma(-rho[i], v, t[j]) }
        }
        self.trow_ind = (1..=self.n).filter(|&j| t[j] != 0.0).collect();
        self.trow_vec = t;
    }
    fn update_bbar(&mut self) {
        if self.p > 0 { self.bbar[self.p as usize] = self.get_xN(self.q) + self.teta }
        if self.teta == 0.0 { return }
        for &i in &self.tcol_ind[1..] { if i as isize != self.p { self.bbar[i] = fma(self.tcol_vec[i], self.teta, self.bbar[i]) } }
    }
    fn reeval_cost(&self) -> f64 {
        let mut dq = self.coef[self.head[self.m + self.q]];
        for &i in &self.tcol_ind[1..] { dq = fma(self.coef[self.head[i]], self.tcol_vec[i], dq) }
        dq
    }
    fn update_cbar(&mut self) {
        let q = self.q;
        self.cbar[q] /= self.trow_vec[q];
        let new_dq = self.cbar[q];
        for &j in &self.trow_ind { if j != q { self.cbar[j] = fma(-self.trow_vec[j], new_dq, self.cbar[j]) } }
    }
    fn update_gamma(&mut self) {
        let (m, q) = (self.m, self.q);
        self.refct -= 1;
        let delta_q = if self.refsp[self.head[m + q]] { 1.0 } else { 0.0 };
        let mut gamma_q = delta_q;
        let mut u = vec![0.0; m + 1];
        for &i in &self.tcol_ind[1..] {
            if self.refsp[self.head[i]] { let t = self.tcol_vec[i]; u[i] = t; gamma_q = fma(t, t, gamma_q) }
        }
        self.bfd.fhv_btran(&mut u);
        let pivot = self.trow_vec[q];
        for &j in &self.trow_ind {
            if j == q { continue }
            let t = self.trow_vec[j] / pivot;
            let k = self.head[m + j];
            let s = if k <= m { u[k] } else { let mut s = 0.0; for &(i, v) in &self.A[k - m] { s = fma(-v, u[i], s) } s };
            let t1 = fma(2.0 * t, s, fma(t * t, gamma_q, self.gamma[j]));
            let t2 = fma(delta_q * t, t, if self.refsp[k] { 1.0 } else { 0.0 });
            self.gamma[j] = if t1 >= t2 { t1 } else { t2 };
            if self.gamma[j] < f64::EPSILON { self.gamma[j] = f64::EPSILON }
        }
        self.gamma[q] = if self.tipo[self.head[self.p as usize]] == GLP_FX { 1.0 } else { let g = gamma_q / (pivot * pivot); if g < f64::EPSILON { f64::EPSILON } else { g } };
    }
    fn change_basis(&mut self) {
        let q = self.q;
        if self.p < 0 { self.stat[q] = if self.stat[q] == GLP_NL { GLP_NU } else { GLP_NL } }
        else { self.head.swap(self.p as usize, self.m + q); self.stat[q] = self.p_stat }
    }
    fn set_aux_obj(&mut self) -> usize {
        let tol = tol_bnd * 0.90;
        self.coef.fill(0.0);
        let mut cnt = 0;
        for i in 1..=self.m {
            let k = self.head[i];
            if self.con_lb(k) { let eps = tol * fma(kappa, self.lb[k].abs(), 1.0); if self.bbar[i] < self.lb[k] - eps { self.coef[k] = -1.0; cnt += 1 } }
            if self.con_ub(k) { let eps = tol * fma(kappa, self.ub[k].abs(), 1.0); if self.bbar[i] > self.ub[k] + eps { self.coef[k] = 1.0; cnt += 1 } }
        }
        cnt
    }
    fn set_orig_obj(&mut self) {
        self.coef[1..=self.m].fill(0.0);
        for j in 1..=self.n { self.coef[self.m + j] = self.zeta * self.obj[j] }
    }
    fn check_stab(&self) -> bool {
        (1..=self.m).any(|i| {
            let k = self.head[i];
            let (l, u) = (tol_bnd * fma(kappa, self.lb[k].abs(), 1.0), tol_bnd * fma(kappa, self.ub[k].abs(), 1.0));
            let x = self.bbar[i];
            if self.phase == 1 && self.coef[k] < 0.0 { x > self.lb[k] + l } else if self.phase == 1 && self.coef[k] > 0.0 { x < self.ub[k] - u }
            else { self.con_lb(k) && x < self.lb[k] - l || self.con_ub(k) && x > self.ub[k] + u }
        })
    }
    fn check_feas(&self) -> bool {
        (1..=self.m).any(|i| {
            let k = self.head[i];
            if self.coef[k] < 0.0 { let eps = tol_bnd * fma(kappa, self.lb[k].abs(), 1.0); self.bbar[i] < self.lb[k] - eps }
            else if self.coef[k] > 0.0 { let eps = tol_bnd * fma(kappa, self.ub[k].abs(), 1.0); self.bbar[i] > self.ub[k] + eps }
            else { false }
        })
    }
}
impl glp_prob {
    fn store_sol(&mut self, c: &csa, p: Estado, d: Estado) {
        self.pbs_stat = Some(p);
        self.dbs_stat = Some(d);
        for i in 1..=c.m + c.n {
            let k = c.head[i];
            let l = if k <= c.m { &mut self.row[k - 1] } else { &mut self.col[k - c.m - 1] };
            if i <= c.m { l.stat = GLP_BS; l.prim = c.bbar[i] }
            else { l.stat = c.stat[i - c.m]; l.prim = match l.stat { GLP_NU => l.ub, GLP_NF => 0.0, _ => l.lb } }
        }
    }
    fn spx_primal(&mut self, mut head: Vec<usize>) -> Result<(), Fallo> {
        let (m, n) = (self.row.len(), self.col.len());
        let lados = || self.row.iter().chain(&self.col);
        let mut stat = vec![0];
        for (k, l) in lados().enumerate() { if l.stat != GLP_BS { head.push(k + 1); stat.push(l.stat) } }
        let con = |f: &dyn Fn(&Lado) -> f64| -> Vec<f64> { std::iter::once(0.0).chain(lados().map(f)).collect() };
        let obj: Vec<f64> = std::iter::once(self.c0).chain(self.col.iter().map(|c| c.coef)).collect();
        let mut cmax = 0.0;
        for x in &obj[1..] { if cmax < x.abs() { cmax = x.abs() } }
        if cmax == 0.0 { cmax = 1.0 }
        let mut zeta: f64 = if self.maximiza { -1.0 / cmax } else { 1.0 / cmax };
        if zeta.abs() < 1.0 { zeta *= 1000.0 }
        let mut A = vec![vec![]];
        A.extend(self.aij.iter().cloned());
        let mut c = csa {
            m, n, tipo: std::iter::once(0).chain(lados().map(|l| l.tipo)).collect(), lb: con(&|l| l.lb), ub: con(&|l| l.ub), coef: con(&|l| l.coef), obj, zeta,
            A, head, stat, bfd: FHV::default(), N: vec![vec![]; m + 1], phase: 0, bbar: vec![0.0; m + 1], cbar: vec![0.0; n + 1], refct: 0,
            refsp: vec![false; m + n + 1], gamma: vec![1.0; n + 1], q: 0, tcol_ind: vec![], tcol_vec: vec![], tcol_max: 0.0, tcol_num: 0,
            p: 0, p_stat: 0, teta: 0.0, trow_ind: vec![], trow_vec: vec![],
        };
        c.invert_B()?;
        for j in 1..=n { if c.stat[j] != GLP_NS { c.add_N_col(j, c.head[m + j]) } }
        let (mut binv_st, mut bbar_st, mut cbar_st, mut rigorous) = (2, 0, 0, 0);
        loop {
            if binv_st == 0 {
                if c.invert_B().is_err() { return Err(Fallo::EFAIL) }
                binv_st = 1;
                bbar_st = 0;
                cbar_st = 0;
            }
            if bbar_st == 0 {
                c.eval_bbar();
                bbar_st = 1;
                if c.phase == 0 {
                    if c.set_aux_obj() > 0 { c.phase = 1 } else { c.set_orig_obj(); c.phase = 2 }
                    assert!(!c.check_stab());
                    cbar_st = 0;
                }
                if c.check_stab() { c.phase = 0; binv_st = 0; rigorous = 5; continue }
            }
            if c.phase == 1 && !c.check_feas() { c.phase = 2; c.set_orig_obj(); cbar_st = 0 }
            if cbar_st == 0 { c.eval_cbar(); cbar_st = 1 }
            if c.refct == 0 { c.reset_refsp() }
            c.chuzc();
            if c.q == 0 {
                if bbar_st != 1 || cbar_st != 1 {
                    if bbar_st != 1 { bbar_st = 0 }
                    if cbar_st != 1 { cbar_st = 0 }
                    continue;
                }
                if c.phase == 1 {
                    c.set_orig_obj();
                    c.eval_cbar();
                    c.chuzc();
                    self.store_sol(&c, Estado::NOFEAS, if c.q == 0 { Estado::FEAS } else { Estado::INFEAS });
                } else { self.store_sol(&c, Estado::FEAS, Estado::FEAS) }
                return Ok(());
            }
            c.eval_tcol(rigorous != 0);
            c.sort_tcol();
            let (d1, d2) = (c.cbar[c.q], c.reeval_cost());
            assert!(d1 != 0.0);
            if (d1 - d2).abs() > 1e-5 * (1.0 + d2.abs()) || !(d1 < 0.0 && d2 < 0.0 || d1 > 0.0 && d2 > 0.0) {
                if cbar_st != 1 || rigorous == 0 {
                    if cbar_st != 1 { cbar_st = 0 }
                    rigorous = 5;
                    continue;
                }
            }
            let q = c.q;
            c.cbar[q] = if d1 > 0.0 { if d2 > 0.0 { d2 } else { f64::EPSILON } } else if d2 < 0.0 { d2 } else { -f64::EPSILON };
            c.chuzr(0.30 * tol_bnd);
            if c.p == 0 {
                if bbar_st != 1 || cbar_st != 1 || rigorous == 0 {
                    if bbar_st != 1 { bbar_st = 0 }
                    if cbar_st != 1 { cbar_st = 0 }
                    rigorous = 1;
                    continue;
                }
                if c.phase == 1 { return Err(Fallo::EFAIL) }
                self.store_sol(&c, Estado::FEAS, Estado::NOFEAS);
                return Ok(());
            }
            if c.p > 0 {
                let p = c.p as usize;
                let piv = c.tcol_vec[p];
                let eps = 1e-5 * fma(0.01, c.tcol_max, 1.0);
                if piv.abs() < eps && rigorous == 0 { rigorous = 5; continue }
                c.eval_trow(rigorous != 0);
                let (piv1, piv2) = (c.tcol_vec[p], c.trow_vec[q]);
                assert!(piv1 != 0.0);
                if (piv1 - piv2).abs() > 1e-8 * (1.0 + piv1.abs()) || !(piv1 > 0.0 && piv2 > 0.0 || piv1 < 0.0 && piv2 < 0.0) {
                    if binv_st != 1 || rigorous == 0 {
                        if binv_st != 1 { binv_st = 0 }
                        rigorous = 5;
                        continue;
                    }
                    if c.trow_vec[q] == 0.0 { c.trow_ind.push(q) }
                    c.trow_vec[q] = piv1;
                }
            }
            c.update_bbar();
            bbar_st = 2;
            if c.p > 0 {
                let p = c.p as usize;
                c.update_cbar();
                cbar_st = 2;
                if c.phase == 1 { let k = c.head[p]; c.cbar[q] -= c.coef[k]; c.coef[k] = 0.0 }
                if c.refct > 0 { c.update_gamma() }
                let k = c.head[m + q];
                binv_st = if c.update_B(p, k) { 2 } else { 0 };
                c.del_N_col(q, k);
                if c.tipo[c.head[p]] != GLP_FX { c.add_N_col(q, c.head[p]) }
            }
            c.change_basis();
            if rigorous > 0 { rigorous -= 1 }
        }
    }
}
