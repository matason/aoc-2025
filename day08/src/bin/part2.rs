use std::collections::{HashMap, HashSet};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Box {
    x: i64,
    y: i64,
    z: i64,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input))
}

fn run(input: &str) -> i64 {
    let boxes: Vec<Box> = input
        .lines()
        .map(|line| {
            let coordinates: Vec<i64> = line
                .split(",")
                .map(|coordinate| coordinate.parse().unwrap())
                .collect();

            Box {
                x: coordinates[0],
                y: coordinates[1],
                z: coordinates[2],
            }
        })
        .collect();

    let mut pairs: HashMap<(&Box, &Box), f64> = HashMap::new();
    for p in boxes.iter() {
        for q in boxes.iter() {
            if p == q {
                continue;
            }

            if pairs.contains_key(&(p, q)) || pairs.contains_key(&(q, p)) {
                continue;
            }

            let distance: f64 = (((p.x as f64 - q.x as f64).powf(2.0))
                + ((p.y as f64 - q.y as f64).powf(2.0))
                + ((p.z as f64 - q.z as f64).powf(2.0)))
            .sqrt();

            pairs.insert((p, q), distance);
        }
    }

    let mut sorted_pairs: Vec<(&(&Box, &Box), &f64)> = pairs.iter().collect();
    sorted_pairs.sort_by(|((_, _), a), ((_, _), b)| a.partial_cmp(b).unwrap());

    let mut circuits: HashMap<usize, HashSet<Box>> = HashMap::new();
    let pair = 'outer: loop {
        for ((p, q), _) in sorted_pairs.iter() {
            let mut keys: Vec<usize> = Vec::new();
            for key in circuits.keys().into_iter() {
                if circuits[key].contains(p) || circuits[key].contains(q) {
                    keys.push(*key);
                }
            }

            let mut found: HashSet<Box> = HashSet::new();
            if keys.len() > 0 {
                for key in keys.iter() {
                    found = found
                        .union(&circuits.remove(key).unwrap())
                        .map(|f| *f)
                        .collect();
                }

                found.insert(**p);
                found.insert(**q);

                circuits.insert(
                    if let Some(i) = circuits.keys().max() {
                        i + 1
                    } else {
                        0
                    },
                    found,
                );

                if circuits.len() == 1 && circuits[&0].len() == boxes.len() {
                    break 'outer (p, q);
                }
            } else {
                circuits.insert(
                    if let Some(i) = circuits.keys().max() {
                        i + 1
                    } else {
                        0
                    },
                    HashSet::from([**p, **q]),
                );
            }
        }
    };

    pair.0.x * pair.1.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            25272,
            run("162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689")
        );
    }
}
