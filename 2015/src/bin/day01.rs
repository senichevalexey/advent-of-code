fn part1(input: &str) -> i32 {
    todo!()
}

fn part2(input: &str) -> usize {
    todo!()
}

fn main() {
    let input = include_str!("../../inputs/day01.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("(())"), 0);
        assert_eq!(part1("((("), 3);
    }
}
