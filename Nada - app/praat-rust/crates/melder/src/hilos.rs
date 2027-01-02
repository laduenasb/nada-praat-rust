// SPDX-License-Identifier: GPL-3.0-or-later
//! Ajustes de MelderThread.cpp (Copyright © 2025 Paul Boersma).
#![allow(non_snake_case)]

use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AjustesHilos {
    pub useMultithreading: bool,
    pub maximumNumberOfConcurrentThreads: i64,
    pub minimumNumberOfElementsPerThread: i64,
    pub traceThreads: bool,
}

impl AjustesHilos {
    pub const FABRICA: Self = Self {
        useMultithreading: true,
        maximumNumberOfConcurrentThreads: 0,
        minimumNumberOfElementsPerThread: 0,
        traceThreads: false,
    };
}

static AJUSTES: Mutex<AjustesHilos> = Mutex::new(AjustesHilos::FABRICA);

pub fn ajustes() -> AjustesHilos {
    *AJUSTES.lock().unwrap()
}

pub fn MelderThread_debugMultithreading(
    useMultithreading: bool,
    maximumNumberOfConcurrentThreads: i64,
    minimumNumberOfElementsPerThread: i64,
    traceThreads: bool,
) {
    *AJUSTES.lock().unwrap() = AjustesHilos {
        useMultithreading,
        maximumNumberOfConcurrentThreads,
        minimumNumberOfElementsPerThread,
        traceThreads,
    };
}

pub fn MelderThread_getNumberOfProcessors() -> i64 { std::thread::available_parallelism().map_or(1, |n| n.get() as i64) }

/// El número de este hilo: 0 el primero que lo pide, y así sucesivamente.
pub fn Melder_thisThread_getUniqueID() -> i64 {
    static SIGUIENTE: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
    thread_local! { static MIO: i64 = SIGUIENTE.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    MIO.with(|x| *x)
}

pub fn MelderThread_getUseMultithreading() -> bool { ajustes().useMultithreading }

pub fn MelderThread_getMaximumNumberOfConcurrentThreads() -> i64 {
    let a = ajustes();
    if !a.useMultithreading { return 1 }
    if a.maximumNumberOfConcurrentThreads <= 0 { return MelderThread_getNumberOfProcessors() }
    a.maximumNumberOfConcurrentThreads
}

/// 0 es el ajuste de fábrica de cada tarea.
pub fn MelderThread_getMinimumNumberOfElementsPerThread() -> i64 {
    let a = ajustes();
    if !a.useMultithreading { return 1 }
    a.minimumNumberOfElementsPerThread.max(0)
}

pub fn MelderThread_getTraceThreads() -> bool { ajustes().traceThreads }

pub fn MelderThread_computeNumberOfThreads(n: usize, por_hilo: usize) -> usize {
    if !MelderThread_getUseMultithreading() {
        return 1;
    }
    let minimo = match MelderThread_getMinimumNumberOfElementsPerThread() {
        m if m > 0 => m as usize,
        _ => por_hilo.max(1),
    };
    let maximo = MelderThread_getMaximumNumberOfConcurrentThreads() as usize;
    let hilos = if cfg!(windows) {
        n / 2 / minimo
    } else if cfg!(target_os = "macos") {
        n / minimo
    } else {
        (n as f64 / 1.5 / minimo as f64).round() as usize
    };
    // NUMrandom_maximumNumberOfParallelThreads (NUMrandom.h).
    hilos.clamp(1, maximo.min(400))
}

#[cfg(test)]
mod tests_de_consultas {
    use super::*;
    #[test]
    fn consultas_de_fabrica() {
        assert!(MelderThread_getUseMultithreading() && !MelderThread_getTraceThreads());
        assert_eq!(MelderThread_getMaximumNumberOfConcurrentThreads(), MelderThread_getNumberOfProcessors());
        assert_eq!(MelderThread_getMinimumNumberOfElementsPerThread(), 0);
        let aqui = Melder_thisThread_getUniqueID();
        assert_eq!(aqui, Melder_thisThread_getUniqueID());
        assert_ne!(aqui, std::thread::spawn(Melder_thisThread_getUniqueID).join().unwrap());
    }
}
