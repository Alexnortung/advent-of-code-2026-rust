use array2d::{Array2D, Error};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Spot {
    Tree,
    Empty,
}

fn count_squares_at(map: &Array2D<Spot>, pos: (usize, usize)) -> usize {
    let (left, top) = pos;
    let mut right = left + 1;
    let mut bottom = top + 1;

    let mut count = 0;

    if *map.get(left, top).unwrap_or(&Spot::Empty) != Spot::Tree {
        return 0;
    }

    while right < map.row_len() && bottom < map.column_len() {
        let bottom_left = (left, bottom);
        let top_right = (right, top);
        let bottom_right = (right, bottom);

        if map[top_right] == Spot::Tree
            && map[bottom_left] == Spot::Tree
            && map[bottom_right] == Spot::Tree
        {
            count += 1;
        }

        right += 1;
        bottom += 1;
    }

    count
}

fn count_squares_at_with_rotated(map: &Array2D<Spot>, pos: (usize, usize)) -> usize {
    let (left, top) = pos;
    let mut right = left + 1;
    let mut bottom = top + 1;

    let mut count = 0;

    while right < map.row_len() && bottom < map.column_len() {
        for rotation in 0..=(right - left - 1) {
            let top_left = (left + rotation, top);
            let top_right = (right, top + rotation);
            let bottom_right = (right - rotation, bottom);
            let bottom_left = (left, bottom - rotation);

            if map[top_left] == Spot::Tree
                && map[top_right] == Spot::Tree
                && map[bottom_left] == Spot::Tree
                && map[bottom_right] == Spot::Tree
            {
                count += 1;
            }
        }
        right += 1;
        bottom += 1;
    }

    count
}

fn main() {
    let input = include_str!("../../inputs/day03.txt").trim();
    let map: Vec<Vec<Spot>> = input
        .split_whitespace()
        .map(|r| {
            r.chars()
                .map(|c| match c {
                    '.' => Spot::Empty,
                    '#' => Spot::Tree,
                    _ => panic!("Invalid character in input"),
                })
                .collect()
        })
        .collect();

    let map = Array2D::from_rows(&map).unwrap();

    let mut count = 0;
    let mut count_with_rotated = 0;
    for (pos, spot) in map.enumerate_row_major() {
        count_with_rotated += count_squares_at_with_rotated(&map, pos);
        if *spot != Spot::Tree {
            continue;
        }
        count += count_squares_at(&map, pos);
    }

    println!("There are {count} squares");
    println!("And there are {count_with_rotated} when including rotated");
}
