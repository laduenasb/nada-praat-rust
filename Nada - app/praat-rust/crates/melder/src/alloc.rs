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

// ---- Reservas con los mensajes de Praat cuando no hay sitio ----

pub const MAXIMUM_ALLOCATION_SIZE_64: i64 = 8_000_000_000_000_000;

fn grande(x: i64) -> String { crate::ftoa::big_integer(x) }

fn reserva(bytes: usize) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    v.try_reserve_exact(bytes).ok()?;
    Some(v)
}

/// _Melder_malloc: devuelve la memoria reservada (longitud 0, capacidad `size`).
pub fn Melder_malloc(size: i64) -> crate::R<Vec<u8>> {
    if size <= 0 || size > MAXIMUM_ALLOCATION_SIZE_64 {
        return crate::throw(format!("Can never allocate {} bytes.", grande(size)));
    }
    reserva(size as usize).map_or_else(|| crate::throw(format!("Out of memory: there is not enough room for another {} bytes.", grande(size))), Ok)
}

/// Lo que comprueba _Melder_calloc antes de pedir la memoria.
fn cuenta_calloc(nelem: i64, elsize: i64) -> crate::R<()> {
    if nelem <= 0 { return crate::throw(format!("Can never allocate {} elements.", grande(nelem))) }
    if elsize <= 0 { return crate::throw(format!("Can never allocate elements whose size is {} bytes.", grande(elsize))) }
    if nelem > MAXIMUM_ALLOCATION_SIZE_64 / elsize {
        return crate::throw(format!("Can never allocate {} elements whose sizes are {} bytes each.", grande(nelem), grande(elsize)));
    }
    Ok(())
}
fn sin_sitio_calloc(nelem: i64, elsize: i64) -> crate::MelderError {
    crate::MelderError(format!("Out of memory: there is not enough room for {} more elements whose sizes are {elsize} bytes each.", grande(nelem)))
}
/// _Melder_calloc: bytes a cero.
pub fn Melder_calloc(nelem: i64, elsize: i64) -> crate::R<Vec<u8>> {
    cuenta_calloc(nelem, elsize)?;
    let n = (nelem * elsize) as usize;
    let Some(mut v) = reserva(n) else { return Err(sin_sitio_calloc(nelem, elsize)) };
    v.resize(n, 0);
    Ok(v)
}

/// MelderArray::_alloc_generic: el vector o las celdas de una matriz; vacío si no hay celdas.
/// `ceros` distingue newVECzero (calloc) de newVECraw (malloc), que dan mensajes distintos.
fn MelderArray_alloc<T: Clone + Default>(numberOfCells: i64, ceros: bool) -> crate::R<Vec<T>> {
    if numberOfCells <= 0 { return Ok(Vec::new()) }
    let cellSize = std::mem::size_of::<T>().max(1) as i64;
    (|| -> crate::R<Vec<T>> {
        let bytes = numberOfCells.saturating_mul(cellSize);
        if ceros { cuenta_calloc(numberOfCells, cellSize)? }
        else if bytes > MAXIMUM_ALLOCATION_SIZE_64 { return crate::throw(format!("Can never allocate {} bytes.", grande(bytes))) }
        let mut v = Vec::new();
        if v.try_reserve_exact(numberOfCells as usize).is_err() {
            return Err(if ceros { sin_sitio_calloc(numberOfCells, cellSize) }
                else { crate::MelderError(format!("Out of memory: there is not enough room for another {} bytes.", grande(bytes))) });
        }
        // Con ceros, `vec!` usa calloc: el sistema no ocupa la memoria hasta que se escribe, como en Praat.
        if ceros { drop(v); return Ok(vec![T::default(); numberOfCells as usize]) }
        v.resize(numberOfCells as usize, T::default());
        Ok(v)
    })().map_err(|e| crate::MelderError(format!("{}\nTensor of {numberOfCells} cells not created.", e.0)))
}
pub fn newVECzero<T: Clone + Default>(size: i64) -> crate::R<Vec<T>> { MelderArray_alloc(size, true) }
pub fn newVECraw<T: Clone + Default>(size: i64) -> crate::R<Vec<T>> { MelderArray_alloc(size, false) }

/// Melder_realloc_f sobre un Vec: lo agranda hasta `size` bytes de capacidad.
pub fn Melder_realloc_f(mut ptr: Vec<u8>, size: i64) -> Vec<u8> {
    assert!(size > 0 && size <= MAXIMUM_ALLOCATION_SIZE_64, "(Melder_realloc_f:) Can never allocate {} bytes.", grande(size));
    let mas = (size as usize).saturating_sub(ptr.len());
    con_fondo(|| ptr.try_reserve_exact(mas).ok()).unwrap_or_else(|| panic!("Out of memory. Could not extend room to {} bytes.", grande(size)));
    ptr
}

/// El fondo para los días de lluvia: las funciones `_f` lo sueltan y reintentan antes de rendirse.
const theRainyDayFund_SIZE: usize = 3_000_000;
static theRainyDayFund: std::sync::Mutex<Option<Vec<u8>>> = std::sync::Mutex::new(None);
pub fn Melder_alloc_init() { *theRainyDayFund.lock().unwrap() = reserva(theRainyDayFund_SIZE); }

fn con_fondo<T>(mut pide: impl FnMut() -> Option<T>) -> Option<T> {
    if let Some(x) = pide() { return Some(x) }
    theRainyDayFund.lock().unwrap().take();
    let x = pide();
    if x.is_some() {
        eprintln!("Praat is very low on memory.\nSave your work and quit Praat.\nIf you don't do that, Praat may crash.");
    }
    x
}
pub fn Melder_malloc_f(size: i64) -> Vec<u8> {
    assert!(size > 0 && size <= MAXIMUM_ALLOCATION_SIZE_64, "(Melder_malloc_f:) Can never allocate {} bytes.", grande(size));
    con_fondo(|| reserva(size as usize)).unwrap_or_else(|| panic!("Out of memory: there is not enough room for another {} bytes.", grande(size)))
}
pub fn Melder_calloc_f(nelem: i64, elsize: i64) -> Vec<u8> {
    assert!(nelem > 0, "(Melder_calloc_f:) Can never allocate {} elements.", grande(nelem));
    assert!(elsize > 0, "(Melder_calloc_f:) Can never allocate elements whose size is {} bytes.", grande(elsize));
    assert!(nelem <= MAXIMUM_ALLOCATION_SIZE_64 / elsize, "Can never allocate {} elements whose sizes are {} bytes each.", grande(nelem), grande(elsize));
    let n = (nelem * elsize) as usize;
    let mut v = con_fondo(|| reserva(n)).unwrap_or_else(|| panic!("Out of memory: there is not enough room for {} more elements whose sizes are {} bytes each.", grande(nelem), grande(elsize)));
    v.resize(n, 0);
    v
}
/// Melder_dup_f.
pub fn Melder_dup_f(string: &str) -> String {
    let mut s = String::new();
    con_fondo(|| s.try_reserve_exact(string.len()).ok())
        .unwrap_or_else(|| panic!("Out of memory: there is not enough room for another {} bytes.", grande(string.len() as i64 + 1)));
    s.push_str(string);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Tamaños imposibles: fallan al instante, sin reservar nada.
    #[test]
    fn mensajes_sin_memoria() {
        assert_eq!(Melder_malloc(0).unwrap_err().0, "Can never allocate 0 bytes.");
        assert_eq!(Melder_malloc(MAXIMUM_ALLOCATION_SIZE_64).unwrap_err().0, "Out of memory: there is not enough room for another 8,000,000,000,000,000 bytes.");
        assert_eq!(Melder_calloc(1_000_000_000_000_000, 8).unwrap_err().0, "Out of memory: there is not enough room for 1,000,000,000,000,000 more elements whose sizes are 8 bytes each.");
        assert_eq!(Melder_calloc(2_000_000_000_000_000, 8).unwrap_err().0, "Can never allocate 2,000,000,000,000,000 elements whose sizes are 8 bytes each.");
        assert_eq!(newVECzero::<f64>(2_000_000_000_000_000).unwrap_err().0,
            "Can never allocate 2,000,000,000,000,000 elements whose sizes are 8 bytes each.\nTensor of 2000000000000000 cells not created.");
        assert!(newVECraw::<f64>(1_000_000_000_000_000).unwrap_err().0.starts_with("Out of memory: there is not enough room for another 8,000,000,000,000,000 bytes."));
        assert_eq!(newVECzero::<f64>(3).unwrap(), vec![0.0; 3]);
        assert_eq!(newVECzero::<f64>(-1).unwrap(), Vec::<f64>::new());
        Melder_alloc_init();
        assert_eq!(Melder_calloc_f(2, 3), vec![0u8; 6]);
        assert!(Melder_realloc_f(Melder_malloc_f(4), 100).capacity() >= 100);
        assert_eq!(Melder_dup_f("ña"), "ña");
    }
}
