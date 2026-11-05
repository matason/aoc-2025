use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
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
    let mut distances: HashMap<(&JunctionBox, &JunctionBox), i64> = HashMap::new();
    let mut sorted: BTreeMap<i64, (&JunctionBox, &JunctionBox)> = BTreeMap::new();

    let points: Vec<JunctionBox> = input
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

    // Calculate distance between points for all combinations of points.
    for outer_point in points.iter() {
        for inner_point in points.iter() {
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

    dbg!(distances.len());
    dbg!(sorted.len());

    // For the 10 closest junction boxes, work out the circuits.
    // for (_, (start, end)) in sorted.iter().take(10) {
    // }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            0,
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
