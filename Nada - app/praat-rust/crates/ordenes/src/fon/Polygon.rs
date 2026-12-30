// SPDX-License-Identifier: GPL-3.0-or-later
//! fon/Polygon.cpp (Paul Boersma), sin los dibujos.
use super::*;
pub fn Polygon_create(numberOfPoints: i64) -> R<Polygon> {
    (|| -> R<Polygon> {
        let mut me = Polygon::default();
        me.numberOfPoints = numberOfPoints;
        me.x = vec![0.0; (numberOfPoints) as usize];
        me.y = vec![0.0; (numberOfPoints) as usize];
        Ok(me)
    })().context(|| "Polygon not created.".into())
}
pub fn Polygon_randomize(me: &mut Polygon) {
    for i in 1..=me.numberOfPoints {
        let j = NUMrandomInteger(i, me.numberOfPoints);
        let xdum = me.x[u(i)];
        let ydum = me.y[u(i)];
        me.x[u(i)] = me.x[u(j)];
        me.y[u(i)] = me.y[u(j)];
        me.x[u(j)] = xdum;
        me.y[u(j)] = ydum;
    }
}
pub fn Polygon_perimeter(me: &Polygon) -> f64 {
    if me.numberOfPoints < 1 {
        return 0.0;
    }
    let mut dx = me.x[u(1)] - me.x[u(me.numberOfPoints)];
    let mut dy = me.y[u(1)] - me.y[u(me.numberOfPoints)];
    let mut result = hypot(dx, dy);
    for i in 1..=me.numberOfPoints - 1 {
        dx = me.x[u(i)] - me.x[u(i + 1)];
        dy = me.y[u(i)] - me.y[u(i + 1)];
        result += hypot(dx, dy);
    }
    result
}
pub fn computeDistanceTable(me: &Polygon, table: &mut Mat<i64>) -> R<()> {
    for i in 1..=me.numberOfPoints - 1 {
        for j in i + 1..=me.numberOfPoints {
            let dx = me.x[u(i)] - me.x[u(j)];
            let dy = me.y[u(i)] - me.y[u(j)];
            table[p(j, i)] = Melder_ifloor(hypot(dx, dy))?;
            table[p(i, j)] = table[p(j, i)];
        }
    }
    Ok(())
}
pub fn computeTotalDistance(distance: &Mat<i64>, path: &[i64]) -> i64 {
    let mut result = 0;
    for i in 2..=path.len() as i64 {
        result += distance[p(path[u(i - 1)], path[u(i)])];
    }
    result
}
pub fn shuffle(path: &mut [i64]) {
    for i in 1..path.len() as i64 {
        let j = NUMrandomInteger(i, path.len() as i64 - 1);
        path.swap(u(i), u(j));
    }
    path[u(path.len() as i64)] = path[u(1)];
}
pub fn tryExchange(distance: &Mat<i64>, path: &mut [i64], totalDistance: &mut i64) -> bool {
    let mut result = false;
    let mut b1 = path[u(1)];
    let mut b2nr = 1;
    while b2nr < path.len() as i64 - 2 {
        let b2 = path[u(b2nr + 1)];
        let distance_b1_b2 = distance[p(b1, b2)];
        let mut d2nr = b2nr + 2;
        let mut d1 = path[u(d2nr)];
        let mut cont = true;
        while d2nr < path.len() as i64 && cont {
            let d2 = path[u(d2nr + 1)];
            let gain = distance_b1_b2 + distance[p(d1, d2)] - distance[p(b1, d1)] - distance[p(b2, d2)];
            if gain > 0 {
                let mut below = b2nr + 1;
                let mut above = d2nr;
                cont = false;
                loop {
                    let help = path[u(below)];
                    path[u({ below += 1; below - 1 })] = path[u(above)];
                    path[u({ above -= 1; above + 1 })] = help;
                    if !(below < above) { break }
                }
                *totalDistance -= gain;
            }
            d1 = d2;
            d2nr += 1;
        }
        if cont {
            b1 = b2;
            b2nr += 1;
        } else {
            result = true;
        }
    }
    result
}
// REVISAR: instrucción: esperaba ; y hay: ; d1nr ++ ; } result |= ! cont ; } return result ;
pub fn tryAdoption(distance: &Mat<i64>, path: &mut [i64], totalDistance: &mut i64) -> bool {
    let mut help = vec![0; (path.len() as i64) as usize];
    let mut result = false;
    let mut city1 = path[u(1)];
    let mut city2 = path[u(2)];
    let mut maximumDistance = distance[p(city1, city2)];
    for i in 2..path.len() as i64 {
        city1 = city2;
        city2 = path[u(i + 1)];
        if distance[p(city1, city2)] > maximumDistance {
            maximumDistance = distance[p(city1, city2)];
        }
    }
    let maximumGainLeft = maximumDistance;
    for i in 1..path.len() as i64 {
        let mut cont = true;
        let mut b1 = 0;
        let mut b2 = 0;
        let mut distance_b1_b2 = 0;
        let mut d1nr = 3;
        let mut c_ = 0;
        let mut e1nrMax = 6;
        let numberOfCitiesMinus1 = path.len() as i64 - 2;
        for j in 1..path.len() as i64 {
            path[u(j)] = path[u(j + 1)];
        }
        path[u(path.len() as i64)] = path[u(1)];
        b1 = path[u(1)];
        b2 = path[u(2)];
        distance_b1_b2 = distance[p(b1, b2)];
        c_ = path[u(3)];
        while d1nr < numberOfCitiesMinus1 && cont {
            let d1 = path[u(d1nr + 1)];
            let gain1 = distance_b1_b2 + distance[p(d1, c_)] - distance[p(d1, b2)];
            if gain1 + maximumGainLeft > 0 {
                let mut e1nr = d1nr + 1;
                let mut dn = path[u(d1nr + 1)];
                Melder_clipRight(&mut e1nrMax, numberOfCitiesMinus1);
                while e1nr < e1nrMax && cont {
                    let e1 = path[u(e1nr + 1)];
                    let gain = gain1 + distance[p(dn, e1)] - distance[p(dn, b1)] - distance[p(c_, e1)];
                    if gain > 0 {
                        let nAdoption = e1nr - d1nr;
                        let dnnr = e1nr - 1;
                        cont = false;
                        *totalDistance -= gain;
                        for j in 1..=dnnr {
                            help[u(j)] = path[u(j + 1)];
                        }
                        for j in 1..=nAdoption {
                            path[u(j + 1)] = help[u(dnnr - j + 1)];
                        }
                        for j in 1..=d1nr - 1 {
                            path[u(nAdoption + j + 1)] = help[u(j)];
                        }
                    }
                    dn = e1;
                    e1nr += 1;
                }
            }
            e1nrMax += 1;
            c_ = d1;
            d1nr += 1;
        }
        result |= !cont;
    }
    result
}
pub fn Polygon_salesperson(me: &mut Polygon, numberOfIterations: i64) -> R<()> {
    (|| -> R<()> {
        let mut numberOfShortest = 1;
        let mut totalDistance = 0;
        let mut shortestDistance = 0;
        let numberOfCities = me.numberOfPoints;
        if numberOfCities < 1 {
            return throw("No points.");
        }
        let mut distance = Mat::<i64>::zero((numberOfCities) as usize, (numberOfCities) as usize);
        computeDistanceTable(me, &mut distance)?;
        let mut path = vec![0; (numberOfCities + 1) as usize];
        for i in 1..=numberOfCities {
            path[u(i)] = i;
        }
        path[u(numberOfCities + 1)] = 1;
        let mut shortestPath = path.to_vec();
        for iteration in 1..=numberOfIterations {
            if iteration > 1 {
                shuffle(&mut path);
            }
            totalDistance = computeTotalDistance(&distance, &path);
            if iteration == 1 {
                shortestDistance = totalDistance;
            }
            loop {
                loop {
                    if !(tryExchange(&distance, &mut path, &mut totalDistance)) { break }
                }
                if !(tryAdoption(&distance, &mut path, &mut totalDistance)) { break }
            }
            if totalDistance < shortestDistance {
                numberOfShortest = 1;
                asigna(&mut shortestPath, &path);
                shortestDistance = totalDistance;
            } else if totalDistance == shortestDistance {
                numberOfShortest += 1;
            }
        }
        if numberOfIterations > 1 { Melder_casual(&format!("Polygon_salesperson: found {numberOfShortest} times the same shortest path.")) }
        let help = copia(me);
        for i in 1..=numberOfCities {
            me.x[u(i)] = help.x[u(shortestPath[u(i)])];
            me.y[u(i)] = help.y[u(shortestPath[u(i)])];
        }
        Ok(())
    })().context(|| format!("{}: shortest path not found.", messageName(me)))
}

