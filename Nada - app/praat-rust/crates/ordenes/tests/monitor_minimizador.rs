// SPDX-License-Identifier: GPL-3.0-or-later
use praat_algoritmos::dwtools::Minimizers::{
    instala_dibujo_minimizador, minimiza_repeticiones, Funcion, Metodo, Minimizer,
    Minimizer_minimize, Minimizer_minimizeManyTimes, Minimizer_reset,
    SteepestDescentMinimizer_create, VDSmagtMinimizer_create,
};
use praat_melder::{ftoa, progreso, throw, R};
use std::cell::{Cell, RefCell};

type Aviso = (f64, String);

thread_local! {
    static MONITOR: RefCell<Vec<Aviso>> = const { RefCell::new(Vec::new()) };
    static BARRA: RefCell<Vec<Aviso>> = const { RefCell::new(Vec::new()) };
    static HISTORIA: RefCell<Vec<(i64, i64, f64)>> = const { RefCell::new(Vec::new()) };
    static CANCELA_MONITOR: Cell<Option<f64>> = const { Cell::new(None) };
    static CANCELA_BARRA: Cell<Option<f64>> = const { Cell::new(None) };
}

fn recibe_monitor(fraccion: f64, texto: &str) -> R<()> {
    MONITOR.with_borrow_mut(|avisos| avisos.push((fraccion, texto.into())));
    if CANCELA_MONITOR.get() == Some(fraccion) { return throw("Interrupted!"); }
    Ok(())
}

fn recibe_barra(fraccion: f64, texto: &str) -> R<()> {
    BARRA.with_borrow_mut(|avisos| avisos.push((fraccion, texto.into())));
    if CANCELA_BARRA.get() == Some(fraccion) { return throw("Interrupted!"); }
    Ok(())
}

fn dibuja(m: &Minimizer) -> R<()> {
    assert_eq!(m.history[(m.iteration - 1) as usize], m.minimum);
    HISTORIA.with_borrow_mut(|historia| historia.push((m.iteration, m.numberOfFunctionCalls, m.minimum)));
    Ok(())
}

struct Cuadrado(i64);
impl Funcion for Cuadrado {
    fn func(&mut self, p: &[f64]) -> R<f64> {
        self.0 += 1;
        Ok(p[0] * p[0])
    }

    fn dfunc(&mut self, p: &[f64], dp: &mut [f64]) {
        dp[0] = 2.0 * p[0];
    }
}

fn descenso() -> Minimizer {
    let mut m = SteepestDescentMinimizer_create(1);
    m.metodo = Metodo::SteepestDescent { eta: 0.25, momentum: 0.0 };
    Minimizer_reset(&mut m, &[2.0]);
    m
}

struct Salidas;
impl Salidas {
    fn instala() -> Self {
        progreso::instala_monitor(Some(recibe_monitor));
        progreso::instala(Some(recibe_barra));
        instala_dibujo_minimizador(Some(dibuja));
        Self
    }
}

impl Drop for Salidas {
    fn drop(&mut self) {
        progreso::instala_monitor(None);
        progreso::instala(None);
        instala_dibujo_minimizador(None);
        MONITOR.take();
        BARRA.take();
        HISTORIA.take();
        CANCELA_MONITOR.set(None);
        CANCELA_BARRA.set(None);
    }
}

fn comprueba_monitor(maximo: i64) -> Vec<(i64, i64, f64)> {
    let avisos = MONITOR.take();
    let historia = HISTORIA.take();
    assert_eq!(avisos.first().unwrap(), &(0.0, "Starting...".into()));
    assert_eq!(avisos.last().unwrap(), &(1.0, String::new()));
    assert_eq!(avisos.len(), historia.len() + 2);
    for ((fraccion, mensaje), &(iteracion, llamadas, coste)) in avisos[1..avisos.len() - 1].iter().zip(&historia) {
        assert_eq!(*fraccion, iteracion as f64 / maximo as f64);
        assert_eq!(*mensaje, format!("Iterations: {iteracion}, Function calls: {llamadas}, Cost: {}", ftoa::double(coste)));
    }
    historia
}

#[test]
fn descenso_interrumpido_conserva_el_paso_y_reanuda_con_el_mismo_metodo() {
    let _salidas = Salidas::instala();
    let mut m = descenso();
    let mut funcion = Cuadrado(0);
    CANCELA_MONITOR.set(Some(0.25));
    Minimizer_minimize(&mut m, &mut funcion, 4, 0.0);
    assert_eq!(comprueba_monitor(4), [(1, 2, 1.0)]);
    assert_eq!(m.p, [1.0]);
    assert_eq!(m.numberOfFunctionCalls, funcion.0);

    CANCELA_MONITOR.set(None);
    Minimizer_minimize(&mut m, &mut funcion, 1, 0.0);
    assert_eq!(comprueba_monitor(4), [(2, 4, 0.25), (3, 5, 0.0625), (4, 6, 0.015625)]);
    assert_eq!(m.p, [0.125]);
    assert_eq!(m.numberOfFunctionCalls, funcion.0);
    assert!(BARRA.take().is_empty());
}

#[test]
fn vds_magt_informa_despues_de_evaluar_y_cierra_si_se_cancela_el_inicio() {
    let _salidas = Salidas::instala();
    let mut m = VDSmagtMinimizer_create(1);
    Minimizer_reset(&mut m, &[2.0]);
    let mut funcion = Cuadrado(0);
    CANCELA_MONITOR.set(Some(0.0));
    Minimizer_minimize(&mut m, &mut funcion, 4, 0.0);
    assert!(comprueba_monitor(4).is_empty());
    assert_eq!(m.p, [2.0]);
    assert_eq!(m.iteration, 0);
    assert_eq!(funcion.0, 0);

    CANCELA_MONITOR.set(None);
    Minimizer_minimize(&mut m, &mut funcion, 4, 0.0);
    let historia = comprueba_monitor(4);
    assert_eq!(historia.first(), Some(&(1, 2, 1.0)));
    assert!(historia.windows(2).all(|p| p[0].1 < p[1].1));
    assert_eq!(m.numberOfFunctionCalls, funcion.0);
    assert!(matches!(m.metodo, Metodo::VDSmagt(_)));
    assert!(BARRA.take().is_empty());
}

#[test]
fn repeticiones_muestran_solo_la_barra_y_restauran_los_parametros_al_cancelar() {
    let _salidas = Salidas::instala();
    let mut m = descenso();
    let mut funcion = Cuadrado(0);
    let vueltas = RefCell::new(Vec::new());
    CANCELA_BARRA.set(Some(1.0 / 3.0));
    minimiza_repeticiones(&mut m, &mut funcion, 2, 3, 0.0, |i, m| {
        vueltas.borrow_mut().push((i, m.iteration, m.numberOfFunctionCalls));
    }).unwrap();
    assert_eq!(vueltas.into_inner(), [(1, 2, 3)]);
    assert_eq!(funcion.0, 3);
    assert_eq!(BARRA.take(), [
        (0.0, "Minimize many times".into()),
        (1.0 / 3.0, "1 from 3".into()),
        (1.0, String::new()),
    ]);
    assert!(MONITOR.take().is_empty());
    assert!(HISTORIA.take().is_empty());
    assert_eq!(m.p, [2.0]);
    assert_eq!(m.iteration, 0);
    assert_eq!(m.numberOfFunctionCalls, 0);
    assert!(m.history.is_empty());

    CANCELA_BARRA.set(None);
    Minimizer_minimizeManyTimes(&mut m, &mut funcion, 2, 1, 0.0).unwrap();
    assert_eq!(comprueba_monitor(2), [(1, 2, 1.0), (2, 3, 0.25)]);
    assert!(BARRA.take().is_empty());
    assert_eq!(m.p, [2.0]);
}
