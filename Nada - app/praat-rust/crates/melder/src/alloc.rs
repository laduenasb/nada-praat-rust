// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_alloc.cpp (Paul Boersma). Se cuentan las llamadas al
//! asignador global de Rust en los ejecutables que instalan MelderAlloc.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};

static CREATED: AtomicI64 = AtomicI64::new(0);
static DELETED: AtomicI64 = AtomicI64::new(0);
static SIZE: AtomicI64 = AtomicI64::new(0);
static MOVED: AtomicI64 = AtomicI64::new(0);
static IN_PLACE: AtomicI64 = AtomicI64::new(0);

pub struct MelderAlloc;

fn created(size: usize) {
    CREATED.fetch_add(1, Relaxed);
    SIZE.fetch_add(size as i64, Relaxed);
}

// SAFETY: se delegan los punteros, tamaños y alineaciones sin alteración
// a System. La contabilidad no reserva memoria ni puede desenrollar la pila.
unsafe impl GlobalAlloc for MelderAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            created(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            created(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        DELETED.fetch_add(1, Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let address = ptr as usize;
        let p = unsafe { System.realloc(ptr, layout, size) };
        if !p.is_null() {
            if p as usize == address {
                IN_PLACE.fetch_add(1, Relaxed);
            } else {
                created(size);
                DELETED.fetch_add(1, Relaxed);
                MOVED.fetch_add(1, Relaxed);
            }
        }
        p
    }
}

pub struct History {
    pub created: i64,
    pub deleted: i64,
    pub bytes: i64,
    pub moving: i64,
    pub in_situ: i64,
}

pub fn history() -> Option<History> {
    let created = CREATED.load(Relaxed);
    (created > 0).then(|| History {
        created,
        deleted: DELETED.load(Relaxed),
        bytes: SIZE.load(Relaxed),
        moving: MOVED.load(Relaxed),
        in_situ: IN_PLACE.load(Relaxed),
    })
}
