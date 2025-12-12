pub fn solve_part1(input: &str) -> i32 {
    let mut counter = 50;
    let mut zero_times = 0;
    for line in input.lines() {
        let line = line.trim();
        let (turn, value) = line.split_at(1);
        let value: i32 = value.parse().expect("Failed to parse value");
        match turn {
            "L" => counter = (counter - value).rem_euclid(100),
            "R" => counter = (counter + value).rem_euclid(100),
            _ => panic!("Invalid turn direction"),
        }
        if counter == 0 {
            zero_times += 1;
        }
    }
    zero_times
}

pub fn solve_part2(input: &str) -> i32 {
    let mut counter = 50;
    let mut zero_times = 0;
    for line in input.lines() {
        let line = line.trim();
        let (turn, value) = line.split_at(1);
        let value: i32 = value.parse().expect("Failed to parse value");
        match turn {
            "L" => {
                zero_times += (value - counter).div_euclid(100) + if counter == 0 { 0 } else { 1 };
                counter = (counter - value).rem_euclid(100);
            }
            "R" => {
                zero_times += (value + counter).div_euclid(100);
                counter = (counter + value).rem_euclid(100);
            }
            _ => panic!("Invalid turn direction"),
        }
    }
    zero_times
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "L68
            L30
            R48
            L5
            R60
            L55
            L1
            L99
            R14
            L82";
        let result = solve_part1(input);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part1_input() {
        let input = include_str!("input.txt");
        let result = solve_part1(input);
        println!("Part 1 result: {}", result);
        assert_eq!(result, 1064);
    }

    #[test]
    fn test_part2_example() {
        let input = "L68
            L30
            R48
            L5
            R60
            L55
            L1
            L99
            R14
            L82";
        let result = solve_part2(input);
        assert_eq!(result, 6);
    }

    #[test]
    fn test_part2_input() {
        let input = include_str!("input.txt");
        let result = solve_part2(input);
        println!("Part 2 result: {}", result);
        assert_eq!(result, 6122);
    }
}
