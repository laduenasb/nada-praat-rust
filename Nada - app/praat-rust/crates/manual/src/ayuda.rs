// SPDX-License-Identifier: GPL-3.0-or-later
//! Las órdenes de ayuda de los praat_*.cpp (`HELP (U"…")`), para `../ordenes`: qué página del manual abre cada una.
use crate::ayudas::{AYUDA_DE_FORMULARIOS, ORDENES_HELP};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ayuda {
    /// `Melder_help`: abrir el manual por esta página.
    Pagina(&'static str),
    /// `Melder_search`: abrir la búsqueda.
    Busqueda,
}
/// Por el nombre de la función de Praat, como `HELP__AffineTransform_help`. None: no es una orden de ayuda.
pub fn de(funcion: &str) -> Option<Ayuda> {
    let i = ORDENES_HELP.binary_search_by(|x| x.0.cmp(funcion)).ok()?;
    Some(match ORDENES_HELP[i].1 { "" => Ayuda::Busqueda, t => Ayuda::Pagina(t) })
}
/// La página del botón «Help» de la ventana de argumentos de una orden FORM, FORM_READ o FORM_SAVE.
pub fn deFormulario(funcion: &str) -> Option<&'static str> {
    AYUDA_DE_FORMULARIOS.binary_search_by(|x| x.0.cmp(funcion)).ok().map(|i| AYUDA_DE_FORMULARIOS[i].1)
}
/// (función, título) de todas; las de búsqueda, sin título.
pub fn todas() -> impl Iterator<Item = (&'static str, &'static str)> { ORDENES_HELP.iter().map(|x| (x.0, x.1)) }

/// `helpProc` de sys/praat.cpp: la ventana del manual abierta por esa página. En un guion por lotes solo se muestra el error y el guion sigue.
pub fn helpProc(manPages: crate::Paginas, query: &str, batch: bool) -> praat_melder::R<crate::Manual::Manual> {
    use praat_melder::Context;
    if batch { return praat_melder::throw("Cannot view manual from batch.") }
    crate::Manual::Manual::Manual_create(query, manPages).context(|| format!("help: no help on \"{query}\"."))
}
