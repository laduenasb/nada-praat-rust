// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/Network.cpp (Paul Boersma 2009-2024), sin el dibujo.
use crate::comun::*;
use crate::tabla::*;
use praat_melder::ftoa;
use praat_numeros::*;
use praat_objetos::clases::*;
use praat_objetos::enums::kNetwork_activityClippingRule as Regla;

/// Los campos comunes de las tres órdenes de crear, en el orden del formulario.
#[derive(Clone, Copy)]
pub struct AjustesRed { pub spreadingRate: f64, pub activityClippingRule: Regla, pub minimumActivity: f64, pub maximumActivity: f64, pub activityLeak: f64, pub learningRate: f64, pub minimumWeight: f64, pub maximumWeight: f64, pub weightLeak: f64 }

pub fn Network_create(a: AjustesRed, xmin: f64, xmax: f64, ymin: f64, ymax: f64, numberOfNodes: integer, numberOfConnections: integer) -> Network {
    Network {
        spreadingRate: a.spreadingRate, activityClippingRule: a.activityClippingRule, minimumActivity: a.minimumActivity, maximumActivity: a.maximumActivity, activityLeak: a.activityLeak,
        learningRate: a.learningRate, minimumWeight: a.minimumWeight, maximumWeight: a.maximumWeight, weightLeak: a.weightLeak, xmin, xmax, ymin, ymax,
        numberOfNodes, nodes: vec![Default::default(); numberOfNodes.max(0) as usize], numberOfConnections, connections: vec![Default::default(); numberOfConnections.max(0) as usize],
        ..Default::default()
    }
}
fn checkNodeNumber(me: &Network, nodeNumber: integer) -> R<()> { require(nodeNumber >= 1 && nodeNumber <= me.numberOfNodes, || format!("{}: node number ({nodeNumber}) out of the range 1..{}.", messageName(me), me.numberOfNodes)) }
fn checkAndDefaultNodeRange(me: &Network, fromNode: &mut integer, toNode: &mut integer) -> R<integer> {
    if *fromNode == 0 { *fromNode = 1 }
    if *toNode == 0 { *toNode = me.numberOfNodes }
    for (que, n) in [("from", *fromNode), ("to", *toNode)] { require(n >= 1 && n <= me.numberOfNodes, || format!("{}: {que}-node number ({n}) out of the range 1..{}.", messageName(me), me.numberOfNodes))? }
    Ok(*toNode - *fromNode + 1)
}
fn no(me: &Network, que: &str) -> String { format!("{}: {que}.", messageName(me)) }
pub fn Network_getActivity(me: &Network, nodeNumber: integer) -> R<f64> {
    checkNodeNumber(me, nodeNumber).context(|| no(me, "activity not gotten"))?;
    Ok(me.nodes[nodeNumber as usize - 1].activity)
}
pub fn Network_getActivities(me: &Network, mut fromNode: integer, mut toNode: integer) -> R<VEC> {
    checkAndDefaultNodeRange(me, &mut fromNode, &mut toNode).context(|| no(me, "activities not gotten"))?;
    Ok(part(&me.nodes, fromNode, toNode).iter().map(|n| n.activity).collect())
}
pub fn Network_setActivity(me: &mut Network, nodeNumber: integer, activity: f64) -> R<()> {
    checkNodeNumber(me, nodeNumber).context(|| no(me, "activity not set"))?;
    let n = &mut me.nodes[nodeNumber as usize - 1];
    n.excitation = activity;
    n.activity = activity;
    Ok(())
}
/// `formula (columna, columnas)`: la evalúa quien llama, sobre una Matrix de ceros con una fila (`self` vale 0 al llegar a cada columna).
pub fn Network_formula_activities(me: &mut Network, mut fromNode: integer, mut toNode: integer, mut formula: impl FnMut(integer, integer) -> R<f64>) -> R<()> {
    let mut haz = || -> R<()> {
        let n = checkAndDefaultNodeRange(me, &mut fromNode, &mut toNode)?;
        for icol in 1..=n { me.nodes[(fromNode - 2 + icol) as usize].activity = formula(icol, n)? }
        Ok(())
    };
    let r = haz();
    r.context(|| no(me, "activities not set from formula"))
}
fn checkConnection(me: &Network, connectionNumber: integer) -> R<()> { require(connectionNumber >= 1 && connectionNumber <= me.numberOfConnections, || format!("{}: connection number ({connectionNumber}) out of the range 1..{}.", messageName(me), me.numberOfConnections)) }
pub fn Network_getWeight(me: &Network, connectionNumber: integer) -> R<f64> {
    checkConnection(me, connectionNumber).context(|| no(me, "weight not gotten"))?;
    Ok(me.connections[connectionNumber as usize - 1].weight)
}
pub fn Network_setWeight(me: &mut Network, connectionNumber: integer, weight: f64) -> R<()> {
    checkConnection(me, connectionNumber).context(|| no(me, "weight not set"))?;
    me.connections[connectionNumber as usize - 1].weight = weight;
    Ok(())
}
pub fn Network_setClamping(me: &mut Network, nodeNumber: integer, clamped: bool) -> R<()> {
    checkNodeNumber(me, nodeNumber).context(|| no(me, "clamping not set"))?;
    me.nodes[nodeNumber as usize - 1].clamped = clamped;
    Ok(())
}
/// Praat no comprueba al añadir una conexión que sus nodos existan, y luego lee fuera de la lista: aquí es un error.
fn conexiones_validas(me: &Network) -> R<()> {
    for c in &me.connections { for n in [c.nodeFrom, c.nodeTo] { checkNodeNumber(me, n)? } }
    Ok(())
}
pub fn Network_spreadActivities(me: &mut Network, numberOfSteps: integer) -> R<()> {
    conexiones_validas(me)?;
    let (minA, maxA, rate) = (me.minimumActivity, me.maximumActivity, me.spreadingRate);
    for _ in 1..=numberOfSteps {
        for n in me.nodes.iter_mut().filter(|n| !n.clamped) { n.excitation = fma(-(rate * me.activityLeak), n.excitation, n.excitation) }
        for c in &me.connections {
            let (f, t) = (c.nodeFrom as usize - 1, c.nodeTo as usize - 1);
            let shunting = if c.weight >= 0.0 { me.shunting } else { 0.0 };
            for (a, b) in [(f, t), (t, f)] {
                if !me.nodes[a].clamped { me.nodes[a].excitation = fma(rate * me.nodes[b].activity, fma(-shunting, me.nodes[a].excitation, c.weight), me.nodes[a].excitation) }
            }
        }
        for n in me.nodes.iter_mut().filter(|n| !n.clamped) {
            n.activity = match me.activityClippingRule {
                Regla::SIGMOID => fma(maxA - minA, NUMsigmoid(fma(-0.5, minA + maxA, n.excitation)), minA),
                Regla::LINEAR => if n.excitation < minA { minA } else if n.excitation > maxA { maxA } else { n.excitation },
                Regla::TOP_SIGMOID => if n.excitation <= minA { minA } else { fma(maxA - minA, fma(2.0, NUMsigmoid(2.0 * (n.excitation - minA) / (maxA - minA)), -1.0), minA) },
                _ => n.activity,
            }
        }
    }
    Ok(())
}
pub fn Network_zeroActivities(me: &mut Network, mut fromNode: integer, mut toNode: integer) -> R<()> {
    if me.numberOfNodes < 1 { return Ok(()) }
    checkAndDefaultNodeRange(me, &mut fromNode, &mut toNode)?;
    for n in part_mut(&mut me.nodes, fromNode, toNode) { n.activity = 0.0; n.excitation = 0.0 }
    Ok(())
}
pub fn Network_normalizeActivities(me: &mut Network, mut fromNode: integer, mut toNode: integer) -> R<()> {
    let newNumberOfNodes = checkAndDefaultNodeRange(me, &mut fromNode, &mut toNode)?;
    if newNumberOfNodes < 1 { return Ok(()) }
    let mut sum = Largo::from(0.0);
    for n in part(&me.nodes, fromNode, toNode) { sum += Largo::from(n.activity) }
    let average = sum.f64() / newNumberOfNodes as f64;
    for n in part_mut(&mut me.nodes, fromNode, toNode) { n.activity -= average }
    Ok(())
}
pub fn Network_updateWeights(me: &mut Network) -> R<()> {
    conexiones_validas(me)?;
    for c in &mut me.connections {
        let (from, to) = (me.nodes[c.nodeFrom as usize - 1].activity, me.nodes[c.nodeTo as usize - 1].activity);
        let fuga = fma(me.instar, to, me.outstar * from) + me.weightLeak;
        c.weight = fma(c.plasticity * me.learningRate, fma(from, to, -(fuga * c.weight)), c.weight);
        c.weight = clip(me.minimumWeight, c.weight, me.maximumWeight);
    }
    Ok(())
}
pub fn Network_normalizeWeights(me: &mut Network, mut fromNode: integer, mut toNode: integer, nodeFromMin: integer, nodeFromMax: integer, newSum: f64) -> R<()> {
    if checkAndDefaultNodeRange(me, &mut fromNode, &mut toNode)? < 1 { return Ok(()) }
    for inode in fromNode..=toNode {
        let vale = |c: &NetworkConnection| c.nodeTo == inode && c.nodeFrom >= nodeFromMin && c.nodeFrom <= nodeFromMax;
        let mut sum = Largo::from(0.0);
        for c in me.connections.iter().filter(|c| vale(c)) { sum += Largo::from(c.weight) }
        if sum != 0.0 {
            let factor = newSum / sum.f64();
            for c in me.connections.iter_mut().filter(|c| vale(c)) { c.weight *= factor }
        }
    }
    Ok(())
}
fn rectangulo(a: AjustesRed, filas: integer, columnas: integer, conexiones: integer, bottomRowClamped: bool) -> Network {
    let mut me = Network_create(a, 0.0, columnas as f64, 0.0, filas as f64, filas * columnas, conexiones);
    for (i, n) in me.nodes.iter_mut().enumerate() {
        let i = i as integer;
        n.x = (i % columnas) as f64 + 0.5;
        n.y = (i / columnas) as f64 + 0.5;
        n.clamped = bottomRowClamped && i < columnas;
        n.activity = NUMrandomUniform(a.minimumActivity, a.maximumActivity);
    }
    me.connections.clear();
    me
}
pub fn Network_create_rectangle(a: AjustesRed, numberOfRows: integer, numberOfColumns: integer, bottomRowClamped: bool, initialMinimumWeight: f64, initialMaximumWeight: f64) -> Network {
    let mut me = rectangulo(a, numberOfRows, numberOfColumns, numberOfRows * (numberOfColumns - 1) + numberOfColumns * (numberOfRows - 1), bottomRowClamped);
    let mut une = |nodeFrom, nodeTo| me.connections.push(NetworkConnection { nodeFrom, nodeTo, weight: NUMrandomUniform(initialMinimumWeight, initialMaximumWeight), plasticity: 1.0 });
    for irow in 1..=numberOfRows { for icol in 1..numberOfColumns { let n = (irow - 1) * numberOfColumns + icol; une(n, n + 1) } }
    for irow in 1..numberOfRows { for icol in 1..=numberOfColumns { let n = (irow - 1) * numberOfColumns + icol; une(n, n + numberOfColumns) } }
    me
}
pub fn Network_create_rectangle_vertical(a: AjustesRed, numberOfRows: integer, numberOfColumns: integer, bottomRowClamped: bool, initialMinimumWeight: f64, initialMaximumWeight: f64) -> Network {
    let mut me = rectangulo(a, numberOfRows, numberOfColumns, numberOfColumns * numberOfColumns * (numberOfRows - 1), bottomRowClamped);
    for icol in 1..=numberOfColumns { for jcol in 1..=numberOfColumns { for irow in 1..numberOfRows {
        me.connections.push(NetworkConnection { nodeFrom: (irow - 1) * numberOfColumns + icol, nodeTo: irow * numberOfColumns + jcol, weight: NUMrandomUniform(initialMinimumWeight, initialMaximumWeight), plasticity: 1.0 });
    } } }
    me
}
pub fn Network_addNode(me: &mut Network, x: f64, y: f64, activity: f64, clamped: bool) {
    me.nodes.push(NetworkNode { x, y, activity, excitation: activity, clamped });
    me.numberOfNodes += 1;
}
pub fn Network_addConnection(me: &mut Network, nodeFrom: integer, nodeTo: integer, weight: f64, plasticity: f64) {
    me.connections.push(NetworkConnection { nodeFrom, nodeTo, weight, plasticity });
    me.numberOfConnections += 1;
}
pub fn Network_setInstar(me: &mut Network, instar: f64) { me.instar = instar }
pub fn Network_setOutstar(me: &mut Network, outstar: f64) { me.outstar = outstar }
pub fn Network_setWeightLeak(me: &mut Network, weightLeak: f64) { me.weightLeak = weightLeak }
pub fn Network_setActivityLeak(me: &mut Network, activityLeak: f64) -> R<()> { me.activityLeak = activityLeak; Network_zeroActivities(me, 0, 0) }
pub fn Network_setShunting(me: &mut Network, shunting: f64) -> R<()> { me.shunting = shunting; Network_zeroActivities(me, 0, 0) }
pub fn Network_setActivityClippingRule(me: &mut Network, activityClippingRule: Regla) -> R<()> { me.activityClippingRule = activityClippingRule; Network_zeroActivities(me, 0, 0) }
/// Las columnas que se piden, en el orden del formulario: número, x, y, (decimales), fijado, actividad, excitación, (decimales).
#[derive(Clone, Copy)]
pub struct ColumnasRed { pub includeNodeNumbers: bool, pub includeX: bool, pub includeY: bool, pub positionDecimals: integer, pub includeClamped: bool, pub includeActivity: bool, pub includeExcitation: bool, pub activityDecimals: integer }
/// Network_listNodes es esto mismo pasado a Table_list (que está en el crate de las órdenes).
pub fn Network_nodes_downto_Table(me: &Network, mut fromNodeNumber: integer, mut toNodeNumber: integer, c: ColumnasRed) -> R<Table> {
    fromNodeNumber = fromNodeNumber.max(1);
    toNodeNumber = toNodeNumber.min(me.numberOfNodes);
    if fromNodeNumber > toNodeNumber { fromNodeNumber = 1; toNodeNumber = me.numberOfNodes }
    let nombres: Vec<&str> = [(c.includeNodeNumbers, "node"), (c.includeX, "x"), (c.includeY, "y"), (c.includeClamped, "clamped"), (c.includeActivity, "activity"), (c.includeExcitation, "excitation")].iter().filter(|x| x.0).map(|x| x.1).collect();
    let mut thee = Table_createWithColumnNames(toNodeNumber - fromNodeNumber + 1, &nombres);
    for (i, n) in (fromNodeNumber..).zip(part(&me.nodes, fromNodeNumber, toNodeNumber)) {
        for (j, nombre) in nombres.iter().enumerate() {
            let texto = match *nombre {
                "node" => i.to_string(),
                "x" => ftoa::fixed(n.x, c.positionDecimals),
                "y" => ftoa::fixed(n.y, c.positionDecimals),
                "clamped" => (n.clamped as i32).to_string(),
                "activity" => ftoa::fixed(n.activity, c.activityDecimals),
                _ => ftoa::fixed(n.excitation, c.activityDecimals),
            };
            // Praat usa el número de nodo como número de fila: si no se empieza por el nodo 1, falla.
            let filas = thee.rows.at.len() as integer;
            require(i <= filas, || format!("Table: the requested row number ({i}) exceeds my number of rows ({filas})."))
                .context(|| format!("Table: {} value not set.", if matches!(*nombre, "node" | "clamped") { "numeric" } else { "string" })).context(|| no(me, "not converted to Table"))?;
            Table_setStringValue(&mut thee, i, j as integer + 1, &texto);
        }
    }
    Ok(thee)
}
