// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/IntensityTier.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn IntensityTier_create(tmin: f64, tmax: f64) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let mut me = IntensityTier::default();
        RealTier_init(&mut me, tmin, tmax);
        Ok(me)
    })().context(|| "IntensityTier not created.".into())
}
// REVISAR: nombre classIntensityTier
pub fn PointProcess_upto_IntensityTier(me: &PointProcess, intensity: f64) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let thee = PointProcess_upto_RealTier::<IntensityTier>(me, intensity)?;
        Ok(thee)
    })().context(|| format!("{}: not converted to IntensityTier.", messageName(me)))
}
// REVISAR: nombre classIntensityTier
pub fn Intensity_downto_IntensityTier(me: &Intensity) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let thee = Vector_to_RealTier::<IntensityTier>(me, 1)?;
        Ok(thee)
    })().context(|| format!("{}: not converted to IntensityTier.", messageName(me)))
}
// REVISAR: nombre classIntensityTier
pub fn Intensity_to_IntensityTier_peaks(me: &Intensity) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let thee = Vector_to_RealTier_peaks::<IntensityTier>(me, 1)?;
        Ok(thee)
    })().context(|| format!("{}: peaks not converted to IntensityTier.", messageName(me)))
}
// REVISAR: nombre classIntensityTier
pub fn Intensity_to_IntensityTier_valleys(me: &Intensity) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let thee = Vector_to_RealTier_valleys::<IntensityTier>(me, 1)?;
        Ok(thee)
    })().context(|| format!("{}: valleys not converted to IntensityTier.", messageName(me)))
}
pub fn Intensity_PointProcess_to_IntensityTier(me: &Intensity, pp: &PointProcess) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let temp = Intensity_downto_IntensityTier(me)?;
        let thee = IntensityTier_PointProcess_to_IntensityTier(&temp, pp)?;
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to IntensityTier.", messageName(me), messageName(pp)))
}
pub fn IntensityTier_PointProcess_to_IntensityTier(me: &IntensityTier, pp: &PointProcess) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        if me.points.at.len() as i64 == 0 {
            return throw("No intensity points.");
        }
        let mut thee = IntensityTier_create(pp.xmin, pp.xmax)?;
        RealTier_PointProcess_into_RealTier(me, pp, &mut thee)?;
        Ok(thee)
    })().context(|| format!("{} & {}: not converted to IntensityTier.", messageName(me), messageName(pp)))
}
pub fn IntensityTier_downto_TableOfReal(me: &IntensityTier) -> R<TableOfReal> {
    Ok(RealTier_downto_TableOfReal(me, "Time (s)", "Intensity (dB)")?)
}
pub fn Sound_IntensityTier_multiply_inplace(me: &mut Sound, intensity: &IntensityTier) {
    if intensity.points.at.len() as i64 == 0 {
        return;
    }
    for isamp in 1..=me.nx {
        let t = fma((isamp - 1) as f64, me.dx, me.x1);
        let factor = pow(10.0, RealTier_getValueAtTime(intensity, t) / 20.0);
        for channel in 1..=me.ny {
            me.z[p(channel, isamp)] *= factor;
        }
    }
}
pub fn Sound_IntensityTier_multiply(me: &Sound, intensity: &IntensityTier, scaleTo09: bool) -> R<Sound> {
    (|| -> R<Sound> {
        let mut thee = copia(me);
        Sound_IntensityTier_multiply_inplace(&mut thee, intensity);
        if scaleTo09 {
            Vector_scale(&mut thee, 0.9)?;
        }
        Ok(thee)
    })().context(|| format!("{}: not multiplied with {}.", messageName(me), messageName(intensity)))
}
pub fn RealTier_to_IntensityTier(me: &RealTier) -> R<IntensityTier> {
    (|| -> R<IntensityTier> {
        let mut thee = IntensityTier::default();
        RealTier::v1_copy(me, &mut thee);
        Ok(thee)
    })().context(|| format!("{}: not converted to IntensityTier.", messageName(me)))
}

