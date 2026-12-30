// SPDX-License-Identifier: GPL-3.0-or-later
//! artsynth/Artword_Speaker_to_Sound.cpp. Copyright (C) 1992-2005,2007,2008,2011,2012,2015-2017,2019,2021 Paul Boersma
use super::*;
use praat_objetos::clases::{Artword, Speaker};
use praat_melder::progreso::Monitor;

type DibujaTracto = fn(&[f64; 78], &[f64; 78], &[f64; 78]);
thread_local! {
    static TRACTO: std::cell::Cell<Option<DibujaTracto>> = const { std::cell::Cell::new(None) };
}
pub fn instala_dibujo_tracto(dibuja: Option<DibujaTracto>) { TRACTO.set(dibuja); }

/// Devuelve el sonido y, por cada tubo pedido que exista, su anchura, presión o velocidad.
fn sintetiza(artword: &mut Artword, speaker: &Speaker, fsamp: f64, oversampling: i64, pedidos: [i64; 9]) -> R<(Sound, Vec<Option<Sound>>)> {
    let nombre = messageName(artword);
    (|| -> R<(Sound, Vec<Option<Sound>>)> {
        let mut result = Sound_createSimple(1, artword.totalTime, fsamp)?;
        let numberOfSamples = result.nx;
        let Dt = 1.0 / fsamp / oversampling as f64;
        let rho0 = 1.14;
        let c = 353.0;
        let onebyc2 = 1.0 / (c * c);
        let rho0c2 = rho0 * c * c;
        let halfDt = 0.5 * Dt;
        let twoDt = 2.0 * Dt;
        let halfc2Dt = 0.5 * c * c * Dt;
        let twoc2Dt = 2.0 * c * c * Dt;
        let onebytworho0 = 1.0 / (2.0 * rho0);
        let Dtbytworho0 = Dt / (2.0 * rho0);
        let mut tension = 0.0;
        let mut rrad = 0.0;
        let mut onebygrad = 0.0;
        let mut art = Art_create();
        let mut T = Speaker_to_Delta(speaker);
        let _monitor = Monitor::nuevo("Articulatory synthesis")?;
        let dibuja = TRACTO.get().filter(|_| Monitor::activo());
        let mut minimo = [100.0; 78];
        let mut maximo = [-100.0; 78];
        Artword_intoArt(artword, &mut art, 0.0);
        Art_Speaker_intoDelta(&art, speaker, &mut T);
        let M = 89;
        let mut trazas = vec![];
        for i in pedidos { trazas.push(if i > 0 && i <= M { Some(Sound_createSimple(1, artword.totalTime, fsamp)?) } else { None }) }
        for m in 1..=M {
            let t = (m) as usize;
            if T[t].left1 == 0 && T[t].right1 == 0 {
                continue;
            }
            T[t].Dx = T[t].Dxeq;
            T[t].dDxdt = 0.0;
            T[t].Dy = T[t].Dyeq;
            T[t].dDydt = 0.0;
            T[t].Dz = T[t].Dzeq;
            T[t].A = T[t].Dz * (if T[t].Dy >= T[t].dy { T[t].Dy + Dymin } else { if T[t].Dy <= -T[t].dy { Dymin } else { (T[t].dy + T[t].Dy) * (T[t].dy + T[t].Dy) / (4.0 * T[t].dy) + Dymin } });
            T[t].Jright = 0.0;
            T[t].Jleft = T[t].Jright;
            T[t].Qright = rho0c2;
            T[t].Qleft = T[t].Qright;
            T[t].pright = 0.0;
            T[t].pleft = T[t].pright;
            T[t].Kright = 0.0;
            T[t].Kleft = T[t].Kright;
            T[t].V = T[t].A * T[t].Dx;
        }
        for sample in 1..=numberOfSamples {
            let time = (sample - 1) as f64 / fsamp;
            Artword_intoArt(artword, &mut art, time);
            Art_Speaker_intoDelta(&art, speaker, &mut T);
            if sample % 100 == 0 {
                if let Some(dibuja) = dibuja {
                    let mut area = [0.0; 78];
                    for i in 0..78 {
                        area[i] = T[i + 1].A;
                        if area[i] < minimo[i] { minimo[i] = area[i]; }
                        if area[i] > maximo[i] { maximo[i] = area[i]; }
                    }
                    dibuja(&minimo, &maximo, &area);
                    Monitor::avisa(sample as f64 / numberOfSamples as f64,
                        &format!("Articulatory synthesis: {} seconds", praat_melder::ftoa::half(time)))?;
                }
            }
            for n in 1..=oversampling {
                for m in 1..=M {
                    let t = (m) as usize;
                    if T[t].left1 == 0 && T[t].right1 == 0 {
                        continue;
                    }
                    T[t].Dxnew = T[t].Dx;
                    if T[t].left1 != 0 && T[T[t].left1].right2 != 0 {
                        T[t].Dxnew = T[T[t].left1].Dxnew;
                    }
                    T[t].Dz = T[t].Dzeq;
                    T[t].eleft = (T[t].Qleft - T[t].Kleft) * T[t].V;
                    T[t].eright = (T[t].Qright - T[t].Kright) * T[t].V;
                    T[t].e = 0.5 * (T[t].eleft + T[t].eright);
                    T[t].p = 0.5 * (T[t].pleft + T[t].pright);
                    T[t].DeltaP = T[t].e / T[t].V - rho0c2;
                    T[t].v = T[t].p / fma(onebyc2, T[t].DeltaP, rho0);
                    {
                        let mut dDy = T[t].Dyeq - T[t].Dy;
                        let cubic = T[t].k3 * dDy * dDy;
                        let (l1, l2, r1, r2) = (T[t].left1, T[t].left2, T[t].right1, T[t].right2);
                        tension = dDy * (T[t].k1 + cubic);
                        T[t].B = 2.0 * T[t].Brel * sqrt(T[t].mass * fma(3.0, cubic, T[t].k1));
                        if T[t].k1left1 != 0.0 && l1 != 0 {
                            tension = fma(T[t].k1left1 * T[t].k1, (dDy - (T[l1].Dyeq - T[l1].Dy)), tension);
                        }
                        if T[t].k1left2 != 0.0 && l2 != 0 {
                            tension = fma(T[t].k1left2 * T[t].k1, (dDy - (T[l2].Dyeq - T[l2].Dy)), tension);
                        }
                        if T[t].k1right1 != 0.0 && r1 != 0 {
                            tension = fma(T[t].k1right1 * T[t].k1, (dDy - (T[r1].Dyeq - T[r1].Dy)), tension);
                        }
                        if T[t].k1right2 != 0.0 && r2 != 0 {
                            tension = fma(T[t].k1right2 * T[t].k1, (dDy - (T[r2].Dyeq - T[r2].Dy)), tension);
                        }
                    }
                    if T[t].Dy < T[t].dy {
                        if T[t].Dy >= -T[t].dy {
                            let dDy = T[t].dy - T[t].Dy;
                            let dDy2 = dDy * dDy;
                            tension = fma(dDy2 / (4.0 * T[t].dy), fma(0.5 * T[t].s3, dDy2, T[t].s1), tension);
                            T[t].B = fma(2.0 * dDy / (2.0 * T[t].dy), sqrt(T[t].mass * fma(T[t].s3, dDy2, T[t].s1)), T[t].B);
                        } else {
                            tension = fma(-T[t].Dy, fma(T[t].s3, fma(T[t].Dy, T[t].Dy, T[t].dy * T[t].dy), T[t].s1), tension);
                            T[t].B = fma(2.0, sqrt(T[t].mass * fma(T[t].s3, fma(3.0 * T[t].Dy, T[t].Dy, T[t].dy * T[t].dy), T[t].s1)), T[t].B);
                        }
                    }
                    T[t].dDydtnew = fma(Dt / T[t].mass, fma(2.0 * T[t].DeltaP * T[t].Dz, T[t].Dx, tension), T[t].dDydt) / (1.0 + T[t].B * Dt / T[t].mass);
                    T[t].Dynew = fma(T[t].dDydtnew, Dt, T[t].Dy);
                    T[t].Anew = T[t].Dz * (if T[t].Dynew >= T[t].dy { T[t].Dynew + Dymin } else { if T[t].Dynew <= -T[t].dy { Dymin } else { (T[t].dy + T[t].Dynew) * (T[t].dy + T[t].Dynew) / (4.0 * T[t].dy) + Dymin } });
                    T[t].Ahalf = 0.5 * (T[t].A + T[t].Anew);
                    T[t].Dxhalf = 0.5 * (T[t].Dxnew + T[t].Dx);
                    T[t].Vnew = T[t].Anew * T[t].Dxnew;
                    {
                        let oneByDyav = T[t].Dz / T[t].A;
                        if T[t].Dy < 0.0 {
                            T[t].R = 12.0 * 1.86e-5 / fma(T[t].dy, T[t].dy, Dymin * Dymin);
                        } else {
                            T[t].R = 12.0 * 1.86e-5 * T[t].parallel * T[t].parallel / fma(T[t].Dy + Dymin, T[t].Dy + Dymin, T[t].dy * T[t].dy);
                        }
                        T[t].R = fma(0.3 * T[t].parallel, oneByDyav, T[t].R);
                    }
                    T[t].r = (1.0 + T[t].R * Dt / rho0) * T[t].Dxhalf / T[t].Anew;
                    T[t].ehalf = fma(halfc2Dt, (T[t].Jleft - T[t].Jright), T[t].e);
                    T[t].phalf = (T[t].p + halfDt * (T[t].Qleft - T[t].Qright) / T[t].Dx) / fma(Dtbytworho0, T[t].R, 1.0);
                    T[t].Jhalf = T[t].phalf * T[t].Ahalf;
                    T[t].Qhalf = fma(onebytworho0 * T[t].phalf, T[t].phalf, T[t].ehalf / (T[t].Ahalf * T[t].Dxhalf));
                }
                for m in 1..=M {
                    let l = m as usize; let (r1, r2) = (T[l].right1, T[l].right2); let r = r1;
                    let l1 = l; let l2 = if r != 0 { T[r].left2 } else { 0 };
                    if T[l].left1 == 0 {
                        if r == 0 {
                            continue;
                        }
                        T[l].Jleftnew = 0.0;
                        T[l].Qleftnew = fma(-twoc2Dt, T[l].Jhalf, T[l].eleft) / T[l].Vnew;
                    }
                    if r == 0 {
                        rrad = 1.0 - c * Dt / 0.02;
                        onebygrad = 1.0 / (1.0 + c * Dt / 0.02);
                        T[l].prightnew = fma(fma(c, onebygrad, T[l].Dxhalf / Dt), T[l].pright, 2.0 * fma(-(T[l].Qright - rho0c2), onebygrad, (T[l].Qhalf - rho0c2))) / fma(c, onebygrad, T[l].r * T[l].Anew / Dt);
                        T[l].Jrightnew = T[l].prightnew * T[l].Anew;
                        T[l].Qrightnew = fma(fma(rrad, (T[l].Qright - rho0c2), c * (T[l].prightnew - T[l].pright)), onebygrad, rho0c2);
                    } else if l2 == 0 && r2 == 0 {
                        if T[l].v > criticalVelocity && T[l].A < T[r].A {
                            T[l].Pturbrightnew = -0.5 * rho0 * (T[l].v - criticalVelocity) * (1.0 - T[l].A / T[r].A) * (1.0 - T[l].A / T[r].A) * T[l].v;
                            if T[l].Pturbrightnew != 0.0 {
                                T[l].Pturbrightnew *= NUMrandomGauss(1.0, noiseFactor);
                            }
                        }
                        if T[r].v < -criticalVelocity && T[r].A < T[l].A {
                            T[l].Pturbrightnew = 0.5 * rho0 * (T[r].v + criticalVelocity) * (1.0 - T[r].A / T[l].A) * (1.0 - T[r].A / T[l].A) * T[r].v;
                            if T[l].Pturbrightnew != 0.0 {
                                T[l].Pturbrightnew *= NUMrandomGauss(1.0, noiseFactor);
                            }
                        }
                        T[r].Jleftnew = fma(twoDt, (T[l].Qhalf - T[r].Qhalf + T[l].Pturbright), fma(T[l].Dxhalf, T[l].pright, T[r].Dxhalf * T[r].pleft)) / (T[l].r + T[r].r);
                        T[l].Jrightnew = T[r].Jleftnew;
                        T[l].prightnew = T[l].Jrightnew / T[l].Anew;
                        T[r].pleftnew = T[r].Jleftnew / T[r].Anew;
                        T[l].Krightnew = onebytworho0 * T[l].prightnew * T[l].prightnew;
                        T[r].Kleftnew = onebytworho0 * T[r].pleftnew * T[r].pleftnew;
                        T[l].Qrightnew = fma(T[r].Kleftnew - T[l].Pturbrightnew, T[r].Vnew, fma(T[l].Krightnew, T[l].Vnew, fma(twoc2Dt, (T[l].Jhalf - T[r].Jhalf), T[l].eright + T[r].eleft))) / (T[l].Vnew + T[r].Vnew);
                        T[r].Qleftnew = T[l].Qrightnew + T[l].Pturbrightnew;
                    } else if r2 != 0 {
                        T[r1].Jleftnew = fma(T[r1].Jleft * T[r1].Dxhalf, (1.0 / (T[l].A + T[r2].A) + 1.0 / T[r1].A), twoDt * (fma(T[l].Ahalf, T[l].Qhalf, T[r2].Ahalf * T[r2].Qhalf) / (T[l].Ahalf + T[r2].Ahalf) - T[r1].Qhalf)) / (1.0 / (1.0 / T[l].r + 1.0 / T[r2].r) + T[r1].r);
                        T[r2].Jleftnew = fma(T[r2].Jleft * T[r2].Dxhalf, (1.0 / (T[l].A + T[r1].A) + 1.0 / T[r2].A), twoDt * (fma(T[l].Ahalf, T[l].Qhalf, T[r1].Ahalf * T[r1].Qhalf) / (T[l].Ahalf + T[r1].Ahalf) - T[r2].Qhalf)) / (1.0 / (1.0 / T[l].r + 1.0 / T[r1].r) + T[r2].r);
                        T[l].Jrightnew = T[r1].Jleftnew + T[r2].Jleftnew;
                        T[l].prightnew = T[l].Jrightnew / T[l].Anew;
                        T[r1].pleftnew = T[r1].Jleftnew / T[r1].Anew;
                        T[r2].pleftnew = T[r2].Jleftnew / T[r2].Anew;
                        T[l].Krightnew = onebytworho0 * T[l].prightnew * T[l].prightnew;
                        T[r1].Kleftnew = onebytworho0 * T[r1].pleftnew * T[r1].pleftnew;
                        T[r2].Kleftnew = onebytworho0 * T[r2].pleftnew * T[r2].pleftnew;
                        T[r2].Qleftnew = fma(T[r2].Kleftnew, T[r2].Vnew, fma(T[r1].Kleftnew, T[r1].Vnew, fma(T[l].Krightnew, T[l].Vnew, fma(twoc2Dt, (T[l].Jhalf - T[r1].Jhalf - T[r2].Jhalf), T[l].eright + T[r1].eleft + T[r2].eleft)))) / (T[l].Vnew + T[r1].Vnew + T[r2].Vnew);
                        T[r1].Qleftnew = T[r2].Qleftnew;
                        T[l].Qrightnew = T[r1].Qleftnew;
                    } else {
                        T[l1].Jrightnew = fma(T[l1].Jright * T[l1].Dxhalf, (1.0 / (T[r].A + T[l2].A) + 1.0 / T[l1].A), -(twoDt * (fma(T[r].Ahalf, T[r].Qhalf, T[l2].Ahalf * T[l2].Qhalf) / (T[r].Ahalf + T[l2].Ahalf) - T[l1].Qhalf))) / (1.0 / (1.0 / T[r].r + 1.0 / T[l2].r) + T[l1].r);
                        T[l2].Jrightnew = fma(T[l2].Jright * T[l2].Dxhalf, (1.0 / (T[r].A + T[l1].A) + 1.0 / T[l2].A), -(twoDt * (fma(T[r].Ahalf, T[r].Qhalf, T[l1].Ahalf * T[l1].Qhalf) / (T[r].Ahalf + T[l1].Ahalf) - T[l2].Qhalf))) / (1.0 / (1.0 / T[r].r + 1.0 / T[l1].r) + T[l2].r);
                        T[r].Jleftnew = T[l1].Jrightnew + T[l2].Jrightnew;
                        T[r].pleftnew = T[r].Jleftnew / T[r].Anew;
                        T[l1].prightnew = T[l1].Jrightnew / T[l1].Anew;
                        T[l2].prightnew = T[l2].Jrightnew / T[l2].Anew;
                        T[r].Kleftnew = onebytworho0 * T[r].pleftnew * T[r].pleftnew;
                        T[l1].Krightnew = onebytworho0 * T[l1].prightnew * T[l1].prightnew;
                        T[l2].Krightnew = onebytworho0 * T[l2].prightnew * T[l2].prightnew;
                        T[l2].Qrightnew = fma(T[l2].Krightnew, T[l2].Vnew, fma(T[l1].Krightnew, T[l1].Vnew, fma(T[r].Kleftnew, T[r].Vnew, fma(twoc2Dt, (T[l1].Jhalf + T[l2].Jhalf - T[r].Jhalf), T[r].eleft + T[l1].eright + T[l2].eright)))) / (T[r].Vnew + T[l1].Vnew + T[l2].Vnew);
                        T[l1].Qrightnew = T[l2].Qrightnew;
                        T[r].Qleftnew = T[l1].Qrightnew;
                    }
                }
                if n == (oversampling + 1) / 2 {
                    let mut out = 0.0;
                    for m in 1..=M {
                        let t = (m) as usize;
                        out = fma(rho0 * T[t].Dx * T[t].Dz * T[t].dDydt * Dt, 1000.0, out);
                        if T[t].right1 == 0 {
                            out += T[t].Jrightnew - T[t].Jright;
                        }
                    }
                    out /= 4.0 * NUMpi * 0.4 * Dt; result.z[(1, sample as usize)] = out;
                    for (k, (i, s)) in pedidos.iter().zip(&mut trazas).enumerate() { if let Some(s) = s { let t = &T[*i as usize]; s.z[(1, sample as usize)] = [t.Dy, t.DeltaP, t.v][k / 3] } }
                }
                for m in 1..=M {
                    let t = (m) as usize;
                    T[t].Jleft = T[t].Jleftnew;
                    T[t].Jright = T[t].Jrightnew;
                    T[t].Qleft = T[t].Qleftnew;
                    T[t].Qright = T[t].Qrightnew;
                    T[t].Dy = T[t].Dynew;
                    T[t].dDydt = T[t].dDydtnew;
                    T[t].A = T[t].Anew;
                    T[t].Dx = T[t].Dxnew;
                    T[t].dDxdt = T[t].dDxdtnew;
                    T[t].eleft = T[t].eleftnew;
                    T[t].eright = T[t].erightnew;
                    T[t].pleft = T[t].pleftnew;
                    T[t].pright = T[t].prightnew;
                    T[t].Kleft = T[t].Kleftnew;
                    T[t].Kright = T[t].Krightnew;
                    T[t].V = T[t].Vnew;
                    T[t].Pturbright = T[t].Pturbrightnew;
                }
            }
        }
        Ok((result, trazas))
    })().context(|| format!("{} & {}: articulatory synthesis not performed.", nombre, messageName(speaker)))
}

pub fn Artword_Speaker_to_Sound(artword: &mut Artword, speaker: &Speaker, fsamp: f64, oversampling: i64, out_w1: Option<&mut Option<Sound>>, iw1: i64, out_w2: Option<&mut Option<Sound>>, iw2: i64, out_w3: Option<&mut Option<Sound>>, iw3: i64, out_p1: Option<&mut Option<Sound>>, ip1: i64, out_p2: Option<&mut Option<Sound>>, ip2: i64, out_p3: Option<&mut Option<Sound>>, ip3: i64, out_v1: Option<&mut Option<Sound>>, iv1: i64, out_v2: Option<&mut Option<Sound>>, iv2: i64, out_v3: Option<&mut Option<Sound>>, iv3: i64) -> R<Sound> {
    let (sound, traces) = sintetiza(artword, speaker, fsamp, oversampling, [iw1, iw2, iw3, ip1, ip2, ip3, iv1, iv2, iv3])?;
    for (out, trace) in [out_w1, out_w2, out_w3, out_p1, out_p2, out_p3, out_v1, out_v2, out_v3].into_iter().zip(traces) {
        if let Some(dest) = out { *dest = trace }
    }
    Ok(sound)
}
