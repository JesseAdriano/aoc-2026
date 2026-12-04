use std::{collections::HashMap};

aoc_2026::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    // Implement the solution for part one here. Return Some(result) if solved, or None if not.
    // Read and parse the input as needed for part one

    let lines = input.lines().collect::<Vec<_>>();
    let mut counts: HashMap<&str, u64> = HashMap::new();
    // From the lines, count the occurrences of each unique line
    for line in lines {
        *counts.entry(line).or_insert(0) += 1;
    }
    // Get top 3 most frequent lines
    let mut top_three: Vec<(&str, u64)> =
        counts.iter().map(|(&line, &count)| (line, count)).collect();
    // Only return top three keys, no count
    top_three.sort_by(|a, b| b.1.cmp(&a.1));
    top_three.truncate(3);
    // Return the product of the counts of the top three most frequent lines
    Some(
        top_three
            .iter()
            .map(|(line, _)| line.parse::<u64>().expect("line should be a number"))
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.lines().collect::<Vec<_>>();
    let mut counts: HashMap<&str, u64> = HashMap::new();
    // From the lines, count the occurrences of each unique line
    for line in lines {
        *counts.entry(line).or_insert(0) += 1;
    }
    let mut least_common: Vec<(&str, u64)> =
        counts.iter().map(|(&line, &count)| (line, count)).collect();
    least_common.sort_by(|a, b | b.1.cmp(&a.1).reverse());
    least_common.truncate(3);

    Some(
        least_common    
            .iter()
            .map(|(line, _)| line.parse::<u64>().expect("line should be a number"))
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let input = aoc_2026::read_file("examples", DAY);
        assert_eq!(part_one(&input), Some(186276));
    }

    #[test]
    fn part_two_example() {
        let input = aoc_2026::read_file("examples", DAY);
        assert_eq!(part_two(&input), Some(193050));
    }
}
