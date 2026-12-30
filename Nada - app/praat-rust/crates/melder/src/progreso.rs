// SPDX-License-Identifier: GPL-3.0-or-later
//! melder_progress.cpp y MelderThread.cpp. Copyright (C) 1992-2018,2020,2024,2025 Paul Boersma.
use crate::R;
use std::cell::Cell;

type Salida = fn(f64, &str) -> R<()>;
thread_local! {
    // Solo se instala en el hilo de la ventana. Ni los trabajadores ni
    // el ejecutable por lotes deben intentar despachar mensajes de Windows.
    static SALIDA: Cell<Option<Salida>> = const { Cell::new(None) };
    static MONITOR: Cell<Option<Salida>> = const { Cell::new(None) };
    static PAUSA: Cell<bool> = const { Cell::new(false) };
    static FRACCION: Cell<Option<f64>> = const { Cell::new(None) };
}

pub fn instala(salida: Option<Salida>) { SALIDA.set(salida); }

pub fn instala_monitor(salida: Option<Salida>) { MONITOR.set(salida); }

/// autoMelderMonitor usa una ventana distinta de autoMelderProgress.
/// Las tareas sin dibujo solo necesitan la fracción y el mensaje.
pub struct Monitor(());
impl Monitor {
    pub fn activo() -> bool { !PAUSA.get() && MONITOR.get().is_some() }
    pub fn nuevo(texto: &str) -> R<Self> {
        Self::avisa(0.0, texto)?;
        Ok(Self(()))
    }
    pub fn avisa(fraccion: f64, texto: &str) -> R<()> {
        if Self::activo() {
            if let Some(f) = MONITOR.get() { return f(fraccion, texto) }
        }
        Ok(())
    }
}
impl Drop for Monitor {
    fn drop(&mut self) { let _ = Self::avisa(1.0, ""); }
}

pub fn avisa(fraccion: f64, texto: &str) -> R<()> {
    if !PAUSA.get() {
        if let Some(f) = SALIDA.get() { return f(fraccion, texto) }
    }
    Ok(())
}

pub struct Progreso(());
impl Progreso {
    pub fn nuevo(texto: &str) -> R<Self> {
        avisa(0.0, texto)?;
        Ok(Self(()))
    }
}
impl Drop for Progreso {
    fn drop(&mut self) { let _ = avisa(1.0, ""); }
}

pub fn sin_progreso<T>(f: impl FnOnce() -> T) -> T {
    struct Pausa(bool);
    impl Drop for Pausa { fn drop(&mut self) { PAUSA.set(self.0); } }
    let _pausa = Pausa(PAUSA.replace(true));
    f()
}

/// Índice desde cero dentro del tramo del hilo, no del sonido entero.
pub fn en_cuadro<T>(i: usize, n: usize, f: impl FnOnce() -> T) -> T {
    if SALIDA.get().is_none() || PAUSA.get() { return f() }
    struct Tramo(Option<f64>);
    impl Drop for Tramo { fn drop(&mut self) { FRACCION.set(self.0); } }
    let _tramo = Tramo(FRACCION.replace(Some((i as f64 + 0.5) / n as f64)));
    f()
}

pub fn estimado() -> Option<f64> { FRACCION.get().filter(|_| !PAUSA.get()) }

pub fn analizados(tarea: &str, n: i64, inicio: f64, intervalo: f64) -> R<()> {
    if let Some(p) = estimado() {
        let cuantos = (p * n as f64).round() as i64;
        avisa(inicio + intervalo * p, &format!("{tarea}: analysed approximately {cuantos} out of {n} frames"))?;
    }
    Ok(())
}
