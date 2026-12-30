// SPDX-License-Identifier: GPL-3.0-or-later
//! Los formularios, contra Ui.cpp, UiPause.cpp y las macros de praatM.h. Los valores por omisión, además, contra lo que
//! praat-ordenes acepta en un guion. No se comparan con Praat.exe.
#![allow(non_snake_case)]
#[path = "comun.rs"] mod comun;
use comun::*;
use praat_interprete::ejecucion::Stackel;
use praat_ventanas::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn madre() -> GuiWindow { let v = GuiWindow_create(50, 60, 300, 200, 0, 0, "Madre", None, 0); GuiThing_show(v); Gui_injectMessageProcs(v); Conector::new(|_| ()).instala(); v }
fn clic(b: GuiButton) { orden(b.d_widget, BN_CLICKED as u32); vacia() }
fn abierto(f: UiForm) -> bool { visible(f.d_dialogForm.d_xmShell) }

#[test]
fn geometria_y_valores() {
    en_escritorio("formulario", || {
        let r = Registro::default();
        let s = r.clone();
        let falla = Rc::new(Cell::new(false));
        let g = falla.clone();
        let f = UiForm_create(madre(), "Título", Rc::new(move |f| { s.di(format!("{:?}", UiForm_valores(f))); if g.get() { throw("no puede ser") } else { Ok(()) } }), Some("Haz algo..."), Some("Ayuda"));
        UiForm_addTexto(f, Tipo::REAL, "a", "left Range (s)", "0.0", 1).unwrap();
        UiForm_addTexto(f, Tipo::POSITIVE, "b", "right Range (s)", "1.5 (= algo)", 1).unwrap();
        UiForm_addComentario(f, Tipo::COMMENT, "", "Sin punto").unwrap();
        UiForm_addBoolean(f, "c", "Marca", true).unwrap();
        UiForm_addOpciones(f, Tipo::CHOICE, "d", "Elige", 2, 1).unwrap();
        for o in ["uno", "dos", "tres"] { UiForm_addOption(f, o); }
        UiForm_addTexto(f, Tipo::TEXT, "e", "Texto", "hola", 3).unwrap();
        UiForm_addOpciones(f, Tipo::OPTIONMENU, "g", "Menú", 1, 1).unwrap();
        for o in ["x", "y"] { UiForm_addOption(f, o); }
        UiForm_finish(f);
        vacia();
        let (T, L) = (Gui_TEXTFIELD_HEIGHT, Gui_TEXTFIELD_HEIGHT - 6);
        // Las cuentas de UiForm_finish, a mano.
        let y = [14, 14, 14 + T + 12, 14 + T + 12 + L - 5 + 12];
        let y5 = y[3] + 20 + 20;
        let y6 = y5 + 3 * 18 + 2 * 8 + 20 + L + 12;
        let y7 = y6 + 3 * (T - 4) + 21 + 12;
        assert_eq!(f.fields.iter().map(|x| x.y).collect::<Vec<_>>(), [y[0], y[1], y[2], y[3], y5, y6, y7]);
        let alto = y7 + 20 + 2 * 20 + Gui_PUSHBUTTON_HEIGHT;
        // fieldX = 264, labelWidth = 236, halfFieldWidth = 112.
        let c = |o: GuiObject| { let m = modelo(o); assert_eq!(m, sitio(o)); m };
        assert_eq!(c(f.fields[0].text.d_widget), [264, 14, 112, T]);
        assert_eq!(c(f.fields[1].text.d_widget), [388, 14, 112, T]);
        assert!(f.fields[1].label.nulo());
        assert_eq!(c(f.fields[3].checkButton.d_widget), [264, y[3], 256, 20]);
        assert_eq!(f.fields[4].radioButtons.iter().map(|b| c(b.d_widget)).collect::<Vec<_>>(), [[264, y5, 256, 18], [264, y5 + 26, 256, 18], [264, y5 + 52, 256, 18]]);
        assert_eq!(c(f.fields[5].text.d_widget), [20, y6, 480, 3 * (T - 4) + 21]);
        assert_eq!(c(f.okButton.d_widget)[1], alto - 20 - Gui_PUSHBUTTON_HEIGHT);
        let b = [f.helpButton, f.revertButton, f.cancelButton, f.applyButton, f.okButton].map(|b| c(b.d_widget));
        assert!(b[0][0] == 20 && b[0][2] == 60 && b[1][0] == 92 && b[1][2] == 100 && b[4][0] + b[4][2] == 500 && b[3][0] + b[3][2] + 12 == b[4][0], "{b:?}");
        assert_eq!(titulo(f.fields[0].label.d_widget.window), "Range (s):");
        assert_eq!((GuiText_getString(f.fields[1].text), GuiRadioButton_getValue(f.fields[4].radioButtons[1]), GuiCheckButton_getValue(f.fields[3].checkButton)), ("1.5 (= algo)".into(), true, true));

        UiForm_do(f, false).unwrap();
        vacia();
        assert!(abierto(f));
        // Apply no cierra y OK sí; las dos escriben el historial.
        UiHistory_clear();
        clic(f.applyButton);
        assert!(abierto(f));
        assert_eq!(r.saca(), ["[(\"a\", Real(0.0)), (\"b\", Real(1.5)), (\"c\", Logico(true)), (\"d\", Opcion(2, \"dos\")), (\"e\", Texto(\"hola\")), (\"g\", Opcion(1, \"x\"))]"]);
        assert_eq!(UiHistory_get(), "\nHaz algo: 0, 1.5, \"yes\", \"dos\", \"hola\", \"x\"");
        // Un valor imposible: el aviso, y el formulario sigue abierto. Tampoco se cierra si la orden falla.
        GuiText_setString(f.fields[1].text, "-3");
        clic(f.okButton);
        assert!(abierto(f) && r.saca().is_empty());
        let m = mensajes();
        assert!(m.len() == 1 && m[0].1.contains("“right Range” should be greater than 0.0.\nPlease correct command window “Título” or cancel."), "{m:?}");
        clic(f.revertButton);
        assert_eq!(GuiText_getString(f.fields[1].text), "1.5 (= algo)");
        falla.set(true);
        clic(f.okButton);
        assert!(abierto(f) && r.saca().len() == 1);
        let m = mensajes();
        assert!(m.len() == 1 && m[0].1.contains("no puede ser"), "{m:?}");
        falla.set(false);
        clic(f.okButton);
        assert!(!abierto(f) && r.saca().len() == 1 && mensajes().is_empty());
        UiForm_do(f, false).unwrap();
        clic(f.cancelButton);
        assert!(!abierto(f) && r.saca().is_empty());
        // Con una tecla pulsada al elegir la orden se ejecuta sin esperar.
        UiForm_do(f, true).unwrap();
        assert!(!abierto(f) && r.saca().len() == 1);
    })
}

#[test]
fn los_de_todas_las_ordenes() {
    en_escritorio("todos", || {
        let madre = madre();
        let (mut hechos, mut campos, mut aceptados) = (0, 0, 0);
        let (mut no, mut distintos): (BTreeMap<String, Vec<&str>>, Vec<String>) = Default::default();
        let salida = Rc::new(RefCell::new(None));
        for n in formularios() {
            let f = formulario(n).unwrap();
            if f.tipo != "FORM" { continue; }
            let s = salida.clone();
            let form = match UiForm_deFormulario(&f, madre, "", Rc::new(move |f| { *s.borrow_mut() = Some((UiForm_valores(f), UiForm_stackels(f))); Ok(()) })) { Ok(x) => x, Err(e) => { no.entry(e.0).or_default().push(n); continue } };
            UiForm_finish(form);
            hechos += 1;
            campos += form.fields.len();
            UiForm_do(form, true).unwrap();
            let m = mensajes();
            // Lo que da la ventana sin tocar nada tiene que valer como argumentos en un guion.
            match (salida.take(), praat_ordenes::registro::registro().funciones.get(n)) {
                (None, _) => no.entry(format!("OK no vale: {}", m.first().map_or("", |m| m.1.as_str()))).or_default().push(n),
                (Some((v, s)), Some(g)) => match praat_ordenes::ui::UiForm_call(g, &s) {
                    Ok(a) => {
                        // El número de una opción cambia con la base de cada enumeración: cuenta su texto.
                        let dice = |x: &praat_ordenes::ui::Valor| match x { praat_ordenes::ui::Valor::Opcion(_, s) => s.clone(), x => format!("{x:?}") };
                        let (x, y) = (v.iter().map(|x| dice(&x.1)).collect::<Vec<_>>(), a.v.iter().map(|x| dice(&x.1)).collect::<Vec<_>>());
                        if x == y { aceptados += 1 } else { distintos.push(format!("{n}: {x:?} / {y:?}")) }
                    }
                    Err(e) => distintos.push(format!("{n}: {}", e.0)),
                },
                (_, None) => distintos.push(format!("{n}: no está en el registro")),
            }
            UiForm_destroy(form);
            vacia();
        }
        println!("formularios hechos {hechos}, campos {campos}, aceptados igual por praat-ordenes {aceptados}");
        for (e, v) in &no { println!("NO {e:?}: {} {:?}", v.len(), &v[..v.len().min(4)]) }
        for d in &distintos { println!("DISTINTO {d}") }
        // Tres valores por omisión de C++ no valen tal cual: 1.1 (male->female), 0.0 en un POSITIVE y 0 en un NATURAL.
        // praat-ordenes tiene las opciones de sonido de Linux: rechaza las dos de Windows que enseña Praat.exe.
        assert_eq!((hechos, campos, aceptados, no.len()), (1939, 6837, 1934, 3));
        assert_eq!(distintos.iter().map(|d| d.split(':').next().unwrap()).collect::<Vec<_>>(), ["SETTINGS__SoundPlayingSettings", "SETTINGS__SoundRecordingSettings"]);
    })
}

#[derive(Default)]
struct Guion { segunda: Cell<bool>, dice: Registro }
impl Pausable for Guion {
    fn isInSecondPass(&self) -> bool { self.segunda.get() }
    fn pon_isInSecondPass(&self, si: bool) { self.segunda.set(si) }
    fn lineNumber(&self) -> i64 { 7 }
    fn haltAll(&self) { self.dice.di("para") }
    fn resumeFromTop(&self) -> R<()> { self.segunda.set(true); self.dice.di("sigue"); Ok(()) }
    fn Interpreter_stop(&self) { self.dice.di("fin") }
    fn addVariables(&self, v: Vec<(String, Stackel)>) { for (n, x) in v { self.dice.di(format!("{n}={}", match x { Stackel::Numero(x) => x.to_string(), Stackel::Texto(s) => s, _ => "?".into() })) } }
}
#[test]
fn pausas() {
    en_escritorio("pausas", || {
        let v = madre();
        let g = Rc::new(Guion::default());
        let i: Rc<dyn Pausable> = g.clone();
        assert!(UiPause_real("x", "1").unwrap_err().0.contains("should be between a “beginPause” and an “endPause”"));
        UiPause_begin(v, "Pausa", &i).unwrap();
        assert!(UiPause_begin(v, "Otra", &i).is_err());
        UiPause_real("Number of people", "3").unwrap();
        UiPause_choice("Color", 2).unwrap();
        UiPause_option("rojo").unwrap();
        UiPause_option("azul").unwrap();
        assert_eq!(UiPause_end(2, 0, &["Ahora", "Luego"], &i).unwrap(), 0);
        vacia();
        assert_eq!(g.dice.saca(), ["para"]);
        // Los botones: Undo, Stop y los de seguir, en su sitio.
        let f = UiPause_formulario();
        assert_eq!([f.revertButton, f.cancelButton, f.continueButtons[0], f.continueButtons[1]].map(|b| titulo(b.d_widget.window)), ["Undo", "Stop", "Ahora", "Luego"]);
        let x = |b: GuiButton| modelo(b.d_widget)[0];
        // x = 20 + 60 + 12 + 50 + 7 = 149; (500 - 149) / 2 = 175.
        assert_eq!([x(f.cancelButton), x(f.continueButtons[0]), modelo(f.continueButtons[0].d_widget)[2], x(f.continueButtons[1])], [92, 500 - 350 + 12, 163, 500 - 175 + 12]);
        clic(f.continueButtons[1]);
        assert_eq!(g.dice.saca(), ["number_of_people=3", "color=2", "color$=azul", "sigue"]);
        assert_eq!(UiPause_end(2, 0, &["Ahora", "Luego"], &i).unwrap(), 2);
        // Stop interrumpe el guion.
        UiPause_pauseScript(v, &i, "Espera").unwrap();
        vacia();
        clic(UiPause_formulario().cancelButton);
        assert_eq!(g.dice.saca(), ["para", "fin"]);
        assert!(mensajes()[0].1.contains("You interrupted the script at line 7."));
    })
}
#[test]
fn todos_los_campos_de_pausa() {
    en_escritorio("campos", || {
        let v = madre();
        let g = Rc::new(Guion::default());
        let i: Rc<dyn Pausable> = g.clone();
        UiPause_begin(v, "Campos", &i).unwrap();
        UiPause_heading("Título").unwrap();
        UiPause_comment("Nota.").unwrap();
        UiPause_caption("Al pie").unwrap();
        UiPause_positive("Uno", "1.5").unwrap();
        UiPause_integer("Dos", "-2").unwrap();
        UiPause_natural0("Tres", "0").unwrap();
        UiPause_natural("Cuatro", "4").unwrap();
        UiPause_word("Palabra", "sol").unwrap();
        UiPause_sentence("Frase", "sol y luna").unwrap();
        UiPause_text("Texto", "uno\ndos", 3).unwrap();
        UiPause_infile("Entrada", "a.wav", 1).unwrap();
        UiPause_outfile("Salida", "b.wav", 1).unwrap();
        UiPause_folder("Carpeta", "C:/", 1).unwrap();
        UiPause_boolean("Marca", true).unwrap();
        UiPause_realvector("Vector", 1, "1.5 2.5", 1).unwrap();
        UiPause_naturalvector("Lista", 2, "1:3 7", 1).unwrap();
        UiPause_optionmenu("Menú", 1).unwrap();
        UiPause_option("a").unwrap();
        UiPause_option("b").unwrap();
        UiPause_end(1, 0, &["Seguir"], &i).unwrap();
        vacia();
        assert_eq!(mensajes(), []);
        let f = UiPause_formulario();
        let campo = |n: &str| f.fields.iter().copied().find(|f| f.name == n).unwrap_or_else(|| panic!("{n}"));
        assert_eq!(GuiText_getString(campo("Texto").text), "uno\ndos");
        clic(f.continueButtons[0]);
        assert_eq!(mensajes(), []);
        let d = g.dice.saca();
        assert_eq!(d, ["para", "uno=1.5", "dos=-2", "tres=0", "cuatro=4", "palabra$=sol", "frase$=sol y luna", "texto$=uno\ndos", "entrada$=a.wav", "salida$=b.wav", "carpeta$=C:/", "marca=1", "vector#=?", "lista#=?", "menú=1", "menú$=a", "sigue"]);
    })
}
#[test]
fn cambiar_campos_y_guardar() {
    en_escritorio("cambiar", || {
        let r = Registro::default();
        let s = r.clone();
        let f = UiForm_create(madre(), "Cambios", Rc::new(|_| Ok(())), None, None);
        UiForm_addTexto(f, Tipo::NATURAL0, "n", "N", "0 (= all)", 1).unwrap();
        UiForm_addBoolean(f, "b", "B", false).unwrap();
        UiForm_addOpciones(f, Tipo::CHOICE, "c", "C", 1, 1).unwrap();
        for o in ["x", "y"] { UiForm_addOption(f, o); }
        UiForm_addOpciones(f, Tipo::OPTIONMENU, "o", "O", 1, 1).unwrap();
        for o in ["x", "y"] { UiForm_addOption(f, o); }
        UiForm_addTexto(f, Tipo::COLOUR, "k", "K", "black", 1).unwrap();
        UiForm_finish(f);
        UiForm_setInteger(f, "n", 5);
        assert_eq!(GuiText_getString(f.fields[0].text), "5");
        UiForm_setInteger(f, "n", 0); // el valor de fábrica vuelve con su comentario
        assert_eq!(GuiText_getString(f.fields[0].text), "0 (= all)");
        UiForm_setBoolean(f, "b", true);
        UiForm_setOption(f, "c", 2);
        UiForm_setOptionAsString(f, "o", "y");
        UiForm_setColourAsGreyValue(f, "k", 0.25);
        assert_eq!((GuiCheckButton_getValue(f.fields[1].checkButton), GuiRadioButton_getValue(f.fields[2].radioButtons[1]), GuiOptionMenu_getValue(f.fields[3].optionMenu), GuiText_getString(f.fields[4].text)), (true, true, 2, "0.25".into()));
        UiForm_setOption(f, "c", 9);
        assert!(GuiRadioButton_getValue(f.fields[2].radioButtons[0]));
        // Guardar: con el nombre elegido, sin él, y con la orden fallando.
        let g = UiOutfile_create(topShell(), "Save as", Rc::new(move |f| { s.di(UiFile_getFile(f).display().to_string()); throw("disco lleno") }), "Save as text file...", None);
        UiHistory_clear();
        UiOutfile_con(g, None).unwrap();
        assert_eq!((UiHistory_get(), r.saca()), (String::new(), vec![]));
        UiOutfile_con(g, Some("D:\\x.txt".into())).unwrap();
        assert_eq!((UiHistory_get().as_str(), r.saca()), ("\nSave as text file: \"D:\\x.txt\"", vec!["D:\\x.txt".to_string()]));
        let m = mensajes();
        assert!(m.len() == 1 && m[0].1.contains("disco lleno") && m[0].1.contains("File “D:\\x.txt” not finished."), "{m:?}");
    })
}
