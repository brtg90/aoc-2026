use std::collections::HashSet;

use utils::read_lines;

fn main() {
    let input = read_lines("inputs/day03pt1.txt");
    let (squares, size) = get_squares_and_size(&input);
    part_1(&squares, size);
    part_2(&squares, size);
}

fn get_squares_and_size(input: &[String]) -> (Vec<(isize, isize)>, (isize, isize)) {
    // Get Vec with coordinates of squares and the size (width x height) of the map
    let mut squares: Vec<(isize, isize)> = Vec::new();

    let width = input[0].len() as isize;
    let height = input.len() as isize;

    for (row, line) in input.iter().enumerate() {
        for (col, chr) in line.chars().enumerate() {
            if chr == '#' {
                squares.push((row as isize, col as isize));
            }
        }
    }

    (squares, (width, height))
}

fn is_valid_square(square_set: &HashSet<(isize, isize)>, row: isize, col: isize, dist: isize) -> bool {
    let pt1 = (row, dist + col);
    let pt2 = (row + dist, col);
    let pt3 = (row + dist, col + dist);

    square_set.contains(&pt1) && square_set.contains(&pt2) && square_set.contains(&pt3)
}

fn is_valid_rotated_square(square_set: &HashSet<(isize, isize)>, row: isize, col: isize, dx: isize, dy: isize) -> bool {
    // Step through the points in counter-clockwise manner
    // Start at the new point in the array
    let pt1 = (row - dx, col + dy);
    let pt2 = (pt1.0 - dy, pt1.1 - dx);

    square_set.contains(&pt1) && square_set.contains(&pt2)

}

fn part_1(squares: &[(isize, isize)], size: (isize, isize)) {
    // Step through all the squares from top-left to bottom-right and check for each possible
    // distance if the other three points of the square are present in squares.
    // Using a set for easy lookup
    let square_set: HashSet<(isize, isize)> = HashSet::from_iter(squares.iter().cloned());

    let mut total = 0;

    squares.iter()
        .for_each(|&(row, col)| {
            // Check max distance (min of max horizontal and max vertical distance)
            let max_dist = (size.0 - col).min(size.1 - row);

            for dist in 1..max_dist + 1 {
                if is_valid_square(&square_set, row, col, dist) {
                    total += 1;
                }
            }

        });

    println!("Part 1: {:?}", total);
}

fn part_2(squares: &[(isize, isize)], size: (isize, isize)) {
    let square_set: HashSet<(isize, isize)> = HashSet::from_iter(squares.iter().cloned());

    let mut total = 0;

    let length_squares = squares.len();

    squares.iter()
        .take(length_squares - 1)
        .enumerate()
        .for_each(|(i, &(row, col))| {
            // Check all other squares. We need to be careful about signs
            // ------- x
            // |
            // y
            for j in i + 1..length_squares {
                let new = squares[j];
                let dy = new.0 - row;
                let dx = new.1 - col;

                if is_valid_rotated_square(&square_set, new.0, new.1, dx, dy) {
                    total += 1;
                }

            }

        });

    // A factor of two pops up with the second point in the square, this will also have
    // three matching points. Correct for this by halving the total
    total /= 2;

    println!("Part 2: {:?}", total);
}
