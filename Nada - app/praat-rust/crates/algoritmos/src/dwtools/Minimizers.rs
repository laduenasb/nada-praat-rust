// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Minimizers.cpp (David Weenink 2001-2020). El paso conjugado es el de P. van der Smagt.
use crate::comun::*;
use praat_melder::progreso::{self, Monitor};
use praat_numeros::{largo::Largo, *};
use std::cell::Cell;

type Dibujo = fn(&Minimizer) -> R<()>;
thread_local! {
    static DIBUJA_HISTORIA: Cell<Option<Dibujo>> = const { Cell::new(None) };
}
pub fn instala_dibujo_minimizador(dibujo: Option<Dibujo>) { DIBUJA_HISTORIA.set(dibujo); }

fn despues_del_paso(me: &Minimizer, mostrar: bool) -> R<()> {
    if !mostrar || me.success || !Monitor::activo() { return Ok(()) }
    if let Some(dibuja) = DIBUJA_HISTORIA.get() { dibuja(me)?; }
    Monitor::avisa(me.iteration as f64 / me.maximumNumberOfIterations as f64,
        &format!("Iterations: {}, Function calls: {}, Cost: {}", me.iteration, me.numberOfFunctionCalls, d(me.minimum)))
}

/// Lo que se minimiza. `dfunc` puede apoyarse en lo que `func` acaba de calcular.
pub trait Funcion {
    fn func(&mut self, p: &[f64]) -> R<f64>;
    fn dfunc(&mut self, p: &[f64], dp: &mut [f64]);
}
#[derive(Clone, Debug, Default)]
pub struct Minimizer {
    pub numberOfParameters: usize,
    pub p: VEC,
    pub minimum: f64,
    pub history: VEC,
    pub tolerance: f64,
    pub numberOfFunctionCalls: integer,
    pub success: bool,
    pub maximumNumberOfIterations: integer,
    pub iteration: integer,
    pub metodo: Metodo,
}
#[derive(Clone, Debug)]
pub enum Metodo { SteepestDescent { eta: f64, momentum: f64 }, VDSmagt(Box<VDSmagt>) }
impl Default for Metodo { fn default() -> Self { Metodo::SteepestDescent { eta: 0.0, momentum: 0.0 } } }
#[derive(Clone, Debug, Default)]
pub struct VDSmagt {
    pub lineSearchGradient: f64,
    pub lineSearchMaxNumOfIterations: integer,
    dp: VEC, pc: VEC, gc: VEC, g0: VEC, s: VEC, srst: VEC, grst: VEC,
    gr0: f64, gropt: f64, df: f64, alplim: f64, alpha: f64, dalpha: f64, alphamin: f64,
    fc: f64, grc: f64, fch: f64, gr2s: f64, temp: f64, grs: f64, beta: f64, gcg0: f64,
    gamma: f64, gamma_in: f64, f0: f64, gsq: f64, gopt_sq: f64,
    lineSearch_iteration: integer, flag: integer, again: integer, one_up: bool, restart: integer,
    restart_flag: bool,
}
fn crea(numberOfParameters: usize, metodo: Metodo) -> Minimizer {
    let mut me = Minimizer { numberOfParameters, p: vec![0.0; numberOfParameters], metodo, ..Default::default() };
    Minimizer_reset(&mut me, &[]);
    me
}
pub fn SteepestDescentMinimizer_create(numberOfParameters: usize) -> Minimizer { crea(numberOfParameters, Metodo::default()) }
pub fn VDSmagtMinimizer_create(numberOfParameters: usize) -> Minimizer {
    let v = vec![0.0; numberOfParameters];
    crea(numberOfParameters, Metodo::VDSmagt(Box::new(VDSmagt {
        dp: v.clone(), pc: v.clone(), gc: v.clone(), g0: v.clone(), s: v.clone(), srst: v.clone(), grst: v,
        lineSearchGradient: 0.9, lineSearchMaxNumOfIterations: 5, ..Default::default()
    })))
}
/// Sin `guess`, parte de un punto al azar.
pub fn Minimizer_reset(me: &mut Minimizer, guess: &[f64]) {
    assert!(guess.is_empty() || guess.len() >= me.numberOfParameters);
    if guess.is_empty() { for p in &mut me.p { *p = NUMrandomUniform(-1.0, 1.0) } } else { me.p.copy_from_slice(guess) }
    me.history.clear();
    me.maximumNumberOfIterations = 0;
    me.numberOfFunctionCalls = 0;
    me.iteration = 0;
    me.success = false;
    me.minimum = 1.0e38;
    if let Metodo::VDSmagt(v) = &mut me.metodo { v.restart_flag = true }
}
impl Minimizer {
    /// La función en `p`; en Praat es ella la que suma la llamada, al acabar bien.
    fn valor(&mut self, f: &mut dyn Funcion) -> R<f64> { let x = f.func(&self.p)?; self.numberOfFunctionCalls += 1; Ok(x) }
}
pub fn Minimizer_getMinimum(me: &Minimizer) -> f64 { me.minimum }
/// Un error al calcular la función termina la minimización, sin más, como en Praat.
pub fn Minimizer_minimize(me: &mut Minimizer, f: &mut dyn Funcion, maximumNumberOfIterations: integer, tolerance: f64) {
    minimiza(me, f, maximumNumberOfIterations, tolerance, true);
}
fn minimiza(me: &mut Minimizer, f: &mut dyn Funcion, maximumNumberOfIterations: integer, tolerance: f64, mostrar: bool) {
    me.tolerance = tolerance;
    if maximumNumberOfIterations <= 0 { return }
    if me.iteration + maximumNumberOfIterations > me.maximumNumberOfIterations {
        me.maximumNumberOfIterations += maximumNumberOfIterations;
        me.history.resize(me.maximumNumberOfIterations as usize, 0.0);
    }
    let _monitor = if mostrar {
        match Monitor::nuevo("Starting...") {
            Ok(monitor) => Some(monitor),
            Err(_) => { let _ = Monitor::avisa(1.0, ""); return }
        }
    } else { None };
    let mut metodo = std::mem::take(&mut me.metodo);
    let _ = match &mut metodo { Metodo::SteepestDescent { eta, momentum } => baja(me, f, *eta, *momentum, mostrar), Metodo::VDSmagt(v) => smagt(me, f, v, mostrar) };
    me.metodo = metodo;
}
/// Praat copia los parámetros en la dirección contraria: al final siempre quedan los de partida. Aquí igual.
pub fn Minimizer_minimizeManyTimes(me: &mut Minimizer, f: &mut dyn Funcion, maxIterationsPerTime: integer, numberOfTimes: integer, tolerance: f64) -> R<()> {
    minimiza_repeticiones(me, f, maxIterationsPerTime, numberOfTimes, tolerance, |_, _| {})
}
pub fn minimiza_repeticiones(me: &mut Minimizer, f: &mut dyn Funcion, maxIterationsPerTime: integer, numberOfTimes: integer, tolerance: f64, informa: impl Fn(integer, &Minimizer)) -> R<()> {
    let mut fopt = me.minimum;
    let popt = me.p.clone();
    let unico = numberOfTimes == 1;
    if !unico { progreso::avisa(0.0, "Minimize many times")?; }
    for iter in 1..=numberOfTimes {
        minimiza(me, f, maxIterationsPerTime, tolerance, unico);
        informa(iter, me);
        if me.minimum < fopt { me.p.copy_from_slice(&popt); fopt = me.minimum }
        Minimizer_reset(me, &[]);
        if !unico && progreso::avisa(iter as f64 / numberOfTimes as f64, &format!("{iter} from {numberOfTimes}")).is_err() { break }
    }
    if !unico { progreso::avisa(1.0, "")?; }
    Minimizer_reset(me, &popt);
    Ok(())
}
fn baja(me: &mut Minimizer, f: &mut dyn Funcion, eta: f64, momentum: f64, mostrar: bool) -> R<()> {
    let (mut dp, mut dpp) = (vec![0.0; me.p.len()], vec![0.0; me.p.len()]);
    let mut fret = me.valor(f)?;
    while me.iteration < me.maximumNumberOfIterations {
        f.dfunc(&me.p, &mut dp);
        for i in 0..dp.len() {
            dpp[i] = (-eta).mul_add(dp[i], momentum * dpp[i]);
            me.p[i] += dpp[i];
        }
        me.minimum = me.valor(f)?;
        me.iteration += 1;
        me.history[me.iteration as usize - 1] = me.minimum;
        me.success = 2.0 * (fret - me.minimum).abs() < me.tolerance * (fret.abs() + me.minimum.abs());
        if despues_del_paso(me, mostrar).is_err() { eprintln!("Interrupted after {} iterations.", me.iteration); break }
        if me.success { break }
        fret = me.minimum;
    }
    Ok(())
}
fn smagt(me: &mut Minimizer, f: &mut dyn Funcion, v: &mut VDSmagt, mostrar: bool) -> R<()> {
    let n = me.numberOfParameters;
    let cero = Largo::from(0.0);
    let (mut decrease_direction_found, mut l_iteration) = (true, 1);
    if v.restart_flag {
        me.minimum = me.valor(f)?;
        f.dfunc(&me.p, &mut v.dp);
        v.df = me.minimum;
        v.restart = 2;
        v.one_up = false;
        v.flag = 0;
        v.gcg0 = 0.0;
        v.gopt_sq = 0.0;
    }
    v.restart_flag = true;
    loop {
        me.iteration += 1;
        if me.iteration > me.maximumNumberOfIterations { break }
        if v.flag & 1 != 0 {
            if v.one_up { decrease_direction_found = false; me.iteration -= 1; break }
            v.one_up = true;
        } else { v.one_up = false }
        if v.flag & 2 != 0 { v.restart = 2 } else if v.gcg0.abs() > 0.2 * v.gopt_sq { v.restart = 1 }
        if v.restart == 0 {
            let (mut a, mut b) = (cero, cero);
            for i in 0..n { a += Largo::from(v.gc[i] * v.grst[i]); b += Largo::from(v.gc[i] * v.srst[i]) }
            v.gamma = (a / Largo::from(v.gamma_in)).f64();
            if (Largo::from(v.beta * v.gropt) - Largo::from(v.gamma) * b).abs() > 0.2 * v.gopt_sq { v.restart = 1 }
            else { for i in 0..n { v.s[i] = v.beta.mul_add(v.s[i], v.gamma * v.srst[i]) - v.gc[i] } }
        }
        if v.restart == 2 {
            for i in 0..n { v.s[i] = -v.dp[i] }
            v.restart = 1;
        } else if v.restart == 1 {
            v.gamma_in = v.gropt - v.gr0;
            for i in 0..n {
                v.srst[i] = v.s[i];
                v.s[i] = v.beta.mul_add(v.s[i], -v.gc[i]);
                v.grst[i] = v.gc[i] - v.g0[i];
            }
            v.restart = 0;
        }
        v.flag = 0;
        v.lineSearch_iteration = 0;
        let mut r = cero;
        for i in 0..n { r += Largo::from(v.dp[i] * v.s[i]); v.g0[i] = v.dp[i] }
        v.gropt = r.f64();
        v.gr0 = v.gropt;
        if l_iteration == 1 { v.alphamin = (v.df / v.gropt).abs() }
        if v.gr0 > 0.0 { v.flag = 1; v.restart = 2; continue }
        v.f0 = me.minimum;
        v.alplim = -1.0;
        v.again = -1;
        v.dalpha = min(v.alphamin, (v.df / v.gropt).abs());
        v.alphamin = 0.0;
        loop {
            loop {
                if v.lineSearch_iteration != 0 {
                    if v.fch != 0.0 { v.gr2s += (v.temp + v.temp) / v.dalpha }
                    v.dalpha = if v.alplim < -0.5 { 9.0 * v.alphamin } else { 0.5 * (v.alplim - v.alphamin) };
                    v.grs = v.dalpha.mul_add(v.gr2s, v.gropt);
                    if v.gropt * v.grs < 0.0 { v.dalpha *= v.gropt / (v.gropt - v.grs) }
                }
                v.alpha = v.alphamin + v.dalpha;
                for i in 0..n { v.pc[i] = v.dalpha.mul_add(v.s[i], me.p[i]) }
                v.fc = f.func(&v.pc)?; me.numberOfFunctionCalls += 1;
                f.dfunc(&v.pc, &mut v.gc);
                l_iteration += 1;
                v.lineSearch_iteration += 1;
                v.gsq = 0.0;
                v.grc = 0.0;
                for i in 0..n { v.gsq = v.gc[i].mul_add(v.gc[i], v.gsq); v.grc = v.gc[i].mul_add(v.s[i], v.grc) }
                v.fch = v.fc - me.minimum;
                v.gr2s = (v.grc - v.gropt) / v.dalpha;
                v.temp = (v.fch + v.fch) / v.dalpha - v.grc - v.gropt;
                if v.fc < me.minimum || (v.fc == me.minimum && v.grc / v.gropt > -1.0) {
                    v.gopt_sq = v.gsq;
                    me.minimum = v.fc;
                    me.history[me.iteration as usize - 1] = v.fc;
                    std::mem::swap(&mut me.p, &mut v.pc);
                    std::mem::swap(&mut v.dp, &mut v.gc);
                    if v.grc * v.gropt <= 0.0 { v.alplim = v.alphamin }
                    v.alphamin = v.alpha;
                    v.gropt = v.grc;
                    v.dalpha = -v.dalpha;
                    me.success = v.gsq < me.tolerance;
                    if despues_del_paso(me, mostrar).is_err() { eprintln!("Interrupted after {} iterations.", me.iteration); break }
                    if me.success { return Ok(()) }
                    if (v.gropt / v.gr0).abs() < v.lineSearchGradient { break }
                } else { v.alplim = v.alpha }
                if v.lineSearch_iteration > v.lineSearchMaxNumOfIterations { break }
            }
            v.fc = me.minimum;
            me.history[me.iteration as usize - 1] = me.minimum;
            let mut r = cero;
            for i in 0..n { v.pc[i] = me.p[i]; v.gc[i] = v.dp[i]; r += Largo::from(v.gc[i] * v.g0[i]) }
            v.gcg0 = r.f64();
            if (v.gropt - v.gr0).abs() > me.tolerance {
                v.beta = (v.gopt_sq - v.gcg0) / (v.gropt - v.gr0);
                if (v.beta * v.gropt).abs() < 0.2 * v.gopt_sq { break }
            }
            v.again += 1;
            if v.again > 0 { v.flag += 2 }
            if v.flag >= 1 { break }
        }
        if v.f0 <= me.minimum { v.flag += 1 }
        v.df = v.gr0 * v.alphamin;
    }
    me.iteration = me.iteration.min(me.maximumNumberOfIterations);
    if decrease_direction_found { v.restart_flag = false }
    Ok(())
}
