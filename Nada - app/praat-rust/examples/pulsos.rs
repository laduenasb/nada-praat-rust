// SPDX-License-Identifier: GPL-3.0-or-later
// Lado Rust de pruebas/pulsos.py. Recibe casos.tsv, con un archivo casoN.PointProcess por fila.
// Escribe rustN.txt (tiempo y Hz, con infinitos) y rustN.PitchTier (exportación para Praat).
use std::fmt::Write;
use nada_praat::{point_process::PointProcess,pulsos::point_process_to_pitch_tier};
fn main(){
    let table=std::path::PathBuf::from(std::env::args_os().nth(1).expect("Falta casos.tsv"));
    let text=std::fs::read_to_string(&table).unwrap();
    for (i,line) in text.lines().enumerate().skip(1){
        let maximum:f64=line.split('\t').nth(1).unwrap().parse().unwrap();
        let file=std::fs::read_to_string(table.with_file_name(format!("caso{i}.PointProcess"))).unwrap();
        let tier=point_process_to_pitch_tier(&PointProcess::from_praat_text(&file).unwrap(),maximum);
        let mut rows=String::new();
        for (time,hz) in tier.points() {writeln!(rows,"{time:e}\t{hz:e}").unwrap()}
        std::fs::write(table.with_file_name(format!("rust{i}.txt")),rows).unwrap();
        std::fs::write(table.with_file_name(format!("rust{i}.PitchTier")),tier.to_praat_text()).unwrap();
    }
}
