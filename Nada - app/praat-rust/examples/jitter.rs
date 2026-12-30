// SPDX-License-Identifier: GPL-3.0-or-later
// Lado Rust de pruebas/jitter.py. Recibe la tabla casos.tsv, con un archivo casoN.PointProcess por fila.
use nada_praat::point_process::{PointProcess,Query};
fn main(){
    let table=std::path::PathBuf::from(std::env::args_os().nth(1).expect("Falta casos.tsv"));
    let text=std::fs::read_to_string(&table).unwrap();
    for (i,line) in text.lines().enumerate().skip(1){
        let v:Vec<f64>=line.split('\t').map(|s|s.parse().unwrap()).collect();
        let q=Query{tmin:v[0],tmax:v[1],pmin:v[2],pmax:v[3],maximum_period_factor:v[4]};
        let file=std::fs::read_to_string(table.with_file_name(format!("caso{i}.PointProcess"))).unwrap();
        let p=PointProcess::from_praat_text(&file).unwrap();
        print!("{}",p.number_of_periods(&q));
        for value in [p.mean_period(&q),p.stdev_period(&q),p.jitter_local(&q),p.jitter_local_absolute(&q),
            p.jitter_rap(&q),p.jitter_ppq5(&q),p.jitter_ddp(&q)]{
            match value{Some(x)=>print!(" {x:e}"),None=>print!(" --undefined--")}
        }
        println!();
    }
}
