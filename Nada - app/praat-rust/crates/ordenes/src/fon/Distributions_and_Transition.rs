// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Distributions_and_Transition.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Distributions_to_Transition(underlying: &Distributions, surface: Option<&Distributions>, environment: i64, adjacency: Option<&Transition>, greedy: bool) -> R<Transition> {
    (|| -> R<Transition> {
        if environment < 1 || environment > underlying.numberOfColumns {
            return throw(format!("Environment ({}) out of range (1-{}).", environment, underlying.numberOfColumns));
        }
        if surface.is_some_and(|s| underlying.numberOfColumns != s.numberOfColumns || underlying.numberOfRows != s.numberOfRows) {
            return throw("Sizes of underlying and surface distributions do not match.");
        }
        if let Some(adjacency) = adjacency.filter(|a| a.numberOfStates != underlying.numberOfColumns) {
            return throw(format!("Number of states ({}) in adjacency matrix does not match number of distributions ({})", adjacency.numberOfStates, underlying.numberOfColumns));
        }
        let surface = surface.unwrap_or(underlying);
        let mut thee = Transition_create(underlying.numberOfColumns)?;
        for i in 1..=thee.numberOfStates {
            thee.stateLabels[u(i)] = underlying.columnLabels[u(i)].clone();
        }
        thee.name = underlying.columnLabels[u(environment)].clone();
        for i in 1..=thee.numberOfStates {
            let mut numberOfAdjacentStates = 0;
            if let Some(adjacency) = adjacency {
                numberOfAdjacentStates = 0;
                for j in 1..=thee.numberOfStates {
                    if i != j && adjacency.data[p(i, j)] != 0.0 {
                        numberOfAdjacentStates += 1;
                    }
                }
            } else {
                numberOfAdjacentStates = thee.numberOfStates - 1;
            }
            for j in 1..=thee.numberOfStates {
                if i != j {
                    if adjacency.is_some_and(|a| a.data[p(i, j)] == 0.0) {
                        continue;
                    }
                    for m in 1..=underlying.numberOfRows {
                        if underlying.data[p(m, i)] != 0.0 {
                            continue;
                        }
                        if greedy && underlying.data[p(m, j)] == 0.0 {
                            continue;
                        }
                        thee.data[p(i, j)] += surface.data[p(m, environment)] / numberOfAdjacentStates as f64;
                    }
                }
            }
        }
        for i in 1..=thee.numberOfStates {
            let mut sum = Largo::from(0.0);
            for j in 1..=thee.numberOfStates {
                if j != i {
                    sum += Largo::from(thee.data[p(i, j)]);
                }
            }
            thee.data[p(i, i)] = if sum > 1.0 { 0.0 } else { 1.0 - sum.f64() };
        }
        Ok(thee)
    })().context(|| format!("{}: Transition not computed.", messageName(underlying)))
}
pub fn Distributions_Transition_map(me: &Distributions, map: &Transition) -> R<Distributions> {
    (|| -> R<Distributions> {
        if map.numberOfStates != me.numberOfRows {
            return throw(format!("Number of data ({}) in mapping matrix does not match number of data ({}) in distribution.", map.numberOfStates, me.numberOfRows));
        }
        let mut thee = copia(me);
        for irow in 1..=me.numberOfRows {
            for icol in 1..=me.numberOfColumns {
                thee.data[p(irow, icol)] = 0.0;
                for istate in 1..=map.numberOfStates {
                    thee.data[p(irow, icol)] = fma(me.data[p(istate, icol)], map.data[p(istate, irow)], thee.data[p(irow, icol)]);
                }
            }
        }
        Ok(thee)
    })().context(|| format!("{}: not mapped to Transition.", messageName(me)))
}
pub fn Transition_to_Distributions_conflate(me: &Transition) -> R<Distributions> {
    (|| -> R<Distributions> {
        let mut thee = Distributions_create(me.numberOfStates, 1)?;
        for i in 1..=me.numberOfStates {
            thee.rowLabels[u(i)] = me.stateLabels[u(i)].clone();
        }
        for i in 1..=me.numberOfStates {
            for j in 1..=me.numberOfStates {
                thee.data[p(i, 1)] += me.data[p(j, i)];
            }
            thee.data[p(i, 1)] /= me.numberOfStates as f64;
        }
        Ok(thee)
    })().context(|| format!("{}: not conflated to Distributions.", messageName(me)))
}

