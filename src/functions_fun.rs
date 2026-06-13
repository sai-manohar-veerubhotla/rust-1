// functions and variables should be snake case
// constants should be screaming snake case
use rand::RngExt;

pub fn hello_world() {
    println!("Hello world from 🦀 functions_fun!");
}

pub fn calculate_area_of_circle(radius: f64) -> f64 {
    let pi = 3.14159;
    return pi * radius * radius;
}

pub fn random_arr(length: usize) -> Vec<i32> {
    let mut rng = rand::rng();
    let mut counter = 0;
    let mut arr = Vec::new();
    loop {
        let random_number: i32 = rng.random_range(0..999);
        println!("Random number: {}", random_number);
        arr.push(random_number);
        counter += 1;
        if counter == length {
            break;
        }
    }
    return arr;
}
