use std::{collections::HashMap, fmt};

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
#[repr(i8)]
enum Colors {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<i8> for Colors {
    fn from(value: i8) -> Self {
        match value {
            0 => Colors::Red,
            1 => Colors::Orange,
            2 => Colors::Yellow,
            3 => Colors::Green,
            4 => Colors::Blue,
            5 => Colors::Violet,
            _ => panic!("Unknown color"),
        }
    }
}

impl fmt::Display for Colors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", color_to_char(self))
    }
}

// impl TryFrom<i8> for Colors {
//     type Error = i8;
//
//     fn try_from(n: i8) -> Result<Self, Self::Error> {
//         match n {
//             0 => Ok(Colors::Red),
//             1 => Ok(Colors::Orange),
//             2 => Ok(Colors::Yellow),
//             3 => Ok(Colors::Green),
//             4 => Ok(Colors::Blue),
//             5 => Ok(Colors::Violet),
//             other => Err(other),
//         }
//     }
// }

fn color_to_char(color: &Colors) -> char {
    match color {
        Colors::Red => 'r',
        Colors::Orange => 'o',
        Colors::Yellow => 'y',
        Colors::Green => 'g',
        Colors::Blue => 'b',
        Colors::Violet => 'v',
    }
}

fn distance_between_colors(from: &Colors, to: &Colors) -> i32 {
    let distance = to.to_owned() as i8 - from.to_owned() as i8;
    let actual_distance = if distance <= 0 {
        distance + 6
    } else {
        distance
    };
    actual_distance as i32
}

fn main() {
    let input = include_str!("../../inputs/day02.txt").trim();
    let input_as_enum = input.chars().map(|c| match c {
        'r' => Colors::Red,
        'o' => Colors::Orange,
        'y' => Colors::Yellow,
        'g' => Colors::Green,
        'b' => Colors::Blue,
        'v' => Colors::Violet,
        c => panic!("Unrecognized command {}", c),
    });

    let mut current_color = Colors::Red;
    let mut pos: i32 = 0;

    for next_color in input_as_enum.clone() {
        let actual_distance = distance_between_colors(&current_color, &next_color);
        // println!(
        //     "Moved from {pos} ({} -> {}) {actual_distance}",
        //     color_to_char(&current_color),
        //     color_to_char(&next_color)
        // );
        pos += actual_distance;
        current_color = next_color;
    }

    println!("Moved to {}", pos);

    // challenge 2
    // let mut counts = HashMap::new();
    // for next_color in input_as_enum {
    //     let entry = counts.entry(next_color).or_insert(0);
    //     *entry += 1;
    // }
    let mut counts = [0u32; 6];
    for color in input_as_enum {
        counts[color as usize] += 1;
    }
    let mut current_color = Colors::Red;
    let mut distance = counts[0] * 6;
    for (index, count) in counts.iter().enumerate().skip(1).rev() {
        let color: Colors = Colors::from(index as i8);
        if *count == 0 {
            continue;
        }
        let distance_to_next_color = distance_between_colors(&current_color, &color) as u32;
        let distance_by_this_color = (count - 1) * 6;
        println!("Moved from {distance} ({current_color} -> {color}) by {distance_to_next_color} and {distance_by_this_color}");
        distance += distance_to_next_color;
        distance += distance_by_this_color;
        current_color = color;
    }

    println!("Max moves from input: {distance}");
}
