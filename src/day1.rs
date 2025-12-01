use crate::read_lines;

const START_POSITION: i32 = 50;
const MIN_POSITION: i32 = 0;
const MAX_POSITION: i32 = 99;
const RANGE_SIZE: i32 = MAX_POSITION - MIN_POSITION + 1;

#[derive(Debug)]
struct Dial {
    position: i32,
}

trait DialTrait {
    fn new() -> Self;
    fn turn(&mut self, steps: i32) -> i32;
}

impl DialTrait for Dial {
    fn new() -> Self {
        Dial {
            position: START_POSITION,
        }
    }

    fn turn(&mut self, steps: i32) -> i32 {
        let mut zero_position = 0;

        let full_turns = steps.abs() / RANGE_SIZE;
        zero_position += full_turns;

        let remaining_rotations = steps % RANGE_SIZE;
        let abs_new_position = (self.position + remaining_rotations - RANGE_SIZE / 2).abs();
        if (abs_new_position > MAX_POSITION / 2) && (self.position != 0) {
            zero_position += 1;
        }

        self.position += steps;
        self.position = (self.position % RANGE_SIZE + RANGE_SIZE) % RANGE_SIZE;

        zero_position
    }
}

pub fn run() {
    let lines = read_lines("./input/day1.txt");

    let mut part_1 = 0;
    let mut part_2 = 0;

    let mut dial = Dial::new();

    for line in lines {
        let direction = &line[0..1];
        let steps: i32 = line[1..].parse().unwrap();

        match direction {
            "L" => part_2 += dial.turn(-steps),
            "R" => part_2 += dial.turn(steps),
            _ => println!("Unknown direction: {}", direction),
        }

        // Check if the position is 0
        if dial.position == 0 {
            part_1 += 1;
        }
    }

    println!("Day 1 Results:");
    println!("Part 1: {}", part_1);
    println!("Part 2: {}", part_2);
}
