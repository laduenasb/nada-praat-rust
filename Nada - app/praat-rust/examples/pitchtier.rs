// SPDX-License-Identifier: GPL-3.0-or-later
// Lado Rust de pruebas/pitchtier.py. Recibe casos.tsv (xmin, xmax, n), con los puntos de todos los casos
// seguidos en puntos.tsv. Imprime una línea por caso y exporta rustN.PointProcess para que Praat lo lea.
use nada_praat::pitchtier::PitchTier;
fn rows(path:&std::path::Path)->Vec<Vec<f64>>{
    std::fs::read_to_string(path).unwrap().lines().skip(1)
        .map(|line|line.split('\t').map(|s|s.parse().unwrap()).collect()).collect()
}
fn main(){
    let table=std::path::PathBuf::from(std::env::args_os().nth(1).expect("Falta casos.tsv"));
    let mut points=rows(&table.with_file_name("puntos.tsv")).into_iter().map(|p|(p[0],p[1]));
    for (i,case) in rows(&table).iter().enumerate(){
        let curve:Vec<_>=points.by_ref().take(case[2] as usize).collect();
        let p=PitchTier::new(case[0],case[1],curve).unwrap().to_point_process().unwrap();
        std::fs::write(table.with_file_name(format!("rust{}.PointProcess",i+1)),p.to_praat_text()).unwrap();
        print!("{:e} {:e} {}",p.xmin,p.xmax,p.t.len());
        for t in &p.t{print!(" {t:e}")}
        println!();
    }
}
