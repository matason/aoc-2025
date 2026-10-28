struct Splitter {
    x: usize,
    y: usize,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input))
}

fn run(input: &str) -> i64 {
    let mut splitters: Vec<Splitter> = Vec::new();
    let mut manifold: Vec<&str> = input.lines().collect();
    manifold.retain(|row| row.contains('S') | row.contains('^'));

    for y in 1..manifold.len() {
        let potential_splitters: Vec<(usize, char)> = manifold[y]
            .char_indices()
            .filter(|(_, c)| *c == '^')
            .collect();

        for (x, _) in potential_splitters {
            if splitters.iter().find(|s| s.x == x && s.y == y).is_some() {
                continue;
            }

            if manifold[y - 1].chars().nth(x).unwrap() == 'S' {
                splitters.push(Splitter { x, y });
                continue;
            }

            for level in (1..y).rev() {
                if manifold[level].chars().nth(x).unwrap() == '^' {
                    break;
                }

                if manifold[level].chars().nth(x - 1).unwrap() == '^'
                    || manifold[level].chars().nth(x + 1).unwrap() == '^'
                {
                    if splitters.iter().find(|s| s.x == x && s.y == y).is_some() {
                        continue;
                    }

                    splitters.push(Splitter { x, y });
                }
            }
        }
    }

    splitters.len() as i64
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
