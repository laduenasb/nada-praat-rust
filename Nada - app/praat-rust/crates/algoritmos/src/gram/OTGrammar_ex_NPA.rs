// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar_ex_NPA.cpp. Copyright (C) 1992-2005,2007,2009,2011,2012,2015-2020 Paul Boersma
use super::{OTGrammar::PairDistribution_add, OTGrammar_ex_NoCoda::grammar};
use crate::comun::*;
use praat_objetos::clases::*;

pub fn OTGrammar_create_NPA_grammar() -> R<OTGrammar> {
    grammar(&[(r"*G\s{ESTURE}", 102.7), (r"*R\s{EPLACE} (n, m)", 100.0), (r"*R\s{EPLACE} (t, p)", 112.0)],
            &[("an+pa", &[("anpa", &[1,0,0]), ("ampa", &[0,1,0])]),
              ("at+ma", &[("atma", &[1,0,0]), ("apma", &[0,0,1])])])
        .context(|| "Nasal place assimilation grammar not created.".into())
}

pub fn OTGrammar_create_NPA_distribution() -> PairDistribution {
    let mut me = PairDistribution::default();
    PairDistribution_add(&mut me, "at+ma", "atma", 100.0);
    PairDistribution_add(&mut me, "at+ma", "apma", 0.0);
    PairDistribution_add(&mut me, "an+pa", "anpa", 20.0);
    PairDistribution_add(&mut me, "an+pa", "ampa", 80.0);
    me
}
