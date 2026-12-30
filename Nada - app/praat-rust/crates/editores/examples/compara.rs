// SPDX-License-Identifier: GPL-3.0-or-later
//! Para las comparaciones de ../pruebas: abre SoundEditor o TextGridEditor en un escritorio oculto, manda las órdenes de sus menús y escribe
//! lo que sale en Info. Los objetos son los de los guiones .praat del mismo nombre (common_Sound_create, de fon/praat_Sound.cpp).
//! foned/SoundAnalysisArea.cpp, SoundArea.cpp y TextGridArea.cpp. Copyright (C) 1992-2026 Paul Boersma, 2007 Erez Volk, 2026 yjzxkxdn.
#[path = "../../ventanas/tests/comun.rs"]
mod comun;
use praat_editores::*;
use praat_interprete::ejecucion::Stackel;
use praat_objetos::clases::{Sound, Spectrum};
use praat_ordenes::{comun::p, fon::*};
use std::cell::RefCell;
use std::rc::Rc;

/// Una orden de menú, con sus argumentos; devuelve lo que ha escrito en Info.
fn o(me: impl Into<Editor>, titulo: &str, args: &[f64]) -> String {
    let me: Editor = me.into();
    let c = *me.menus.iter().flat_map(|m| m.commands.iter()).find(|c| c.itemTitle == titulo).unwrap_or_else(|| panic!("no hay {titulo}"));
    let l: Vec<Stackel> = args.iter().map(|x| Stackel::Numero(*x)).collect();
    MelderInfo_open();
    match (c.commandCallback.expect("orden"))(c.sender, c, if l.is_empty() { Envio::Menu } else { Envio::Lista(&l) }) { Ok(()) => Melder_getInfo(), Err(e) => format!("error: {e:?}") }
}
/// Los números con que empieza cada línea de la respuesta.
fn n(s: String) -> String { let v: Vec<&str> = s.lines().filter_map(|l| l.split_whitespace().next()).filter(|x| *x == "--undefined--" || x.parse::<f64>().is_ok()).collect(); if v.is_empty() { s } else { v.join("\n") } }
fn de(x: impl Data) -> Obj { Rc::new(RefCell::new(Box::new(x))) }
fn sonido(f: impl Fn(f64) -> f64) -> SoundEditor {
    let mut s = Sound_create(1, 0.0, 0.5, 6000, 1.0 / 12000.0, 0.5 * (0.5 - 5999.0 / 12000.0)).unwrap();
    for i in 1..=s.nx { s.z[p(1, i)] = f(i as f64) }
    SoundEditor_create("sonido", de(s)).unwrap()
}
fn muestra(e: SoundEditor, que: &[&str]) { for q in que { let t = format!("Show {q}"); if Editor_getMenuCommand(e, &(q[..1].to_uppercase() + &q[1..]), &t).is_ok() { o(e, &t, &[]); } } }
fn compara(a: &[f64]) {
    let e = sonido(|i| a[0] * ((i % a[1]) / a[1] - 0.5));
    muestra(e, &["intensity", "formants"]);
    o(e, "Move cursor to...", &[a[2]]);
    o(e, "Move cursor to nearest zero crossing", &[]);
    println!("{}", n(o(e, "Get cursor", &[])));
    let formante = |i: usize, que: &str| n(o(e, &format!("Get {que}..."), &[i as f64]));
    let v = |que: &str| n(o(e, que, &[]));
    o(e, "Move cursor to...", &[a[2]]);
    let (f0, i0, f): (_, _, Vec<_>) = (v("Get pitch"), v("Get intensity"), (1..=5).map(|i| formante(i, "formant")).collect());
    o(e, "Select...", &[a[3], a[4]]);
    println!("{f0} {} {} {}", v("Get pitch"), v("Get minimum pitch"), v("Get maximum pitch"));
    println!("{i0} {} {} {}", v("Get intensity"), v("Get minimum intensity"), v("Get maximum intensity"));
    for i in 1..=5 { println!("{} {} {}", f[i - 1], formante(i, "formant"), formante(i, "bandwidth")) }
}
fn listados(a: &[f64]) {
    let e = sonido(|i| (i % a[0]) / a[0] - 0.5);
    muestra(e, &["intensity", "formants", "pulses"]);
    o(e, "Move frequency cursor to...", &[a[3]]);
    o(e, "Move cursor to...", &[a[1]]);
    println!("{}", n(o(e, "Get spectral power at cursor cross", &[])));
    o(e, "Select...", &[a[1], a[2]]);
    for l in ["Pitch listing", "Pulse listing", "Intensity listing", "Formant listing"] { print!("{}", o(e, l, &[])) }
}
fn amplitudes(_: &[f64]) {
    let mut s = Sound_createSimple(2, 1.0, 1024.0).unwrap();
    for c in 1..=2 { for i in 1..=s.nx { s.z[p(c, i)] = ((i % 31) * c) as f64 / 64.0 } }
    let e = SoundEditor_create("onda", de(s)).unwrap();
    let t = [0.0, 0.00048828125, 0.01, 0.123456, 0.5, 0.99, 1.0];
    for (a, b) in t.iter().map(|t| (*t, *t)).chain(t.windows(2).map(|w| (w[0], w[1]))) {
        o(e, "Select...", &[a, b]);
        println!("{}", n(o(e, "Get amplitude(s)", &[])));
    }
}
fn cortes(_: &[f64]) {
    thread_local! { static CORTE: RefCell<Option<Box<dyn Data>>> = RefCell::default(); }
    let e = sonido(|i| (i % 60.0) / 60.0 - 0.5);
    Editor_setPublicationCallback(e, Some(Rc::new(|_, x| { CORTE.with(|c| *c.borrow_mut() = Some(x)); Ok(()) })));
    for (a, b) in [(0.0, 0.0), (0.25, 0.25), (0.5, 0.5), (0.12, 0.38), (0.0, 0.5)] {
        o(e, "Select...", &[a, b]);
        let r = o(e, "View spectral slice", &[]);
        let x = CORTE.with(|c| c.borrow_mut().take()).unwrap_or_else(|| panic!("{r}"));
        let v = x.as_any().downcast_ref::<Spectrum>().unwrap();
        println!("{}", v.nx);
        for i in 1..=v.nx { println!("{} {}", v.z[p(1, i)], v.z[p(2, i)]) }
        if a != b {
            let mut t = vec![];
            for q in ["minimum", "maximum"] { o(e, "Select...", &[a, b]); let r = o(e, &format!("Move cursor to {q} pitch"), &[]); assert!(!r.starts_with("error"), "{r}"); t.push(n(o(e, "Get cursor", &[]))) }
            println!("{}", t.join(" "));
        }
    }
}
fn dice(e: TextGridEditor, t: &[f64]) {
    for t in t {
        o(e, "Move cursor to...", &[*t]);
        println!("{}|{}|{}", n(o(e, "Get starting point of interval", &[])), n(o(e, "Get end point of interval", &[])), o(e, "Get label of interval", &[]).trim_end_matches('\n'));
    }
}
fn intervalos(_: &[f64]) {
    let mut g = TextGrid_create(-1.0, 2.0, "texto puntos", "puntos").unwrap();
    for t in [0.0, 0.125] { TextGrid_insertBoundary(&mut g, 1, t).unwrap() }
    TextGrid_setIntervalText(&mut g, 1, 1, "árbol").unwrap();
    TextGrid_setIntervalText(&mut g, 1, 3, "सा").unwrap();
    dice(TextGridEditor_create("texto", de(g), None, Yo::NULO, None).unwrap(), &[-1.0, -0.01, -1e-15, 0.0, 1e-15, 0.12499999999999999, 0.125, 1.0, 2.0])
}
fn insercion(_: &[f64]) {
    let e = TextGridEditor_create("texto", de(TextGrid_create(-1.0, 2.0, "texto puntos", "puntos").unwrap()), None, Yo::NULO, None).unwrap();
    o(e, "Move cursor to...", &[-0.75]);
    assert_eq!(o(e, "Add on tier 2", &[]), "");
    o(e, "Select previous tier", &[]);
    // «Add interval on tier» también corta en el último tiempo de las otras filas: aquí, el punto de -0.75.
    o(e, "Select...", &[-0.5, -0.5]);
    GuiText_setString(e.textArea, "á");
    GuiText_setSelection(e.textArea, 0, 1);
    assert_eq!(o(e, "Add interval on tier 1", &[]), "");
    for (a, b, texto, i, j) in [(0.0, 0.125, "zसाΩ", 1, 3), (0.125, 1.0, "Ωx", 0, 1), (1.999999, 2.0, "xy", 1, 2)] {
        o(e, "Select...", &[a, b]);
        GuiText_setString(e.textArea, texto);
        GuiText_setSelection(e.textArea, i, j);
        assert_eq!(o(e, "Add on tier 1", &[]), "");
    }
    dice(e, &[-1.0, -0.75, -0.5, 0.0, 0.125, 1.0, 1.999999, 2.0])
}
fn main() {
    let mut a = std::env::args().skip(1);
    let f = match a.next().as_deref() { Some("compara") => compara, Some("listados") => listados, Some("amplitudes") => amplitudes, Some("cortes") => cortes, Some("intervalos") => intervalos, Some("insercion") => insercion, x => panic!("{x:?}") };
    let a: Vec<f64> = a.map(|x| x.parse().expect("número")).collect();
    comun::en_escritorio("compara", move || {
        pon_salida(None);
        Conector::new(|_: Option<&str>| ()).instala();
        f(&a);
        // Sin esperar a que se destruyan las ventanas.
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
        std::process::exit(0)
    })
}
