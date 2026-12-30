// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Artword.cpp. Copyright (C) 1992-2009,2011,2015-2018,2020 Paul Boersma
use super::*;
use praat_objetos::clases::{Artword};
pub fn Artword_create(totalTime: f64) -> Artword {
    let mut me = Artword::default();
    me.totalTime = totalTime;
    for muscle in 1..=kArt_muscle::MAX.0 as i64 { Artword_setDefault(&mut me, muscle) }
    me
}
pub fn Artword_setDefault(me: &mut Artword, muscle: i64) {
    me.data[muscle as usize] = ArtwordData { numberOfTargets: 2, targets: vec![0.0; 2], times: vec![0.0, me.totalTime], _iTarget: 1 };
}
pub fn Artword_removeTarget(me: &mut Artword, muscle: i64, targetNumber: i16) -> R<()> {
    require((1..me.data.len() as i64).contains(&muscle), || "Invalid muscle.".into())?;
    let f = &mut me.data[muscle as usize];
    require((1..=f.numberOfTargets).contains(&targetNumber), || "Invalid target number.".into())?;
    let i = targetNumber as usize - 1;
    if targetNumber == 1 || targetNumber == f.numberOfTargets {
        f.targets[i] = 0.0;
    } else {
        f.times.remove(i);
        f.targets.remove(i);
        f.numberOfTargets -= 1;
    }
    f._iTarget = 1;
    Ok(())
}
pub fn Artword_setTarget(me: &mut Artword, muscle: i64, time: f64, target: f64) -> R<()> {
    require((1..me.data.len() as i64).contains(&muscle), || "Invalid muscle.".into())?;
    let nombre = messageName(me);
    let time = if time < 0.0 { 0.0 } else if time > me.totalTime { me.totalTime } else { time };
    let f = &mut me.data[muscle as usize];
    let i = f.times.iter().take_while(|t| **t < time).count();
    if f.times[i] == time { f.targets[i] = target; return Ok(()) }
    if f.numberOfTargets == i16::MAX { return throw("An Artword cannot have more than 32767 targets.").context(|| format!("{nombre}: target not set.")) }
    f.times.insert(i, time); f.targets.insert(i, target); f.numberOfTargets += 1;
    Ok(())
}
pub fn Artword_getTarget(me: &mut Artword, muscle: i64, time: f64) -> f64 {
    let f = &mut me.data[muscle as usize];
    let mut n = if f._iTarget == 0 { 1 } else { f._iTarget as i64 };
    while time > f.times[u(n + 1)] && n < f.numberOfTargets as i64 - 1 { n += 1 }
    while time < f.times[u(n)] && n > 1 { n -= 1 }
    f._iTarget = n as i16;
    f.targets[u(n)] + (time - f.times[u(n)]) * (f.targets[u(n + 1)] - f.targets[u(n)]) / (f.times[u(n + 1)] - f.times[u(n)])
}
pub fn Artword_intoArt(me: &mut Artword, art: &mut Art, time: f64) { for m in 1..=kArt_muscle::MAX.0 as i64 { art.art[m as usize] = Artword_getTarget(me, m, time) } }
