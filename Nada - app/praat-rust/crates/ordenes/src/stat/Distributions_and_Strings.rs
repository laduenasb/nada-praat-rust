// SPDX-License-Identifier: GPL-3.0-or-later
//! stat/Distributions_and_Strings.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Distributions_to_Strings(me: &Distributions, column: i64, numberOfStrings: i64) -> R<Strings> {
    (|| -> R<Strings> {
        let mut thee = Strings::default();
        thee.numberOfStrings = numberOfStrings;
        thee.strings = vec![None; (numberOfStrings) as usize];
        for istring in 1..=numberOfStrings {
            let mut string: Option<String> = None;
            Distributions_peek(me, column, Some(&mut string), None)?;
            thee.strings[u(istring)] = string;
        }
        Ok(thee)
    })().context(|| format!("{}: Strings not generated.", messageName(me)))
}
// REVISAR: función Strings_randomize
pub fn Distributions_to_Strings_exact(me: &Distributions, column: i64) -> R<Strings> {
    (|| -> R<Strings> {
        let mut total = 0;
        let mut istring = 0;
        if column > me.numberOfColumns {
            return throw(format!("No column {}.", column));
        }
        if me.numberOfRows < 1 {
            return throw("No candidates.");
        }
        for irow in 1..=me.numberOfRows {
            let value = me.data[p(irow, column)];
            if value != Melder_roundDown(value) {
                return throw(format!("Non-integer value {} in row {}.", d(value), irow));
            }
            if value < 0.0 {
                return throw(format!("Found a negative value {} in row {}.", d(value), irow));
            }
            total += value as i64;
        }
        if total <= 0 {
            return throw("Column total not positive.");
        }
        let mut thee = Strings::default();
        thee.numberOfStrings = total;
        thee.strings = vec![None; (total) as usize];
        for irow in 1..=me.numberOfRows {
            let number = me.data[p(irow, column)] as i64;
            let string = s(&me.rowLabels[u(irow)]);
            if false {
                return throw(format!("No string in row {}.", irow));
            }
            for i in 1..=number {
                thee.strings[u({ istring += 1; istring })] = Some(string.to_string());
            }
        }
        Strings_randomize(&mut thee);
        Ok(thee)
    })().context(|| format!("{}: Strings not generated.", messageName(me)))
}
pub fn Strings_to_Distributions(me: &Strings) -> R<Distributions> {
    (|| -> R<Distributions> {
        let mut thee = Distributions_create(me.numberOfStrings, 1)?;
        let mut idist = 0;
        for i in 1..=me.numberOfStrings {
            let string = s(&me.strings[u(i)]);
            let mut where_ = 0;
            let mut j = 1;

            while j <= idist {
                if s(&thee.rowLabels[u(j)]) == string {
                    where_ = j;
                    break;
                }
                j += 1;
            }
            if where_ != 0 {
                thee.data[p(j, 1)] += 1.0;
            } else {
                thee.rowLabels[u({ idist += 1; idist })] = Some(string.to_string());
                thee.data[p(idist, 1)] = 1.0;
            }
        }
        thee.numberOfRows = idist;
        TableOfReal_sortByLabel(&mut thee, 1, 0);
        Ok(thee)
    })().context(|| format!("{}: distribution not computed.", messageName(me)))
}

