// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas Rust de dwtools/LongSound_extensions.cpp. Sin ejecutar el programa
//! original, abrir el micrófono ni escribir sobre un destino existente.
use praat_objetos::clases::Sound;
use praat_ordenes::{
    audio,
    fon::{LongSound_open, LongSound_setBufferSizePref_seconds, LongSounds_appendToExistingSoundFile,
          SoundOLongSound::{S, L}, Sound_createSimple},
    guarda::{Sound_saveAsAudioFile, Tipo},
};
use std::{fs, io::Write, path::PathBuf};

fn bloque(canales: i64, frecuencia: f64, signo: f64) -> Sound {
    let mut s = Sound_createSimple(canales, 5.0 / frecuencia, frecuencia).unwrap();
    for c in 1..=canales as usize {
        let a = signo * c as f64 / 8.0;
        s.z.row_mut(c).copy_from_slice(&[0., a, -a, 0.5, -1.0]);
    }
    s
}

// Sólo se elimina el fichero que esta prueba haya creado con create_new.
struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

#[test]
fn anexar_pcm_conserva_muestras_canales_y_orden() {
    LongSound_setBufferSizePref_seconds(10);
    for canales in [1, 2] {
        let a = bloque(canales, 8000.0, 1.);
        let b = bloque(canales, 8000.0, -1.);
        let ruta = std::env::temp_dir().join(format!("nada-largo-{}-{canales}.wav", std::process::id()));
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&ruta).unwrap();
        let temporal = Temporal(ruta);
        let archivo = temporal.0.to_str().unwrap();
        let bytes = Sound_saveAsAudioFile(&b, archivo, Tipo::Wav, 16).unwrap();
        f.write_all(&bytes).unwrap();
        drop(f);
        for tipo in [Tipo::Wav, Tipo::Aiff, Tipo::Aifc, Tipo::Nist, Tipo::NextSun] {
            let original = Sound_saveAsAudioFile(&a, "inicio", tipo, 16).unwrap();
            for modo in 0..3 {
                let mut objetos = match modo {
                    0 => vec![S(b.clone())],
                    1 => vec![L(LongSound_open(archivo).unwrap())],
                    _ => vec![L(LongSound_open(archivo).unwrap()), S(a.clone())],
                };
                let salida = LongSounds_appendToExistingSoundFile(&mut objetos, "destino", &original).unwrap();
                let cab = audio::comprueba(&salida).unwrap().unwrap();
                let n = if modo == 2 { 15 } else { 10 };
                assert_eq!((cab.canales, cab.frecuencia, cab.muestras), (canales, 8000., n));
                let mut leido = Sound_createSimple(canales, n as f64 / 8000., 8000.).unwrap();
                audio::lee("destino", &cab, &salida, &mut leido.z);
                for canal in 1..=canales as usize {
                    let fila = leido.z.row(canal);
                    assert_eq!(&fila[..5], a.z.row(canal));
                    assert_eq!(&fila[5..10], b.z.row(canal));
                    if modo == 2 { assert_eq!(&fila[10..], a.z.row(canal)); }
                }
            }
        }
        assert_eq!(fs::read(archivo).unwrap(), bytes);
    }
}

#[test]
fn comprueba_toda_la_seleccion_antes_de_anexar() {
    let a = bloque(1, 8000., 1.);
    let original = Sound_saveAsAudioFile(&a, "inicio", Tipo::Wav, 16).unwrap();
    for (otro, motivo) in [(bloque(2, 8000., 1.), "channels"), (bloque(1, 16000., 1.), "frequencies")] {
        let mut seleccion = [S(a.clone()), S(otro)];
        let error = LongSounds_appendToExistingSoundFile(&mut seleccion, "destino", &original).unwrap_err();
        assert!(error.0.contains(motivo), "{}", error.0);
    }
    assert!(LongSounds_appendToExistingSoundFile(&mut [], "destino", &original).is_err());
    assert!(LongSounds_appendToExistingSoundFile(&mut [S(a)], "destino", b"").is_err());
}

#[test]
fn reescribe_una_cabecera_au_mas_larga_que_el_archivo_anexado() {
    let mut original = b".snd".to_vec();
    for campo in [24_i32, 1, 2, 8000, 1] {
        original.extend(campo.to_be_bytes());
    }
    original.push(0);
    let sonido = Sound_createSimple(1, 1.0 / 8000., 8000.).unwrap();
    let salida = LongSounds_appendToExistingSoundFile(&mut [S(sonido)], "destino", &original).unwrap();
    // Praat anexa al final y después escribe la cabecera de 32 bytes desde el inicio.
    // La cabecera nueva pisa las muestras de este AU mínimo.
    let mut esperado = b".snd".to_vec();
    for campo in [32_i32, 4, 3, 8000, 1, 0, 0] {
        esperado.extend(campo.to_be_bytes());
    }
    assert_eq!(salida, esperado);
}

#[test]
fn destino_mp3_distingue_los_escritores_de_reales_y_cortos() {
    LongSound_setBufferSizePref_seconds(10);
    let silencio = Sound_createSimple(1, 0.25, 44100.).unwrap();
    let original = praat_audio::mp3_guarda::Sound_saveAsMP3File_VBR(
        silencio.dx, &[silencio.z.row(1)], 0.0,
    ).unwrap();
    let bytes = Sound_saveAsAudioFile(&silencio, "inicio", Tipo::Wav, 16).unwrap();
    let ruta = std::env::temp_dir().join(format!("nada-anexar-mp3-{}.wav", std::process::id()));
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&ruta).unwrap();
    let temporal = Temporal(ruta);
    f.write_all(&bytes).unwrap();
    drop(f);
    let largo = LongSound_open(temporal.0.to_str().unwrap()).unwrap();
    for (objeto, motivo) in [(S(silencio), "Unknown format."), (L(largo), "Unknown encoding 20.")] {
        let error = LongSounds_appendToExistingSoundFile(&mut [objeto], "destino", &original).unwrap_err();
        assert_eq!(error.0, format!("{motivo}\nSamples not written to audio file."));
    }
}
