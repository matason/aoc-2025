fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    let mut rows: Vec<&str> = input.lines().collect();
    let operators: &str = rows.pop().unwrap();
    let mut operands: Vec<i64> = Vec::new();
    let mut number: String = String::new();
    let mut total: i64 = 0;

    for index in (0..operators.len()).rev() {
        let operator: char = operators.chars().nth(index).unwrap();
        match operator {
            '*' | '+' | ' ' => {
                for row in 0..rows.len() {
                    number.push_str(&rows[row].chars().nth(index).unwrap().to_string());
                }

                if number.trim().is_empty() {
                    continue;
                }

                operands.push(number.trim().parse().unwrap());
                number.clear();

                match operator {
                    '*' => {
                        total += operands.iter().product::<i64>();
                        operands.clear();
                    }
                    '+' => {
                        total += operands.iter().sum::<i64>();
                        operands.clear();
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
