use std::collections::HashMap;
use std::fs;

fn calc_distance(from: &char, to: &char, waypoints: &Vec<char>) -> i32 {
    let mut i = 0;
    let mut i_from: i32 = 0;
    let mut i_to: i32 = 0;
    for char in waypoints {
        if char == from { i_from = i }; 
        if char == to { i_to = i };

        // break if both from and to are found
        if i_from != 0 && i_to != 0 { break };

        i += 1;
    }

    if i_to <= i_from {
        i_to += waypoints.len() as i32;
    }

    let distance = (i_from - i_to).abs();
    return distance;
}

fn which_i_waypoint(waypoint: &char, waypoints: &Vec<char>) -> i32 {
    let mut i = 0;
    for char in waypoints {
        if waypoint == char { return i };
        i += 1;
    }
    return -1;
}

fn main() {
    let test_input = fs::read_to_string("input/input1.txt").unwrap();
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut from: char = 'r';
    let mut to: char;
    let mut distances: HashMap<Vec<char>, i32> = HashMap::new();
    let mut total_distance: i32 = 0;
    let mut characters: Vec<char> = test_input.chars().collect();
    let mut waypoint_sort_order: Vec<char> = waypoints.iter().copied().rev().collect();

    waypoint_sort_order.rotate_right(1);

    characters.sort_by_key(|k| which_i_waypoint(k, &waypoint_sort_order));

    for character in characters {
        to = character;
        let path: Vec<char> = vec![from, to];
        if !distances.contains_key(&path) {
            // calculate the distance between two points only
            // if they haven't been encountered before
            distances.insert(path.clone(), calc_distance(&from, &to, &waypoints));
        }
        total_distance += distances.get(&path).unwrap();
        from = to
    }

    println!("The total distance is {}", total_distance);

}
