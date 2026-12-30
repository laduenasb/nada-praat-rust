// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Sound_PointProcess.cpp (Paul Boersma), sin los dibujos.
use super::*;
// REVISAR: función Melder_iround_tieDown
pub fn Sound_PointProcess_to_SoundEnsemble_correlate(me: &Sound, thee: &PointProcess, fromLag: f64, toLag: f64) -> R<Sound> {
    (|| -> R<Sound> {
        if me.ny > 1 {
            return throw("Sound should be mono.");
        }
        let numberOfPoints = thee.nt;
        let hisDuration = toLag - fromLag;
        let numberOfSamples = Melder_ifloor(hisDuration / me.dx)? + 1;
        if numberOfSamples < 1 {
            return throw("Time window too short.");
        }
        let midTime = 0.5 * (fromLag + toLag);
        let hisPhysicalDuration = numberOfSamples as f64 * me.dx;
        let firstTime = fma(0.5, me.dx, fma(-0.5, hisPhysicalDuration, midTime));
        let mut him = Sound_create(numberOfPoints, fromLag, toLag, numberOfSamples, me.dx, firstTime)?;
        for ipoint in 1..=numberOfPoints {
            let myTimeOfPoint = thee.t[u(ipoint)];
            let hisTimeOfPoint = 0.0;
            let mySample = 1.0 + (myTimeOfPoint - me.x1) / me.dx;
            let hisSample = 1.0 + (hisTimeOfPoint - him.x1) / me.dx;
            let sampleDifference = Melder_iround_tieDown(mySample - hisSample)?;
            for isample in 1..=numberOfSamples {
                let jsample = isample + sampleDifference;
                him.z[p(ipoint, isample)] = if jsample < 1 || jsample > me.nx { 0.0 } else { me.z[p(1, jsample)] };
            }
        }
        Ok(him)
    })().context(|| format!("{} & {}: Sound ensemble not created.", messageName(me), messageName(thee)))
}

