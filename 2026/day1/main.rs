use itertools::Itertools;

fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|l| l.parse().unwrap())
        .collect()
}

fn part1(input: &str) -> u32 {
    let data = parse_input(input);
    data
        .into_iter()
        .counts()
        .iter()
        .k_largest_by_key(3, |&(_, &count)| count)
        .map(|(n, _)| *n as u32)
        .product()
}

fn part2(input: &str) -> u32 {
    let data = parse_input(input);
    data
        .into_iter()
        .counts()
        .iter()
        .k_smallest_by_key(3, |&(_, &count)| count)
        .map(|(n, _)| *n as u32)
        .product()
}

fn main() -> std::io::Result<()> {
    let input = include_str!("input.txt");

    aoc2026_utils::timeit("Part 1", || part1(input));
    aoc2026_utils::timeit("Part 2", || part2(input));
    Ok(())
}
