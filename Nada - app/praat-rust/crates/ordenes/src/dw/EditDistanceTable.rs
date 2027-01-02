// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/EditDistanceTable.cpp (David Weenink, Paul Boersma).
use crate::comun::*;
use crate::fon::*;
use crate::stat::*;
use crate::comun::{kMelder_number, kMelder_string, Melder_numberMatchesCriterion, Melder_stringMatchesCriterion, Melder_warning, MelderInfo_writeLine, u, p, d, s};
use super::*;
use praat_objetos::{clases::*, enums::*};
use praat_numeros::*;
const WARPING_fromLeft: i64 = 1;
const WARPING_fromBelow: i64 = 2;
const WARPING_fromDiag: i64 = 4;
pub fn EditCostsTable_v_matchTargetSymbol(me: &EditCostsTable, targetSymbol: &str, symbol: &str) -> bool {
    targetSymbol == symbol
}
pub fn EditCostsTable_v_matchSourceSymbol(me: &EditCostsTable, sourceSymbol: &str, symbol: &str) -> bool {
    sourceSymbol == symbol
}
pub fn EditCostsTable_v_matchTargetWithSourceSymbol(me: &EditCostsTable, targetSymbol: &str, sourceSymbol: &str) -> bool {
    targetSymbol == sourceSymbol
}
pub fn EditCostsTable_create(targetAlphabetSize: i64, sourceAlphabetSize: i64) -> R<EditCostsTable> {
    (|| -> R<EditCostsTable> {
        let mut me = EditCostsTable::default();
        TableOfReal_init(&mut me, targetAlphabetSize + 2, sourceAlphabetSize + 2)?;
        Ok(me)
    })().context(|| "EditCostsTable not created.".into())
}
pub fn EditCostsTable_createDefault() -> R<EditCostsTable> {
    (|| -> R<EditCostsTable> {
        let mut me = EditCostsTable_create(0, 0)?;
        me.data[p(1, 1)] = 0.0;
        me.data[p(2, 2)] = 2.0;
        me.data[p(2, 1)] = 1.0;
        me.data[p(1, 2)] = 1.0;
        Ok(me)
    })().context(|| "Default EditCostsTable not created.".into())
}
pub fn EditCostsTable_setDefaultCosts(me: &mut EditCostsTable, insertionCosts: f64, deletionCosts: f64, substitutionCosts: f64) {
    let (nr, nc) = (me.numberOfRows, me.numberOfColumns);
    me.data[p(nr - 1, nc - 1)] = 0.0;
    me.data[p(nr, nc)] = substitutionCosts;
    me.data[p(nr, nc - 1)] = deletionCosts;
    me.data[p(nr - 1, nc)] = insertionCosts;
}
pub fn EditCostsTable_getTargetIndex(me: &EditCostsTable, symbol: &str) -> i64 {
    for i in 1..=me.numberOfRows - 2 {
        if me.rowLabels[u(i)] .as_deref().unwrap_or("") == symbol {
            return i;
        }
    }
    0
}
pub fn EditCostsTable_getSourceIndex(me: &EditCostsTable, symbol: &str) -> i64 {
    for j in 1..=me.numberOfColumns - 2 {
        if me.columnLabels[u(j)] .as_deref().unwrap_or("") == symbol {
            return j;
        }
    }
    0
}
pub fn EditCostsTable_setInsertionCosts(me: &mut EditCostsTable, targets_string: &str, cost: f64) {
    let targets = splitByWhitespace_STRVEC(targets_string);
    for itarget in 1..=targets.len() as i64 {
        let mut irow = EditCostsTable_getTargetIndex(me, &targets[u(itarget)]);
        irow = (if irow > 0 { irow } else { me.numberOfRows - 1 });
        { let c = me.numberOfColumns; me.data[p(irow, c)] = cost };
    }
}
pub fn EditCostsTable_setDeletionCosts(me: &mut EditCostsTable, sources_string: &str, cost: f64) {
    let sources = splitByWhitespace_STRVEC(sources_string);
    for isource in 1..=sources.len() as i64 {
        let mut icol = EditCostsTable_getSourceIndex(me, &sources[u(isource)]);
        icol = (if icol > 0 { icol } else { me.numberOfColumns - 1 });
        { let r = me.numberOfRows; me.data[p(r, icol)] = cost };
    }
}
pub fn EditCostsTable_setOthersCosts(me: &mut EditCostsTable, insertionCost: f64, deletionCost: f64, substitutionCost_equal: f64, substitutionCost_unequal: f64) {
    let (nr, nc) = (me.numberOfRows, me.numberOfColumns);
    me.data[p(nr - 1, nc)] = insertionCost;
    me.data[p(nr, nc - 1)] = deletionCost;
    me.data[p(nr - 1, nc - 1)] = substitutionCost_unequal;
    me.data[p(nr, nc)] = substitutionCost_equal;
}
pub fn EditCostsTable_getOthersCost(me: &EditCostsTable, costType: i64) -> f64 {
    (if costType == 1 { me.data[p(me.numberOfRows - 1, me.numberOfColumns)] } else { (if costType == 2 { me.data[p(me.numberOfRows, me.numberOfColumns - 1)] } else { (if costType == 3 { me.data[p(me.numberOfRows, me.numberOfColumns)] } else { me.data[p(me.numberOfRows - 1, me.numberOfColumns - 1)] }) }) })
}
pub fn EditCostsTable_setSubstitutionCosts(me: &mut EditCostsTable, targets_string: &str, sources_string: &str, cost: f64) -> R<()> {
    (|| -> R<()> {
        let targets = splitByWhitespace_STRVEC(targets_string);
        let sources = splitByWhitespace_STRVEC(sources_string);
        let mut targetIndex = vec![0; (me.numberOfRows) as usize];
        let mut sourceIndex = vec![0; (me.numberOfRows) as usize];
        let mut numberOfTargetSymbols = 0;
        for itarget in 1..=targets.len() as i64 {
            let mut index = EditCostsTable_getTargetIndex(me, &targets[u(itarget)]);
            if index > 0 {
                numberOfTargetSymbols += 1; targetIndex[u(numberOfTargetSymbols)] = index;
            }
        }
        if numberOfTargetSymbols == 0 {
            numberOfTargetSymbols += 1; targetIndex[u(numberOfTargetSymbols)] = me.numberOfRows - 1;
        }
        let mut numberOfSourceSymbols = 0;
        for isource in 1..=sources.len() as i64 {
            let index = EditCostsTable_getSourceIndex(me, &sources[u(isource)]);
            if index > 0 {
                numberOfSourceSymbols += 1; sourceIndex[u(numberOfSourceSymbols)] = index;
            }
        }
        if numberOfSourceSymbols == 0 {
            numberOfSourceSymbols += 1; sourceIndex[u(numberOfSourceSymbols)] = me.numberOfColumns - 1;
        }
        for i in 1..=numberOfTargetSymbols {
            let irow = targetIndex[u(i)];
            for j in 1..=numberOfSourceSymbols {
                me.data[p(irow, sourceIndex[u(j)])] = cost;
            }
        }
        Ok(())
    })().context(|| format!("{}: substitution costs not set.", messageName(me)))
}
pub fn EditCostsTable_getInsertionCost(me: &EditCostsTable, symbol: &str) -> f64 {
    let mut irow = EditCostsTable_getTargetIndex(me, symbol);
    irow = (if irow == 0 { me.numberOfRows - 1 } else { irow });
    me.data[p(irow, me.numberOfColumns)]
}
pub fn EditCostsTable_getDeletionCost(me: &EditCostsTable, sourceSymbol: &str) -> f64 {
    let mut icol = EditCostsTable_getSourceIndex(me, sourceSymbol);
    icol = (if icol == 0 { me.numberOfColumns - 1 } else { icol });
    me.data[p(me.numberOfRows, icol)]
}
pub fn EditCostsTable_getSubstitutionCost(me: &EditCostsTable, symbol: &str, replacement: &str) -> f64 {
    let mut irow = EditCostsTable_getTargetIndex(me, symbol);
    let mut icol = EditCostsTable_getSourceIndex(me, replacement);
    if irow == 0 && icol == 0 {
        irow = me.numberOfRows;
        icol = me.numberOfColumns;
        if symbol == replacement {
            irow -= 1;
            icol -= 1;
        }
    } else {
        irow = (if irow == 0 { me.numberOfRows - 1 } else { irow });
        icol = (if icol == 0 { me.numberOfColumns - 1 } else { icol });
    }
    me.data[p(irow, icol)]
}
pub fn EditCostsTable_to_TableOfReal(me: &EditCostsTable) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut thee = TableOfReal_create(me.numberOfRows, me.numberOfColumns)?;
        asigna(&mut thee.columnLabels, &me.columnLabels);
        asigna(&mut thee.rowLabels, &me.rowLabels);
        thee.data = me.data.clone();
        Ok(thee)
    })().context(|| format!("{}: not converted to TableOfReal.", messageName(me)))
}
pub fn EditDistanceTable_create(target: &Strings, source: &Strings) -> R<EditDistanceTable> {
    (|| -> R<EditDistanceTable> {
        let mut me = EditDistanceTable::default();
        let numberOfSourceSymbols = source.numberOfStrings;
        let numberOfTargetSymbols = target.numberOfStrings;
        TableOfReal_init(&mut me, numberOfTargetSymbols + 1, numberOfSourceSymbols + 1)?;
        TableOfReal_setColumnLabel(&mut me, 1, "")?;
        for j in 1..=numberOfSourceSymbols {
            me.columnLabels[u(j + 1)] = source.strings[u(j)].clone();
        }
        TableOfReal_setRowLabel(&mut me, 1, "")?;
        for i in 1..=numberOfTargetSymbols {
            me.rowLabels[u(i + 1)] = target.strings[u(i)].clone();
        }
        me.path = vec![Default::default(); (numberOfTargetSymbols + numberOfSourceSymbols + 1) as usize];
        me.pathLength = me.path.len() as i64;
        me.editCostsTable = Some(Box::new(EditCostsTable_createDefault()?));
        EditDistanceTable_findPath(&mut me, None)?;
        Ok(me)
    })().context(|| "EditDistanceTable not created.".into())
}
pub fn EditDistanceTable_setEditCosts(me: &mut EditDistanceTable, thee: &EditCostsTable) -> R<()> {
    (|| -> R<()> {
        me.editCostsTable = Some(Box::new(copia(thee)));
        Ok(())
    })().context(|| format!("{}: edit costs not set.", messageName(me)))
}
pub fn EditDistanceTable_setDefaultCosts(me: &mut EditDistanceTable, insertionCosts: f64, deletionCosts: f64, substitutionCosts: f64) -> R<()> {
    EditCostsTable_setDefaultCosts(me.editCostsTable.as_mut().unwrap(), insertionCosts, deletionCosts, substitutionCosts);
    EditDistanceTable_findPath(me, None)?;
    Ok(())
}
pub fn EditDistanceTable_to_TableOfReal_directions(me: &mut EditDistanceTable) -> R<TableOfReal> {
    let mut tor: TableOfReal = Default::default();
    EditDistanceTable_findPath(me, Some(&mut tor))?;
    Ok(tor)
}
// REVISAR: nombre WARPING_fromBelow; nombre WARPING_fromDiag; nombre WARPING_fromLeft
pub fn EditDistanceTable_findPath(me: &mut EditDistanceTable, mut out_directions: Option<&mut TableOfReal>) -> R<()> {
    (|| -> R<()> {
        let numberOfSources = me.numberOfColumns - 1;
        let numberOfTargets = me.numberOfRows - 1;
        let mut psi = Mat::<i64>::zero((me.numberOfRows) as usize, (me.numberOfColumns) as usize);
        let mut delta = MAT::zero((me.numberOfRows) as usize, (me.numberOfColumns) as usize);
        for icol in 2..=me.numberOfColumns {
            delta[p(1, icol)] = delta[p(1, icol - 1)] + EditCostsTable_getDeletionCost(me.editCostsTable.as_ref().unwrap(), s(&me.columnLabels[u(icol)]));
            psi[p(1, icol)] = WARPING_fromLeft;
        }
        for irow in 2..=me.numberOfRows {
            delta[p(irow, 1)] = delta[p(irow - 1, 1)] + EditCostsTable_getInsertionCost(me.editCostsTable.as_ref().unwrap(), s(&me.rowLabels[u(irow)]));
            psi[p(irow, 1)] = WARPING_fromBelow;
        }
        for icol in 2..=me.numberOfColumns {
            for irow in 2..=me.numberOfRows {
                let left = delta[p(irow, icol - 1)] + EditCostsTable_getInsertionCost(me.editCostsTable.as_ref().unwrap(), s(&me.rowLabels[u(irow)]));
                let bottom = delta[p(irow - 1, icol)] + EditCostsTable_getDeletionCost(me.editCostsTable.as_ref().unwrap(), s(&me.columnLabels[u(icol)]));
                let mut mindist = delta[p(irow - 1, icol - 1)] + EditCostsTable_getSubstitutionCost(me.editCostsTable.as_ref().unwrap(), s(&me.rowLabels[u(irow)]), s(&me.columnLabels[u(icol)]));
                psi[p(irow, icol)] = WARPING_fromDiag;
                if bottom < mindist {
                    mindist = bottom;
                    psi[p(irow, icol)] = WARPING_fromBelow;
                }
                if left < mindist {
                    mindist = left;
                    psi[p(irow, icol)] = WARPING_fromLeft;
                }
                delta[p(irow, icol)] = mindist;
            }
        }
        me.path.resize((me.numberOfRows + me.numberOfColumns - 1) as usize, Default::default());
        for i in 1..=me.path.len() as i64 {
            me.path[u(i)].y = 0;
            me.path[u(i)].x = me.path[u(i)].y;
        }
        me.pathLength = me.path.len() as i64;
        let mut iy = numberOfTargets;
        let mut ix = numberOfSources;
        let mut index = me.pathLength;
        me.path[u(index)].x = ix;
        me.path[u(index)].y = iy;
        while !(ix == 0 && iy == 0) {
            if psi[p(1 + iy, 1 + ix)] == WARPING_fromLeft {
                ix -= 1;
            } else if psi[p(1 + iy, 1 + ix)] == WARPING_fromBelow {
                iy -= 1;
            } else {
                ix -= 1;
                iy -= 1;
            }
            index -= 1; me.path[u(index)].x = ix;
            me.path[u(index)].y = iy;
        }
        if index > 1 {
            let mut k = 1;
            for i in index..=me.pathLength {
                me.path[u(k)] = me.path[u(i)].clone(); k += 1;
                me.path[u(i)].y = 0;
                me.path[u(i)].x = me.path[u(i)].y;
            }
            me.path.resize((k - 1) as usize, Default::default());
            me.pathLength = me.path.len() as i64;
        }
        for i in 1..=me.pathLength {
            me.path[u(i)].x += 1;
            me.path[u(i)].y += 1;
        }
        me.data = delta.clone();
        if let Some(out_directions) = out_directions.as_deref_mut() {
            let mut him = EditDistanceTable_to_TableOfReal(me)?;
            for irow in 1..=me.numberOfRows {
                for icol in 1..=me.numberOfColumns {
                    him.data[p(irow, icol)] = psi[p(irow, icol)] as f64;
                }
            }
            *out_directions = him;
        }
        Ok(())
    })().context(|| format!("{}: minimum path not found.", messageName(me)))
}
pub fn EditDistanceTable_to_TableOfReal(me: &EditDistanceTable) -> R<TableOfReal> {
    (|| -> R<TableOfReal> {
        let mut thee = TableOfReal_create(me.numberOfRows, me.numberOfColumns)?;
        asigna(&mut thee.columnLabels, &me.columnLabels);
        asigna(&mut thee.rowLabels, &me.rowLabels);
        thee.data = me.data.clone();
        Ok(thee)
    })().context(|| format!("{}: no TableOfReal created.", messageName(me)))
}

/// Nadie la llama en Praat.
pub fn EditDistanceTable_createFromCharacterStrings(chars1: &str, chars2: &str) -> R<EditDistanceTable> {
    EditDistanceTable_create(&Strings_createAsCharacters(chars1), &Strings_createAsCharacters(chars2)).context(|| "EditDistanceTable not created from character strings.".into())
}

#[cfg(test)]
mod pruebas_sin_llamada {
    use super::*;
    #[test]
    fn de_dos_cadenas() {
        let t = EditDistanceTable_createFromCharacterStrings("ab", "abc").unwrap();
        // Filas: los símbolos del primero y una de arranque; columnas, los del segundo.
        assert_eq!((t.numberOfRows, t.numberOfColumns), (3, 4));
        assert_eq!(t.rowLabels[2].as_deref(), Some("b"));
        assert_eq!(t.columnLabels[3].as_deref(), Some("c"));
    }
}
