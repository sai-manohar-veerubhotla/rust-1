use std::io::stdin;

pub fn control_flow_demo() {
    // validate_driving_age();
    loop_demo();
    while_loop_demo();
    for_loop_demo();
}

fn validate_driving_age() {
    println!("Enter your age: ");
    let mut age_input = String::new();
    stdin()
        .read_line(&mut age_input)
        .expect("Failed to read line");
    let age: u16 = age_input
        .trim()
        .parse()
        .expect("Please enter a valid number");
    if check_driving_age(age) {
        println!("You are old enough to drive!");
    } else {
        println!("You are not old enough to drive.");
    }
}

fn check_driving_age(age: u16) -> bool {
    if age >= 18 { true } else { false }
}

// loops
// Loop
// While loop
// For loop

fn loop_demo() {
    let mut _count: i32 = 0;
    loop {
        if _count >= 5 {
            break;
        } else {
            println!("Count: {}", _count);
            _count += 1;
        }
    }

    // labels in loops

    let mut _count: i32 = 0;
    'outer: loop {
        println!("Entered the outer loop");
        'inner: loop {
            println!("Entered the inner loop");
            _count += 1;

            if _count == 8 {
                println!("Breaking out of the outer loop because count is 8");
                break 'outer; // This will break out of the outer loop
            }

            if _count == 5 {
                println!("Breaking out of the inner loop because count is 5");
                break 'inner; // This will break out of the inner loop
            }
        }
    }
}

fn while_loop_demo() {
    let mut count: i32 = 0;
    while count < 5 {
        println!("Count: {}", count);
        count += 1;
    }
}

fn for_loop_demo() {
    let arr = [10, 20, 30, 40, 50];
    for num in arr.iter() {
        println!("Number: {}", num);
    }

    for (index, &num) in arr.iter().enumerate() {
        println!("Index: {}, Number: {}", index, num);
    }
}
