fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    // Split the input on new lines.
    let mut rows: Vec<&str> = input.lines().collect();
    // Pop off the last row, which are the operators, but also maybe whitespace.
    let operators: &str = rows.pop().unwrap();

    // Create something to hold a column of numbers.
    let mut col: Vec<i64> = Vec::new();

    // And something to hold our number as we build it.
    let mut number: String = String::new();

    // And an accumulator for the total.
    let mut total: i64 = 0;

    // Iterate over the operators in reverse.
    for i in (0..operators.len()).rev() {
        // Operator maybe whitespace, which means either a gutter between columns or a column.
        let operator = operators.chars().nth(i).unwrap();
        match operator {
            '*' | '+' | ' ' => {
                for n in 0..rows.len() {
                    number.push_str(&rows[n].chars().nth(i).unwrap().to_string());
                }

                // If this column is a gutter, in other words, no number, don't push it.
                if number.trim().is_empty() {
                    continue;
                }

                // We have a number, parse it and push it.
                col.push(number.trim().parse().unwrap());
                // Clear number, so we can start building the next one.
                number.clear();

                // Do the math if we've reached a math operator.
                match operator {
                    '*' => {
                        total += col.iter().product::<i64>();

                        // Clear out the column, so we can start the next.
                        col.clear();
                    }
                    '+' => {
                        total += col.iter().sum::<i64>();

                        // Clear out the column, so we can start the next.
                        col.clear();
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
