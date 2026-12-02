use itertools::Itertools;
use std::{collections::HashMap, iter::once};

fn parse_input(input: &str) -> Vec<u32> {
    let table = HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    input.chars().map(|c| table[&c]).collect()
}

fn solve(data: Vec<u32>) -> u32 {
    once(&0)
        .chain(&data)
        .tuple_windows()
        .map(|(a, b)| (5 + b - a) % 6 + 1)
        .sum()
}

fn part1(input: &str) -> u32 {
    let data = parse_input(input);
    solve(data)
}

fn part2(input: &str) -> u32 {
    let mut data = parse_input(input);
    data.sort_unstable_by(|a, b| b.cmp(a));
    solve(data)
}

fn main() -> std::io::Result<()> {
    let input = include_str!("input.txt");

    aoc2026_utils::timeit("Part 1", || part1(input));
    aoc2026_utils::timeit("Part 2", || part2(input));
    Ok(())
}
