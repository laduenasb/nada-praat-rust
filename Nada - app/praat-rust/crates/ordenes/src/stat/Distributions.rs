// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/Distributions.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Distributions_create(numberOfRows: i64, numberOfColumns: i64) -> R<Distributions> {
    (|| -> R<Distributions> {
        let mut me = Distributions::default();
        TableOfReal_init(&mut me, numberOfRows, numberOfColumns)?;
        Ok(me)
    })().context(|| "Distributions not created.".into())
}
pub fn Distributions_checkSpecifiedColumnNumberWithinRange(me: &Distributions, columnNumber: i64) -> R<()> {
    if columnNumber < 1 {
        return throw(format!("{}: the specified column number is {}, but should be at least 1.", messageName(me), columnNumber));
    }
    if columnNumber > me.numberOfColumns {
        return throw(format!("{}: the specified column number is {}, but should be at most my number of columns ({}).", messageName(me), columnNumber, me.numberOfColumns));
    }
    Ok(())
}
pub fn Distributions_peek(me: &Distributions, column: i64, mut out_string: Option<&mut Option<String>>, mut out_number: Option<&mut i64>) -> R<()> {
    Distributions_checkSpecifiedColumnNumberWithinRange(me, column)?;
    if me.numberOfRows < 1 {
        return throw(format!("{}: I have no candidates.", messageName(me)));
    }
    let mut total = Largo::from(0.0);
    for irow in 1..=me.numberOfRows {
        total += Largo::from(me.data[p(irow, column)]);
    }
    if total <= 0.0 {
        return throw(format!("{}: the total weight of column {} is not positive.", messageName(me), column));
    }
    let mut irow = 0;
    loop {
        let rand = NUMrandomUniform(0.0, total.f64());
        let mut sum = Largo::from(0.0);
        irow = 1;
        while irow <= me.numberOfRows {
            sum += Largo::from(me.data[p(irow, column)]);
            if rand <= sum.f64() {
                break;
            }
            irow += 1;
        }
        if !(irow > me.numberOfRows) { break }
    }
    if me.rowLabels[u(irow)].is_none() {
        return throw(format!("{}: no string in row {}.", messageName(me), irow));
    }
    if let Some(out_string) = out_string.as_deref_mut() {
        *out_string = me.rowLabels[u(irow)].clone();
    }
    if let Some(out_number) = out_number.as_deref_mut() {
        *out_number = irow;
    }
    Ok(())
}
pub fn Distributions_getProbability(me: &Distributions, string: &str, column: i64) -> f64 {
    let mut row = 0;
    let mut rowOfString = 0;
    let mut total = Largo::from(0.0);
    if column < 1 || column > me.numberOfColumns {
        return undefined;
    }
    row = 1;
    while row <= me.numberOfRows {
        total += Largo::from(me.data[p(row, column)]);
        if me.rowLabels[u(row)].is_some() && s(&me.rowLabels[u(row)]) == string {
            rowOfString = row;
        }
        row += 1;
    }
    if total <= 0.0 {
        return undefined;
    }
    if rowOfString == 0 {
        return 0.0;
    }
    me.data[p(rowOfString, column)] / total.f64()
}
pub fn Distributionses_getMeanAbsoluteDifference(me: &Distributions, thee: &Distributions, column: i64) -> f64 {
    if column < 1 || column > me.numberOfColumns || column > thee.numberOfColumns || me.numberOfRows != thee.numberOfRows {
        return undefined;
    }
    let mut total = Largo::from(0.0);
    for irow in 1..=me.numberOfRows {
        total += Largo::from(fabs(me.data[p(irow, column)] - thee.data[p(irow, column)]));
    }
    total.f64() / me.numberOfRows as f64
}
pub fn unicize(me: &mut Distributions) {
    let mut nrow = 0;
    let mut ifrom = 1;
    for irow in 1..=me.numberOfRows {
        if irow == me.numberOfRows || !me.rowLabels[u(irow)].is_none() != !me.rowLabels[u(irow + 1)].is_none() || me.rowLabels[u(irow)].is_some() && !(s(&me.rowLabels[u(irow)]) == s(&me.rowLabels[u(irow + 1)])) {
            nrow += 1;
            let ito = irow;
            if ifrom != nrow {
                me.rowLabels[u(nrow)] = me.rowLabels[u(ifrom)].clone();
                for icol in 1..=me.numberOfColumns {
                    me.data[p(nrow, icol)] = me.data[p(ifrom, icol)];
                }
            }
            for j in ifrom + 1..=ito {
                me.rowLabels[u(j)] = Default::default();
                for icol in 1..=me.numberOfColumns {
                    me.data[p(nrow, icol)] += me.data[p(j, icol)];
                }
            }
            ifrom = ito + 1;
        }
    }
    me.numberOfRows = nrow;
}
pub fn Distributions_addTwo(me: &Distributions, thee: &Distributions) -> R<Distributions> {
    (|| -> R<Distributions> {
        let mut him = a_distribuciones(TablesOfReal_append(me, thee)?);
        TableOfReal_sortByLabel(&mut him, 0, 0);
        unicize(&mut him);
        Ok(him)
    })().context(|| format!("{} & {}: not added.", messageName(me), messageName(thee)))
}
// REVISAR: instrucción: esperaba ) y hay: OrderedOf < structTableOfReal > * ) me ) . static_cast_move < structDistributions > (; nombre ); nombre OrderedOf; nombre structTableOfReal; nombre thee
pub fn Distributions_addMany(me: &[&TableOfReal]) -> R<Distributions> {
    (|| -> R<Distributions> {
        let mut thee = a_distribuciones(TablesOfReal_appendMany(me)?);
        TableOfReal_sortByLabel(&mut thee, 0, 0);
        unicize(&mut thee);
        Ok(thee)
    })().context(|| "Distributions objects not added.".into())
}

/// static_cast_move: en Praat la tabla nueva ya es de la clase de la primera.
pub fn a_distribuciones(x: TableOfReal) -> Distributions { let mut me = Distributions::default(); me.base = x; me }
