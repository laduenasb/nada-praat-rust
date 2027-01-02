// SPDX-License-Identifier: GPL-3.0-or-later
//! melder/melder_app.cpp (Paul Boersma): nombre, versión, fecha y dirección del programa.
//! Arrancan con lo que Praat pone al iniciarse (main/main_Praat.cpp y praat_version.h).
use std::sync::RwLock;

struct App { mayusculas: String, minusculas: String, version: String, numero: i64, anio: i64, mes: i64, dia: i64, direccion: String }
static theApp: RwLock<Option<App>> = RwLock::new(None);

fn inicial() -> App {
    App { mayusculas: "Praat".into(), minusculas: "praat".into(), version: "7.0.04".into(), numero: 7004, anio: 2026, mes: 12, dia: 23, direccion: "paul.boersma@uva.nl".into() }
}
fn lee<T>(f: impl FnOnce(&App) -> T) -> T { match &*theApp.read().unwrap() { Some(a) => f(a), None => f(&inicial()) } }
fn pone(f: impl FnOnce(&mut App)) { f(theApp.write().unwrap().get_or_insert_with(inicial)) }

/// upperCamelCase_STR (melder/STR.cpp): mayúscula al principio y tras cada `_`, que se quita.
fn upperCamelCase_STR(s: &str) -> String {
    let mut r = String::new();
    let mut sube = true;
    for c in s.chars() {
        if sube { r.extend(c.to_uppercase().next()); sube = false }
        else if c == '_' { sube = true }
        else { r.push(c) }
    }
    r
}
/// lowerSnakeCase_STR, tal cual: tras un `_` que pone, la letra siguiente también pasa a minúscula.
fn lowerSnakeCase_STR(s: &str) -> String {
    let mut r = String::new();
    let mut baja = true;
    let minuscula = |c: char| c.to_lowercase().next().unwrap_or(c);
    for c in s.chars() {
        if baja { r.push(minuscula(c)); baja = false }
        else if c.is_uppercase() { r.push('_'); r.push(minuscula(c)); baja = true }
        else { r.push(c) }
    }
    r
}

pub fn Melder_setAppName(appName: &str) { let (a, b) = (upperCamelCase_STR(appName), lowerSnakeCase_STR(appName)); pone(|x| { x.mayusculas = a; x.minusculas = b }) }
pub fn Melder_upperCaseAppName() -> String { lee(|a| a.mayusculas.clone()) }
pub fn Melder_lowerCaseAppName() -> String { lee(|a| a.minusculas.clone()) }
pub fn Melder_setAppVersion(versionText: &str, versionNumber: i64) { pone(|a| { a.version = versionText.into(); a.numero = versionNumber }) }
pub fn Melder_appVersionSTR() -> String { lee(|a| a.version.clone()) }
pub fn Melder_appVersion() -> i64 { lee(|a| a.numero) }
pub fn Melder_setAppDate(year: i64, month: i64, day: i64) { pone(|a| { a.anio = year; a.mes = month; a.dia = day }) }
pub fn Melder_appYear() -> i64 { lee(|a| a.anio) }
pub fn Melder_appMonth() -> i64 { lee(|a| a.mes) }
pub fn Melder_appMonthSTR() -> &'static str {
    const NOMBRES: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let m = Melder_appMonth();
    assert!(m > 0 && m <= 12);
    NOMBRES[m as usize - 1]
}
pub fn Melder_appDay() -> i64 { lee(|a| a.dia) }
pub fn Melder_setAppContactAddress(firstPartOfEmailAddress: &str, secondPartOfEmailAdress: &str) { pone(|a| a.direccion = format!("{firstPartOfEmailAddress}@{secondPartOfEmailAdress}")) }
pub fn Melder_appContactAddress() -> String { lee(|a| a.direccion.clone()) }
