use crate::read_line;

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
}

fn part_1_invalid(num: u64) -> u64 {
    let num_str = format!("{}", num);

    if num_str.len() % 2 != 0 {
        return 0;
    }

    let half_len = num_str.len() / 2;
    let first_half: u64 = num_str[..half_len].parse().unwrap();
    let second_half: u64 = num_str[half_len..].parse().unwrap();

    if first_half == second_half {
        num
    } else {
        0
    }
}

fn part_2_invalid(num: u64) -> u64 {
    let num_str = format!("{}", num);

    let len = num_str.len();
    for seg_len in 1..=(len / 2) {
        if len % seg_len != 0 {
            continue;
        }

        let segment = &num_str[0..seg_len];
        let mut all_match = true;

        for i in (0..len).step_by(seg_len) {
            if &num_str[i..i + seg_len] != segment {
                all_match = false;
                break;
            }
        }

        if all_match {
            return num;
        }
    }
    0
}

pub fn run() {
    let line = read_line("./input/day2.txt");

    let parts: Vec<&str> = line.split(',').collect();
    let ranges: Vec<Range> = parts
        .iter()
        .map(|part| {
            let bounds: Vec<u64> = part
                .split('-')
                .map(|num_str| num_str.parse::<u64>().unwrap())
                .collect();
            Range {
                start: bounds[0],
                end: bounds[1],
            }
        })
        .collect();

    let mut part1: u64 = 0;
    let mut part2: u64 = 0;

    println!("Day 2 Results:");
    for range in ranges {
        for num in range.start..=range.end {
            part1 += part_1_invalid(num);
            part2 += part_2_invalid(num);
        }
    }

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
