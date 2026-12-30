// SPDX-License-Identifier: GPL-3.0-or-later
use praat_ordenes::{
    fon::{
        LongSound_open, Sound_createSimple, TextGrid_anySound_alignInterval,
        TextGrid_checkSpecifiedTierIsIntervalTier, TextGrid_create, TextGrid_insertBoundary,
    },
    guarda::{Sound_saveAsAudioFile, Tipo},
};
use std::{fs, io::Write, path::PathBuf};

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

#[test]
fn alinear_longsound_lee_el_intervalo_seleccionado() {
    let mut sonido = Sound_createSimple(1, 1.0, 8000.0).unwrap();
    sonido.z.row_mut(1)[2000..3000].fill(0.125);
    let bytes = Sound_saveAsAudioFile(&sonido, "intervalo.wav", Tipo::Wav, 16).unwrap();
    let ruta = std::env::temp_dir().join(format!("nada-intervalo-largo-{}.wav", std::process::id()));
    let mut archivo = fs::OpenOptions::new().write(true).create_new(true).open(&ruta).unwrap();
    let temporal = Temporal(ruta);
    archivo.write_all(&bytes).unwrap();
    drop(archivo);
    let largo = LongSound_open(temporal.0.to_str().unwrap()).unwrap();

    let mut rejilla = TextGrid_create(0.0, 1.25, "texto", "").unwrap();
    for tiempo in [0.25, 0.375, 1.125] {
        TextGrid_insertBoundary(&mut rejilla, 1, tiempo).unwrap();
    }

    // LongSound rechaza un intervalo completamente fuera del archivo.
    // Si se convirtiera primero todo el archivo a Sound, la extracción rellenaría con ceros.
    let idioma = "English (Great Britain)";
    let error = TextGrid_anySound_alignInterval(&mut rejilla, &largo, 1, 4, idioma, true, false)
        .unwrap_err();
    assert!(error.0.contains("Less than 1 sample in window."));
    assert_eq!(rejilla.tiers.as_ref().unwrap().items.len(), 1);

    // Una etiqueta vacía comprueba la extracción y los límites sin sintetizar voz.
    TextGrid_anySound_alignInterval(&mut rejilla, &largo, 1, 2, idioma, true, false).unwrap();
    let palabras = TextGrid_checkSpecifiedTierIsIntervalTier(&rejilla, 2).unwrap();
    assert_eq!(palabras.name.as_deref(), Some("texto/word"));
    let intervalo = &palabras.intervals.at[1];
    assert_eq!((intervalo.xmin, intervalo.xmax), (0.25, 0.375));
}
