// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/praat_Artsynth.cpp (Paul Boersma).
use super::*;
use praat_algoritmos::artsynth::{Art_Speaker_to_VocalTract::*, Articulation::*, Artword::*, Artword_Speaker_to_Sound::*, Artword_to_Art::*, Speaker::*};
use praat_objetos::clases::*;
pub fn apunta(t: &mut Tabla) {
    t.insert("NEW1_Art_create", |c| { let n = c.a.s("name").to_string(); c.nuevo(Art_create(), &n) });
    t.insert("NEW1_Artword_create", |c| { let n = c.a.s("name").to_string(); let d = c.a.r("duration"); c.nuevo(Artword_create(d), &n) });
    t.insert("NEW1_Speaker_create", |c| { let n = c.a.s("name").to_string(); let r = Speaker_create(c.a.s("kindOfSpeaker"), c.a.s("numberOfTubesInGlottis").parse().unwrap_or(0)); c.nuevo(r, &n) });
    t.insert("REAL_Artword_getTarget", |c| { let (x, m) = (c.a.r("time"), c.a.i("muscle")); let o = c.uno::<Artword>().0; let r = Artword_getTarget(&mut cambia::<Artword>(&o), m, x); c.real(r, ""); Ok(()) });
    t.insert("MODIFY_EACH_Artword_setTarget", |c| {
        let (x, y, m) = (c.a.r("time"), c.a.r("targetValue"), c.a.i("muscle")); if x < 0.0 { return throw("The specified time should not be less than 0.") }
        c.modifica_cada::<Artword>(|_, o| Artword_setTarget(&mut cambia::<Artword>(o), m, x, y))
    });
    t.insert("CONVERT_EACH_Artword_to_Art", |c| { let x = c.a.r("time"); for (o, n) in c.todos::<Artword>() { let r = Artword_to_Art(&mut cambia::<Artword>(&o), x); c.nuevo(r, &n)? } Ok(()) });
    t.insert("CONVERT_TWO_Art_Speaker_to_VocalTract", |c| { let (a, b) = (c.uno::<Art>(), c.uno::<Speaker>()); let r = Art_Speaker_to_VocalTract(&ver::<Art>(&a.0), &ver::<Speaker>(&b.0))?; c.nuevo(r, &format!("{}_{}", a.1, b.1)) });
    t.insert("NEW1_Artword_Speaker_to_Sound", |c| {
        let q: [i64; 9] = ["width1", "width2", "width3", "pressure1", "pressure2", "pressure3", "velocity1", "velocity2", "velocity3"].map(|x| c.a.i(x));
        let (f, k) = (c.a.r("samplingFrequency"), c.a.i("oversamplingFactor")); let (a, b) = (c.uno::<Artword>(), c.uno::<Speaker>());
        let mut v: [Option<Sound>; 9] = Default::default();
        let s = { let [w1, w2, w3, p1, p2, p3, v1, v2, v3] = v.each_mut().map(Some);
            Artword_Speaker_to_Sound(&mut cambia::<Artword>(&a.0), &ver::<Speaker>(&b.0), f, k, w1, q[0], w2, q[1], w3, q[2], p1, q[3], p2, q[4], p3, q[5], v1, q[6], v2, q[7], v3, q[8])? };
        c.nuevo(s, &format!("{}_{}", a.1, b.1))?;
        for (j, (s, k)) in v.into_iter().zip(q).enumerate() { if k != 0 { match s { Some(s) => c.nuevo(s, &format!("{}{k}", ["width", "pressure", "velocity"][j / 3]))?, None => return throw(crate::comun::NULO) } } }
        Ok(())
    });
}
