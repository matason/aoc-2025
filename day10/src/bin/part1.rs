use std::{
    collections::HashMap,
    fmt::{self, Debug},
    ops::{Index, IndexMut},
};

struct Machine {
    lights: Vec<char>,
    buttons: Vec<Vec<char>>,
}

impl Machine {
    fn new(instructions: &str) -> Self {
        let (a, b) = instructions.split_once(" ").unwrap();
        let (b, _) = b.rsplit_once(" ").unwrap();

        let lights: Vec<char> = a
            .trim_matches(|c| c == '[' || c == ']')
            .replace(".", "0")
            .replace("#", "1")
            .chars()
            .collect();

        let b: Vec<String> = b
            .split(" ")
            .map(|button| button.replace("(", "").replace(")", ""))
            .collect();

        let mut buttons: Vec<Vec<char>> = Vec::new();
        for button in b.iter() {
            let mut pins = String::from("0".repeat(lights.len()));

            for c in button.split(",") {
                let pos = c.parse::<usize>().unwrap();
                pins.replace_range(pos..=pos, "1");
            }

            buttons.push(pins.chars().collect());
        }

        let machine: Machine = Machine {
            lights: lights,
            buttons: buttons,
        };

        machine
    }
}

impl Debug for Machine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lights: String = self.lights.iter().collect::<String>();

        let buttons: Vec<String> = self
            .buttons
            .iter()
            .map(|row| row.iter().collect::<String>())
            .collect();

        f.debug_struct("Machine")
            .field("lights", &lights)
            .field("buttons", &buttons.join(","))
            .finish()
    }
}

struct Matrix {
    matrix: Vec<Vec<char>>,
    row_count: usize,
    column_count: usize,
    meta: MatrixMeta,
}

impl Matrix {
    fn new(matrix: Vec<Vec<char>>) -> Self {
        let row_count = matrix.len();
        let column_count = matrix[0].len();

        Matrix {
            matrix,
            row_count,
            column_count,
            meta: MatrixMeta {
                free_variables: Vec::new(),
                pivots: Vec::new(),
            },
        }
    }

    fn augment(machine: &Machine) -> Self {
        let mut matrix: Matrix =
            Matrix::new(vec![vec!['0'; machine.buttons.len()]; machine.lights.len()]);

        for (col, _) in machine.buttons.iter().enumerate() {
            for row in 0..machine.lights.len() {
                matrix[row][col] = *machine.buttons[col].get(row).unwrap();
            }
        }

        for (row, light) in machine.lights.iter().enumerate() {
            matrix[row].push(*light);
        }

        matrix
    }

    fn reduce(&mut self, pivot: Pivot) -> &mut Self {
        self.swap(pivot);

        match self.matrix[pivot.row][pivot.col] {
            '0' => {
                self.meta.free_variables.push(pivot.col);

                if pivot.col < self.column_count - 1 {
                    return self.reduce(Pivot::new(pivot.row, pivot.col + 1));
                }
            }
            '1' => {
                self.meta.pivots.push(pivot);

                let mut rows: Vec<usize> = Vec::new();
                for r in 0..self.row_count {
                    if r == pivot.row || self.matrix[r][pivot.col] == '0' {
                        continue;
                    }

                    rows.push(r);
                }

                if rows.len() > 0 {
                    for i in rows.iter() {
                        self.xor(pivot, *i);
                    }
                }

                if self.meta.pivots.len() == self.row_count {
                    for c in pivot.col + 1..self.column_count {
                        self.meta.free_variables.push(c);
                    }

                    return self;
                }

                let c = (pivot.col + 1).min(self.column_count - 1);
                let r = (pivot.row + 1).min(self.row_count - 1);
                if pivot.col < self.column_count - 1 || pivot.row < self.row_count - 1 {
                    return self.reduce(Pivot::new(r, c));
                }
            }
            _ => panic!("Found an unexpected value in the matrix"),
        }

        self
    }

    fn substitute(&mut self) -> Vec<Vec<usize>> {
        let mut pivots: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut targets: HashMap<usize, usize> = HashMap::new();

        for pivot in self.meta.pivots.iter() {
            targets.insert(
                pivot.col,
                self.matrix[pivot.row][self.column_count]
                    .to_digit(2)
                    .unwrap() as usize,
            );
            pivots.insert(
                pivot.col,
                self.matrix[pivot.row].iter().enumerate().fold(
                    Vec::new(),
                    |mut acc, (index, c)| {
                        if *c == '1' && index > pivot.col && index < self.column_count {
                            acc.push(index);
                        }

                        acc
                    },
                ),
            );
        }

        let mut results: Vec<Vec<usize>> = Vec::new();
        let rows = 1usize << self.meta.free_variables.len();

        for row in 0..rows {
            let mut result = vec![0usize; self.column_count];
            for (i, free) in self.meta.free_variables.iter().enumerate() {
                result[*free] = (row >> i) & 1;
            }
            results.push(result);
        }

        for (col, pivot) in pivots.iter() {
            for result in results.iter_mut() {
                let mut variables: Vec<usize> = Vec::with_capacity(pivot.len() + 1);
                variables.push(targets[col]);
                for p in pivot.iter() {
                    variables.push(result[*p]);
                }

                result[*col] = variables.iter().fold(0, |acc, v| acc ^ v);
            }
        }

        results
    }

    fn insert(&mut self, index: usize, row: Vec<char>) -> &mut Self {
        self.matrix.insert(index, row);

        self
    }

    fn swap(&mut self, pivot: Pivot) -> &mut Self {
        if self.matrix[pivot.row][pivot.col] == '0' {
            for r in pivot.row..self.row_count {
                if self.matrix[r][pivot.col] == '1' && r > pivot.row {
                    let row = self.matrix.remove(r);
                    self.matrix.insert(pivot.row, row);
                    break;
                }
            }
        }

        self
    }

    fn xor(&mut self, pivot: Pivot, row: usize) -> &mut Self {
        let p = self.matrix[pivot.row].clone().iter().collect::<String>();
        let r = self.matrix[row].clone().iter().collect::<String>();
        let length = p.len().max(r.len());
        let result = u64::from_str_radix(&r, 2).unwrap() ^ u64::from_str_radix(&p, 2).unwrap();

        self.matrix.remove(row);
        self.insert(
            row,
            format!("{:0length$b}", result)
                .chars()
                .collect::<Vec<char>>(),
        );

        self
    }
}

impl Debug for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let matrix: Vec<String> = self
            .matrix
            .iter()
            .map(|row| row.iter().collect::<String>())
            .collect();

        f.debug_struct("Matrix")
            .field("matrix", &matrix)
            .finish_non_exhaustive()
    }
}

impl Index<usize> for Matrix {
    type Output = Vec<char>;
    fn index(&self, index: usize) -> &Self::Output {
        &self.matrix[index]
    }
}

impl IndexMut<usize> for Matrix {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.matrix[index]
    }
}

struct MatrixMeta {
    free_variables: Vec<usize>,
    pivots: Vec<Pivot>,
}

#[derive(Debug, Clone, Copy)]
struct Pivot {
    row: usize,
    col: usize,
}

impl Pivot {
    fn new(row: usize, col: usize) -> Self {
        Pivot { row, col }
    }
}

fn read(results: Vec<Vec<usize>>) -> usize {
    let count: Option<usize> = results
        .iter()
        .map(|result| result.iter().filter(|v| **v == 1).count())
        .min();

    count.unwrap()
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let machines: Vec<Machine> = input
        .lines()
        .map(|instructions| Machine::new(instructions))
        .collect();

    machines.iter().fold(0, |acc, machine| {
        acc + read(Matrix::substitute(Matrix::reduce(
            &mut Matrix::augment(machine),
            Pivot::new(0, 0),
        )))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            7,
            run("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}")
        );
    }
}
