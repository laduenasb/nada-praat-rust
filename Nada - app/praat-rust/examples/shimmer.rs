// SPDX-License-Identifier: GPL-3.0-or-later
// Lado Rust de pruebas/shimmer.py. Recibe la tabla casos.tsv, con un archivo casoN.AmplitudeTier por fila.
use nada_praat::shimmer::{AmplitudeTier,Query};
fn main(){
    let table=std::path::PathBuf::from(std::env::args_os().nth(1).expect("Falta casos.tsv"));
    let text=std::fs::read_to_string(&table).unwrap();
    for (i,line) in text.lines().enumerate().skip(1){
        let v:Vec<f64>=line.split('\t').map(|s|s.parse().unwrap()).collect();
        let q=Query{pmin:v[0],pmax:v[1],maximum_amplitude_factor:v[2]};
        let file=std::fs::read_to_string(table.with_file_name(format!("caso{i}.AmplitudeTier"))).unwrap();
        let t=AmplitudeTier::from_praat_text(&file).unwrap();
        print!("{}",t.points().len());
        for m in [t.shimmer_local(&q),t.shimmer_local_db(&q),t.shimmer_apq3(&q),
            t.shimmer_apq5(&q),t.shimmer_apq11(&q),t.shimmer_dda(&q)]{
            match m.value{Some(x)=>print!(" {x:e}"),None=>print!(" --undefined--")}
        }
        println!();
    }
}
