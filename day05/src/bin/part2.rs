fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    let (ranges, _) = input.split_once("\n\n").unwrap();
    let mut database: Vec<(i64, i64)> = Vec::new();

    for range in ranges.lines() {
        let (start, end) = range.split_once("-").unwrap();
        add_range(
            start.parse::<i64>().unwrap(),
            end.parse::<i64>().unwrap(),
            &mut database,
        );
    }

    // Not sure if the following sort and dedupe is necessary... I get a different count without
    // it!
    database.sort();
    database.dedup_by(|a, b| a == b);

    database
        .iter()
        .fold(0, |count, (start, end)| count + (end - start) + 1)

    // 286648841193048
    // 286648841193061
    // 310430268104082
    // 311818569908241
    // 360339887391528
    // 360339887391541
    // 360339887391544
    // 360637701817757
    // 361138149913045
    // 371651782138947
}

fn add_range(mut start: i64, mut end: i64, database: &mut Vec<(i64, i64)>) -> () {
    // Recently added this check: don't add a range I already have in the collection.
    if database
        .iter()
        .find(|range| **range == (start, end))
        .is_some()
    {
        return;
    }

    for i in 0..database.len() {
        let (current_start, current_end) = database[i];

        // If the incoming range doesn't overlap an existing range, skip on.
        if end < current_start || start > current_end {
            continue;
        }

        // The incoming range overlaps to the right, so we increase the upper bound.
        if start >= current_start && start <= current_end && end > current_end {
            start = current_start;
        }

        // The incoming range overlaps to the left, so we decrease the lower bound.
        if end >= current_start && end <= current_end && start < current_start {
            end = current_end;
        }

        // If we get here, we are covering two scenarios:
        // - partial overlap of an existing range, so we extend the bound
        // - an entire encapsulation of an existing range, replace it entirely
        database.remove(i);
        return add_range(start, end, database);
    }

    // And if we get here, we have a range we haven't seen before, so push it. Push it real good.
    if database
        .iter()
        .find(|range| **range == (start, end))
        .is_none()
    {
        database.push((start, end));
    }
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            14,
            run("3-5
10-14
16-20
12-18

1
5
8
11
17
32")
        );
    }
}
