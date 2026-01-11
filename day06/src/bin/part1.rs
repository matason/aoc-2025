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

    let symbols_length: i32 = symbols.len().try_into().unwrap();
    let line_count: i32 = TryInto::<i32>::try_into(numbers.len()).unwrap() / symbols_length;

    let mut total = 0;
    for column_number in 0..symbols_length {
        let mut column: Vec<i64> = vec![];
        for n in 0..line_count {
            let index: usize = ((n * symbols_length) + column_number).try_into().unwrap();
            column.push(numbers[index]);
        }

        let symbol_index: usize = column_number.try_into().unwrap();
        match symbols[symbol_index] {
            "*" => total += column.iter().product::<i64>(),
            "+" => total += column.iter().sum::<i64>(),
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
