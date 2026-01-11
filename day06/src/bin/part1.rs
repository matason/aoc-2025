fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    let symbols = input
        .lines()
        .last()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>();

    let numbers = input.replace("\n", " ");
    let numbers = numbers
        .split_whitespace()
        .filter_map(|s| s.parse::<i64>().ok())
        .collect::<Vec<_>>();

    let column_count: i32 = symbols.len().try_into().unwrap();
    let line_count: i32 = TryInto::<i32>::try_into(numbers.len()).unwrap() / column_count;

    let mut total = 0;
    for column_number in 0..column_count {
        let mut values: Vec<i64> = vec![];
        for line_number in 0..line_count {
            let index: usize = ((line_number * column_count) + column_number)
                .try_into()
                .unwrap();
            values.push(numbers[index]);
        }

        let symbol_index: usize = column_number.try_into().unwrap();
        match symbols[symbol_index] {
            "*" => total += values.iter().product::<i64>(),
            "+" => total += values.iter().sum::<i64>(),
            _ => panic!("Oh, heavens above. I didn't expect that!"),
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
            4277556,
            run("123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ")
        );
    }
}
