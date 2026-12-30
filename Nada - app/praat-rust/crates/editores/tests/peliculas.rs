// SPDX-License-Identifier: GPL-3.0-or-later
//! Películas de matrices sintéticas en un escritorio oculto, sin audio ni archivos.
#[path = "../../ventanas/tests/comun.rs"]
mod comun;

use praat_editores::*;
use praat_algoritmos::artsynth::{Artword_create, Artword_setTarget, Speaker_create};
use praat_objetos::{clases::{Cochleagram, Sound, Spectrogram}, enums::kArt_muscle};
use praat_ordenes::fon::{Matrix_createSimple, Sound_createSimple};
use std::cell::{Cell, RefCell};
use std::ptr::null;
use std::rc::Rc;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, IsWindowVisible, WM_CLOSE,
};

fn ventana(titulo: &str) -> HWND {
    unsafe { FindWindowW(null(), w(titulo).as_ptr()) }
}

fn area(ventana: HWND) -> HWND {
    unsafe {
        let form = FindWindowExW(ventana, std::ptr::null_mut(), null(), w("form").as_ptr());
        assert!(!form.is_null());
        let area = FindWindowExW(form, std::ptr::null_mut(), null(), w("drawingArea").as_ptr());
        assert!(!area.is_null());
        area
    }
}

#[test]
fn peliculas_de_matrices_reusan_ventana_y_validan_filas() {
    comun::en_escritorio("peliculas", || {
        Conector::new(|_: Option<&str>| ()).instala();
        praat_pon_ordenes_de_editor(ordenes::orden);
        praat_init(true);
        praat_uvafon_init();
        praat_run(|| ());

        let mut matrix = Matrix_createSimple(3, 2).unwrap();
        for fila in 1..=3 {
            matrix.z[(fila, 1)] = fila as f64;
            matrix.z[(fila, 2)] = (4 - fila) as f64;
        }
        let spectrogram = Spectrogram { base: Matrix_createSimple(4, 2).unwrap() };
        let mut cochleagram = Cochleagram { base: Matrix_createSimple(3, 2).unwrap() };
        cochleagram.xmax = cochleagram.xmin;

        let ejecuta = |orden| conector().con_praat(|p| p.praat_executeScriptFromText(orden));
        let p = programa();
        p.publica(Box::new(matrix)).unwrap();
        ejecuta("Play movie\n").unwrap();
        let original = ventana("Matrix movie");
        assert!(!original.is_null());
        assert_ne!(unsafe { IsWindowVisible(original) }, 0);
        let area = area(original);
        // La última columna baja. La primera dejaba la diagonal opuesta.
        assert!((72..=78).any(|y| comun::pixel(area, 75, y) == 0));
        assert_eq!(comun::pixel(area, 75, 225), 0x00ff_ffff);
        comun::envia(original, WM_CLOSE, 0, 0);
        assert_eq!(unsafe { IsWindowVisible(original) }, 0);

        p.publica(Box::new(spectrogram)).unwrap();
        ejecuta("Play movie\n").unwrap();
        assert_eq!(ventana("Spectrogram movie"), original);
        assert_ne!(unsafe { IsWindowVisible(original) }, 0);
        assert!((147..=153).any(|y| comun::pixel(area, 75, y) == 0));

        p.publica(Box::new(cochleagram)).unwrap();
        ejecuta("Movie\n").unwrap();
        assert_eq!(ventana("Cochleagram movie"), original);
        assert!((147..=153).any(|y| comun::pixel(area, 75, y) == 0));

        p.publica(Box::new(Matrix_createSimple(1, 2).unwrap())).unwrap();
        let error = ejecuta("Play movie\n").unwrap_err();
        assert!(error.0.contains("cannot play a movie for a Matrix with less than 2 rows."));
        assert_eq!(ventana("Matrix movie"), original);
        assert_eq!(p.objetos().len(), 4);
    });
}

#[test]
fn pelicula_articulatoria_sigue_el_altavoz_simulado() {
    #[derive(Default)]
    struct AltavozSimulado {
        intervalo: Cell<Option<(f64, f64)>>,
        aviso: RefCell<Option<Aviso>>,
    }
    impl Altavoz for AltavozSimulado {
        fn toca(&self, _: &Sound, tmin: f64, tmax: f64, aviso: Option<Aviso>) {
            self.intervalo.set(Some((tmin, tmax)));
            *self.aviso.borrow_mut() = aviso;
        }
        fn suena(&self) -> bool { self.aviso.borrow().is_some() }
        fn para(&self, _: bool) { self.aviso.borrow_mut().take(); }
    }

    comun::en_escritorio("pelicula-articulatoria", || {
        Conector::new(|_: Option<&str>| ()).instala();
        praat_pon_ordenes_de_editor(ordenes::orden);
        praat_init(true);
        praat_uvafon_init();
        praat_run(|| ());
        let altavoz = Rc::new(AltavozSimulado::default());
        pon_altavoz(Some(altavoz.clone()));

        let mut artword = Artword_create(0.05);
        Artword_setTarget(&mut artword, kArt_muscle::ORBICULARIS_ORIS.0 as i64, 0.05, 0.8).unwrap();
        let p = programa();
        p.publica(Box::new(artword)).unwrap();
        p.publica(Box::new(Speaker_create("female", 2))).unwrap();
        for o in p.objetos() { p.selecciona(o.id, true); }
        let ejecuta = |orden| conector().con_praat(|p| p.praat_executeScriptFromText(orden));
        ejecuta("Play movie\n").unwrap();
        assert_eq!(altavoz.intervalo.get(), None);
        let original = ventana("Artword & Speaker movie");
        assert!(!original.is_null());
        let area = area(original);
        let captura = || unsafe {
            let dc = GetDC(area);
            assert!(!dc.is_null());
            let pixeles: Vec<_> = (25..275).step_by(2)
                .flat_map(|y| (25..275).step_by(2).map(move |x| GetPixel(dc, x, y)))
                .collect();
            ReleaseDC(area, dc);
            pixeles
        };
        let ultimo_sin_sonido = captura();
        assert!(ultimo_sin_sonido.contains(&0));
        assert!(ultimo_sin_sonido.contains(&0x00ff_ffff));

        p.publica(Box::new(Sound_createSimple(1, 0.05, 8_000.0).unwrap())).unwrap();
        for o in p.objetos() { p.selecciona(o.id, true); }
        ejecuta("Movie\n").unwrap();
        assert_eq!(ventana("Artword & Speaker & Sound movie"), original);
        assert_eq!(altavoz.intervalo.get(), Some((0.0, 0.05)));
        let aviso = altavoz.aviso.borrow().clone().unwrap();
        assert_eq!(aviso(1, 0.0, 0.05, 0.0), 1);
        assert_ne!(captura(), ultimo_sin_sonido);
        assert_eq!(aviso(2, 0.0, 0.05, 0.03), 1);
        assert_eq!(captura(), ultimo_sin_sonido);
        ejecuta("Remove\n").unwrap();
        assert!(p.objetos().is_empty());
        assert_eq!(aviso(3, 0.0, 0.05, 0.05), 1);
        assert_ne!(captura(), ultimo_sin_sonido);

        p.publica(Box::new(Matrix_createSimple(2, 1).unwrap())).unwrap();
        ejecuta("Play movie\n").unwrap();
        let fotograma_matriz = captura();
        assert_eq!(aviso(2, 0.0, 0.05, 0.01), 1);
        assert_eq!(captura(), fotograma_matriz);
    });
}
