#![warn(clippy::pedantic)]

use std::{fs::File, io::Read, path::Path, println};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day07;
mod day08;
mod day11;

fn main() {
    println!("Hello, world!");

    let file = File::open("./input/day01.txt");
    match file {
        Ok(mut file) => {
            let input = {
                let mut buf = String::new();
                file.read_to_string(&mut buf);
                buf
            };

            let result = day01::part_1(&input);
            println!("Day 01 => part_1\t\t{}", result);

            let result = day01::part_2(&input);
            println!("Day 01 => part_2\t\t{}", result);
        }
        Err(e) => println!("Failed to open file"),
    }
}
