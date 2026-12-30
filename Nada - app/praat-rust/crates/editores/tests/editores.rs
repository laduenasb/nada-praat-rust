// SPDX-License-Identifier: GPL-3.0-or-later
//! Los editores en un escritorio oculto, con sus menús de verdad: lo que comprobaban las pruebas anteriores de este crate. Contra lo que dice la fuente
//! (sys/Editor.cpp, foned/FunctionEditor.cpp, SoundArea.cpp, SoundAnalysisArea.cpp, TextGridArea.cpp y RealTierArea.cpp), no contra Praat.exe.
#![allow(non_snake_case)]
#[path = "../../ventanas/tests/comun.rs"] mod comun;
use comun::en_escritorio;
use praat_editores::*;
use praat_interprete::ejecucion::Stackel;
use praat_objetos::clases::{PitchTier, Sound, TextGrid};
use praat_ordenes::{comun::p, fon::*};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Un altavoz mudo: apunta lo que se le pide.
#[derive(Default)]
struct Mudo {
    ultima: RefCell<Vec<Vec<f64>>>,
    pedido: Cell<Option<(f64, f64)>>, canales: Cell<i64>, suena: Cell<bool>,
    secuencia: RefCell<Vec<(bool, f64, f64, i64, f64)>>,
}
impl Altavoz for Mudo {
    fn toca_seleccion(&self, s: &Sound, a: f64, b: f64, espera: bool) -> R<()> {
        *self.ultima.borrow_mut() = (1..=s.ny as usize).map(|i| s.z.row(i).to_vec()).collect();
        let energia = s.z.row(1).iter().map(|x| x * x).sum::<f64>();
        self.secuencia.borrow_mut().push((espera, a, b, s.nx, energia));
        self.toca(s, a, b, None);
        Ok(())
    }
    fn toca_pcm(&self, pcm: ReproduccionPcm, _: Option<Aviso>, _: bool) -> R<()> {
        self.pedido.set(Some(pcm.intervalo()));
        self.canales.set(pcm.canales as i64);
        self.suena.set(true);
        Ok(())
    }
    fn toca(&self, s: &Sound, a: f64, b: f64, _: Option<Aviso>) { self.pedido.set(Some((a, b))); self.canales.set(s.ny); self.suena.set(true) }
    fn suena(&self) -> bool { self.suena.get() }
    fn para(&self, _: bool) { self.suena.set(false) }
}
fn prueba(nombre: &str, f: fn(Rc<Mudo>)) {
    en_escritorio(nombre, move || {
        pon_salida(None);
        Conector::new(|_: Option<&str>| ()).instala();
        let m = Rc::new(Mudo::default());
        pon_altavoz(Some(m.clone()));
        f(m);
        // El grupo de ventanas es de todo el programa: sin cerrarlas, las de una prueba se agrupan con las de la siguiente.
        for i in 1..=THE_MAXIMUM_GROUP_SIZE { let e = theGroupMembers()[i as usize]; if e.si() { forget(e) } }
    })
}

#[test]
fn reproduce_lista_y_detiene_sin_dispositivo() {
    prueba("lista_audio", |m| {
        let p = programa();
        for n in [80,160] {
            let s = Sound_createSimple(1, n as f64/8000.0, 8000.0).unwrap();
            p.publica(Box::new(s)).unwrap();
        }
        for o in p.objetos() { p.selecciona(o.id, true); }
        ordenes::orden("PLAY_EACH__Sound_play", &[]).unwrap().unwrap();
        assert_eq!(m.pedido.get(), Some((0.0, 0.03)));
        assert!(MelderAudio_isPlaying());
        ordenes::orden("PLAY__stopPlayingSound", &[]).unwrap().unwrap();
        assert!(!MelderAudio_isPlaying());
        assert!(!MelderAudio_stopWasExplicit());
        p.publica(Box::new(Sound_createSimple(2, 0.01, 8000.0).unwrap())).unwrap();
        for o in p.objetos() { p.selecciona(o.id, true); }
        let e = ordenes::orden("PLAY_EACH__Sound_play", &[]).unwrap().unwrap_err();
        assert!(e.0.contains("numbers of channels"));
        assert!(!MelderAudio_isPlaying());
    });
}

#[test]
fn grabadora_interactiva_simulada() {
    #[derive(Default)]
    struct Entrada { canales: Cell<i64>, paradas: Cell<i32> }
    impl Microfono for Entrada {
        fn graba(&self, canales: i64, hz: f64, n: i64) -> R<()> {
            assert_eq!(n * canales, 500000);
            assert!(hz > 0.0);
            self.canales.set(canales);
            Ok(())
        }
        fn grabado(&self) -> Vec<i16> { vec![-32768, 0, 16384, -16384] }
        fn para(&self) -> R<()> { self.paradas.set(self.paradas.get()+1); Ok(()) }
    }
    prueba("grabadora_interactiva", |m| {
        praat_init(false);
        praat_uvafon_init();
        praat_run(|| ());
        let entrada = Rc::new(Entrada::default());
        SoundRecorder_setBufferSizePref_MB(1);
        pon_microfono(Some(entrada.clone()));
        let graba = |funcion: &str| -> SoundRecorder {
            ordenes::orden(funcion, &[]).unwrap().unwrap();
            let lista = editores();
            assert_eq!(lista.len(), 1);
            assert_eq!(lista[0].classInfo.nombre(), "SoundRecorder");
            lista[0].como()
        };
        let mono = graba("SINGLETON_CREATION_WINDOW__Sound_recordMono");
        assert_eq!(mono.dir(), graba("SINGLETON_CREATION_WINDOW__Sound_recordMono").dir());
        let pulsa = |b: GuiButton| comun::orden(b.d_widget, 0);
        pulsa(mono.recordButton);
        assert!(mono.recording);
        assert_eq!(entrada.canales.get(), 1);
        // Cambiar de mono a estéreo detiene la sesión anterior.
        let estereo = graba("SINGLETON_CREATION_WINDOW__Sound_recordStereo");
        assert_eq!(entrada.paradas.get(), 1);
        pulsa(estereo.recordButton);
        assert_eq!(entrada.canales.get(), 2);
        pulsa(estereo.stopButton);
        assert!(!estereo.recording);
        assert_eq!((estereo.nsamp, entrada.paradas.get()), (2, 2));
        pulsa(estereo.playButton);
        assert_eq!(m.canales.get(), 2);
        GuiText_setString(estereo.soundName, "muestra");
        pulsa(estereo.okButton);
        assert!(editores().is_empty());
        let lista = programa().objetos();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].completo(), "Sound muestra");
        let o = programa().objeto(lista[0].id).unwrap();
        let d = o.borrow();
        let s = d.as_any().downcast_ref::<Sound>().unwrap();
        assert_eq!(s.z.row(1), &[-1.0, 0.5]);
        assert_eq!(s.z.row(2), &[0.0, -0.5]);
        pon_microfono(None);
    })
}

#[test]
fn grabacion_fija_simulada() {
    struct Entrada {
        cierre: Cell<usize>,
        modo: Cell<u8>,
    }
    impl Microfono for Entrada {
        fn graba(&self, canales: i64, hz: f64, n: i64) -> R<()> {
            assert_eq!((canales, hz, n), (1, 8000.0, 4));
            Ok(())
        }
        fn espera_bloque(&self, n: i64) -> R<()> {
            assert_eq!(n, 4);
            if self.modo.get() == 1 { return throw("Input failed."); }
            Ok(())
        }
        fn grabado(&self) -> Vec<i16> {
            if self.modo.get() == 2 { vec![1] } else { vec![-32768, -1, 0, 32767, 99] }
        }
        fn para(&self) -> R<()> { self.cierre.set(self.cierre.get()+1); Ok(()) }
    }
    prueba("grabacion_fija", |_| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        praat_init(false);
        praat_uvafon_init();
        praat_run(|| ());
        let m = Rc::new(Entrada { cierre: Cell::new(0), modo: Cell::new(0) });
        pon_microfono(Some(m.clone()));
        let guion = || conector().con_praat(|p| p.praat_executeScriptFromText(
            "Record Sound (fixed time): \"microphone\", 1, 0.5, \"8000\", 0.0005\n"));
        guion().unwrap();
        let objetos = programa().objetos();
        assert_eq!(objetos.len(), 1);
        assert_eq!(objetos[0].completo(), "Sound untitled");
        assert!(objetos[0].seleccionado);
        let o = programa().objeto(objetos[0].id).unwrap();
        {
            let d = o.borrow();
            let s = d.as_any().downcast_ref::<Sound>().unwrap();
            assert_eq!((s.ny,s.nx,s.xmax), (1,4,0.0005));
            assert_eq!(s.z.row(1), &[-1.0, -1.0/32768.0, 0.0, 32767.0/32768.0]);
        }
        for modo in [1, 2] {
            m.modo.set(modo);
            assert!(guion().unwrap_err().0.contains("Sound not recorded."));
        }
        assert_eq!(m.cierre.get(), 3);
        pon_microfono(None);
        assert!(guion().unwrap_err().0.contains("No input devices available."));
        assert_eq!(programa().objetos().len(), 1);
    })
}

#[test]
fn canales_y_matriz_de_mezcla() {
    prueba("mezcla_audio", |m| {
        use praat_algoritmos::dwtools::MixingMatrix::MixingMatrix_create;
        praat_pon_ordenes_de_editor(ordenes::orden);
        let programa = programa();
        let mut s = Sound_createSimple(2, 0.001, 8000.0).unwrap();
        let a = vec![0.5,0.0,-0.25,0.0,0.0,0.0,0.0,0.0];
        let b = vec![0.0,-0.5,0.0,0.25,0.0,0.0,0.0,0.0];
        s.z.row_mut(1).copy_from_slice(&a);
        s.z.row_mut(2).copy_from_slice(&b);
        programa.publica(Box::new(s)).unwrap();
        let guion = |t: &str| conector().con_praat(|p| p.praat_executeScriptFromText(t));
        guion("Play one channel: 2\n").unwrap();
        assert_eq!(*m.ultima.borrow(), vec![b.clone()]);
        let error = guion("Play one channel: 3\n").unwrap_err();
        assert!(error.0.contains("there is no channel 3. Sound has only 2 channels."), "{}", error.0);
        assert_eq!(m.secuencia.borrow().len(), 1);
        for inversa in [false, true] {
            let mut matriz = MixingMatrix_create(2,2).unwrap();
            matriz.data[(1, if inversa {2} else {1})] = 1.0;
            matriz.data[(2, if inversa {1} else {2})] = 1.0;
            programa.publica(Box::new(matriz)).unwrap();
            let nuevo = programa.objetos().last().unwrap().id;
            for o in programa.objetos() { programa.selecciona(o.id, o.clase == "Sound" || o.id == nuevo); }
            guion("Play\n").unwrap();
            assert_eq!(*m.ultima.borrow(), if inversa {vec![b.clone(), a.clone()]} else {vec![a.clone(), b.clone()]});
        }
    });
}

#[test]
fn desplaza_frecuencia_conservando_intervalo() {
    prueba("desplaza_audio", |m| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        let dt = 1.0 / 8192.0;
        let mut s = Sound_create(1, 2.0, 2.125, 1024, dt, 2.0 + 0.5 * dt).unwrap();
        for (i, x) in s.z.row_mut(1).iter_mut().enumerate() {
            *x = (std::f64::consts::TAU * 256.0 * dt * i as f64).sin();
        }
        programa().publica(Box::new(s)).unwrap();
        for (cambio, destino) in [(64,320),(-64,192)] {
            conector().con_praat(|p| p.praat_executeScriptFromText(&format!(
                "Play as frequency shifted: {cambio}, 8192, 20\n"))).unwrap();
            assert_eq!(m.pedido.get(), Some((2.0, 2.125)));
            let salida = m.ultima.borrow();
            assert_eq!(salida[0].len(),1024);
            for (i, x) in salida[0].iter().enumerate() {
                let esperado = (std::f64::consts::TAU * destino as f64 * dt * i as f64).sin();
                assert!((x - esperado).abs() < 1e-9, "muestra {i}: {x} frente a {esperado}");
            }
        }
    });
}

#[test]
fn estilos_y_compatibilidad_por_guion() {
    prueba("estilos_cpp", |_| {
        use praat_algoritmos::lpc::PowerCepstrum::PowerCepstrum_getCPPcompatibility;
        praat_pon_ordenes_de_editor(ordenes::orden);
        let g = |t: &str| conector().con_praat(|p| p.praat_executeScriptFromText(t)).unwrap();
        g("CJK font style settings: \"Japanese\"\nCPP compatibility settings: \"6.0.48\"\n");
        assert_eq!((cjkFontStyle(), PowerCepstrum_getCPPcompatibility().0), (1, 2));
        g("CJK font style settings: \"Chinese\"\nCPP compatibility settings: \"current\"\n");
        assert_eq!((cjkFontStyle(), PowerCepstrum_getCPPcompatibility().0), (0, 1));
    });
}

#[test]
fn ajustes_desde_guion_sin_hardware() {
    prueba("ajustes_audio", |m| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        let g = |t: &str| conector().con_praat(|p| p.praat_executeScriptFromText(t));
        m.suena.set(true);
        for (i, modo) in ["synchronous (nothing)", "calling back (view running cursor)",
                         "interruptable (Escape key stops playing)", "asynchronous (anything)"].iter().enumerate() {
            g(&format!("Sound playing settings: \"{modo}\", 0.125, 0.375, \"MME\"\n")).unwrap();
            let s = ajustes_audio::salida();
            assert_eq!((s.maximo, s.antes, s.despues), (i as i64, 0.125, 0.375));
            assert!(!m.suena.get());
        }
        let original = ajustes_audio::salida();
        let error = g("Sound playing settings: \"synchronous (nothing)\", 0, 0, \"MME via PortAudio\"\n").unwrap_err();
        assert!(error.0.contains("not available"), "{}",error.0);
        assert_eq!(ajustes_audio::salida(), original);
        g("Sound recording settings: 21, \"MME via PortAudio\"\n").unwrap();
        assert_eq!(SoundRecorder_getBufferSizePref_MB(), 21);
        let error = g("Sound recording settings: 1001, \"MME via PortAudio\"\n").unwrap_err();
        assert!(error.0.contains("Buffer size cannot exceed 1000 megabytes."));
        assert_eq!(SoundRecorder_getBufferSizePref_MB(), 21);
        g("LongSound settings: 3\n").unwrap();
        assert_eq!(LongSound_getBufferSizePref_seconds(),10);
        g("LongSound settings: 20000\n").unwrap();
        assert_eq!(LongSound_getBufferSizePref_seconds(),10000);
    });
}

#[test]
fn klatt_play_special_y_restablecimiento() {
    prueba("voz_klatt", |m| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        let g = |t: &str| conector().con_praat(|p| p.praat_executeScriptFromText(t)).unwrap();
        g("Create KlattGrid example\nPlay\n");
        let completo = m.pedido.get().unwrap();
        assert!(completo.1 > 0.12);
        let pico = || m.ultima.borrow()[0].iter().map(|x| x.abs()).fold(0.0, f64::max);
        assert!((pico() - 0.99).abs() < 1e-9);
        let ajustes = "\"yes\", \"yes\", \"yes\", \"yes\", \"yes\", \"yes\", \"Powers in tiers\", \"yes\", \"yes\", \"yes\", \"Cascade\", 1, 5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 6, \"yes\"";
        g(&format!("Play special: 0.04, 0.12, {ajustes}\n"));
        assert_eq!(m.pedido.get(), Some((0.04,0.12)));
        assert!((pico() - 0.99).abs() < 1e-9);
        g("Play\n");
        assert_eq!(m.pedido.get(), Some(completo));
        g(&format!("Play special: 0, 0, {ajustes}\n"));
        assert_eq!(m.pedido.get(), Some(completo));
        assert_eq!(m.secuencia.borrow().len(),4);
        assert_eq!(programa().objetos().len(),1);
        g(&format!("To Sound (special): 0, 0, 22050, {ajustes}\n"));
        assert_eq!(programa().objetos().len(),2);
    });
}

#[test]
fn play_text_sintetiza_y_entrega_sin_publicar() {
    prueba("voz_texto", |m| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        conector().con_praat(|p| p.praat_executeScriptFromText(
            "Create SpeechSynthesizer: \"English (Great Britain)\", \"Female1\"\nPlay text: \"Hello there.\"\n"
        )).unwrap();
        let datos = m.secuencia.borrow();
        assert_eq!(datos.len(),1);
        let (espera, a, b, n, energia) = datos[0];
        assert!(!espera && a == 0.0 && b > 0.0 && n > 0 && energia > 0.0 && energia.is_finite());
        assert_eq!(programa().objetos().len(),1);
    });
}

#[test]
fn guion_de_reproduccion_pasa_por_el_conector() {
    prueba("guion_audio", |m| {
        praat_pon_ordenes_de_editor(ordenes::orden);
        let guion = |texto: &str| conector().con_praat(|p| p.praat_executeScriptFromText(texto)).unwrap();
        guion("Create Sound as pure tone: \"uno\", 1, 0, 0.15, 16000, 200, 0.1, 0.01, 0.01\nPlay\n");
        assert!(m.suena.get());
        assert_eq!(m.pedido.get(), Some((0.0, 0.15)));
        guion("Stop playing sound\n");
        assert!(!m.suena.get());
        guion("Create PitchTier: \"tono\", 0, 0.2\nAdd point: 0.1, 175\nPlay sine\nPlay pulses\nHum\n");
        assert_eq!(m.secuencia.borrow().len(), 4);
        assert_eq!(m.pedido.get(), Some((0.0, 0.2)));
        guion("Stop playing sound\n");
        assert!(!m.suena.get());
    });
}

#[test]
fn reproduce_altura_pulsos_y_manipulacion() {
    prueba("sintesis_muda", |m| {
        let p = programa();
        let mut s = Sound_createSimple(1, 0.4, 16000.0).unwrap();
        for (i,x) in s.z.row_mut(1).iter_mut().enumerate() {
            *x = 0.7 * (i as f64 * std::f64::consts::TAU * 175.0 / 16000.0).sin();
        }
        let mut pp = PointProcess_create(0.0, 0.4, 100).unwrap();
        for i in 1..70 { PointProcess_addPoint(&mut pp, i as f64 / 175.0).unwrap(); }
        p.publica(Box::new(pp)).unwrap();
        p.publica(Box::new(Sound_to_Pitch(&s, 0.01, 75.0, 400.0).unwrap())).unwrap();
        p.publica(Box::new(Sound_to_Manipulation(&s, 0.01, 75.0, 400.0).unwrap())).unwrap();
        for fin in [0.4,0.6] {
            let mut t = PitchTier_create(0.0, fin).unwrap();
            RealTier_addPoint(&mut t, 0.1, 180.0).unwrap();
            RealTier_addPoint(&mut t, 0.3, 195.0).unwrap();
            p.publica(Box::new(t)).unwrap();
        }
        for (clase, acciones) in [
            ("PointProcess", &["play","hum"][..]),
            ("Pitch", &["play","hum"][..]),
            ("PitchTier", &["play","hum","playSine"][..]),
            ("Manipulation", &["play_lpc","play_overlapAdd"][..]),
        ] {
            for o in p.objetos() { p.selecciona(o.id, o.clase == clase); }
            for accion in acciones {
                m.secuencia.borrow_mut().clear();
                let nombre = format!("PLAY_{clase}_{accion}");
                ordenes::orden(&nombre, &[]).unwrap().unwrap_or_else(|e|panic!("{nombre}: {}",e.0));
                let bloques = m.secuencia.borrow();
                let varios = clase == "PitchTier";
                assert_eq!(bloques.len(), if varios {2} else {1}, "{nombre}");
                for (i, &(espera, a, b, n, energia)) in bloques.iter().enumerate() {
                    assert_eq!(espera, varios, "{nombre}");
                    assert!((a - 0.0).abs() < 1e-6 && (b - [0.4,0.6][i]).abs() < 0.002, "{nombre}: {a} {b}");
                    assert!(n > 0 && energia.is_finite() && energia > 0.0, "{nombre}: {energia}");
                }
            }
        }
    });
}
fn busca(me: Editor, titulo: &str) -> EditorCommand { *me.menus.iter().flat_map(|m| m.commands.iter()).find(|c| c.itemTitle == titulo).unwrap_or_else(|| panic!("no hay {titulo}")) }
fn manda(me: impl Into<Editor>, titulo: &str, l: &[Stackel]) -> R<String> {
    let c = busca(me.into(), titulo);
    MelderInfo_open();
    (c.commandCallback.expect("orden"))(c.sender, c, if l.is_empty() { Envio::Menu } else { Envio::Lista(l) })?;
    Ok(Melder_getInfo())
}
fn o(me: impl Into<Editor>, titulo: &str, args: &[f64]) -> R<String> { manda(me, titulo, &args.iter().map(|x| Stackel::Numero(*x)).collect::<Vec<_>>()) }
fn num(s: R<String>) -> f64 { let s = s.unwrap(); s.split_whitespace().next().unwrap().parse().unwrap_or(f64::NAN) }
fn de(x: impl Data) -> Obj { Rc::new(RefCell::new(Box::new(x))) }
fn anade(e: TextGridEditor, orden: &str, texto: &str, i: i64, j: i64) -> R<String> { GuiText_setString(e.textArea, texto); GuiText_setSelection(e.textArea, i, j); o(e, orden, &[]) }
fn publicado(e: impl Into<Editor>) -> Rc<RefCell<Option<Box<dyn Data>>>> {
    let r: Rc<RefCell<Option<Box<dyn Data>>>> = Rc::default();
    let q = r.clone();
    Editor_setPublicationCallback(e, Some(Rc::new(move |_, x| { *q.borrow_mut() = Some(x); Ok(()) })));
    r
}
fn raton(e: FunctionEditor, phase: Phase, shift: bool) -> GuiDrawingArea_MouseEvent { GuiDrawingArea_MouseEvent { widget: e.drawingArea, x: 0, y: 0, phase, shiftKeyPressed: shift, commandKeyPressed: false, optionKeyPressed: false } }
fn sonido(canales: i64, frecuencia: f64, f: impl Fn(i64, i64) -> f64) -> Obj {
    let mut s = Sound_createSimple(canales, 1.0, frecuencia).unwrap();
    for c in 1..=canales { for i in 1..=s.nx { s.z[p(c, i)] = f(c, i) } }
    de(s)
}
fn tono(t: &[(f64, f64)]) -> Obj { let mut x = PitchTier_create(0.0, 1.0).unwrap(); for (a, b) in t { RealTier_addPoint(&mut x, *a, *b).unwrap() } de(x) }

#[test]
fn respuesta_del_editor_al_guion() { prueba("respuesta", |_| {
    let e = PitchTierEditor_create("tono", tono(&[]), None).unwrap();
    o(e, "Select...", &[0.15, 0.35]).unwrap();
    conector().con_praat(|p| {
        let i = p.Interpreter_createFromEnvironment(None).unwrap();
        let anterior = Melder_getInfo();
        let (r, valor) = p.desvia_info("sin resultado", |p| {
            Editor_doMenuCommand(e, "Get end of selection", Envio::Lista(&[]), p, Some(i.clone()))
        });
        r.unwrap();
        assert_eq!(valor, "0.35 seconds");
        assert_eq!(Melder_getInfo(), anterior);
        let (_, vacio) = p.desvia_info("sin resultado", |p| {
            con_interprete(p, Some(i.clone()), || Melder_information(""))
        });
        assert_eq!(vacio, "");
        let (_, sin_respuesta) = p.desvia_info("sin resultado", |p| {
            con_interprete(p, Some(i), || ())
        });
        assert_eq!(sin_respuesta, "sin resultado");
    });
}) }

#[test]
fn deshacer() { prueba("deshacer", |_| {
    let e = PitchTierEditor_create("tono", tono(&[]), None).unwrap();
    let cambios = Rc::new(Cell::new(0));
    let c = cambios.clone();
    Editor_setDataChangedCallback(e, Some(Rc::new(move |_| c.set(c.get() + 1))));
    let cuantos = || e.data().como::<PitchTier>().points.at.len();
    for i in 1..=12 { o(e, "Add point at...", &[i as f64 / 20.0, 100.0]).unwrap(); }
    assert_eq!((cuantos(), cambios.get()), (12, 12));
    let (deshaz, rehaz) = ("Can't undo", "Can't redo");
    for _ in 0..11 { o(e, deshaz, &[]).unwrap(); }
    assert_eq!(cuantos(), 2); // solo se guardan diez pasos
    assert_eq!(comun::titulo(e.windowForm.d_xmShell.window), "tono");
    o(e, rehaz, &[]).unwrap();
    assert_eq!(cuantos(), 3);
    o(e, "Clear undo history", &[]).unwrap();
    o(e, deshaz, &[]).unwrap();
    assert_eq!(cuantos(), 3);
}) }
#[test]
fn navegacion() { prueba("navegacion", |mudo| {
    let e = SoundEditor_create("sonido", sonido(1, 12000.0, |_, i| (i % 60) as f64 / 60.0 - 0.5)).unwrap();
    assert_eq!((e.startSelection, e.endSelection), (0.5, 0.5));
    o(e, "Select...", &[0.4, 0.1]).unwrap();
    o(e, "Zoom to selection", &[]).unwrap();
    assert_eq!((e.startWindow, e.endWindow), (0.1, 0.4));
    o(e, "Play or stop", &[]).unwrap();
    assert_eq!(mudo.pedido.get(), Some((0.1, 0.4)));
    o(e, "Play or stop", &[]).unwrap();
    assert!(!mudo.suena());
    o(e, "Zoom back", &[]).unwrap();
    assert_eq!((e.startWindow, e.endWindow), (0.0, 1.0));
    assert!(o(e, "Zoom...", &[1.2, 1.3]).is_err());
    o(e, "Select...", &[1.1, -9.0]).unwrap();
    assert_eq!((e.startSelection, e.endSelection), (0.0, 1.0));
    o(e, "Play window", &[]).unwrap();
    assert_eq!(mudo.pedido.get(), Some((0.0, 1.0)));
    // Una orden escondida sigue valiendo.
    assert_eq!(num(o(e, "Get end of selection", &[])), 1.0);
}) }
#[test]
fn raton_en_los_datos() { prueba("raton", |_| {
    let e: FunctionEditor = PitchTierEditor_create("tono", tono(&[]), None).unwrap().into();
    let m = |f, x| FunctionEditor_defaultMouseInWideDataView(e, &raton(e, f, false), x);
    let cursor = || 0.5 * (e.startSelection + e.endSelection);
    assert!(!m(Phase::DROP, 0.0));
    m(Phase::CLICK, 0.5);
    m(Phase::DRAG, 0.5000001); // demasiado cerca: todavía no es un arrastre
    assert_eq!(cursor(), 0.5);
    m(Phase::DRAG, 2.0);
    assert_eq!(e.endSelection, 1.0);
    m(Phase::DROP, 0.5000001); // pero una vez arrastrado, sí
    assert_eq!(e.endSelection, 0.5000001);
}) }
#[test]
fn puntos_con_el_raton() { prueba("puntos", |_| {
    let e = PitchTierEditor_create("tono", tono(&[(0.2, 100.0), (0.5, 200.0), (0.8, 150.0)]), None).unwrap();
    let (a, f): (_, FunctionEditor) = (e.pitchTierArea(), e.into());
    assert_eq!((a.ymin, a.ymax), (50.0, 300.0));
    let y = |hz: f64| (hz - a.ymin) / (a.ymax - a.ymin);
    let punto = |i: usize| { let t = e.data().como::<PitchTier>(); (t.points.at[i].number, t.points.at[i].value) };
    for (fase, t, hz) in [(Phase::CLICK, 0.5, 200.0), (Phase::DRAG, 0.55, 210.0), (Phase::DROP, 0.6, 225.0)] { a.v_mouse(&raton(f, fase, false), t, y(hz)).unwrap(); }
    let (t, hz) = punto(1);
    assert!((t - 0.6).abs() < 1e-12 && (hz - 225.0).abs() < 1e-9, "{t} {hz}");
    assert_eq!((e.startSelection, e.endSelection), (t, t));
    // No puede pasar por encima del vecino.
    for (fase, x) in [(Phase::CLICK, t), (Phase::DROP, 0.9)] { a.v_mouse(&raton(f, fase, false), x, y(hz)).unwrap(); }
    assert_eq!(punto(1), (t, hz));
    o(e, "Remove point(s)", &[]).unwrap();
    assert_eq!(e.data().como::<PitchTier>().points.at.len(), 2);
    assert!(o(e, "Add point at...", &[0.3, -5.0]).is_err());
}) }
#[test]
fn grupo() { prueba("grupo", |_| {
    let e = |a, b| -> FunctionEditor { let mut x = PitchTier_create(a, b).unwrap(); RealTier_addPoint(&mut x, a, 100.0).unwrap(); PitchTierEditor_create("tono", de(x), None).unwrap().into() };
    let (a, b, c) = (e(1.0, 3.0), e(1.0, 3.0), e(-2.0, 2.0));
    assert!(a.group && b.group && !c.group); // los de igual dominio entran solos
    o(a, "Zoom...", &[1.5, 2.5]).unwrap();
    assert_eq!((b.startWindow, b.endWindow), (1.5, 2.5));
    o(a, "Select...", &[1.6, 1.7]).unwrap();
    assert_eq!((b.startSelection, b.endSelection), (1.6, 1.7));
    assert_eq!((c.startWindow, c.endWindow), (-2.0, 2.0));
    forget(a);
    o(b, "Show all", &[]).unwrap();
    assert_eq!((b.startWindow, b.endWindow), (1.0, 3.0));
}) }
#[test]
fn cortar_y_pegar() { prueba("cortar", |_| {
    let e = SoundEditor_create("sonido", sonido(2, 8.0, |c, i| if c == 1 { i as f64 } else { -i as f64 })).unwrap();
    let s = || e.data().como::<Sound>();
    let antes = s().z.clone();
    o(e, "Select...", &[0.25, 0.75]).unwrap();
    o(e, "Cut", &[]).unwrap();
    assert_eq!((s().nx, s().z[p(2, 3)]), (4, -7.0));
    assert_eq!((e.startSelection, e.endSelection, e.endWindow), (0.25, 0.25, 0.5));
    o(e, "Paste over selection", &[]).unwrap();
    assert!(s().z == antes);
    assert_eq!((e.startSelection, e.endSelection), (0.25, 0.75));
    o(e, "Reverse selection", &[]).unwrap();
    assert_eq!(s().z[p(1, 3)], 6.0);
    o(e, "Set selection to zero", &[]).unwrap();
    assert_eq!((s().z[p(1, 3)], s().z[p(2, 7)]), (0.0, -7.0));
    o(e, "Select...", &[0.0, 1.0]).unwrap();
    assert!(o(e, "Cut", &[]).is_err());
    assert_eq!(s().nx, 8);
}) }
#[test]
fn canales() { prueba("canales", |mudo| {
    let e = SoundEditor_create("sonido", sonido(10, 8.0, |_, i| i as f64)).unwrap();
    let a = e.soundArea();
    o(e, "Show spectrogram", &[]).unwrap();
    a.v_mouse(&raton(e.into(), Phase::CLICK, false), 1.0 + 0.5 * (a.functionViewerRight_WC() - 1.0).max(0.01), 0.1).unwrap();
    let mut t = manda(e, "Mute channels...", &[Stackel::Vector((3..=10).map(f64::from).collect::<Vec<_>>().into())]);
    assert!(t.is_ok(), "{t:?}");
    SoundArea_play(a, 0.0, 1.0).unwrap();
    assert_eq!(mudo.canales.get(), 2);
    t = manda(e, "Mute channels...", &[Stackel::Vector((1..=10).map(f64::from).collect::<Vec<_>>().into())]);
    assert!(t.is_ok() && SoundArea_play(a, 0.0, 1.0).is_err());
}) }
#[test]
fn mientras_suena() { prueba("suena", |mudo| {
    let mut e: FunctionEditor = SoundEditor_create("sonido", sonido(1, 8000.0, |_, i| (i % 40) as f64)).unwrap().into();
    (e.startSelection, e.endSelection) = (0.2, 0.8);
    e.v_playCallback(1, 0.2, 0.8, 0.2);
    assert!(e.duringPlay);
    mudo.suena.set(true);
    MelderAudio_stopPlaying(MelderAudio_EXPLICIT);
    e.v_playCallback(3, 0.2, 0.8, 0.4); // parado a mano: la selección empieza donde se paró
    assert_eq!((e.startSelection, e.endSelection, e.duringPlay), (0.4, 0.8, false));
}) }
#[test]
fn filas() { prueba("filas", |_| {
    let mut g = TextGrid_create(0.0, 60.0, "a b", "b").unwrap();
    TextGrid_insertBoundary(&mut g, 1, 15.0).unwrap();
    TextGrid_insertPoint(&mut g, 2, 12.0, "x").unwrap();
    TextGrid_insertPoint(&mut g, 2, 17.0, "y").unwrap();
    let e = TextGridEditor_create("texto", de(g), None, Yo::NULO, None).unwrap();
    let sale = publicado(e);
    assert_eq!(e.endWindow, 30.0);
    assert_eq!(num(o(e, "Get starting point of interval", &[])), 15.0);
    o(e, "Select next tier", &[]).unwrap();
    assert_eq!((e.startSelection, e.endSelection), (12.0, 17.0));
    assert_eq!(GuiText_getString(e.textArea), "x");
    assert!(o(e, "Get label of interval", &[]).is_err());
    o(e, "Extract selected TextGrid (time from 0)", &[]).unwrap();
    let x = sale.borrow_mut().take().unwrap();
    let x = x.as_any().downcast_ref::<TextGrid>().unwrap();
    assert_eq!((x.xmin, x.xmax), (0.0, 5.0));
    o(e, "Select next tier", &[]).unwrap();
    assert_eq!(num(o(e, "Get end point of interval", &[])), 15.0);
}) }
#[test]
fn partir_y_mover() { prueba("partir", |_| {
    let mut g = TextGrid_create(0.0, 1.0, "a b", "b").unwrap();
    TextGrid_insertPoint(&mut g, 2, 0.125, "x").unwrap();
    let mut e = TextGridEditor_create("texto", de(g), None, Yo::NULO, None).unwrap();
    let texto = |e| o(e, "Get label of interval", &[]).unwrap().trim_end().to_string();
    (e.startSelection, e.endSelection) = (0.25, 0.75);
    anade(e, "Add on tier 1", "a🎵सा", 1, 2).unwrap();
    assert_eq!(texto(e), "🎵");
    e.endSelection = 0.5;
    // «Move to B» y «Move to E» están desactivados en el menú de Praat (TextGridArea.cpp:2023).
    assert!(!e.menus.iter().flat_map(|m| m.commands.iter()).any(|c| c.itemTitle.starts_with("Move to E")));
    e.startSelection = 0.8;
    e.endSelection = 0.8;
    assert_eq!(texto(e), "सा");
    (e.startSelection, e.endSelection) = (0.2, 0.2);
    anade(e, "Add interval on tier 1", "a", 0, 1).unwrap(); // también corta en el punto de la otra fila
    assert!(anade(e, "Add on tier 1", "", 0, 0).is_err());
    (e.startSelection, e.endSelection) = (0.0, 0.0);
    assert_eq!((texto(e).as_str(), num(o(e, "Get end point of interval", &[]))), ("a", 0.125));
    (e.startSelection, e.endSelection) = (0.15, 0.15);
    assert_eq!(texto(e), "");
    // Mientras suena, los límites se ponen donde va el cursor.
    e.duringPlay = true;
    e.playCursor = 0.9;
    anade(e, "Add on tier 2", "", 0, 0).unwrap();
    assert_eq!(e.startSelection, 0.9);
    assert!(anade(e, "Add on tier 2", "", 0, 0).is_err());
    e.duringPlay = false;
}) }
#[test]
fn analisis_visible() { prueba("visible", |_| {
    let e = SoundEditor_create("sonido", sonido(1, 12000.0, |_, i| (i % 60) as f64 / 60.0 - 0.5)).unwrap();
    let sale = publicado(e);
    for que in ["intensity", "minimum pitch"] { assert!(o(e, &format!("Get {que}"), &[]).is_err()) } // la intensidad no se ve; el mínimo pide una selección
    for m in ["Show formants", "Show pulses", "Show intensity"] { o(e, m, &[]).unwrap(); }
    for q in ["pitch contour", "spectrogram", "formant contour", "intensity contour", "pulses"] {
        o(e, &format!("Extract visible {q}"), &[]).unwrap();
        assert!(sale.borrow_mut().take().is_some(), "{q}");
    }
    o(e, "View spectral slice", &[]).unwrap();
    let n = sale.borrow_mut().take().unwrap().thing().name.clone().unwrap_or_default();
    assert!(n.ends_with("_0.500"), "{n}");
}) }
#[test]
fn sonido_largo() { prueba("largo", |mudo| {
    // 40 s de WAV mono a 8000 Hz
    let n = 320000u32;
    let mut b = [&b"RIFF"[..], &(36 + 2 * n).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &8000u32.to_le_bytes(), &16000u32.to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &(2 * n).to_le_bytes()].concat();
    for i in 0..n { b.extend((((i % 100) as i16 - 50) * 100).to_le_bytes()) }
    let ruta = std::env::temp_dir().join(format!("nada-largo-{}.wav", std::process::id()));
    std::fs::write(&ruta, b).unwrap();
    let e = SoundEditor_create("largo", de(LongSound_open(&ruta.to_string_lossy()).unwrap())).unwrap();
    assert_eq!((e.startWindow, e.endWindow, e.startSelection), (0.0, 30.0, 15.0));
    o(e, "Select...", &[1.0, 1.5]).unwrap();
    o(e, "Zoom to selection", &[]).unwrap();
    o(e, "Play or stop", &[]).unwrap();
    assert_eq!(mudo.pedido.get(), Some((1.0, 1.5)));
    programa().publica(Box::new(LongSound_open(&ruta.to_string_lossy()).unwrap())).unwrap();
    for o in programa().objetos() { programa().selecciona(o.id, true); }
    let args = [("fromTime".into(), Valor::Real(2.0)), ("toTime".into(), Valor::Real(2.25))];
    ordenes::orden("PLAY_LongSound_playPart", &args).unwrap().unwrap();
    assert_eq!(mudo.pedido.get(), Some((2.0, 2.25)));
    assert!(!e.menus.iter().flat_map(|m| m.commands.iter()).any(|c| c.itemTitle == "Cut" || c.itemTitle == "Get amplitude(s)"));
    let _ = std::fs::remove_file(&ruta);
}) }
