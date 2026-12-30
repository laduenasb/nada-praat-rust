// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(windows)]
#![allow(non_snake_case)]

use praat_editores::{
    frecuencia_de_salida_windows, pon_altavoz, prepara_reproduccion_windows, Altavoz, Aviso,
    Sound_play, SILENCIO_ANTES_WINDOWS, SILENCIO_DESPUES_WINDOWS,
};
use praat_objetos::clases::Sound;
use praat_objetos::longsound::LongSound;
use praat_editores::prepara_ventana_larga;
use praat_ordenes::fon::{Sound_create, Sound_createSimple};
use std::{cell::{Cell, RefCell}, rc::Rc};

#[test]
fn seleccion_inclusiva_pcm_y_silencios() {
    let dx = 1.0 / 8000.0;
    let mut sonido = Sound_create(3, -dx, 3.0 * dx, 4, dx, 0.0).unwrap();
    sonido.z.row_mut(1).copy_from_slice(&[1.0, -2.0, 0.5 / 32768.0, 1.0]);
    sonido.z.row_mut(2).copy_from_slice(&[1.0, 2.0, -0.5 / 32768.0, 1.0]);
    sonido.z.row_mut(3).copy_from_slice(&[1.0, 1.5 / 32768.0, -1.5 / 32768.0, 1.0]);
    let pcm = prepara_reproduccion_windows(&sonido, dx, 2.0 * dx, 1.9 * dx, 2.9 * dx, || {})
        .unwrap().unwrap();
    assert_eq!(pcm.frecuencia, 8000);
    assert_eq!(pcm.canales, 3);
    assert_eq!(pcm.fotogramas(), 5);
    assert_eq!(pcm.muestras, [
        0, 0, 0, -32768, 32767, 1, 0, -1, -2, 0, 0, 0, 0, 0, 0,
    ]);
}

#[test]
fn seleccion_vacia_detiene_la_reproduccion_anterior() {
    let sonido = Sound_createSimple(1, 0.01, 8000.0).unwrap();
    let veces = Cell::new(0);
    let pcm = prepara_reproduccion_windows(
        &sonido, 0.02, 0.03, SILENCIO_ANTES_WINDOWS, SILENCIO_DESPUES_WINDOWS,
        || veces.set(veces.get() + 1),
    ).unwrap();
    assert!(pcm.is_none());
    assert_eq!(veces.get(), 1);
}

#[test]
fn frecuencia_windows_y_remuestreo_solo_de_la_parte() {
    for tasa in [8000, 11025, 16000, 22050, 32000, 44100, 48000, 96000] {
        assert_eq!(frecuencia_de_salida_windows(tasa), tasa);
    }
    assert_eq!(frecuencia_de_salida_windows(10000), 44100);
    let mut sonido = Sound_createSimple(1, 0.03, 10000.0).unwrap();
    sonido.z.row_mut(1)[..100].fill(1.0);
    sonido.z.row_mut(1)[200..].fill(-1.0);
    let veces = Cell::new(0);
    let pcm = prepara_reproduccion_windows(
        &sonido, 0.01, 0.02, SILENCIO_ANTES_WINDOWS, SILENCIO_DESPUES_WINDOWS,
        || veces.set(veces.get() + 1),
    ).unwrap().unwrap();
    assert_eq!(veces.get(), 1);
    assert_eq!(pcm.frecuencia, 44100);
    assert_eq!(pcm.fotogramas(), 441 + 4410);
    assert!(pcm.muestras.iter().all(|&muestra| muestra == 0));
}

#[test]
fn avisos_en_los_bordes_y_al_interrumpir() {
    let dx = 1.0 / 8000.0;
    let sonido = Sound_create(1, -dx, 5.0 * dx, 5, dx, 0.0).unwrap();
    let (tmin, tmax) = (dx, 3.0 * dx);
    let pcm = prepara_reproduccion_windows(&sonido, tmin, tmax, dx, dx, || {})
        .unwrap().unwrap();
    let llamadas = Rc::new(RefCell::new(Vec::new()));
    let registro = llamadas.clone();
    let aviso: Aviso = Rc::new(move |fase, a, b, t| {
        registro.borrow_mut().push((fase, a, b, t));
        0
    });
    pcm.avisa_inicio(Some(&aviso));
    assert!(!pcm.avisa(Some(&aviso), 1, true));
    assert!(!pcm.avisa(Some(&aviso), 2, true));
    pcm.avisa(Some(&aviso), 2, false);
    pcm.avisa(Some(&aviso), 5, false);
    assert_eq!(&*llamadas.borrow(), &[
        (1, tmin, tmax, tmin),
        (2, tmin, tmax, tmin),
        (2, tmin, tmax, 1.5 * dx),
        (3, tmin, tmax, 1.5 * dx),
        (3, tmin, tmax, tmax),
    ]);
    assert!(pcm.avisa(None, 0, true));
}

#[test]
fn reintento_estereo_duplica_mono_y_promedia_grupos() {
    let dx = 1.0 / 8000.0;
    let mut mono = Sound_create(1, -dx, 2.0 * dx, 2, dx, 0.0).unwrap();
    mono.z.row_mut(1).copy_from_slice(&[0.5, -0.5]);
    let mut pcm = prepara_reproduccion_windows(&mono, -dx, 2.0 * dx, 0.0, 0.0, || {})
        .unwrap().unwrap();
    pcm.convierte_a_estereo().unwrap();
    assert_eq!(pcm.canales, 2);
    assert_eq!(pcm.muestras, [16384, 16384, -16384, -16384]);

    let mut varios = Sound_create(5, -dx, 2.0 * dx, 2, dx, 0.0).unwrap();
    for (canal, muestras) in [[-5, 1], [0, 2], [2, 7], [3, 8], [5, 9]].into_iter().enumerate() {
        varios.z.row_mut(canal + 1).copy_from_slice(&muestras.map(|m| f64::from(m) / 32768.0));
    }
    let mut pcm = prepara_reproduccion_windows(&varios, -dx, 2.0 * dx, 0.0, 0.0, || {})
        .unwrap().unwrap();
    pcm.convierte_a_estereo().unwrap();
    assert_eq!(pcm.canales, 2);
    assert_eq!(pcm.muestras, [-2, 3, 1, 8]);
}

#[test]
fn sound_play_entrega_el_sonido_entero_al_altavoz() {
    #[derive(Default)]
    struct Mudo(Cell<Option<(f64, f64, i64)>>);
    impl Altavoz for Mudo {
        fn toca(&self, sonido: &Sound, a: f64, b: f64, _: Option<Aviso>) {
            self.0.set(Some((a, b, sonido.nx)));
        }
        fn suena(&self) -> bool { false }
        fn para(&self, _: bool) {}
    }

    let sonido = Sound_create(1, 2.0, 2.01, 80, 1.0 / 8000.0, 2.0 + 0.5 / 8000.0).unwrap();
    let altavoz = Rc::new(Mudo::default());
    pon_altavoz(Some(altavoz.clone()));
    Sound_play(&sonido, None);
    pon_altavoz(None);
    assert_eq!(altavoz.0.get(), Some((2.0, 2.01, 80)));
}

// Ventana ya presente en el búfer de LongSound, sin archivo ni dispositivo.
fn largo(hz: f64, canales: i64) -> LongSound {
    let mut s = LongSound::default();
    s.dx = 1.0 / hz;
    s.x1 = s.dx * 0.5;
    s.xmin = 0.0;
    s.xmax = 10.0 / hz;
    s.sampleRate = hz;
    s.nx = 10;
    s.numberOfChannels = canales;
    s.imin = 2;
    s.imax = 10;
    s.nmax = 100;
    s.buffer = (2..=10).flat_map(|i| (0..canales).map(move |c| (100 * i + c) as i16)).collect();
    s
}

#[test]
fn largo_copia_intervalo_intercalado_y_anade_silencio() {
    let mut s = largo(8000.0, 2);
    let a = 2.0/8000.0;
    let b = 5.0/8000.0;
    let pcm = prepara_ventana_larga(&mut s,a,b).unwrap().unwrap();
    assert_eq!(&pcm.muestras[..6], &[300,301,400,401,500,501]);
    assert_eq!(pcm.fotogramas(),803);
    assert!(pcm.muestras[6..].iter().all(|&n| n == 0));
    assert_eq!(pcm.intervalo(), (a,b));
    assert!(prepara_ventana_larga(&mut s,a,3.0/8000.0).unwrap().is_none());
}

#[test]
fn largo_interpolacion_lineal_conserva_canales() {
    for canales in [1,2,4] {
        let mut s = largo(10000.0, canales);
        let pcm = prepara_ventana_larga(&mut s,0.0002,0.0006).unwrap().unwrap();
        assert_eq!(pcm.frecuencia,44100);
        assert_eq!(pcm.fotogramas(),16 + 4410);
        for c in 0..canales as usize {
            assert_eq!(pcm.muestras[c],300 + c as i16);
            assert_eq!(pcm.muestras[canales as usize + c],322 + c as i16);
            assert_eq!(pcm.muestras[15 * canales as usize + c],600 + c as i16);
        }
    }
}

#[test]
fn largo_rechaza_exceso_de_ventana_y_buffer_incompleto() {
    let mut s = largo(8000.0, 1);
    s.nmax = 2;
    assert!(prepara_ventana_larga(&mut s,0.0002,0.0009).err().unwrap().0.contains("Sound too long"));
    s.nmax = 100;
    s.buffer.clear();
    assert!(prepara_ventana_larga(&mut s,0.0002,0.0009).is_err());
}
