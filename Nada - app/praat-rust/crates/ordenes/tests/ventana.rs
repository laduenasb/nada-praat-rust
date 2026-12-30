// SPDX-License-Identifier: GPL-3.0-or-later
//! Las órdenes que elige una persona en una ventana (Ventana::ejecuta_de_ventana) frente a las de un guion.
use praat_interprete::{anfitrion::Anfitrion, ejecucion::Stackel, Obj, Praat};
use praat_objetos::clases::{Matrix, Sound};
use praat_ordenes::{anfitrion::Ventana, contexto::Ctx, registro::registro, ui::Args, Tabla};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn guardar_y_titulos_repetidos() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    let f = std::env::temp_dir().join(format!("praat_ventana_{}.txt", std::process::id()));
    let archivo = [Stackel::Texto(f.display().to_string())];
    p.praat_executeScriptFromText("Create simple Matrix: \"m\", 2, 2, \"row + col\"\n").unwrap();
    // El guion no puede guardar, ni antes ni después de una orden de ventana.
    let guion = format!("Save as text file: \"{}\"\n", f.display());
    let e = p.praat_executeScriptFromText(&guion).unwrap_err().0;
    assert!(e.contains("not allowed without --FULL-TRUST") && !f.exists(), "{e}");
    v.ejecuta_de_ventana(&mut p, true, "SAVE_Data_writeToTextFile", "Save as text file...", &archivo).unwrap();
    assert!(std::fs::read_to_string(&f).unwrap().contains("Object class = \"Matrix 2\""));
    std::fs::remove_file(&f).unwrap();
    assert!(p.praat_executeScriptFromText(&guion).is_err() && !f.exists());
    // Una fórmula escrita en una ventana sigue sin poder escribir en el disco.
    let formula = [Stackel::Texto(format!("writeFile (\"{}\", \"x\")", f.display()))];
    assert!(v.ejecuta_de_ventana(&mut p, true, "MODIFY_Matrix_formula", "Formula...", &formula).is_err() && !f.exists());
    // Las que devuelven un objeto o cambian el actual no necesitan intérprete.
    v.ejecuta_de_ventana(&mut p, false, "NEW1_Copy", "Copy...", &[Stackel::Texto("n".into())]).unwrap();
    v.ejecuta_de_ventana(&mut p, true, "MODIFY_Matrix_formula", "Formula...", &[Stackel::Texto("self + 1".into())]).unwrap();
    assert_eq!(v.objetos().last().unwrap().nombre, "n");
    // «Praat Intro» está en dos ventanas, con dos funciones; y una acción de otra clase no vale.
    for f in ["HELP_PraatIntro", "HELP_PraatIntro_picture"] { let r = v.ejecuta_de_ventana(&mut p, false, f, "Praat Intro", &[]); assert!(r.is_ok(), "{f}: {r:?}"); }
    assert!(v.ejecuta_de_ventana(&mut p, true, "NEW_Sound_to_Pitch", "To Pitch...", &[]).is_err());
}

thread_local! {
    static OBJETOS: RefCell<Vec<(i64, Obj)>> = const { RefCell::new(Vec::new()) };
    static AVISOS: RefCell<Vec<(i64, f64)>> = const { RefCell::new(Vec::new()) };
}

fn registra_cambio(id: i64) {
    OBJETOS.with(|objetos| {
        let objetos = objetos.borrow();
        let (_, objeto) = objetos.iter().find(|(i, _)| *i == id).unwrap();
        let objeto = objeto.borrow();
        let xmin = match objeto.as_any().downcast_ref::<Matrix>() {
            Some(matriz) => matriz.xmin,
            None => objeto.as_any().downcast_ref::<Sound>().unwrap().xmin,
        };
        AVISOS.with(|avisos| avisos.borrow_mut().push((id, xmin)));
    });
}

#[test]
fn modifica_cada_avisa_segun_el_modelo_y_se_detiene_al_fallar() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    let mut tabla = Tabla::new();
    praat_ordenes::modifica!(tabla, "prueba", Matrix, |me, _a| {
        if me.xmin == 2.0 {
            if me.xmax == 1.0 { me.xmin += 10.0; }
            praat_melder::throw::<()>("fallo de prueba")?;
        }
        me.xmin += 10.0;
    });

    for (modelo, debil) in [("MODIFY_Matrix_setValue", false), ("MODIFY_Matrix_formula", true)] {
        let v = v.as_ref();
        for n in [1, 2, 3] {
            let mut matriz = Matrix::default();
            matriz.xmin = f64::from(n);
            matriz.xmax = if debil { 1.0 } else { 0.0 };
            v.nuevo(Box::new(matriz), None, "matriz").unwrap();
        }
        let objetos = v.objetos();
        for objeto in &objetos { v.selecciona(objeto.id, true); }
        OBJETOS.with(|o| o.replace(objetos.iter().map(|o| (o.id, o.objeto.clone())).collect()));
        v.datos_cambiados.set(Some(registra_cambio));

        let f = &registro().funciones[modelo];
        let mut c = Ctx { p: &mut p, h: v, a: Args::default(), f, titulo: "" };
        assert_eq!(tabla["prueba"](&mut c).unwrap_err().0, "fallo de prueba");
        let mut esperados = vec![(objetos[0].id, 11.0)];
        if debil { esperados.push((objetos[1].id, 12.0)); }
        assert_eq!(AVISOS.with(|a| a.take()), esperados);
        let no_visitado = objetos[2].objeto.borrow();
        assert_eq!(no_visitado.as_any().downcast_ref::<Matrix>().unwrap().xmin, 3.0);
        for objeto in &objetos { v.elimina(objeto.id); }
    }
    OBJETOS.with(|o| o.take());
}

#[test]
fn desplazar_sonidos_avisa_por_objeto_y_rechazar_escala_no_avisa() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText(concat!(
        "Create Sound from formula: \"a\", 1, 0, 0.01, 8000, ~ 0\n",
        "Create Sound from formula: \"b\", 1, 0, 0.01, 8000, ~ 0\n",
    )).unwrap();
    let objetos = v.objetos();
    for objeto in &objetos { v.selecciona(objeto.id, true); }
    OBJETOS.with(|o| o.replace(objetos.iter().map(|o| (o.id, o.objeto.clone())).collect()));
    v.datos_cambiados.set(Some(registra_cambio));

    v.ejecuta_de_ventana(&mut p, true, "MODIFY_TimeFunction_shiftTimesBy", "Shift times by...", &[Stackel::Numero(0.5)]).unwrap();
    let esperados: Vec<_> = objetos.iter().map(|o| (o.id, 0.5)).collect();
    assert_eq!(AVISOS.with(|a| a.take()), esperados);

    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_TimeFunction_scaleTimesTo", "Scale times to...", &[Stackel::Numero(2.0), Stackel::Numero(1.0)]).unwrap_err();
    assert!(error.0.contains("New end time should be greater than new start time."));
    assert!(AVISOS.with(|a| a.take()).is_empty());
    OBJETOS.with(|o| o.take());
}

#[test]
fn cambiar_valor_de_matrices_avisa_hasta_el_primer_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText(concat!(
        "Create simple Matrix: \"a\", 2, 1, \"0\"\n",
        "Create simple Matrix: \"b\", 1, 1, \"0\"\n",
        "Create simple Matrix: \"c\", 2, 1, \"0\"\n",
    )).unwrap();
    let objetos = v.objetos();
    for objeto in &objetos { v.selecciona(objeto.id, true); }
    OBJETOS.with(|o| o.replace(objetos.iter().map(|o| (o.id, o.objeto.clone())).collect()));
    v.datos_cambiados.set(Some(registra_cambio));

    let args = [Stackel::Numero(2.0), Stackel::Numero(1.0), Stackel::Numero(7.0)];
    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_Matrix_setValue", "Set value...", &args).unwrap_err();
    assert!(error.0.contains("Your row number should not be greater than your number of rows."));
    let celda = |i: usize| {
        let objeto = objetos[i].objeto.borrow();
        let matriz = objeto.as_any().downcast_ref::<Matrix>().unwrap();
        (matriz.xmin, matriz.z[(2, 1)])
    };
    let (xmin, valor) = celda(0);
    assert_eq!(valor, 7.0);
    assert_eq!(celda(2).1, 0.0);
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].id, xmin)]);
    OBJETOS.with(|o| o.take());
}
