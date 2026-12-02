use std::collections::HashMap;
use std::fs;

fn main() {
    let test_input = fs::read_to_string("input/input1.txt").expect("File could not be read");
    let n_ids = 3;
    let mut frequencies = HashMap::new();
    let mut product_most_common: i32 = 1;
    let mut product_least_common: i32 = 1;

    let test_input_vector = test_input.split("\r\n");

    for part in test_input_vector {
        *frequencies.entry(part).or_insert(0) += 1;
    }

    let mut frequencies_vector: Vec<_> = frequencies.iter().collect();
    frequencies_vector.sort_by(|a, b| b.1.cmp(&a.1));

    let freq_leng = frequencies_vector.len();
    let most_common_ids = &frequencies_vector[0..n_ids];

    let least_common_ids = &frequencies_vector[freq_leng-n_ids..freq_leng];

    for id in most_common_ids {
        product_most_common *= id.0.parse::<i32>().unwrap();
        println!("{0} komt {1} keer voor", id.0, id.1);
    }

    for id in least_common_ids {
        product_least_common *= id.0.parse::<i32>().unwrap();
        println!("{0} komt {1} keer voor", id.0, id.1);
    }

    println!("product van meest voorkomende: {}", product_most_common);
    println!("product van minst voorkomende: {}", product_least_common);
}
