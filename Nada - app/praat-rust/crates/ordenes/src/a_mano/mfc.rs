// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/ExperimentMFC.cpp y fon/praat_ExperimentMFC.cpp (Paul Boersma).
use super::*;

fn Categories_sort(me: &mut Categories) {
    let texto = |x: &Box<dyn Data>| x.as_any().downcast_ref::<SimpleString>().unwrap().string.clone();
    me.items.sort_by_cached_key(texto);
}
fn Categories_getEntropy(me: &Categories) -> f64 {
    let mut copia = me.clone();
    Categories_sort(&mut copia);
    let mut entropy = 0.0;
    let mut previous = None;
    let mut count = 0;
    let mut acumula = |n: i64| {
        let p = n as f64 / copia.items.len() as f64;
        entropy = fma(-p, NUMlog2(p), entropy);
    };
    for x in &copia.items {
        let text = x.as_any().downcast_ref::<SimpleString>().unwrap().string.as_deref();
        if previous.is_some() && previous != text { acumula(count); count = 0; }
        count += 1;
        previous = text;
    }
    if count > 0 { acumula(count); }
    entropy
}

fn ExperimentMFC_extractResults(me: &ExperimentMFC) -> R<ResultsMFC> {
    if me.trial == 0 || me.trial <= me.numberOfTrials {
        Melder_warning(&format!("The experiment was not finished. Only the first {} responses are valid.", me.trial - 1 + me.pausing as i64));
    }
    let mut out = ResultsMFC::default();
    out.numberOfTrials = me.numberOfTrials;
    for i in 0..me.numberOfTrials as usize {
        let stim = &me.stimulus[u(me.stimuli[i])];
        let visible = s(&stim.visibleText);
        let pipe = visible.find('|').map_or("", |j| &visible[j..]);
        let response = if me.responses[i] == 0 { Some(String::new()) } else { me.response[u(me.responses[i])].name.clone() };
        out.result.push(TrialMFC { stimulus: Some(format!("{}{pipe}", s(&stim.name))), response,
            goodness: me.goodnesses[i], reactionTime: me.reactionTimes[i] });
    }
    Ok(out)
}

fn ResultsMFC_removeUnsharedStimuli(me: &ResultsMFC, other: &ResultsMFC) -> R<ResultsMFC> {
    let mut out = ResultsMFC::default();
    for x in &other.result {
        if me.result.iter().any(|y| y.stimulus == x.stimulus) {
            out.result.push(TrialMFC { stimulus: x.stimulus.clone(), response: x.response.clone(), ..Default::default() });
        }
    }
    out.numberOfTrials = out.result.len() as i64;
    if out.numberOfTrials == 0 {
        return throw("No shared stimuli.").context(|| format!("{} & {}: unshared stimuli not removed.", messageName(me), messageName(other)))
    }
    Ok(out)
}

fn ResultsMFCs_to_Table(list: &[&ResultsMFC]) -> R<Table> {
    let trials = || list.iter().flat_map(|m| m.result.iter());
    let good = trials().any(|x| x.goodness != 0.0);
    let times = trials().any(|x| x.reactionTime != 0.0);
    let mut columns = vec!["subject".into(), "stimulus".into(), "response".into()];
    if good { columns.push("goodness".into()); }
    if times { columns.push("reactionTime".into()); }
    let mut t = Table_createWithColumnNames(trials().count() as i64, &columns)?;
    let mut row = 0;
    for m in list {
        for x in &m.result {
            row += 1;
            Table_setStringValue(&mut t, row, 1, s(&m.name))?;
            Table_setStringValue(&mut t, row, 2, s(&x.stimulus))?;
            Table_setStringValue(&mut t, row, 3, s(&x.response))?;
            if good { Table_setNumericValue(&mut t, row, 4, x.goodness)?; }
            if times { Table_setNumericValue(&mut t, row, 4 + good as i64, x.reactionTime)?; }
        }
    }
    Ok(t)
}
fn categorias(c: &mut Ctx, estimulos: bool) -> R<()> {
    for (o, name) in c.todos::<ResultsMFC>() {
        let mut cat = Categories::default();
        for x in &ver::<ResultsMFC>(&o).result {
            let string = if estimulos { x.stimulus.clone() } else { x.response.clone() };
            cat.items.push(Box::new(SimpleString { string, ..Default::default() }));
        }
        c.nuevo(cat, &name)?;
    }
    Ok(())
}
pub fn apunta(t: &mut Tabla) {
    t.insert("REAL_Categories_getEntropy", |c| {
        let (o, _) = c.uno::<Categories>();
        c.real(Categories_getEntropy(&ver::<Categories>(&o)), " bits");
        Ok(())
    });
    crate::modifica!(t, "MODIFY_Categories_sort", Categories, |me, _a| Categories_sort(me));
    t.insert("WINDOW_ExperimentMFC_run", |_| throw("Cannot run experiments from the command line."));
    t.insert("NEW_ExperimentMFC_extractResults", |c| {
        for (o, name) in c.todos::<ExperimentMFC>() {
            c.nuevo(ExperimentMFC_extractResults(&ver::<ExperimentMFC>(&o))?, &name)?;
        }
        Ok(())
    });
    t.insert("NEW1_ResultsMFC_removeUnsharedStimuli", |c| {
        let ((o, _), (p, name)) = c.dos::<ResultsMFC>();
        let r = ResultsMFC_removeUnsharedStimuli(&ver::<ResultsMFC>(&o), &ver::<ResultsMFC>(&p))?;
        c.nuevo(r, &(name + "_shared"))
    });
    t.insert("NEW_ResultsMFC_to_Categories_stimuli", |c| categorias(c, true));
    t.insert("NEW_ResultsMFC_to_Categories_responses", |c| categorias(c, false));
    t.insert("NEW1_ResultsMFCs_to_Table", |c| {
        let objetos = c.todos::<ResultsMFC>();
        let refs: Vec<_> = objetos.iter().map(|(o, _)| ver::<ResultsMFC>(o)).collect();
        let tabla = ResultsMFCs_to_Table(&refs.iter().map(|m| &**m).collect::<Vec<_>>())
            .context(|| "ResultsMFC objects not collected to Table.".into())?;
        c.nuevo(tabla, "allResults")
    });
}
