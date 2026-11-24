use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Corner {
    x: usize,
    y: usize,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let corners: Vec<Corner> = input
        .lines()
        .map(|line| {
            let coordinates: Vec<&str> = line.split(",").collect();

            Corner {
                x: coordinates[0].parse().unwrap(),
                y: coordinates[1].parse().unwrap(),
            }
        })
        .collect();

    let mut rectangles: HashMap<(&Corner, &Corner), usize> = HashMap::new();
    for p in corners.iter() {
        for q in corners.iter() {
            if p == q {
                continue;
            }

            if rectangles.contains_key(&(p, q)) || rectangles.contains_key(&(q, p)) {
                continue;
            }

            rectangles.insert(
                (p, q),
                (usize::abs_diff(p.x, q.x) + 1) * (usize::abs_diff(p.y, q.y) + 1),
            );
        }
    }

    let mut sorted: Vec<_> = rectangles.iter().collect();
    sorted.sort_by(|(_, a), (_, b)| b.cmp(a));
    
    *sorted[0].1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            50,
            run("7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3")
        );
    }
}
