fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    let mut rows = input.lines().collect::<Vec<_>>();
    let symbols = rows.pop().unwrap();
    let mut cols: Vec<String> = Vec::new();
    let mut total: i64 = 0;

    for i in (0..symbols.len()).rev() {
        let symbol = symbols.chars().nth(i).unwrap();
        match symbol {
            '*' | '+' | ' ' => {
                let mut number = String::new();

                for n in 0..rows.len() {
                    number.push_str(&rows[n].chars().nth(i).unwrap().to_string());
                }

                if number.trim().is_empty() {
                    continue;
                }

                cols.push(number);

                match symbol {
                    '*' => {
                        total += cols
                            .iter()
                            .map(|n| n.trim().parse::<i64>().unwrap())
                            .product::<i64>();

                        cols.clear();
                    }
                    '+' => {
                        total += cols
                            .iter()
                            .map(|n| n.trim().parse::<i64>().unwrap())
                            .sum::<i64>();

                        cols.clear();
                    }
                    _ => (),
                }
            }
            _ => (),
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            3263827,
            run("123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ")
        );
    }
}
