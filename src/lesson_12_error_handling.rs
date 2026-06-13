pub fn error_handling_demo() {
    println!("Error handling demo");

    println!("Using Option:{:?}", divide(1.0, 0.0));

    println!("Using Result:{:?}", divide_result(1.0, 0.0));
}

// approach 1: Option
#[derive(Debug)]
enum MyOption<T> {
    Some(T), // Represents a value of type T
    None,    // Represents the absence of a value
}

fn divide(a: f64, b: f64) -> MyOption<f64> {
    if b == 0.0 {
        MyOption::None // Return None if division by zero
    } else {
        MyOption::Some(a / b) // Return Some with the result of the division
    }
}

// approach 2: Result
#[derive(Debug)]
enum MyResult<T, E> {
    Ok(T),  // Represents a successful result containing a value of type T
    Err(E), // Represents an error containing a value of type E
}

fn divide_result(a: f64, b: f64) -> MyResult<f64, String> {
    if b == 0.0 {
        MyResult::Err(String::from("Cannot divide by zero")) // Return an error message if division by zero
    } else {
        MyResult::Ok(a / b) // Return Ok with the result of the division
    }
}
