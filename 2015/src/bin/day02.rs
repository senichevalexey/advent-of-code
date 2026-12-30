fn parse_dimensions(line: &str) -> [i32; 3] {
    let mut parts = line.split('x');

    let mut dimensions = std::array::from_fn(|_| {
        parts
            .next()
            .expect("missing dimensions")
            .trim()
            .parse()
            .expect("invalid dimension")
    });

    assert!(parts.next().is_none(), "too many dimensions");

    dimensions.sort_unstable();
    dimensions
}

fn part1(input: &str) -> i32 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_dimensions)
        .map(|[a, b, c]| {
            let surface = 2 * (a * b + b * c + a * c);
            let extra = a * b;

            surface + extra
        })
        .sum()
}

fn part2(input: &str) -> i32 {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(parse_dimensions)
        .map(|[a, b, c]| {
            let perimeter = 2 * a + 2 * b;
            let bow_length = a * b * c;

            perimeter + bow_length
        })
    .sum()
}

fn main() {
    let input = include_str!("../../inputs/day02.txt");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dimensions() {
        assert_eq!(parse_dimensions("2x3x4"), [2, 3, 4]);
        assert_eq!(parse_dimensions("4x2x3"), [2, 3, 4]);
        assert_eq!(parse_dimensions("10x1x1"), [1, 1, 10]);
    }

    #[test]
    fn test_part1() {
        let cases = [
            ("2x3x4", 58),
            ("1x1x10", 43),
            ("4x3x2", 58),
            ("2x3x4\n1x1x10", 101),
            ("2x3x4\n1x1x10\n", 101),
            ("", 0),
        ];

        for (input, expected) in cases {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn test_part2() {
        let cases = [
            ("2x3x4", 34),
            ("1x1x10", 14),
        ];

        for (input, expected) in cases {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }
}
