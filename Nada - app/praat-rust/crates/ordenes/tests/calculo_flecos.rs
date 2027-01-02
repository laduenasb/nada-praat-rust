// SPDX-License-Identifier: GPL-3.0-or-later
//! Funciones de Praat a las que no llega ninguna orden: valores sacados a mano del C++.
use praat_interprete::{anfitrion::Anfitrion, Praat};
use praat_numeros::MAT;
use praat_objetos::clases::{Autosegment, IntervalTier, Label, Matrix, NMF, OptimalCeilingTier, RealPoint, TableOfReal, Tier};
use praat_objetos::thing::Data;
use praat_ordenes::{anfitrion::Ventana, contexto::Ctx, corpus::Corpus_importFromTIMIT, dw, fon, stat, ui::Args};
use std::{path::PathBuf, rc::Rc};

#[test]
fn nmf_matrix_comprueba_el_tamano() {
    let mut me = NMF::default();
    (me.numberOfRows, me.numberOfColumns) = (2, 3);
    let thee = Matrix::default();
    for f in [dw::NMF_Matrix_improveFactorization_mu, dw::NMF_Matrix_improveFactorization_als, dw::NMF_Matrix_improveFactorization_is] {
        assert_eq!(f(&mut me, &thee, 1, 1e-9, 1e-9, false).unwrap_err().0, "The dimensions of the NMF and the Matrix must match.");
    }
}

#[test]
fn etiquetas_que_coinciden() {
    let mut me = TableOfReal::default();
    (me.numberOfRows, me.numberOfColumns) = (3, 2);
    me.data = MAT::zero(3, 2);
    me.rowLabels = vec![Some("aa".into()), None, Some("ab".into())];
    me.columnLabels = vec![Some("aa".into()), Some("aa".into())];
    let n = |b: &str, col, re| stat::TableOfReal_getNumberOfLabelMatches(&me, b, col, re).unwrap();
    assert_eq!((n("", false, false), n("aa", false, false), n("aa", true, false), n("^a", false, true)), (0, 1, 2, 2));
    assert!(stat::TableOfReal_getNumberOfLabelMatches(&me, "(", false, true).unwrap_err().0.ends_with("Can't get number of matches."));
}

#[test]
fn techo_optimo_a_tabla() {
    let mut me = OptimalCeilingTier::default();
    (me.xmin, me.xmax) = (0.0, 1.0);
    for (t, f) in [(0.25, 5000.0), (0.75, 5500.0)] { let mut p = RealPoint::default();
        (p.number, p.value) = (t, f);
        me.points.at.push(p) }
    let t = fon::OptimalCeilingTier_downto_TableOfReal(&me).unwrap();
    assert_eq!((t.numberOfRows, t.numberOfColumns), (2, 2));
    let col: Vec<&str> = t.columnLabels.iter().map(|x| x.as_deref().unwrap_or("")).collect();
    assert_eq!(col, ["Time (s)", "Frequency (Hz)"]);
    assert_eq!(t.data.cells, [0.25, 5000.0, 0.75, 5500.0]);
}

/// Carpeta propia de la prueba; se borra al terminar.
struct Carpeta(PathBuf);
impl Drop for Carpeta { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn wav(muestras: u32) -> Vec<u8> {
    let datos = muestras * 2;
    let mut v = b"RIFF".to_vec();
    v.extend((36 + datos).to_le_bytes());
    v.extend(b"WAVEfmt ");
    for x in [16u32, 0x0001_0001, 16000, 32000, 0x0010_0002] { v.extend(x.to_le_bytes()) }
    v.extend(b"data");
    v.extend(datos.to_le_bytes());
    v.resize(v.len() + datos as usize, 0);
    v
}

#[test]
fn corpus_de_una_carpeta_timit_inventada() {
    let raiz = PathBuf::from(format!("D:/Nada-pruebas/calculo-funciones/timit-{}", std::process::id()));
    std::fs::create_dir_all(raiz.parent().unwrap()).unwrap();
    std::fs::create_dir(&raiz).unwrap();
    let raiz = Carpeta(raiz);
    let escribe = |ruta: &str, texto: &[u8]| {
        let f = raiz.0.join(ruta);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, texto).unwrap();
    };
    for (uso, region, quien) in [("train", "dr1", "fcjf0"), ("test", "dr2", "mabc0")] {
        escribe(&format!("{uso}/{region}/{quien}/sa1.wav"), &wav(16000));
        escribe(&format!("{uso}/{region}/{quien}/sa1.phn"), b"0 8000 h#\n8000 16000 iy\n");
        escribe(&format!("{uso}/{region}/{quien}/sa1.wrd"), b"0 16000 she\n");
        escribe(&format!("{uso}/{region}/{quien}/sa1.txt"), b"0 16000 She had.\n");
    }
    // este sonido no tiene anotaciones: se salta
    escribe("train/dr1/fcjf0/sa2.wav", &wav(160));
    escribe("doc/spkrinfo.txt", b"; cabecera\nCJF0 F 1 TRN 03/03/86 06/17/60 5'07\" WHT BS two words\n");

    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    let f = praat_ordenes::registro::registro().funciones.values().next().unwrap();
    let mut c = Ctx { p: &mut praat, h: &ventana, a: Args::default(), f, titulo: "" };
    let ruta = raiz.0.to_str().unwrap().replace('/', "\\");
    let me = Corpus_importFromTIMIT(&mut c, &ruta).unwrap();
    let r = me.recordings.as_ref().unwrap();
    let texto = |t: &praat_objetos::clases::Table| (1..=t.rows.at.len() as i64)
        .map(|i| (1..=t.numberOfColumns).map(|j| stat::Table_getStringValue_a(t, i, j).to_string()).collect::<Vec<_>>().join("|"))
        .collect::<Vec<_>>();
    assert_eq!(texto(r), ["train|dr1|fcjf0|sa1|train\\dr1\\fcjf0\\sa1.wav", "test|dr2|mabc0|sa1|test\\dr2\\mabc0\\sa1.wav"]);
    assert_eq!(me.textGrids.at.len(), 2);
    // 5'07" = (5*30.38 + 7*2.54)/100 = 1.6968 m
    assert_eq!(texto(me.speakers.as_ref().unwrap()), ["cjf0|f|1|trn|19860303|19600617|1.70|wht|bs|two words"]);
    assert!(Corpus_importFromTIMIT(&mut c, &format!("{ruta}\\no")).unwrap_err().0.starts_with("TIMIT folder"));
}

#[test]
fn etiqueta_a_rejilla_con_dominio_sugerido() {
    let mut tier = Tier::default();
    tier.items.push(Box::new(praat_algoritmos::fon3::Autosegment_create(0.25, 0.75, Some("a"))));
    let mut l = Label::default();
    l.items.push(Box::new(tier));
    // dominio sugerido: (0, 0.75 + 1); el único intervalo se estira a todo él
    let g = praat_ordenes::a_mano::varios::Label_to_TextGrid(&l, 0.0).unwrap();
    let k = g.tiers.as_ref().unwrap().items[0].as_any().downcast_ref::<IntervalTier>().unwrap();
    assert_eq!((g.xmin, g.xmax, k.intervals.at.len(), k.intervals.at[0].xmax), (0.0, 1.75, 1, 1.75));
}

#[test]
fn formula_en_las_amplitudes_de_un_klattgrid() {
    use praat_algoritmos::dwtools::KlattGrid as kg;
    use praat_objetos::{clases::KlattGrid, enums::kKlattGridFormantType};
    let ORAL = kKlattGridFormantType::ORAL;
    let mut me = kg::KlattGrid_create(0.0, 1.0, 2, 0, 0, 0, 0, 0, 0);
    for (i, v) in [(1, 10.0), (2, 20.0)] {
        kg::KlattGrid_getAddressOfAmplitudes_mut(&mut me, ORAL).unwrap().at[i - 1].points.at.push({ let mut p = RealPoint::default(); (p.number, p.value) = (0.5, v); p });
    }
    let ventana = Rc::new(Ventana::new());
    let mut praat = Praat::new(ventana.clone());
    let f = praat_ordenes::registro::registro().funciones.values().next().unwrap();
    let o: praat_interprete::Obj = Rc::new(std::cell::RefCell::new(Box::new(me) as Box<dyn Data>));
    // con el intérprete local de las órdenes de ventana
    praat.sin_interprete(|p| {
        let mut c = Ctx { p, h: &ventana, a: Args::default(), f, titulo: "" };
        praat_ordenes::a_mano::formulas::KlattGrid_formula_amplitudes(&mut c, &o, ORAL, "self + row * 100")
    }).unwrap();
    let dato = o.borrow();
    let me = dato.as_any().downcast_ref::<KlattGrid>().unwrap();
    let v: Vec<f64> = kg::KlattGrid_getAddressOfAmplitudes(me, ORAL).unwrap().at.iter().map(|t| t.points.at[0].value).collect();
    assert_eq!(v, [110.0, 220.0]);
}
