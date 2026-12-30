// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_time.cpp (Paul Boersma): reloj y fechas.
use std::cell::Cell;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Fecha { year: i64, month: i64, wday: i64, mday: i64, hour: i64, min: i64, sec: i64 }

#[cfg(windows)]
mod sistema {
    use super::Fecha;
    #[repr(C)]
    #[derive(Default)]
    struct SYSTEMTIME { year: u16, month: u16, wday: u16, mday: u16, hour: u16, min: u16, sec: u16, ms: u16 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut SYSTEMTIME);
        fn GetSystemTime(t: *mut SYSTEMTIME);
    }
    pub fn fecha(utc: bool) -> Fecha {
        let mut t = SYSTEMTIME::default();
        unsafe { if utc { GetSystemTime(&mut t) } else { GetLocalTime(&mut t) } }
        Fecha { year: t.year as i64, month: t.month as i64, wday: t.wday as i64, mday: t.mday as i64, hour: t.hour as i64, min: t.min as i64, sec: t.sec as i64 }
    }
}
#[cfg(not(windows))]
mod sistema {
    use super::Fecha;
    /// Sin la zona horaria del sistema: solo hora universal.
    pub fn fecha(_utc: bool) -> Fecha {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        super::civil(s)
    }
}
/// Días desde 1970 de una fecha gregoriana.
fn dias(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}
#[cfg(not(windows))]
fn civil(s: i64) -> Fecha {
    let (n, r) = (s.div_euclid(86400), s.rem_euclid(86400));
    let mut y = 1970 + n / 366;
    while dias(y + 1, 1, 1) <= n { y += 1 }
    let month = (1..=12).rev().find(|&m| dias(y, m, 1) <= n).unwrap();
    Fecha { year: y, month, wday: (n + 4).rem_euclid(7), mday: n - dias(y, month, 1) + 1, hour: r / 3600, min: r / 60 % 60, sec: r % 60 }
}
fn segundos(f: Fecha) -> i64 { dias(f.year, f.month, f.mday) * 86400 + f.hour * 3600 + f.min * 60 + f.sec }

/// asctime sin el salto de línea final.
fn asctime(f: Fecha) -> String {
    let dia = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][f.wday as usize];
    let mes = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][f.month as usize - 1];
    format!("{dia} {mes} {:2} {:02}:{:02}:{:02} {}", f.mday, f.hour, f.min, f.sec, f.year)
}
fn iso(f: Fecha) -> String { format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}", f.year, f.month, f.mday, f.hour, f.min, f.sec) }
fn vector(f: Fecha) -> Vec<f64> { [f.year, f.month, f.mday, f.hour, f.min, f.sec].map(|x| x as f64).to_vec() }

pub fn date_STR() -> String { asctime(sistema::fecha(false)) }
pub fn date_utc_STR() -> String { asctime(sistema::fecha(true)) }
pub fn date_iso_STR() -> String {
    let local = sistema::fecha(false);
    let zona = (segundos(local) - segundos(sistema::fecha(true)) + 86430).div_euclid(60) - 1440;
    format!("{}{}{:02}:{:02}", iso(local), if zona < 0 { '-' } else { '+' }, zona.abs() / 60, zona.abs() % 60)
}
pub fn date_utc_iso_STR() -> String { iso(sistema::fecha(true)) + "Z" }
pub fn date_VEC() -> Vec<f64> { vector(sistema::fecha(false)) }
pub fn date_utc_VEC() -> Vec<f64> { vector(sistema::fecha(true)) }

/// Segundos de un reloj que nunca retrocede; el origen es el primer uso.
pub fn Melder_clock() -> f64 {
    static ORIGEN: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    ORIGEN.get_or_init(Instant::now).elapsed().as_secs_f64()
}
/// Tiempo desde la llamada anterior en este hilo; −1 la primera vez.
pub fn Melder_stopwatch() -> f64 {
    thread_local! { static ANTERIOR: Cell<Option<Instant>> = const { Cell::new(None) }; }
    let ahora = Instant::now();
    ANTERIOR.replace(Some(ahora)).map_or(-1.0, |a| (ahora - a).as_secs_f64())
}
pub fn Melder_sleep(duration: f64) { if duration > 0.0 { std::thread::sleep(std::time::Duration::from_secs_f64(duration.min(1e9))) } }
