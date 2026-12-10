use std::collections::{HashMap, HashSet, VecDeque};
use std::time;
use std::time::Instant;
use utils::read_lines;

fn main() {
    let start = Instant::now();
    let input = read_lines("inputs/day06pt1.txt");
    part_1(&input);
    let duration1 = start.elapsed();
    part_2(&input);
    let duration2 = start.elapsed();
    println!("Part 1 duration: {:?}", duration1);
    println!("Part 2 duration: {:?}", duration2);
}

fn map_grid(input: &[String]) -> HashMap<usize, HashSet<usize>> {
    // Constructs the original grid from the input
    let mut grid = HashMap::new();

    input.iter()
        .for_each(|line| {
            let parts: Vec<&str> = line.split("-").collect();

            let source = parts[0].parse::<usize>().unwrap();
            let destinations = parts[1].split(",")
                .map(|s| s.parse::<usize>().unwrap())
                .collect::<HashSet<_>>();

            destinations.iter()
                .for_each(|&dest| {
                    grid.entry(dest)
                        .and_modify(|set: &mut HashSet<usize>| {set.insert(source);})
                        .or_insert(HashSet::from([source]));
                });

            grid.entry(source)
                .and_modify(|set: &mut HashSet<usize> | set.extend(&destinations))
                .or_insert(destinations);
        });

    grid
}

fn peel_away_layers(grid: &mut HashMap<usize, HashSet<usize>>) {
    // Remove all entries that have two or three connections, these are the edges, until there are
    // only nine elements left. The only remaining entry with four connection is the center.
    while grid.len() > 9 {
        let mut remove : HashSet<usize> = HashSet::new();

        grid.iter()
            .for_each(|(pos, connection)| {
                if connection.len() < 4 {
                    remove.insert(*pos);
                }
            });

        // Remove the keys and values from the sets of other points
        remove.iter()
            .for_each(|element| {
                grid.remove(element);

                grid.iter_mut()
                    .for_each(|(_, connections)| {
                        connections.remove(element);
                    })
            });
    }
}

fn bfs(grid: &HashMap<usize, HashSet<usize>>, start: usize, end: usize) -> isize {
    let mut queue: VecDeque<(usize, isize)> = VecDeque::new();
    let mut visited: HashSet<usize> = HashSet::new();

    queue.push_back((start, 0));

    while !queue.is_empty() {
        let (pos, dist) = queue.pop_front().unwrap();

        if visited.contains(&pos) {
            continue
        }

        if pos == end {
            return dist
        }

        // Possible new points
        let new = grid.get(&pos).unwrap();

        visited.insert(pos);
        for element in new {
            queue.push_back((*element, dist + 1))
        }

    }
    0
}

fn all_valid_points_distance_from_start(start: (isize, isize), distance: isize) -> HashSet<(isize, isize)>{
    // Returns all points that are distance away (Manhattan distance)
    let max = distance + 1;
    let mut points: HashSet<(isize, isize)> = HashSet::new();
    for x in 0..max {
        let y = distance - x;

    points.insert((start.0 + x, start.1 + y));
    points.insert((start.0 + x, start.1 - y));
    points.insert((start.0 - x, start.1 + y));
    points.insert((start.0 - x, start.1 - y));
    }
    points
}

fn get_corner_coordinates(grid: &HashMap<usize, HashSet<usize>>, known: &[(usize, (isize, isize))]) -> Vec<(isize, isize)> {
    let corners = grid.iter().filter(|(_, connections)| {
        connections.len() == 2
    })
        .map(|(num, _)| *num)
    .collect::<Vec<usize>>();

    let grid_length = grid.len().isqrt() as isize; // square grid

    let mut corner_points: HashMap<usize, HashSet<(isize, isize)>> = HashMap::new();

    for corner in corners {
            let triangulated = triangulate(grid, corner, known);
        corner_points.insert(corner, triangulated);
    }
    // println!("Corner points");
    // for entry in corner_points {
    //     println!("{:?}", entry);
    // }

    // Check if Manhattan distance between entries matches grid_length
    let coordinates = corner_points.values().collect::<Vec<&HashSet<(isize, isize)>>>();
    let reference = coordinates[0];
    'outer: loop {
        for coord in &coordinates[1..] {
            let coord_dist: Vec<((isize, isize), isize)> = coord.iter()
                .map(|coordinate| {
                    let mut result: ((isize, isize), isize) = ((0, 0), 0);
                    for ref_coord in reference {
                        result = (*coordinate, manhattan_distance(*ref_coord, *coordinate))
                    }
                    result
                })
                .filter(|(_, dist)| dist == &grid_length)
                .collect();
            if coord_dist.len() == 1 {
                break 'outer
            }
        }
    }

    vec![]
}

fn triangulate(grid: &HashMap<usize, HashSet<usize>>, goal: usize, known: &[(usize, (isize, isize))])
    -> HashSet<(isize, isize)> {
    let dist_1 = bfs(&grid, known[0].0, goal);
    let dist_2 = bfs(&grid, known[1].0, goal);
    let dist_3 = bfs(&grid, known[2].0, goal);

    let points_1 = all_valid_points_distance_from_start(known[0].1, dist_1);
    let points_2 = all_valid_points_distance_from_start(known[1].1, dist_2);
    let points_3 = all_valid_points_distance_from_start(known[2].1, dist_3);

    let mut triangulated: HashSet<(isize, isize)> = points_1.intersection(&points_2)
        .map(|x| *x)
        .collect();
    triangulated = triangulated.intersection(&points_3)
        .map(|x| *x)
        .collect();

    triangulated
}

fn manhattan_distance(point_1: (isize, isize), point_2: (isize, isize)) -> isize {
    (point_1.0 - point_2.0).abs() + (point_1.1 - point_2.1).abs()
}

fn part_1(input: &[String]) {
    let mut grid = map_grid(input);
    peel_away_layers(&mut grid);

    let center = grid.iter().find(|(pos, connections)| {
        connections.len() == 4
        })
        .unwrap()
        .0;

    println!("Part 1: {:?}", center);
}

fn part_2(input: &[String]) {
    let grid = map_grid(input);
    // 772: 	(60, 26)
    // 1224: 	(20, 26)
    // 4:	(20, 66)
    // 597:	(60, 66)

    let pos_1: (isize, isize) = (47, 30);
    // let pos_1: (isize, isize) = (20, 26);
    let pos_2: (isize, isize) = (29, 59);
    // let pos_2: (isize, isize) = (60, 66);
    let pos_3: (isize, isize) = (56, 35);
    // let pos_3: (isize, isize) = (20, 66);


    let corners = get_corner_coordinates(&grid, &[(1, pos_1), (2, pos_2), (3, pos_3)]);

    let goal = 2026;

    let triangulated = triangulate(&grid, goal, &[(1, pos_1), (2, pos_2), (3, pos_3)]);

    println!("Triangulated: {:?}", triangulated);
    assert_eq!(triangulated.len(),1);

    let coordinate = triangulated.iter().next().unwrap();
    println!("Part 2: {:?}", coordinate);
}
