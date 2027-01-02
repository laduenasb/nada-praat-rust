// SPDX-License-Identifier: GPL-3.0-or-later
//! Los atributos que las fórmulas ven de cada clase: v_hasGet… y v_get… de sys/Data.h, fon/{Function,Sampled,SampledXY,Matrix,Vector,Sound,RealTier,FormantGrid,Photo}, stat/{Table,TableOfReal}, sys/Strings (Paul Boersma).
//! Cada función da None donde v_hasGet… sería falso.
use crate::ancestros::*;
use praat_melder::{ftoa::atof, throw, R};
use praat_objetos::{clases::{FormantGrid, Matrix, Photo, RealTier, Vector}, praat_picture::PraatPictureFunction, thing::Data};

pub trait Atributos {
    fn dato(&self) -> &dyn Data;
    fn className(&self) -> &'static str { self.dato().class_info().name }
    fn v_getNrow(&self) -> Option<f64> {
        let x = self.dato();
        foto(x).map(|p| p.ny as f64).or_else(|| como_Matrix(x).map(|m| m.ny as f64)).or_else(|| como_TableOfReal(x).map(|t| t.numberOfRows as f64)).or_else(|| como_Table(x).map(|t| t.rows.at.len() as f64))
    }
    fn v_getNcol(&self) -> Option<f64> {
        let x = self.dato();
        foto(x).map(|p| p.nx as f64).or_else(|| como_Matrix(x).map(|m| m.nx as f64)).or_else(|| como_RealTier(x).map(|t| t.points.at.len() as f64))
            .or_else(|| como_TableOfReal(x).map(|t| t.numberOfColumns as f64)).or_else(|| como_Table(x).map(|t| t.numberOfColumns as f64))
    }
    fn v_getXmin(&self) -> Option<f64> { como_Function(self.dato()).map(|f| f.xmin).or_else(|| funcion(self.dato()).map(|f| f.xmin)) }
    fn v_getXmax(&self) -> Option<f64> { como_Function(self.dato()).map(|f| f.xmax).or_else(|| funcion(self.dato()).map(|f| f.xmax)) }
    fn v_getYmin(&self) -> Option<f64> { como_SampledXY(self.dato()).map(|f| f.ymin) }
    fn v_getYmax(&self) -> Option<f64> { como_SampledXY(self.dato()).map(|f| f.ymax) }
    fn v_getNx(&self) -> Option<f64> { let x = self.dato(); como_Sampled(x).map(|f| f.nx as f64).or_else(|| como_RealTier(x).map(|t| t.points.at.len() as f64)).or_else(|| funcion(x).map(|f| f.nx as f64)) }
    fn v_getNy(&self) -> Option<f64> { como_SampledXY(self.dato()).map(|f| f.ny as f64) }
    fn v_getDx(&self) -> Option<f64> { como_Sampled(self.dato()).map(|f| f.dx).or_else(|| funcion(self.dato()).map(|f| f.dx)) }
    fn v_getDy(&self) -> Option<f64> { como_SampledXY(self.dato()).map(|f| f.dy) }
    // x e y van fundidas (FMA) en Praat.exe: pruebas/coordenadas.praat.
    fn v_getX(&self, ix: i64) -> Option<f64> {
        let x = self.dato();
        como_Sampled(x).map(|s| ((ix - 1) as f64).mul_add(s.dx, s.x1)).or_else(|| como_RealTier(x).map(|t| t.points.at.get((ix - 1) as usize).map_or(f64::NAN, |p| p.number)))
            .or_else(|| funcion(x).map(|f| ((ix - 1) as f64).mul_add(f.dx, f.x1)))
    }
    fn v_getY(&self, iy: i64) -> Option<f64> { como_SampledXY(self.dato()).map(|s| ((iy - 1) as f64).mul_add(s.dy, s.y1)) }
    fn v_hasGetRowStr(&self) -> bool { como_TableOfReal(self.dato()).is_some() }
    fn v_hasGetColStr(&self) -> bool { como_TableOfReal(self.dato()).is_some() || como_Table(self.dato()).is_some() }
    fn v_getRowStr(&self, irow: i64) -> Option<String> { etiqueta(&como_TableOfReal(self.dato())?.rowLabels, irow) }
    fn v_getColStr(&self, icol: i64) -> Option<String> {
        if let Some(t) = como_TableOfReal(self.dato()) { return etiqueta(&t.columnLabels, icol); }
        como_Table(self.dato())?.columnHeaders.get(usize::try_from(icol - 1).ok()?).map(|h| h.label.clone().unwrap_or_default())
    }
    fn v_getRowIndex(&self, label: &str) -> Option<f64> { como_TableOfReal(self.dato()).map(|t| busca(t.rowLabels.iter(), label)) }
    fn v_getColIndex(&self, label: &str) -> Option<f64> {
        como_TableOfReal(self.dato()).map(|t| busca(t.columnLabels.iter(), label)).or_else(|| como_Table(self.dato()).map(|t| busca(t.columnHeaders.iter().map(|h| &h.label), label)))
    }
    fn v_hasGetVector(&self) -> bool { let x = self.dato(); como_Vector(x).is_some() || como_RealTier(x).is_some() || x.as_any().is::<FormantGrid>() }
    fn v_getVector(&self, irow: i64, icol: i64) -> R<f64> {
        let x = self.dato();
        if let Some(v) = como_Vector(x) { return vector_columna(v, irow, icol); }
        let t = if let Some(t) = como_RealTier(x) { t } else { grada(x, irow)? };
        Ok(usize::try_from(icol - 1).ok().and_then(|i| t.points.at.get(i)).map_or(f64::NAN, |p| p.value))
    }
    fn v_getVectorStr(&self, icol: i64) -> Option<String> { como_Strings(self.dato()).map(|s| etiqueta(&s.strings, icol).unwrap_or_default()) }
    fn v_getMatrix(&self, irow: i64, icol: i64) -> Option<f64> {
        let x = self.dato();
        if let Some(s) = como_Sound(x) { if irow == 0 { return Some(vector_columna(s, 0, icol).unwrap_or(f64::NAN)); } }
        else if como_Vector(x).is_some() { return None; }
        if let Some(m) = como_Matrix(x) { return Some(if irow < 1 || irow > m.ny || icol < 1 || icol > m.nx { 0.0 } else { m.z[(irow as usize, icol as usize)] }); }
        if let Some(t) = como_TableOfReal(x) { return Some(if irow < 1 || irow > t.numberOfRows || icol < 1 || icol > t.numberOfColumns { f64::NAN } else { t.data[(irow as usize, icol as usize)] }); }
        let t = como_Table(x)?;
        Some(if irow < 1 || irow > t.rows.at.len() as i64 || icol < 1 || icol > t.numberOfColumns { f64::NAN } else { t.rows.at[irow as usize - 1].cells[icol as usize - 1].string.as_deref().map_or(f64::NAN, atof) })
    }
    fn v_getMatrixStr(&self, irow: i64, icol: i64) -> Option<String> {
        let t = como_Table(self.dato())?;
        if irow < 1 || irow > t.rows.at.len() as i64 || icol < 1 || icol > t.numberOfColumns { return Some(String::new()); }
        Some(t.rows.at[irow as usize - 1].cells[icol as usize - 1].string.clone().unwrap_or_default())
    }
    fn v_hasGetFunction1(&self) -> bool { self.v_hasGetVector() }
    fn v_getFunction1(&self, irow: i64, x: f64) -> R<f64> {
        let o = self.dato();
        if let Some(v) = como_Vector(o) { return vector_interpolado(v, irow, x); }
        let t = if let Some(t) = como_RealTier(o) { t } else { grada(o, irow)? };
        Ok(RealTier_getValueAtTime(t, x))
    }
    fn v_hasGetFunction2(&self) -> bool { let x = self.dato(); como_Sound(x).is_some() || (como_Matrix(x).is_some() && como_Vector(x).is_none()) }
    fn v_getFunction2(&self, x: f64, y: f64) -> R<f64> {
        if let Some(s) = como_Sound(self.dato()) {
            let c = praat_numeros::Melder_ifloor(y)?;
            return if c < 0 || c > s.ny || y != c as f64 { Ok(0.0) } else { vector_interpolado(s, c, x) };
        }
        let Some(m) = como_Matrix(self.dato()) else { return Ok(f64::NAN) };
        matriz_interpolada(m, x, y)
    }
}
impl Atributos for dyn Data { fn dato(&self) -> &dyn Data { self } }
impl Atributos for Box<dyn Data> { fn dato(&self) -> &dyn Data { self.as_ref() } }

fn funcion(x: &dyn Data) -> Option<&PraatPictureFunction> { x.as_any().downcast_ref() }
fn foto(x: &dyn Data) -> Option<&Photo> { x.as_any().downcast_ref() }
fn etiqueta(v: &[Option<String>], i: i64) -> Option<String> { v.get(usize::try_from(i - 1).ok()?).map(|s| s.clone().unwrap_or_default()) }
fn busca<'a>(v: impl Iterator<Item = &'a Option<String>>, label: &str) -> f64 { v.enumerate().find(|(_, s)| s.as_deref() == Some(label)).map_or(0.0, |(i, _)| i as f64 + 1.0) }
fn grada(x: &dyn Data, irow: i64) -> R<&RealTier> {
    match x.as_any().downcast_ref::<FormantGrid>().and_then(|f| f.formants.at.get(usize::try_from(irow - 1).ok()?)) { Some(t) => Ok(t), None => throw("Formant number out of range.") } // el original leería fuera del arreglo
}
/// structVector :: v_getVector. Con más de dos canales la media se hace en precisión ampliada, como el original.
fn vector_columna(v: &Vector, irow: i64, icol: i64) -> R<f64> {
    if icol < 1 || icol > v.nx { return Ok(0.0); }
    let c = icol as usize;
    if v.ny == 1 { return Ok(v.z[(1, c)]); }
    if irow == 0 {
        if v.ny == 2 { return Ok(0.5 * (v.z[(1, c)] + v.z[(2, c)])); }
        let columna: Vec<f64> = (1..=v.ny as usize).map(|i| v.z[(i, c)]).collect();
        return crate::puente::NUMmean(&columna);
    }
    if irow < 0 || irow > v.ny { return throw("Channel number out of range."); } // Melder_assert en el original
    Ok(v.z[(irow as usize, c)])
}
fn vector_interpolado(v: &Vector, irow: i64, x: f64) -> R<f64> {
    let real = (x - v.x1) / v.dx + 1.0;
    if real.is_nan() || real.abs() > 9e18 { return throw(format!("When rounding down the real value {}, the result cannot be represented in an integer.", crate::ejecucion::d(real))); }
    let i = real.floor();
    let fase = real - i;
    // Fundido (FMA) como en el Praat.exe de Windows: comprobado con pruebas/interpolacion.praat.
    Ok((1.0 - fase).mul_add(vector_columna(v, irow, i as i64)?, fase * vector_columna(v, irow, i as i64 + 1)?))
}
fn matriz_interpolada(m: &Matrix, x: f64, y: f64) -> R<f64> {
    let (rrow, rcol) = ((y - m.y1) / m.dy + 1.0, (x - m.x1) / m.dx + 1.0);
    let (r, c) = (praat_numeros::Melder_ifloor(rrow)?, praat_numeros::Melder_ifloor(rcol)?);
    let (dr, dc) = (rrow - r as f64, rcol - c as f64);
    let z = |r: i64, c: i64| if r < 1 || r > m.ny || c < 1 || c > m.nx { 0.0 } else { m.z[(r as usize, c as usize)] };
    // Fundido, como arriba.
    let s = ((1.0 - dr) * (1.0 - dc)).mul_add(z(r, c), dr * (1.0 - dc) * z(r + 1, c));
    Ok((dr * dc).mul_add(z(r + 1, c + 1), ((1.0 - dr) * dc).mul_add(z(r, c + 1), s)))
}
pub fn RealTier_getValueAtTime(t: &RealTier, x: f64) -> f64 {
    let p = &t.points.at;
    let (Some(a), Some(b)) = (p.first(), p.last()) else { return f64::NAN };
    if x <= a.number { return a.value; }
    if x >= b.number { return b.value; }
    if x.is_nan() { return f64::NAN; }
    let i = p.partition_point(|q| q.number <= x); // AnyTier_timeToLowIndex
    let (l, r) = (&p[i - 1], &p[i]);
    if x == r.number { r.value } else if l.number == r.number { 0.5 * (l.value + r.value) } else { l.value + (x - l.number) * (r.value - l.value) / (r.number - l.number) }
}
