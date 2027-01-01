// SPDX-License-Identifier: GPL-3.0-or-later
//! LPC/FormantPath.cpp (David Weenink). Conversion del vector de candidatos antiguo.
use crate::clases::{FormantPath, FunctionList, IntervalTier, TextGrid, TextInterval};
use praat_melder::{throw, R};

fn intervalo(xmin: f64, xmax: f64, texto: &str) -> TextInterval {
    let mut intervalo = TextInterval::default();
    intervalo.xmin = xmin;
    intervalo.xmax = xmax;
    intervalo.text = Some(texto.into());
    intervalo
}

fn tier_path(xmin: f64, xmax: f64, texto: &str) -> IntervalTier {
    let mut tier = IntervalTier::default();
    tier.xmin = xmin;
    tier.xmax = xmax;
    tier.name = Some("path".into());
    tier.intervals.at.push(intervalo(xmin, xmax, texto));
    tier
}

fn rejilla_path(tier: IntervalTier) -> TextGrid {
    let mut rejilla = TextGrid::default();
    rejilla.xmin = tier.xmin;
    rejilla.xmax = tier.xmax;
    let mut tiers = FunctionList::default();
    tiers.items.push(Box::new(tier));
    rejilla.tiers = Some(Box::new(tiers));
    rejilla
}

pub fn TextGrid_path(xmin: f64, xmax: f64, texto: &str) -> TextGrid {
    rejilla_path(tier_path(xmin, xmax, texto))
}

pub fn FormantPath_to_TextGrid_version0(me: &FormantPath, path: &[i64]) -> R<TextGrid> {
    let Some((&primer_candidato, candidatos)) = path.split_first() else {
        return throw("The FormantPath has no candidate frames.");
    };
    let mut anterior = primer_candidato;
    let mut tier = tier_path(me.xmin, me.xmax, &anterior.to_string());
    for (i, &candidato) in candidatos.iter().enumerate() {
        if candidato == anterior {
            continue;
        }
        let centro = ((i + 1) as f64).mul_add(me.dx, me.x1);
        let borde = (-0.5_f64).mul_add(me.dx, centro);
        if !(borde >= me.xmin && borde < me.xmax) {
            return throw("A FormantPath interval boundary lies outside its time domain.");
        }
        let k = tier.intervals.at.partition_point(|item| item.xmax <= borde);
        tier.intervals.at[k].xmax = borde;
        tier.intervals.add_to_sorted_set(intervalo(borde, me.xmax, &candidato.to_string()), |item| item.xmin);
        anterior = candidato;
    }
    Ok(rejilla_path(tier))
}
