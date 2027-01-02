// SPDX-License-Identifier: GPL-3.0-or-later
//! Órdenes escritas a mano: las que usan el intérprete, la lista de objetos o archivos. Mandan sobre las generadas.
#![allow(unused_variables, clippy::all)]
use crate::{anfitrion::Accion, comun::*, contexto::*, fon::*, stat::*, dw::*, Tabla};
use praat_interprete::{formula, interprete::ReturnType, Obj};
pub mod algo;
pub mod artsynth;
pub mod dw;
pub mod formulas;
pub mod gram;
pub mod memoria;
mod biblioteca_c;
mod parametros_c;
pub mod mfc;
pub mod klattgrid;
pub mod tiempo;
pub mod varios;
pub mod pruebas_de_praat;
pub mod sistema;
pub mod voz;
pub use sistema::fecha;

/// Equivalente de praat_dataChanged para un objeto que ya está en la lista.
pub(crate) fn avisa_cambio(c: &Ctx, objeto: &Obj) {
    use praat_interprete::anfitrion::Anfitrion;
    if let Some(avisa) = c.h.datos_cambiados.get() {
        if let Some(entrada) = c.h.objetos().into_iter().find(|o| std::rc::Rc::ptr_eq(&o.objeto, objeto)) {
            avisa(entrada.id);
        }
    }
}
pub fn apunta(t: &mut Tabla) { voz::apunta(t); algo::apunta(t); artsynth::apunta(t); dw::apunta(t); formulas::apunta(t); gram::apunta(t); memoria::apunta(t); mfc::apunta(t); klattgrid::apunta(t); tiempo::apunta(t); varios::apunta(t); pruebas_de_praat::apunta(t); sistema::apunta(t); crate::lectores::apunta(t); crate::etiquetas::apunta(t); crate::corpus::apunta(t); crate::guarda::apunta(t); crate::fon::f_LongSound::apunta(t); }
