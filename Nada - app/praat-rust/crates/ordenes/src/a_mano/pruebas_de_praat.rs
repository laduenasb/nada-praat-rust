// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Praat_tests.cpp (Paul Boersma): las pruebas de velocidad. Los tiempos son los de esta traducción.
//! De ThingAuto (asignaciones de punteros de C++, con sus direcciones en stderr) no hay nada que traducir: solo sale la línea del tiempo.
use super::*;
use std::hint::black_box;
pub fn apunta(t: &mut Tabla) {
    t.insert("INFO_Praat_test", |c| {
        let ent = |x: &str| x.trim().parse::<f64>().map_or(0, |x| x as i64);   // Melder_atoi
        let (que, n, m) = (kPraatTests(c.a.i("test") as i32), ent(c.a.s("arg1")), ent(c.a.s("arg2")));
        let gauss = || -> Vec<f64> { (0..m).map(|_| NUMrandomGauss(0.0, 1.0)).collect() };
        let mut r = String::new();
        c.p.cronometro();
        let t = match que.text() {
            "_" | "CheckRandom1009_2009" => 0.0,
            "TimeRandomFraction" => { for _ in 0..n { black_box(NUMrandomFraction()); } c.p.cronometro() }
            "TimeRandomGauss" => { for _ in 0..n { black_box(NUMrandomGauss(0.0, 1.0)); } c.p.cronometro() }
            "TimeSort" => { let mut v = vec![0.0; m as usize]; c.p.cronometro(); for _ in 0..n { for x in v.iter_mut() { *x = NUMrandomFraction() } sort_e_VEC_inout(&mut v); } c.p.cronometro() / (m as f64 * (m as f64).log2()) }
            "TimeInner" => { let (x, y) = (gauss(), gauss()); let mut z = 0.0; for _ in 0..n { z += crate::x87::interior(black_box(&x), &y) } let t = c.p.cronometro() / m as f64; r = d(z) + "\n"; t }
            "TimeSum" => { let x = gauss(); let mut z = 0.0; for _ in 0..n { z += crate::x87::suma(black_box(&x)) } let t = c.p.cronometro() / m as f64; r = d(z) + "\n"; t }
            "TimeMean" => { let x = gauss(); let mut z = 0.0; for _ in 0..n { z += crate::x87::media(black_box(&x)) } let t = c.p.cronometro() / m as f64; r = d(z) + "\n"; t }
            "TimeAlloc" | "TimeAlloc0" => { for _ in 0..n { black_box(vec![0.0; m as usize]); } c.p.cronometro() / m as f64 }
            "TimeZero" => { let mut v = vec![0.0; m as usize]; let mut z = 0.0; for _ in 0..n { for (i, x) in v.iter_mut().enumerate() { *x = i as f64 + 1.0 } z += if m >= 2 { black_box(&v)[m as usize - 2] } else { 0.0 } } let t = c.p.cronometro() / m as f64; r = d(z) + "\n"; t }
            "TimeMalloc" | "TimeCalloc" => { let q = if que.text() == "TimeCalloc" { 0.0 } else { c.a.s("arg3").trim().parse().unwrap_or(f64::NAN) }; let mut z = 0.0; for _ in 0..n { let v = vec![q; m as usize]; z += black_box(&v)[0] } let t = c.p.cronometro() / m as f64; r = d(z) + "\n"; t }
            "TimeInteger" => { let mut z = 0i64; for i in 1..=n { z = z.wrapping_add(black_box(i).wrapping_mul(i - 1).wrapping_mul(i - 2)) } let t = c.p.cronometro(); r = format!("{z}\n"); t }
            "TimeFloat" => { let (mut z, mut f) = (0.0, 1.0); while f <= n as f64 { z += f * (f - 1.0) * (f - 2.0); f += 1.0 } let t = c.p.cronometro(); r = d(z) + "\n"; t }
            "TimeFloatToUnsigned_builtin" | "TimeFloatToUnsigned_extern" => { let (mut z, mut f) = (0u64, 1.0); while f <= n as f64 { z += black_box(f) as i64 as u32 as u64; f += 1.0 } let t = c.p.cronometro(); r = format!("{z}\n"); t }
            "TimeUnsignedToFloat_builtin" | "TimeUnsignedToFloat_extern" => { let mut z = 0.0; for i in 1..=n as u32 { z += black_box(i) as f64 } let t = c.p.cronometro(); r = d(z) + "\n"; t }
            x if x.starts_with("TimeString") || ["TimeStrcpy", "TimeWcscpy", "TimeStr32cpy"].contains(&x) => {
                let palabra = format!("ab{}", NUMrandomInteger('a' as i64, 'z' as i64) as u8 as char);
                let mut s = String::new();
                for _ in 0..n { if x == "TimeStringMelder32_alloc" { s = String::new() } s.clear(); for _ in 0..31 { s += black_box(&palabra) } black_box(&s); }
                let t = c.p.cronometro();
                // Con cero vueltas Praat enseña el búfer sin iniciar.
                if x == "TimeStrcpy" || x == "TimeStr32cpy" { r = s + "\n" }
                t
            }
            "TimeGraphicsTextTop" => { for _ in 0..n { crate::dibujo::dibujo(c).praat_picture_open().Graphics_textTop(false, "hello world") } c.p.cronometro() }
            "TimeUndefinedNUMundefined" | "TimeUndefinedIsinfOrIsnan" | "TimeUndefined0x7FF" => { let (mut x, mut si) = (0.0, true); for i in 1..=n { x += i as f64; si &= f64::is_finite(black_box(x)) } let t = c.p.cronometro(); r = format!("{} {}\n", si as i32, d(x)); t }
            "TimeOuter##" => { let g = || (0..100).map(|_| NUMrandomGauss(0.0, 1.0)).collect::<Vec<_>>(); let (x, y) = (g(), g()); for _ in 0..n { black_box(outer_MAT(&x, &y)); } c.p.cronometro() / 1e4 }
            "invFisherQ(0.003,1,100000)" => { r = d(NUMinvFisherQ(0.003, 1.0, 100000.0)?) + "\n"; 0.0 }
            "TimeAutostring" | "TimeChar32" => { let v = ["ghdg", "jhd", "hkfjjd", "fhfj", "jhksfd", "hfjs"]; let mut z = 0; for i in 1..=n { z += black_box(v[i as usize % 6].to_string()).len() } let t = c.p.cronometro(); r = format!("{z}\n"); t }
            "TimeStdev" => { let x: Vec<f64> = (0..10000).map(|_| NUMrandomGauss(0.0, 1.0)).collect(); let mut z = 0.0; for _ in 0..n { z += crate::x87::desviacion(black_box(&x)) } let t = c.p.cronometro() / 1e4; r = d(z) + "\n"; t }
            "TimeAdd" | "TimeSin" => {
                let mut a = MAT::zero(m as usize, m as usize); a.cells.iter_mut().for_each(|x| *x = NUMrandomGauss(0.0, 1.0));
                c.p.cronometro();
                for _ in 0..n { if que.text() == "TimeAdd" { a.cells.fill(5.0) } else { sin_MAT_inout(&mut a) } black_box(&a); }
                let t = c.p.cronometro() / m as f64 / m as f64; r = d(crate::x87::suma(&a.cells)) + "\n"; t
            }
            "TimeVecAdd" => { let (x, y) = (gauss(), gauss()); let mut z = vec![0.0; m as usize]; c.p.cronometro(); for _ in 0..n { for (i, z) in z.iter_mut().enumerate() { *z = x[i] + y[i] } black_box(&z); } let t = c.p.cronometro() / m as f64; r = d(crate::x87::suma(&z)) + "\n"; t }
            "TimeMatMul" => {
                let (mut a, mut b) = (ent(c.a.s("arg3")), ent(c.a.s("arg4")));
                if a == 0 || b == 0 { (a, b) = (m, m) }
                let (mut x, mut y) = (MAT::zero(m as usize, a as usize), MAT::zero(a as usize, b as usize)); x.cells.fill(10.0); y.cells.fill(3.0);
                let mut z = MAT::zero(m as usize, b as usize);
                c.p.cronometro();
                for _ in 0..n { z = _mul_allowAllocation_MAT_out(black_box(&x), &y) }
                let k = m * a * b * 2;
                let t = c.p.cronometro() / k as f64;
                r = format!("{} computations per store\n{} should be {}\n", d(k as f64 / (m * a + a * b + m * b + 10000) as f64), d(crate::x87::suma(&z.cells)), d((m * a * b) as f64 * 30.0)); t
            }
            "ThingAuto" | "TimeNsDate" => 0.0,
            "FileInMemory_io" => { super::memoria::test_FileInMemory_io(c, &mut r)?; 0.0 }
            "TimeMedian" => { timeMedian(c, &mut r)?; 0.0 }
            "TimeSlopeSelection" => { timeSlopeSelection(c, &mut r).map_err(|e| praat_melder::MelderError(e.0 + "\n"))?; 0.0 }
            "TimeMelderClock" => { let i = std::time::Instant::now(); let mut k = 0; while i.elapsed().as_secs_f64() < 1.0 { k += 1 } r = format!("{k} per second\n"); 0.0 }
            "TimeStopwatch" => { let i = std::time::Instant::now(); for _ in 0..n { c.p.cronometro(); } i.elapsed().as_secs_f64() }
            x => return throw(format!("Pendiente de traducir: Praat test... {x}")),
        };
        c.informa(&format!("{r}{} nanoseconds per iteration\n", praat_melder::ftoa::single(t * 1e9 / n as f64))); Ok(())
    });
}
/// dwsys/NUMselect.cpp (David Weenink)
fn timeMedian(c: &mut Ctx, r: &mut String) -> R<()> {
    *r += "Old: O(n log(n)); sort, NUMquantile(0.5)\nNew: Alexandrescu (2017) O(n)\n\nn tNew tOld tOld/tNew info\n";
    for n in [11i64, 101, 501, 1001, 10001, 100001] {
        let mut p: Vec<f64> = (1..=n).map(|i| i as f64).collect();
        for que in ["increasing 1..n", "decreasing n..1", "inc-dec", "uniform(-100,100)", "gauss(0,1)"] {
            match que {
                "decreasing n..1" => for i in 0..n { p[i as usize] = (n - i) as f64 },
                // El último elemento se queda con lo que hubiera.
                "inc-dec" => for i in 0..n / 2 { p[i as usize] = (i + 1) as f64; p[(n / 2 + i) as usize] = (n / 2 - i) as f64 },
                "uniform(-100,100)" => for x in &mut p { *x = NUMrandomUniform(-100.0, 100.0) },
                "gauss(0,1)" => for x in &mut p { *x = NUMrandomGauss(0.0, 1.0) },
                _ => {}
            }
            let mut q = p.clone();
            c.p.cronometro();
            sort_e_VEC_inout(&mut q);
            let a = NUMquantile(&q, 0.5);
            let t1 = c.p.cronometro();
            let b = NUMquantile_e(&mut p, 0.5)?;
            let t2 = c.p.cronometro();
            assert_eq!(a, b);
            *r += &format!("{n} {} {} *{}* {que}\n", d(t2), d(t1), d(t1 / t2));
        }
    }
    Ok(())
}
/// dwsys/SlopeSelector.cpp (David Weenink)
fn timeSlopeSelection(c: &mut Ctx, r: &mut String) -> R<()> {
    use praat_algoritmos::dwsys::SlopeSelector::SlopeSelector_create;
    let sube = |n: i64| (0..n).map(|i| if i == n - 1 { 10.0 } else { 0.0 + i as f64 * (10.0 / (n - 1) as f64) }).collect::<Vec<f64>>();
    *r += "Old: n² slopes, sort, NUMquantile(0.5)\nNew: Matoušek (1991) O(n log(n))\n";
    SlopeSelector_create(&SPECIAL50.0, &SPECIAL50.1);
    SlopeSelector_create(&sube(50), &ONE_SPECIAL).slopeQuantile_TheilSen(0.5)?;
    *r += "n ntries tTS tSiegel tOld tOld/tTS tOld/tSiegel SlopeOld/Siegel\n";
    for n in [10i64, 50, 100, 500, 1000, 5000, 10000] {
        let x = sube(n);
        let mut y: Vec<f64> = (0..n).map(|_| NUMrandomGauss(4.0, 0.1)).collect();
        for (y, x) in y.iter_mut().zip(&x) { *y += 1.0 * x }
        let mut s = SlopeSelector_create(&x, &y);
        c.p.cronometro();
        let p1 = s.slopeQuantile_orderNSquaredWithBuffer(0.5)?;
        let t1 = c.p.cronometro();
        let p2 = s.slopeQuantile_TheilSen(0.5)?;
        let t2 = c.p.cronometro();
        let intentos = s.numberOfTries;
        assert_eq!(p1, p2);
        c.p.cronometro();
        let p3 = s.getSlope_Siegel()?;
        let t3 = c.p.cronometro();
        *r += &format!("{n} {intentos} {} {} {} *{}* {} {}\n\n\n\n\n", d(t1), d(t2), d(t3), d(t1 / t2), d(t1 / t3), d(p1 / p3));
        for _ in 0..5 {
            let p = NUMrandomUniform(0.1, 10.0);
            for (y, x) in y.iter_mut().zip(&x) { *y = p * x }
            for _ in 0..n / 10 { let i = NUMrandomInteger(1, n) as usize; y[i - 1] += NUMrandomUniform(-20.0, 20.0) }
            s.newDataPoints(&x, &y);
            let q = s.slopeQuantile_TheilSen(0.5)?;
            *r += &format!("slope:{} TS:{} {}\n", d(p), d(q), d(((q - p) / p).abs()));
        }
    }
    Ok(())
}
const ONE_SPECIAL: [f64; 50] = [0.0, 0.30673083561016756, 0.61346167122033513, 0.92019250683050269, 1.2269233424406703, 1.5336541780508377, 1.8403850136610054, 2.1471158492711728, 2.4538466848813405, 2.7605775204915082, 3.0673083561016754, 3.3740391917118435, 3.6807700273220108, 3.987500862932178, 4.2942316985423457, 4.6009625341525133, 4.907693369762681, 5.2144242053728478, 5.5211550409830163, -1.4631136353303322, 12.947760971671986, 6.4413475478135185, 6.748078383423687, 7.0548092190338538, 7.3615400546440215, 7.6682708902541883, 7.975001725864356, 8.2817325614745236, 8.5884633970846913, 8.895194232694859, 9.2019250683050267, 18.280348785400811, 9.815386739525362, 10.12211757513553, 10.428848410745696, 10.735579246355865, 11.042310081966033, 11.349040917576199, 11.655771753186368, 11.962502588796536, 12.269233424406702, 12.575964260016869, 12.882695095627037, 13.189425931237205, 13.496156766847374, 13.802887602457542, 14.109618438067708, 14.416349273677875, 33.000553040186531, 15.029810944898209];
const SPECIAL50: ([f64; 50], [f64; 50]) = ([0.0, 0.20408163265306123, 0.40816326530612246, 0.61224489795918369, 0.81632653061224492, 1.0204081632653061, 1.2244897959183674, 1.4285714285714286, 1.6326530612244898, 1.8367346938775511, 2.0408163265306123, 2.2448979591836737, 2.4489795918367347, 2.6530612244897958, 2.8571428571428572, 3.0612244897959187, 3.2653061224489797, 3.4693877551020407, 3.6734693877551021, 3.8775510204081636, 4.0816326530612246, 4.2857142857142856, 4.4897959183673475, 4.6938775510204085, 4.8979591836734695, 5.1020408163265305, 5.3061224489795915, 5.5102040816326534, 5.7142857142857144, 5.9183673469387754, 6.1224489795918373, 6.3265306122448983, 6.5306122448979593, 6.7346938775510203, 6.9387755102040813, 7.1428571428571432, 7.3469387755102042, 7.5510204081632653, 7.7551020408163271, 7.9591836734693882, 8.1632653061224492, 8.3673469387755102, 8.5714285714285712, 8.7755102040816322, 8.979591836734695, 9.183673469387756, 9.387755102040817, 9.591836734693878, 9.795918367346939, 10.0], [0.0, 0.92803998653746245, 1.8560799730749249, 2.7841199596123873, 3.7121599461498498, 4.6401999326873122, 5.5682399192247747, 6.4962799057622371, 7.4243198922996996, 8.3523598788371629, 9.2803998653746245, 10.208439851912088, 11.136479838449549, 12.064519824987011, 12.992559811524474, 13.920599798061938, 14.848639784599399, 15.776679771136861, 16.704719757674326, 17.632759744211789, 18.560799730749249, 11.892870479075036, 20.416879703824176, 21.344919690361639, 22.272959676899099, 23.200999663436559, 24.129039649974022, 25.057079636511489, 25.985119623048949, 26.913159609586408, 27.841199596123875, 28.769239582661339, 29.697279569198798, 30.625319555736258, 31.553359542273721, 32.481399528811188, 33.409439515348652, 34.337479501886108, 35.265519488423578, 36.193559474961035, 52.020555528667835, 38.049639448035961, 38.977679434573417, 39.905719421110881, 40.833759407648351, 48.501531333854921, 42.689839380723278, 43.617879367260734, 44.545919353798197, 35.700411620170151]);
