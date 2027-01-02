// SPDX-License-Identifier: GPL-3.0-or-later
//! La lista de objetos y las órdenes de menú de Praat 7.0.04 (Paul Boersma, David Weenink y otros), traducidas de C++.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types, clippy::too_many_arguments, clippy::type_complexity)]
use std::collections::HashMap;
pub use praat_interprete::x87;
pub mod a_mano;
pub mod alg;
pub mod anfitrion;
pub mod estadisticas;
pub mod archivos;
pub mod corpus;
pub mod otros_lectores;
pub mod xlsx;
pub mod etiquetas;
pub mod audio;
#[rustfmt::skip]
pub mod clases;
pub mod contexto;
pub mod comun;
pub mod dibujo;
pub mod dibujos_generados;
pub mod figuras;
pub mod fon;
pub mod stat;
pub mod dw;
pub mod guarda;
pub mod ordenes_generadas;
pub mod lectores;
pub mod manual;
pub mod registro;
pub mod ui;

pub type Tabla = HashMap<&'static str, anfitrion::Accion>;
/// Cada función de orden de Praat con su traducción.
pub fn apunta(t: &mut Tabla) {
    anfitrion::apunta(t);
    dibujos_generados::apunta(t);
    dibujo::apunta(t);
    ordenes_generadas::apunta(t);
    a_mano::apunta(t);
    manual::apunta(t);
}

#[cfg(test)]
mod pruebas {
    /// Toda orden traducida existe en el registro de Praat.
    #[test]
    fn nombres() {
        let mut t = super::Tabla::new();
        super::apunta(&mut t);
        let malos: Vec<_> = t.keys().filter(|k| !super::registro::registro().funciones.contains_key(**k)).collect();
        assert!(malos.is_empty(), "{malos:?}");
    }
}
