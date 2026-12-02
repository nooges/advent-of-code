use std::collections::HashMap;

fn parse_input(input: &str) -> Vec<i32> {
    let table = HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    input.chars().map(|c| table[&c]).collect()
}

fn part1(input: &str) -> u32 {
    let data = parse_input(input);
    data.iter()
        .fold((0, 0), |(prev, acc), &curr| {
            (curr, acc + (5 + curr - prev) % 6 + 1)
        })
        .1 as u32
}

fn part2(input: &str) -> u32 {
    let mut data = parse_input(input);
    data.sort_unstable_by(|a, b| b.cmp(a));
    data.iter()
        .fold((0, 0), |(prev, acc), &curr| {
            (curr, acc + (5 + curr - prev) % 6 + 1)
        })
        .1 as u32
}

fn main() -> std::io::Result<()> {
    let input = include_str!("input.txt");

    aoc2026_utils::timeit("Part 1", || part1(input));
    aoc2026_utils::timeit("Part 2", || part2(input));
    Ok(())
}
