use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone)]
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
        for (x, _) in manifold[y].char_indices().filter(|(_, c)| *c == '^') {
            for layer in (0..y).rev() {
                if manifold[layer].chars().nth(x).unwrap() == '^' {
                    break;
                }

                if manifold[layer].chars().nth(x - 1).unwrap() == '^'
                    || manifold[layer].chars().nth(x + 1).unwrap() == '^'
                {
                    if splitters.iter().find(|&s| s.x == x && s.y == y).is_some() {
                        continue;
                    }

                    splitters.push(Splitter { x, y });
                }
            }
        }
    }

    let mut cache: HashMap<(usize, usize), usize> = HashMap::new();
    find_paths(&splitters[0], &splitters, &manifold, &mut cache)
}

fn find_paths(
    splitter: &Splitter,
    splitters: &Vec<Splitter>,
    manifold: &Vec<&str>,
    cache: &mut HashMap<(usize, usize), usize>,
) -> usize {
    if splitter.y >= manifold.len() - 1 {
        if splitters.contains(splitter) {
            return 2;
        } else {
            return 1;
        }
    }

    if let Some(count) = cache.get(&(splitter.x, splitter.y)) {
        return *count;
    }

    let count = if splitters.contains(splitter) {
        find_paths(
            &Splitter {
                x: splitter.x + 1,
                y: splitter.y + 1,
            },
            splitters,
            manifold,
            cache,
        ) + find_paths(
            &Splitter {
                x: splitter.x - 1,
                y: splitter.y + 1,
            },
            splitters,
            manifold,
            cache,
        )
    } else {
        find_paths(
            &Splitter {
                x: splitter.x,
                y: splitter.y + 1,
            },
            splitters,
            manifold,
            cache,
        )
    };

    cache.insert((splitter.x, splitter.y), count);

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            40,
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
