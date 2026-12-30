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

pub fn MelderThread_computeNumberOfThreads(n: usize, por_hilo: usize) -> usize {
    let a = ajustes();
    if !a.useMultithreading {
        return 1;
    }
    let minimo = if a.minimumNumberOfElementsPerThread > 0 {
        usize::try_from(a.minimumNumberOfElementsPerThread).unwrap_or(usize::MAX)
    } else {
        por_hilo.max(1)
    };
    let maximo = if a.maximumNumberOfConcurrentThreads > 0 {
        usize::try_from(a.maximumNumberOfConcurrentThreads).unwrap_or(usize::MAX)
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    };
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
