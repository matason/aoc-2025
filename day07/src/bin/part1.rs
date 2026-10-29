#[derive(Debug, PartialEq, Eq, Clone)]
struct Splitter {
    x: usize,
    y: usize,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input))
}

fn run(input: &str) -> usize {
    let mut splitters: Vec<Splitter> = Vec::new();
    let manifold: Vec<&str> = input.lines().filter(|line| line.contains('^')).collect();

    splitters.push(Splitter {
        x: manifold[0].chars().position(|c| c == '^').unwrap(),
        y: 0,
    });

    for y in 1..manifold.len() {
        let potentials: Vec<Splitter> = manifold[y]
            .char_indices()
            .filter_map(|(x, c)| {
                if c == '^' {
                    Some(Splitter { x: x, y: y })
                } else {
                    None
                }
            })
            .collect();

        for splitter in potentials.iter() {
            for row in (0..y).rev() {
                if manifold[row].chars().nth(splitter.x).unwrap() == '^' {
                    break;
                }

                if manifold[row].chars().nth(splitter.x - 1).unwrap() == '^'
                    || manifold[row].chars().nth(splitter.x + 1).unwrap() == '^'
                {
                    if splitters.iter().find(|&s| s == splitter).is_some() {
                        continue;
                    }

                    splitters.push(splitter.clone());
                }
            }
        }
    }

    splitters.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            21,
            run(".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............")
        );
    }
}
