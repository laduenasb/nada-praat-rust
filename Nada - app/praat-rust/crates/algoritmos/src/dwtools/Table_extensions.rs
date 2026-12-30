// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/Table_extensions.cpp (David Weenink 1997-2023; Paul Boersma). Sin los dibujos ni la lectura de XLSX.
//! Las funciones «Where» reciben la condición ya evaluada (cierre fila → valor): el intérprete de fórmulas es de otro crate.
use crate::comun::*;
use crate::dwsys::{Index::*, Permutation::kStrings_sorting};
use crate::dwtools::{Covariance::*, SSCP::*};
use crate::stat::*;
use crate::tabla::*;
use praat_melder::ftoa;
use praat_numeros::*;
use praat_objetos::clases::{Covariance, SSCP, StringsIndex, Table, TableOfReal, TableRow};
use praat_objetos::enums::kMelder_number;

// --- lo necesario de stat/Table.cpp (Paul Boersma)
fn celda(me: &Table, fila: integer, col: integer) -> &str { me.rows.at[fila as usize - 1].cells[col as usize - 1].string.as_deref().unwrap_or("") }
fn valor(me: &Table, fila: integer, col: integer) -> f64 { me.rows.at[fila as usize - 1].cells[col as usize - 1].number }
fn filas(me: &Table) -> integer { me.rows.at.len() as integer }
pub fn Table_columnNameToNumber_e(me: &Table, columnLabel: &str) -> R<integer> {
    me.columnHeaders.iter().position(|c| c.label.as_deref() == Some(columnLabel)).map(|i| i as integer + 1).ok_or(()).or_else(|_| throw(format!("{}: there is no column named “{columnLabel}”.", messageName(me))))
}
/// Melder_isStringNumeric para textos sin espacios delante.
fn esNumero(s: &str) -> bool {
    let s = s.trim_end().strip_suffix('%').unwrap_or(s.trim_end());
    s.parse::<f64>().is_ok() && s.bytes().all(|c| c.is_ascii_digit() || b"+-.eE".contains(&c))
}
fn Table_isColumnNumeric_ErrorFalse(me: &Table, col: integer) -> bool {
    let blanco = |c: char| c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\u{b}' || c == '\u{c}';
    me.rows.at.iter().all(|r| {
        let s = r.cells[col as usize - 1].string.as_deref().unwrap_or("").trim_start_matches(blanco);
        let resto = s.strip_prefix('?').or_else(|| s.strip_prefix("--undefined--"));
        s.is_empty() || resto.map_or_else(|| esNumero(s), |x| x.trim_start_matches(blanco).is_empty())
    })
}
pub fn Table_numericize_a(me: &mut Table, col: integer) {
    let c = col as usize - 1;
    if me.columnHeaders[c].numericized != 0 { return }
    if Table_isColumnNumeric_ErrorFalse(me, col) {
        for r in &mut me.rows.at { let x = &mut r.cells[c]; x.number = match x.string.as_deref() { None | Some("" | "?") => undefined, Some(s) => ftoa::atof(s) } }
    } else {
        let mut distintas: Vec<String> = me.rows.at.iter().map(|r| r.cells[c].string.clone().unwrap_or_default()).collect();
        distintas.sort();
        distintas.dedup();
        for r in &mut me.rows.at { let x = &mut r.cells[c]; x.number = distintas.binary_search(&x.string.clone().unwrap_or_default()).unwrap() as f64 + 1.0 }
    }
    me.columnHeaders[c].numericized = 1;
}
fn messageColumn(me: &Table, col: integer) -> String { me.columnHeaders.get(col as usize - 1).and_then(|c| c.label.as_ref()).filter(|s| !s.is_empty()).map_or(col.to_string(), |s| format!("“{s}”")) }
fn Table_sortRows_a(me: &mut Table, col: integer) {
    Table_numericize_a(me, col);
    std_sort(&mut me.rows.at, |a, b| a.cells[col as usize - 1].number < b.cells[col as usize - 1].number);
}
/// Strings_extensions.cpp
pub fn Table_to_StringsIndex_column(me: &mut Table, column: integer, sorting: kStrings_sorting) -> R<StringsIndex> {
    let s = messageName(me);
    (|| {
        Table_checkSpecifiedColumnNumberWithinRange(me, column)?;
        Table_numericize_a(me, column);
        let v: Vec<String> = (1..=filas(me)).map(|i| celda(me, i, column).into()).collect();
        StringsIndex_createFromSTRVEC(&v, sorting)
    })().context(|| format!("{s}No StringsIndex created from column {column}."))
}

pub fn Table_getMedianAbsoluteDeviation(me: &mut Table, columnNumber: integer) -> R<f64> {
    let s = messageName(me);
    (|| Ok(NUMmad(&Table_getColumnVector(me, columnNumber)?, None)?.1))().context(|| format!("{s}: cannot compute median absolute deviation of column {columnNumber}."))
}
pub fn Table_getColumnVector(me: &mut Table, columnNumber: integer) -> R<Vec<f64>> {
    let s = messageName(me);
    (|| {
        Table_checkSpecifiedColumnNumberWithinRange(me, columnNumber)?;
        Table_numericize_a(me, columnNumber);
        require(filas(me) > 0, || "The table is empty.".into())?;
        (1..=filas(me)).map(|i| {
            let x = valor(me, i, columnNumber);
            require(!isundef(x), || format!("The cell in row {i} of column {} is undefined.", messageColumn(me, columnNumber)))?;
            Ok(x)
        }).collect::<R<Vec<f64>>>()
    })().context(|| format!("{s}: cannot get column vector."))
}
/// Devuelve (posición, escala).
pub fn Table_reportHuberMStatistics(me: &mut Table, columnNumber: integer, k_std: f64, tol: f64, maximumNumberOfIterations: integer) -> R<(f64, f64)> {
    let s = messageName(me);
    (|| NUMstatistics_huber(&Table_getColumnVector(me, columnNumber)?, None, None, k_std, tol, maximumNumberOfIterations))().context(|| format!("{s}: cannot compute median absolute deviation of column {columnNumber}."))
}
fn numericas(me: &mut Table, col: integer) -> Vec<f64> { Table_numericize_a(me, col); (1..=filas(me)).map(|i| valor(me, i, col)).collect() }
fn columnasValidas(me: &Table, column: integer, factorColumn: integer) -> R<()> {
    require(column > 0 && column <= me.numberOfColumns, || "Invalid column number.".into())?;
    require(factorColumn > 0 && factorColumn <= me.numberOfColumns && factorColumn != column, || "Invalid group column number.".into())
}
fn clase(x: &StringsIndex, i: integer) -> String { StringsIndex_getClassLabelFromClassIndex(x, i).into() }
/// Devuelve la tabla de grupos, la probabilidad, el estadístico y los grados de libertad.
pub fn Table_getOneWayKruskalWallis(me: &mut Table, column: integer, factorColumn: integer) -> R<(Table, f64, f64, f64)> {
    let s = messageName(me);
    (|| {
        columnasValidas(me, column, factorColumn)?;
        let n = filas(me);
        let mut data = numericas(me, column);
        let mut levels = Table_to_StringsIndex_column(me, factorColumn, kStrings_sorting::NUMBER_AWARE)?;
        let numberOfLevels = StringsIndex_listAllClasses(&levels).len() as integer;
        require(numberOfLevels > 1, || "There should be at least two levels.".into())?;
        NUMsortTogether(&mut data, &mut levels.classIndex);
        VECrankSorted(&mut data);
        let mut c = Largo::from(0.0);
        let mut j = 1;
        while j < n {
            let mut jt = j + 1;
            while jt <= n && data[jt as usize - 1] == data[j as usize - 1] { jt += 1 }
            let m = (jt - j) as f64;
            if m > 1.0 { c += Largo::from(m * fma(m, m, -1.0)) }
            j = jt;
        }
        let nd = n as f64;
        let tiesCorrection = 1.0 - c.f64() / (nd * fma(nd, nd, -1.0));
        let (mut sizes, mut sums) = (vec![0i64; numberOfLevels as usize], vec![0.0; numberOfLevels as usize]);
        for (x, i) in data.iter().zip(&levels.classIndex) { sizes[*i as usize - 1] += 1; sums[*i as usize - 1] += x }
        let mut k = Largo::from(0.0);
        for l in 0..numberOfLevels as usize {
            require(sizes[l] >= 2, || format!("Group {} has fewer than two cases.", clase(&levels, l as integer + 1)))?;
            k += Largo::from(sums[l] * sums[l] / sizes[l] as f64);
        }
        k = Largo::from(12.0 / (nd * (nd + 1.0))) * k - Largo::from(3.0 * (n + 1) as f64);
        k /= Largo::from(tiesCorrection);
        let df = numberOfLevels as f64 - 1.0;
        let mut him = Table_createWithColumnNames(numberOfLevels, &["Group(R)", "Sums(R)", "Cases"]);
        for i in 1..=numberOfLevels {
            Table_setStringValue(&mut him, i, 1, &clase(&levels, i));
            Table_setNumericValue(&mut him, i, 2, sums[i as usize - 1]);
            Table_setNumericValue(&mut him, i, 3, sizes[i as usize - 1] as f64);
        }
        Table_numericize_a(&mut him, 2);
        Table_numericize_a(&mut him, 3);
        Ok((him, NUMchiSquareQ(k.f64(), df), k.f64(), df))
    })().context(|| format!("{s}: no one-way Kruskal-Wallis performed."))
}
/// Devuelve las diferencias entre medias y sus probabilidades.
fn _Table_postHocTukeyHSD(me: &mut Table, sumOfSquaresWithin: f64, degreesOfFreedomWithin: f64) -> R<(Table, Table)> {
    let s = messageName(me);
    (|| {
        let (means, cases) = (numericas(me, 2), numericas(me, 3));
        let n = filas(me);
        let mut meansD = Table_createWithoutColumnNames(n - 1, n);
        for i in 1..n {
            Table_setStringValue(&mut meansD, i, 1, celda(me, i, 1));
            Table_renameColumn_e(&mut meansD, i + 1, celda(me, i + 1, 1));
        }
        let dif = |i: integer, j: integer| (means[i as usize - 1] - means[j as usize - 1]).abs();
        for i in 1..n { for j in i + 1..=n { Table_setNumericValue(&mut meansD, i, j, dif(i, j)) } }
        let mut meansP = meansD.clone();
        for i in 1..n {
            for j in i + 1..=n {
                let oneOverNstar = 0.5 * (1.0 / cases[j as usize - 1] + 1.0 / cases[i as usize - 1]);
                let q = dif(i, j) / (sumOfSquaresWithin * oneOverNstar).sqrt();
                Table_setNumericValue(&mut meansP, i, j, NUMtukeyQ(q, n as f64, degreesOfFreedomWithin, 1.0)?);
            }
        }
        Ok((meansD, meansP))
    })().context(|| format!("{s}: no post-hoc performed."))
}
fn izq(s: &str, n: usize) -> String { let l = s.chars().count(); if l > n { s.chars().skip(l - n).collect() } else { format!("{s:>n$}") } }
/// Lo que Praat escribe en la ventana Info.
pub fn Table_printAsAnovaTable(me: &mut Table) -> String {
    if me.numberOfColumns < 6 { return String::new() }
    let ancho = [25, 15, 10, 15, 10, 10];
    let mut t = ["Source", "SS", "Df", "MS", "F", "P"].iter().zip(ancho).map(|(s, n)| format!("{s:>n$}")).collect::<Vec<_>>().join("\t") + "\n";
    for c in 2..=6 { Table_numericize_a(me, c) }
    for i in 1..=filas(me) {
        t += &izq(celda(me, i, 1), ancho[0]);
        for j in 2..=6 { let x = valor(me, i, j); t += &format!("\t{:>1$}", if isundef(x) { String::new() } else { ftoa::single(x) }, ancho[j as usize - 1]) }
        t += "\n";
    }
    t
}
pub fn Table_printAsMeansTable(me: &mut Table) -> String {
    for c in 2..=me.numberOfColumns { Table_numericize_a(me, c) }
    let mut t = me.columnHeaders.iter().map(|c| izq(c.label.as_deref().unwrap_or(""), 10)).collect::<Vec<_>>().join("\t") + "\n";
    for i in 1..=filas(me) {
        t += &izq(celda(me, i, 1), 10);
        for j in 2..=me.numberOfColumns { let x = valor(me, i, j); t += &format!("\t{:>10}", if isundef(x) { String::new() } else { ftoa::half(x) }) }
        t += "\n";
    }
    t
}
/// praat_David_init.cpp
pub fn print_means(me: &mut Table) -> String {
    Table_numericize_a(me, 2);
    Table_numericize_a(me, 3);
    let mut t = me.columnHeaders[..3].iter().map(|c| izq(c.label.as_deref().unwrap_or(""), 15)).collect::<Vec<_>>().join("\t") + "\n";
    for i in 1..=filas(me) { t += &format!("{}\t{}\t{}\n", izq(celda(me, i, 1), 15), izq(&ftoa::double(valor(me, i, 2)), 15), izq(&ftoa::double(valor(me, i, 3)), 15)) }
    t
}
fn ponFila(me: &mut Table, fila: integer, titulo: &str, v: &[f64]) {
    Table_setStringValue(me, fila, 1, titulo);
    for (j, x) in v.iter().enumerate() { Table_setNumericValue(me, fila, j as integer + 2, *x) }
}
pub struct Anova { pub anova: Table, pub means: Table, pub meansDiff: Table, pub meansDiffProbabilities: Table }
pub fn Table_getOneWayAnalysisOfVarianceF(me: &mut Table, column: integer, factorColumn: integer) -> R<Anova> {
    let s = messageName(me);
    (|| {
        columnasValidas(me, column, factorColumn)?;
        let n = filas(me);
        let data = numericas(me, column);
        let levels = Table_to_StringsIndex_column(me, factorColumn, kStrings_sorting::NUMBER_AWARE)?;
        let numberOfLevels = StringsIndex_listAllClasses(&levels).len() as integer;
        require(numberOfLevels > 1, || "There should be at least two levels.".into())?;
        let (mut sizes, mut means) = (vec![0i64; numberOfLevels as usize], vec![0.0; numberOfLevels as usize]);
        let sumOfSquares = Largo::from(NUMsum2(&data));
        let suma = Largo::from(NUMsum(&data));
        for (x, i) in data.iter().zip(&levels.classIndex) { sizes[*i as usize - 1] += 1; means[*i as usize - 1] += x }
        let mut c = Largo::from(0.0);
        for l in 0..numberOfLevels as usize {
            require(sizes[l] >= 2, || format!("Level \"{}\" has less then two members.", clase(&levels, l as integer + 1)))?;
            c += Largo::from(means[l] * means[l] / sizes[l] as f64);
            means[l] /= sizes[l] as f64;
        }
        let corr = suma * suma / Largo::from(n as f64);
        let (total, entre, dentro) = ((sumOfSquares - corr).f64(), (c - corr).f64(), (sumOfSquares - c).f64());
        let (df_w, df_b) = ((n - numberOfLevels) as f64, (numberOfLevels - 1) as f64);
        let mut anova = Table_createWithColumnNames(3, &["Source", "SS", "Df", "MS", "F", "P"]);
        let (ms_b, ms_w) = (entre / df_b, dentro / df_w);
        let f = ms_b / ms_w;
        ponFila(&mut anova, 1, "Between", &[entre, df_b, ms_b, f, NUMfisherQ(f, df_b, df_w)]);
        ponFila(&mut anova, 2, "Within", &[dentro, df_w, ms_w]);
        ponFila(&mut anova, 3, "Total", &[total, df_w + df_b]);
        let mut ameans = Table_createWithColumnNames(numberOfLevels, &["Group", "Mean", "Cases"]);
        for i in 1..=numberOfLevels { ponFila(&mut ameans, i, &clase(&levels, i), &[means[i as usize - 1], sizes[i as usize - 1] as f64]) }
        Table_sortRows_a(&mut ameans, 2);
        let (meansDiff, meansDiffProbabilities) = _Table_postHocTukeyHSD(&mut ameans, ms_w, df_w)?;
        Ok(Anova { anova, means: ameans, meansDiff, meansDiffProbabilities })
    })().context(|| format!("{s}: no one-way anova performed."))
}
/// Devuelve el análisis, las medias y los tamaños de las casillas.
pub fn Table_getTwoWayAnalysisOfVarianceF(me: &mut Table, column: integer, factorColumnA: integer, factorColumnB: integer) -> R<(Table, Table, Table)> {
    let s = messageName(me);
    (|| {
        let nc = me.numberOfColumns;
        require(column > 0 && column <= nc, || "Invalid column number.".into())?;
        require(factorColumnA > 0 && factorColumnA <= nc && factorColumnA != column, || "Invalid A group column number.".into())?;
        require(factorColumnB > 0 && factorColumnB <= nc && factorColumnB != column && factorColumnA != factorColumnB, || "Invalid B group column number.".into())?;
        let n = filas(me);
        let data = numericas(me, column);
        let levelsA = Table_to_StringsIndex_column(me, factorColumnA, kStrings_sorting::NUMBER_AWARE)?;
        let levelsB = Table_to_StringsIndex_column(me, factorColumnB, kStrings_sorting::NUMBER_AWARE)?;
        let (nA, nB) = (StringsIndex_listAllClasses(&levelsA).len(), StringsIndex_listAllClasses(&levelsB).len());
        let etiqueta = |c: integer| me.columnHeaders[c as usize - 1].label.clone().unwrap_or_default();
        let (label_A, label_B) = (etiqueta(factorColumnA), etiqueta(factorColumnB));
        require(nA > 1, || format!("There should be at least two levels in \"{label_A}\"."))?;
        require(nB > 1, || format!("There should be at least two levels in \"{label_B}\"."))?;
        let (mut sizes, mut means) = (MAT::zero(nA + 1, nB + 1), MAT::zero(nA + 1, nB + 1));
        for k in 0..n as usize {
            let i = (levelsA.classIndex[k] as usize, levelsB.classIndex[k] as usize);
            sizes[i] += 1.0;
            means[i] += data[k];
        }
        let mut nh = Largo::from(0.0);
        for i in 1..=nA {
            for j in 1..=nB {
                // El mensaje original busca también el segundo nombre entre los de A.
                require(sizes[(i, j)] > 0.0, || format!("Level {} of {} has no data.", clase(&levelsA, i as integer), clase(&levelsA, j as integer)))?;
                means[(i, j)] /= sizes[(i, j)];
                nh += Largo::from(1.0 / sizes[(i, j)]);
            }
        }
        nh = Largo::from((nA * nB) as f64) / nh;
        let mut sum = Largo::from(0.0);
        for i in 1..=nA {
            for j in 1..=nB {
                let (m, t) = (means[(i, j)], sizes[(i, j)]);
                means[(i, nB + 1)] += m;
                sum += Largo::from(m);
                sizes[(i, nB + 1)] += t;
            }
            means[(i, nB + 1)] /= nB as f64;
        }
        let mean = sum.f64() / (nA * nB) as f64;
        means[(nA + 1, nB + 1)] = mean;
        sizes[(nA + 1, nB + 1)] = n as f64;
        for j in 1..=nB {
            for i in 1..=nA {
                let (m, t) = (means[(i, j)], sizes[(i, j)]);
                means[(nA + 1, j)] += m;
                sizes[(nA + 1, j)] += t;
            }
            means[(nA + 1, j)] /= nA as f64;
        }
        let cuadrados = |v: &mut dyn Iterator<Item = f64>| { let mut s = Largo::from(0.0); for x in v { s += Largo::from(x * x) } s };
        let ss_T = cuadrados(&mut data.iter().map(|x| x - mean));
        let ss_A = cuadrados(&mut (1..=nA).map(|i| means[(i, nB + 1)] - mean)) * (nh * Largo::from(nB as f64));
        let ss_B = cuadrados(&mut (1..=nB).map(|j| means[(nA + 1, j)] - mean)) * (nh * Largo::from(nA as f64));
        let ss_AB = cuadrados(&mut (1..=nA).flat_map(|i| (1..=nB).map(move |j| (i, j))).map(|(i, j)| means[(i, j)] - means[(i, nB + 1)] - means[(nA + 1, j)] + mean)) * nh;
        let mut ss_E = (ss_T - ss_A - ss_B - ss_AB).f64();
        let replications = sizes[(nA + 1, 1)] != nA as f64;
        let mut ameans = Table_createWithoutColumnNames(nA as integer + 1, nB as integer + 2);
        for k in 1..=nB as integer { Table_renameColumn_e(&mut ameans, k + 1, &clase(&levelsB, k)) }
        Table_renameColumn_e(&mut ameans, nB as integer + 2, "Mean");
        for i in 1..=nA + 1 { ponFila(&mut ameans, i as integer, &if i <= nA { clase(&levelsA, i as integer) } else { "Mean".into() }, means.row(i)) }
        let mut asizes = ameans.clone();
        Table_renameColumn_e(&mut asizes, nB as integer + 2, "Total");
        for i in 1..=nA + 1 { let t = if i <= nA { celda(&ameans, i as integer, 1).to_string() } else { "Total".into() }; ponFila(&mut asizes, i as integer, &t, sizes.row(i)) }
        let mut anova = Table_createWithColumnNames(if replications { 5 } else { 4 }, &["Source", "SS", "Df", "MS", "F", "P"]);
        let (dof_A, dof_B) = (nA as f64 - 1.0, nB as f64 - 1.0);
        let entre = |a: Largo, b: f64| (a / Largo::from(b)).f64();
        let (ms_A, ms_B) = (entre(ss_A, dof_A), entre(ss_B, dof_B));
        let dof_AB = dof_A * dof_B;
        let (dof_E, ms_E, mut ms_AB) = if replications {
            let g = n as f64 - dof_A - dof_B - dof_AB - 1.0;
            (g, ss_E / g, entre(ss_AB, dof_AB))
        } else {
            ss_E = ss_AB.f64();
            let g = n as f64 - dof_A - dof_B - 1.0;
            (g, entre(ss_AB, g), 0.0)
        };
        let par = |ms: f64, g: f64| (ms / ms_E, NUMfisherQ(ms / ms_E, g, dof_E));
        let ((f_A, p_A), (f_B, p_B)) = (par(ms_A, dof_A), par(ms_B, dof_B));
        ponFila(&mut anova, 1, &label_A, &[ss_A.f64(), dof_A, ms_A, f_A, p_A]);
        ponFila(&mut anova, 2, &label_B, &[ss_B.f64(), dof_B, ms_B, f_B, p_B]);
        let cruce = format!("{label_A} x {label_B}");
        if replications {
            let (f_AB, p_AB) = par(ms_AB, dof_AB);
            ponFila(&mut anova, 3, &cruce, &[ss_AB.f64(), dof_AB, ms_AB, f_AB, p_AB]);
            ponFila(&mut anova, 4, "Error", &[ss_E, dof_E, ms_E]);
        } else {
            ms_AB = ms_E;
            ponFila(&mut anova, 3, &cruce, &[ss_E, dof_E, ms_AB]);
        }
        ponFila(&mut anova, if replications { 5 } else { 4 }, "Total", &[ss_T.f64(), n as f64 - 1.0]);
        Ok((anova, ameans, asizes))
    })().context(|| format!("{s}: two-way anova not created."))
}

pub fn Table_listRowNumbersWhere(me: &Table, mut condicion: impl FnMut(integer) -> R<f64>) -> R<Vec<integer>> {
    let mut v = vec![];
    for i in 1..=filas(me) { if condicion(i).context(|| format!("{}: cannot find matches.", messageName(me)))? != 0.0 { v.push(i) } }
    Ok(v)
}
pub fn Table_getNumberOfRowsWhere(me: &Table, condicion: impl FnMut(integer) -> R<f64>) -> R<integer> { Ok(Table_listRowNumbersWhere(me, condicion)?.len() as integer) }
fn sinFilas(me: &Table) -> Table {
    let mut thee = Table_createWithoutColumnNames(0, me.numberOfColumns);
    for (a, b) in thee.columnHeaders.iter_mut().zip(&me.columnHeaders) { a.label = b.label.clone() }
    thee
}
fn conFilas(me: &Table, v: &[integer]) -> Table { let mut thee = sinFilas(me); thee.rows.at = v.iter().map(|i| me.rows.at[*i as usize - 1].clone()).collect::<Vec<TableRow>>(); thee }
pub fn Table_extractRowsWhere(me: &Table, condicion: impl FnMut(integer) -> R<f64>) -> R<Table> { Ok(conFilas(me, &Table_listRowNumbersWhere(me, condicion).context(|| format!("{}: no Table could be extracted.", messageName(me)))?)) }
pub fn Table_extractRowsWhere_e(me: &Table, condicion: impl FnMut(integer) -> R<f64>) -> R<Table> {
    let t = Table_extractRowsWhere(me, condicion)?;
    require(!t.rows.at.is_empty(), || "No row matches criterion.".into()).context(|| format!("{}: no Table could be extracted.", messageName(me)))?;
    Ok(t)
}
fn Table_to_TableOfReal_selectedColumns(me: &mut Table, columnNumbers: &[integer], labelColumnNumber: integer) -> R<TableOfReal> {
    let s = messageName(me);
    (|| {
        require(!columnNumbers.is_empty(), || "No columns selected.".into())?;
        if labelColumnNumber != 0 { require(labelColumnNumber > 0 && labelColumnNumber <= me.numberOfColumns, || format!("The label column number ({labelColumnNumber}) in not valid."))? }
        let mut thee = TableOfReal_create(filas(me), columnNumbers.len() as integer)?;
        for (j, c) in columnNumbers.iter().enumerate() {
            Table_numericize_a(me, *c);
            for i in 1..=filas(me) { thee.data[(i as usize, j + 1)] = valor(me, i, *c) }
            TableOfReal_setColumnLabel(&mut thee, j as integer + 1, me.columnHeaders[*c as usize - 1].label.as_deref());
        }
        if labelColumnNumber > 0 { for i in 1..=filas(me) { TableOfReal_setRowLabel(&mut thee, i, Some(celda(me, i, labelColumnNumber))) } }
        Ok(thee)
    })().context(|| format!("{s}: could not create TableOfReal for selected columns."))
}
pub fn Melder_numberMatchesCriterion(value: f64, which: kMelder_number, criterion: f64) -> bool {
    match which.0 { 1 => value == criterion, 2 => value != criterion, 3 => value < criterion, 4 => value <= criterion, 5 => value > criterion, 6 => value >= criterion, _ => false }
}
fn Table_SSCPList_extractMahalanobis(me: &mut Table, thee: &[&SSCP], which: kMelder_number, numberOfSigmas: f64, factorColumnNumber: integer) -> R<Table> {
    (|| {
        let columnas: Vec<integer> = thee[0].columnLabels.iter().map(|x| Table_columnNameToNumber_e(me, x.as_deref().unwrap_or(""))).collect::<R<_>>()?;
        let covs: Vec<Covariance> = thee.iter().map(|x| { let mut c = SSCP_to_Covariance(x, 1); SSCP_expandWithLowerCholeskyInverse(&mut c); c }).collect();
        for c in &columnas { Table_numericize_a(me, *c) }
        let mut v = vec![];
        for i in 1..=filas(me) {
            let mut grupo = 0;
            if factorColumnNumber > 0 {
                let label = celda(me, i, factorColumnNumber);
                grupo = thee.iter().position(|x| nombre(*x).unwrap_or("") == label).ok_or(()).or_else(|_| throw(format!("The label \"{label}\" in row {i} is not valid in this context.")))?;
            }
            let x: Vec<f64> = columnas.iter().map(|c| valor(me, i, *c)).collect();
            let c = &covs[grupo];
            let dm2 = NUMmahalanobisDistanceSquared(&c.lowerCholeskyInverse, &x, &c.centroid);
            if Melder_numberMatchesCriterion(dm2.sqrt(), which, numberOfSigmas) { v.push(i) }
        }
        Ok(conFilas(me, &v))
    })().context(|| format!("{}Table (mahalanobis) not extracted.", messageName(me)))
}
pub fn Table_extractMahalanobis(me: &mut Table, columnNumbers: &[integer], which: kMelder_number, numberOfSigmas: f64, factorColumnNumber: integer) -> R<Table> {
    let s = messageName(me);
    (|| {
        let t = Table_to_TableOfReal_selectedColumns(me, columnNumbers, factorColumnNumber)?;
        let him = TableOfReal_to_SSCPList_byLabel(&t)?;
        let v: Vec<&SSCP> = him.items.iter().map(|x| x.as_any().downcast_ref::<SSCP>().unwrap()).collect();
        Table_SSCPList_extractMahalanobis(me, &v, which, numberOfSigmas, factorColumnNumber)
    })().context(|| format!("{s}Table not extracted."))
}
pub fn Table_extractColumnsByNumber(me: &Table, columnNumbers: &[integer]) -> R<Table> {
    (|| {
        for c in columnNumbers { Table_checkSpecifiedColumnNumberWithinRange(me, *c)? }
        let mut thee = Table_createWithoutColumnNames(filas(me), columnNumbers.len() as integer);
        for (j, c) in columnNumbers.iter().enumerate() {
            Table_renameColumn_e(&mut thee, j as integer + 1, me.columnHeaders[*c as usize - 1].label.as_deref().unwrap_or(""));
            for i in 1..=filas(me) { Table_setStringValue(&mut thee, i, j as integer + 1, celda(me, i, *c)) }
        }
        Ok(thee)
    })().context(|| format!("{}: no column range extracted.", messageName(me)))
}
