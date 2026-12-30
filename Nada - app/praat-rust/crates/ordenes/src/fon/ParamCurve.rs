// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/ParamCurve.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn ParamCurve_init(me: &mut ParamCurve, x: &Sound, y: &Sound) -> R<()> {
    if x.xmax <= y.xmin || x.xmin >= y.xmax {
        return throw("Domains do not overlap.");
    }
    me.x = Some(Box::new(copia(x)));
    me.y = Some(Box::new(copia(y)));
    me.xmin = if x.xmin > y.xmin { x.xmin } else { y.xmin };
    me.xmax = if x.xmax < y.xmax { x.xmax } else { y.xmax };
    Ok(())
}
pub fn ParamCurve_create(x: &Sound, y: &Sound) -> R<ParamCurve> {
    (|| -> R<ParamCurve> {
        let mut me = ParamCurve::default();
        ParamCurve_init(&mut me, x, y)?;
        Ok(me)
    })().context(|| "ParamCurve not created.".into())
}
pub fn ParamCurve_swapXY(me: &mut ParamCurve) { let help = me.x.take(); me.x = me.y.take(); me.y = help; }

