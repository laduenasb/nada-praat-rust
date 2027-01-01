// SPDX-License-Identifier: GPL-3.0-or-later
use praat_interprete::{anfitrion::Anfitrion, ejecucion::Stackel, Obj, Praat};
use praat_algoritmos::fon::Sound_create;
use praat_algoritmos::dwsys::Eigen::Eigen_create;
use praat_objetos::clases::{EEG, ERP, FileInMemory, FileInMemorySet, Network, NetworkNode, OTGrammar, PCA, PitchTier, Strings, TextGrid};
use praat_ordenes::anfitrion::Ventana;
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static OBJETOS: RefCell<Vec<(i64, Obj)>> = const { RefCell::new(Vec::new()) };
    static AVISOS: RefCell<Vec<(i64, usize)>> = const { RefCell::new(Vec::new()) };
}

fn tamano(o: &Obj) -> usize {
    let objeto = o.borrow();
    let datos = objeto.as_any();
    if let Some(me) = datos.downcast_ref::<TextGrid>() {
        me.tiers.as_ref().unwrap().items.len()
    } else if let Some(me) = datos.downcast_ref::<PitchTier>() {
        me.points.at.len()
    } else if let Some(me) = datos.downcast_ref::<EEG>() {
        me.numberOfChannels as usize
    } else if let Some(me) = datos.downcast_ref::<ERP>() {
        me.z[(1, 1)] as usize
    } else if let Some(me) = datos.downcast_ref::<FileInMemorySet>() {
        me.items.len()
    } else if let Some(me) = datos.downcast_ref::<praat_objetos::clases::ExcitationList>() {
        me.items.len()
    } else if let Some(me) = datos.downcast_ref::<PCA>() {
        (me.eigenvectors[(1, 1)] > 0.0) as usize
    } else if let Some(me) = datos.downcast_ref::<OTGrammar>() {
        me.numberOfConstraints as usize
    } else {
        datos.downcast_ref::<Network>().unwrap().nodes.len()
    }
}

fn registra_aviso(id: i64) {
    let n = OBJETOS.with(|objetos| {
        let objetos = objetos.borrow();
        let (_, objeto) = objetos.iter().find(|(i, _)| *i == id).unwrap();
        tamano(objeto)
    });
    AVISOS.with(|avisos| avisos.borrow_mut().push((id, n)));
}

fn seleccion_y_avisos(v: &Ventana) -> Vec<(i64, Obj)> {
    let objetos: Vec<_> = v.objetos().into_iter().map(|o| (o.id, o.objeto)).collect();
    for (id, _) in &objetos {
        v.selecciona(*id, true);
    }
    OBJETOS.with(|o| o.replace(objetos.clone()));
    v.datos_cambiados.set(Some(registra_aviso));
    objetos
}

#[test]
fn escala_con_longsound_avisa_al_textgrid_sin_abrir_archivos() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText("Create TextGrid: 0, 1, \"a\", \"\"\n").unwrap();
    let mut sonido = praat_objetos::longsound::LongSound::default();
    sonido.xmin = 2.0;
    sonido.xmax = 4.0;
    v.nuevo(Box::new(sonido), None, "virtual").unwrap();
    let objetos = seleccion_y_avisos(&v);
    p.praat_executeScriptFromText("Scale times\n").unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1)]);
    let datos = objetos[0].1.borrow();
    let rejilla = datos.as_any().downcast_ref::<TextGrid>().unwrap();
    assert_eq!((rejilla.xmin, rejilla.xmax), (2.0, 4.0));
    OBJETOS.with(|o| o.take());
}

#[test]
fn orden_generada_avisa_solo_a_la_lista_tras_agregar_todos() {
    use praat_ordenes::fon::Excitation_create;
    use praat_objetos::clases::ExcitationList;
    for dimension in [3, 4] {
        let v = Rc::new(Ventana::new());
        let mut p = Praat::new(v.clone());
        v.nuevo(Box::new(Excitation_create(0.1, 3).unwrap()), None, "a").unwrap();
        v.nuevo(Box::new(ExcitationList::default()), None, "lista").unwrap();
        v.nuevo(Box::new(Excitation_create(0.1, dimension).unwrap()), None, "b").unwrap();
        let objetos = seleccion_y_avisos(&v);
        let r = p.praat_executeScriptFromText("Add to ExcitationList\n");
        if dimension == 3 {
            r.unwrap();
            assert_eq!(AVISOS.with(|a| a.take()), [(objetos[1].0, 2)]);
        } else {
            // FIRST_STRONG_END__ se salta al fallar aunque ya se añadió el primer elemento.
            assert!(r.is_err());
            assert_eq!(tamano(&objetos[1].1), 1);
            assert!(AVISOS.with(|a| a.take()).is_empty());
        }
        OBJETOS.with(|o| o.take());
    }
}

#[test]
fn duplicar_conserva_el_limite_del_primer_textgrid() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText(concat!(
        "Create TextGrid: 0, 1, \"a\", \"\"\n",
        "Create TextGrid: 0, 1, \"b c\", \"c\"\n",
    )).unwrap();
    let objetos = seleccion_y_avisos(&v);
    p.praat_executeScriptFromText("Duplicate tier: 2, 1, \"copia\"\n").unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 2), (objetos[1].0, 3)]);
    let o = objetos[1].1.borrow();
    let tiers = &o.as_any().downcast_ref::<TextGrid>().unwrap().tiers.as_ref().unwrap().items;
    assert_eq!(tiers[0].class_info().name, "IntervalTier");
    assert_eq!(tiers[2].class_info().name, "TextTier");
    OBJETOS.with(|o| o.take());
}

#[test]
fn quitar_tier_avisa_solo_por_el_textgrid_que_cambio() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText(concat!(
        "Create TextGrid: 0, 1, \"a b\", \"\"\n",
        "Create TextGrid: 0, 1, \"c\", \"\"\n",
        "Create TextGrid: 0, 1, \"d e\", \"\"\n",
    )).unwrap();
    let objetos = seleccion_y_avisos(&v);

    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_TextGrid_removeTier", "Remove tier...", &[Stackel::Numero(2.0)]).unwrap_err();
    assert!(error.0.contains("Sorry, I refuse to remove the last tier."));
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1)]);
    assert_eq!(tamano(&objetos[1].1), 1);
    assert_eq!(tamano(&objetos[2].1), 2);
    OBJETOS.with(|o| o.take());
}

#[test]
fn quitar_puntos_de_pitchtier_avisa_por_cada_objeto() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText(concat!(
        "Create PitchTier: \"a\", 0, 1\n",
        "Add point: 0.2, 100\n",
        "Create PitchTier: \"b\", 0, 1\n",
        "Add point: 0.3, 200\n",
    )).unwrap();
    let objetos = seleccion_y_avisos(&v);

    v.ejecuta_de_ventana(&mut p, true, "MODIFY_TimeTier_removePoint", "Remove point...", &[Stackel::Numero(1.0)]).unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 0), (objetos[1].0, 0)]);
    OBJETOS.with(|o| o.take());
}

#[test]
fn formula_de_actividades_avisa_por_la_red_que_dio_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    for nombre in ["primera", "segunda"] {
        let mut red = Network::default();
        red.numberOfNodes = 1;
        red.nodes.push(NetworkNode::default());
        v.nuevo(Box::new(red), None, nombre).unwrap();
    }
    let objetos = seleccion_y_avisos(&v);

    let args = [Stackel::Numero(1.0), Stackel::Numero(2.0), Stackel::Texto("0".into())];
    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_EACH_WEAK__Network_formula_activities", "Formula (activities)...", &args).unwrap_err();
    assert!(error.0.contains("to-node number (2) out of the range 1..1."));
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1)]);
    OBJETOS.with(|o| o.take());
}

fn eeg_con_canales(canales: &[&str]) -> EEG {
    let n = canales.len() as i64;
    let mut eeg = EEG::default();
    eeg.numberOfChannels = n;
    eeg.channelNames = canales.iter().map(|nombre| Some((*nombre).into())).collect();
    let mut sonido = Sound_create(n, 0.0, 1.0, 1, 1.0, 0.5);
    for canal in 1..=n {
        sonido.z[(canal as usize, 1)] = canal as f64;
    }
    eeg.sound = Some(Box::new(sonido));
    eeg
}

#[test]
fn quitar_canal_avisa_tambien_si_el_eeg_cambio_antes_del_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    v.nuevo(Box::new(eeg_con_canales(&["Iz", "Cz"])), None, "primero").unwrap();
    v.nuevo(Box::new(eeg_con_canales(&["Iz"])), None, "segundo").unwrap();
    v.nuevo(Box::new(eeg_con_canales(&["Iz", "Fz"])), None, "tercero").unwrap();
    let objetos = seleccion_y_avisos(&v);

    let args = [Stackel::Texto("Iz".into())];
    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_EEG_removeChannel", "Remove channel...", &args).unwrap_err();
    assert!(error.0.contains("Cannot remove last remaining channel."));
    assert!(error.0.contains("EEG “segundo”: channel 1 not removed."));
    assert!(error.0.contains("EEG “segundo”: channel Iz not removed."));
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1), (objetos[1].0, 0)]);

    let primero = objetos[0].1.borrow();
    let primero = primero.as_any().downcast_ref::<EEG>().unwrap();
    assert_eq!(primero.channelNames, [Some("Cz".to_owned()), None]);
    let sonido = primero.sound.as_deref().unwrap();
    assert_eq!(sonido.ny, 1);
    assert_eq!(sonido.z[(1, 1)], 2.0);
    let segundo = objetos[1].1.borrow();
    let segundo = segundo.as_any().downcast_ref::<EEG>().unwrap();
    assert_eq!(segundo.channelNames, [None::<String>]);
    let sonido = segundo.sound.as_deref().unwrap();
    assert_eq!(sonido.ny, 1);
    assert_eq!(sonido.z[(1, 1)], 1.0);
    assert_eq!(tamano(&objetos[2].1), 2);
    OBJETOS.with(|o| o.take());
}

#[test]
fn quitar_un_canal_ausente_no_avisa_ni_continua_la_seleccion() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    v.nuevo(Box::new(eeg_con_canales(&["Cz"])), None, "primero").unwrap();
    v.nuevo(Box::new(eeg_con_canales(&["Iz", "Fz"])), None, "segundo").unwrap();
    let objetos = seleccion_y_avisos(&v);

    let args = [Stackel::Texto("Iz".into())];
    let error = v.ejecuta_de_ventana(&mut p, true, "MODIFY_EEG_removeChannel", "Remove channel...", &args).unwrap_err();
    assert!(error.0.contains("No channel named \"Iz\"."));
    assert!(AVISOS.with(|a| a.take()).is_empty());
    assert_eq!(tamano(&objetos[0].1), 1);
    assert_eq!(tamano(&objetos[1].1), 2);
    OBJETOS.with(|o| o.take());
}

#[test]
fn reemplazar_textgrid_avisa_solo_por_el_eeg() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    let mut eeg = eeg_con_canales(&["Iz"]);
    eeg.textgrid = Some(Box::new(TextGrid::default()));
    v.nuevo(Box::new(eeg), None, "registro").unwrap();
    p.praat_executeScriptFromText("Create TextGrid: 0, 1, \"a b\", \"\"\n").unwrap();
    let objetos = seleccion_y_avisos(&v);

    v.ejecuta_de_ventana(&mut p, true, "MODIFY_EEG_TextGrid_replaceTextGrid", "Replace TextGrid", &[]).unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1)]);
    let eeg = objetos[0].1.borrow();
    let eeg = eeg.as_any().downcast_ref::<EEG>().unwrap();
    let original = objetos[1].1.borrow();
    let original = original.as_any().downcast_ref::<TextGrid>().unwrap();
    let copia = eeg.textgrid.as_deref().unwrap();
    assert_eq!(copia.tiers.as_ref().unwrap().items.len(), 2);
    assert!(!std::ptr::eq(copia, original));
    OBJETOS.with(|o| o.take());
}

#[test]
fn formula_de_erp_avisa_despues_de_cada_cambio_y_en_el_primer_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    for (nombre, valor) in [("primero", 2.0), ("segundo", 4.0)] {
        let mut base = Sound_create(1, 0.0, 1.0, 1, 1.0, 0.5);
        base.z[(1, 1)] = valor;
        let erp = ERP { base, channelNames: vec![Some("Cz".into())] };
        v.nuevo(Box::new(erp), None, nombre).unwrap();
    }
    let objetos = seleccion_y_avisos(&v);

    let aplica = |p: &mut Praat, formula: &str| {
        v.ejecuta_de_ventana(
            p, true, "MODIFY_ERP_formula", "Formula...", &[Stackel::Texto(formula.into())],
        )
    };
    aplica(&mut p, "self + 1").unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 3), (objetos[1].0, 5)]);

    let error = aplica(&mut p, "(").unwrap_err();
    assert!(error.0.contains("formula not completed"));
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 3)]);
    assert_eq!(tamano(&objetos[1].1), 5);
    OBJETOS.with(|o| o.take());
}

#[test]
fn alinear_autovectores_avisa_por_la_seleccion_completa() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    for (nombre, signo) in [("primero", 1.0), ("segundo", -1.0), ("tercero", -1.0)] {
        let mut base = Eigen_create(1, 1);
        base.eigenvectors[(1, 1)] = signo;
        v.nuevo(Box::new(PCA { base, ..PCA::default() }), None, nombre).unwrap();
    }
    let objetos = seleccion_y_avisos(&v);
    let titulo = "Align eigenvectors";
    let funcion = "MODIFY_ALL__Eigens_alignEigenvectors";
    {
        let mut tercero = objetos[2].1.borrow_mut();
        tercero.as_any_mut().downcast_mut::<PCA>().unwrap().dimension = 2;
    }
    let error = v.ejecuta_de_ventana(&mut p, true, funcion, titulo, &[]).unwrap_err();
    assert!(error.0.contains("offending object is 3"));
    assert!(AVISOS.with(|a| a.take()).is_empty());
    assert_eq!(tamano(&objetos[1].1), 0);
    {
        let mut tercero = objetos[2].1.borrow_mut();
        tercero.as_any_mut().downcast_mut::<PCA>().unwrap().dimension = 1;
    }
    v.ejecuta_de_ventana(&mut p, true, funcion, titulo, &[]).unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[0].0, 1), (objetos[1].0, 1), (objetos[2].0, 1)]);
    OBJETOS.with(|o| o.take());
}

#[test]
fn agregar_archivo_en_memoria_solo_avisa_por_el_conjunto() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    for ruta in ["primero", "segundo"] {
        let mut archivo = FileInMemory { d_data: vec![1, 0], d_numberOfBytes: 1, ..FileInMemory::default() };
        archivo.string = Some(ruta.into());
        v.nuevo(Box::new(archivo), None, ruta).unwrap();
    }
    v.nuevo(Box::new(FileInMemorySet::default()), None, "conjunto").unwrap();
    let objetos = seleccion_y_avisos(&v);
    v.ejecuta_de_ventana(&mut p, true, "MODIFY_FIRST_OF_ONE_AND_ONE__FileInMemorySet_addItemsToSet", "Add items to set", &[]).unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), [(objetos[2].0, 1)]);
    let conjunto = objetos[2].1.borrow();
    let conjunto = conjunto.as_any().downcast_ref::<FileInMemorySet>().unwrap();
    let archivo = conjunto.items[0].as_any().downcast_ref::<FileInMemory>().unwrap();
    assert_eq!(archivo.string.as_deref(), Some("segundo"));
    OBJETOS.with(|o| o.take());
}

#[test]
fn aprender_gramatica_avisa_dos_veces_si_falla_y_conserva_la_historia() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText("Create NoCoda grammar\n").unwrap();
    let cadenas = Strings { numberOfStrings: 1, strings: vec![Some("imposible".into())], ..Strings::default() };
    v.nuevo(Box::new(cadenas), None, "entradas").unwrap();
    let objetos = seleccion_y_avisos(&v);

    let args = [
        Stackel::Numero(0.0), Stackel::Texto("Symmetric all".into()), Stackel::Numero(0.1), Stackel::Numero(0.0),
        Stackel::Numero(1.0), Stackel::Numero(1.0), Stackel::Numero(1.0),
    ];
    let funcion = "MODIFY_FIRST_OF_ONE_WEAK_AND_ONE_WITH_HISTORY__OTGrammar_Strings_learnFromPartialOutputs";
    v.ejecuta_de_ventana(&mut p, true, funcion, "Learn from partial outputs...", &args).unwrap();
    let esperado = (objetos[0].0, tamano(&objetos[0].1));
    assert_eq!(AVISOS.with(|a| a.take()), [esperado, esperado]);
    assert_eq!(v.objetos()[2].objeto.borrow().class_info().name, "OTHistory");
    OBJETOS.with(|o| o.take());
}

#[test]
fn consultar_una_gramatica_avisa_una_vez_en_exito_y_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    p.praat_executeScriptFromText("Create NoCoda grammar\n").unwrap();
    let objetos = seleccion_y_avisos(&v);
    let esperado = [(objetos[0].0, tamano(&objetos[0].1))];
    let funcion = "QUERY_ONE_WEAK_FOR_STRING__OTGrammar_inputToOutput";
    let titulo = "Input to output...";

    let args = [Stackel::Texto("pat".into()), Stackel::Numero(0.0)];
    v.ejecuta_de_ventana(&mut p, true, funcion, titulo, &args).unwrap();
    assert_eq!(AVISOS.with(|a| a.take()), esperado);

    let args = [Stackel::Texto("ausente".into()), Stackel::Numero(0.0)];
    let error = v.ejecuta_de_ventana(&mut p, true, funcion, titulo, &args).unwrap_err();
    assert!(error.0.contains("not in list of tableaus"));
    assert_eq!(AVISOS.with(|a| a.take()), esperado);
    assert_eq!(v.objetos().into_iter().filter(|o| o.seleccionado)
        .map(|o| o.id).collect::<Vec<_>>(), [objetos[0].0]);
    OBJETOS.with(|o| o.take());
}

#[test]
fn convertir_gramaticas_avisa_hasta_el_primer_error() {
    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    // Separar los identificadores de las posiciones en la lista.
    p.praat_executeScriptFromText("Create NoCoda grammar\nRemove\n").unwrap();
    p.praat_executeScriptFromText("Create NoCoda grammar\n").unwrap();
    v.nuevo(Box::new(OTGrammar::default()), None, "vacia").unwrap();
    p.praat_executeScriptFromText("Create NoCoda grammar\n").unwrap();
    let objetos = seleccion_y_avisos(&v);

    let args = [Stackel::Numero(1.0), Stackel::Numero(0.0), Stackel::Texto("pat".into())];
    let funcion = "CONVERT_EACH_WEAK_TO_ONE__OTGrammar_inputToOutputs";
    let error = v.ejecuta_de_ventana(&mut p, true, funcion, "Input to outputs...", &args).unwrap_err();
    assert!(error.0.contains("not in list of tableaus"));
    let esperado = [(objetos[0].0, tamano(&objetos[0].1)), (objetos[1].0, 0)];
    assert_eq!(AVISOS.with(|a| a.take()), esperado);
    assert_eq!(v.objetos().len(), 4);
    assert_eq!(v.objetos()[3].objeto.borrow().class_info().name, "Strings");
    assert!(objetos[0].0 > 1);
    let resultado = v.objetos()[3].id;
    assert!(resultado > objetos[2].0);
    assert_eq!(v.objetos().into_iter().filter(|o| o.seleccionado)
        .map(|o| o.id).collect::<Vec<_>>(), [resultado]);
    OBJETOS.with(|o| o.take());
}

#[test]
fn formula_de_excitaciones_avisa_si_falla_despues_de_modificar_una_celda() {
    use praat_objetos::clases::{Excitation, ExcitationList};
    use praat_ordenes::fon::Excitation_create;

    let v = Rc::new(Ventana::new());
    let mut p = Praat::new(v.clone());
    let mut lista = ExcitationList::default();
    lista.items.push(Box::new(Excitation_create(0.1, 3).unwrap()));
    v.nuevo(Box::new(lista), None, "lista").unwrap();
    let objetos = seleccion_y_avisos(&v);

    let error = p.praat_executeScriptFromText("valores# = {25}\nFormula: ~ valores#[col]\n").unwrap_err();
    assert!(error.0.contains("Element index out of bounds."));
    assert_eq!(AVISOS.take(), [(objetos[0].0, 1)]);
    let lista = objetos[0].1.borrow();
    let lista = lista.as_any().downcast_ref::<ExcitationList>().unwrap();
    let excitacion = lista.items[0].as_any().downcast_ref::<Excitation>().unwrap();
    assert_eq!(excitacion.z[(1, 1)], 25.0);
    OBJETOS.take();
}
