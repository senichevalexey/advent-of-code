fn part1(input: &str) -> i32 {
    input
        .trim()
        .bytes()
        .map(|b| match b {
            b'(' => 1,
            b')' => -1,
            _ => unreachable!("invalid input"),
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let mut floor = 0;

    for (index, b) in input.trim().bytes().enumerate() {
        match b {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => unreachable!("invalid input"),
        }

        if floor == -1 {
            return index + 1;
        }
    }

    unreachable!("basement was never reached")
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
        let cases = [
            ("", 0),
            ("(())", 0),
            ("()()", 0),
            ("(((", 3),
            ("(()(()(", 3),
            ("))(((((", 3),
            ("())", -1),
            ("))(", -1),
            (")))", -3),
            (")())())", -3),
        ];

        for (input, expected) in cases {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn test_part2() {
        let cases = [(")", 1), ("()())", 5)];

        for (input, expected) in cases {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }
}
