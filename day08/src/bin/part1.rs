use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct JunctionBox {
    x: i64,
    y: i64,
    z: i64,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input))
}

fn run(input: &str) -> usize {
    // Convert input into a Vec of junction boxes.
    let junction_boxes: Vec<JunctionBox> = input
        .lines()
        .map(|line| {
            let coordinates: Vec<&str> = line.split(',').collect();

            JunctionBox {
                x: coordinates[0].parse().unwrap(),
                y: coordinates[1].parse().unwrap(),
                z: coordinates[2].parse().unwrap(),
            }
        })
        .collect();

    // Calculate distance between all combinations of junction boxes.
    // Not ideal to be using a pair of junction boxes as the key, as they can be in different order.
    let mut distances: HashMap<(&JunctionBox, &JunctionBox), i64> = HashMap::new();
    let mut sorted: BTreeMap<i64, (&JunctionBox, &JunctionBox)> = BTreeMap::new();

    for outer_point in junction_boxes.iter() {
        for inner_point in junction_boxes.iter() {
            if outer_point == inner_point {
                continue;
            }

            if distances.get(&(outer_point, inner_point)).is_some()
                || distances.get(&(inner_point, outer_point)).is_some()
            {
                continue;
            }

            let distance = (i64::pow(outer_point.x - inner_point.x, 2)
                + i64::pow(outer_point.y - inner_point.y, 2)
                + i64::pow(outer_point.z - inner_point.z, 2))
            .isqrt();

            distances.insert((outer_point, inner_point), distance);
            sorted.insert(distance, (outer_point, inner_point));
        }
    }

    // Something to store our circuits in.
    let mut circuits: Vec<HashSet<JunctionBox>> = Vec::new();

    // The two closest junction boxes form a circuit.
    let (_, (first, second)) = sorted.pop_first().unwrap();
    let first_circuit: HashSet<JunctionBox> = HashSet::from([*first, *second]);
    circuits.push(first_circuit);

    for (_, (start, end)) in sorted.iter().take(10) {
        let mut found: bool = false;

        // Do we have a circuit that contains either of the junction boxes?
        let immutable_circuits = circuits.clone();
        for (index, junction_boxes) in immutable_circuits.iter().enumerate() {
            if junction_boxes.contains(*start) || junction_boxes.contains(*end) {
                circuits[index].insert(**start);
                circuits[index].insert(**end);
                found = true;
                break;
            }
        }

        if found == false {
            circuits.push(HashSet::from([**start, **end]));
        }
    }

    circuits.sort_by(|a, b| b.len().cmp(&a.len()));

    circuits
        .iter()
        .take(3)
        .into_iter()
        .fold(1, |acc, c| acc * c.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            40,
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
