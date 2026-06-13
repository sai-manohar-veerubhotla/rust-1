pub fn variables_and_mutability_demo() {
    // all variables in rust are immutable by default, which means once a value is assigned to a variable, it cannot be changed.
    let x = 5;
    println!("The value of x is: {}", x);
    // The following line will cause a compile-time error because x is immutable.
    // x = 6; // Uncommenting this line will cause an error

    let mut y = 10; // To make a variable mutable, we use the `mut` keyword.
    println!("The value of y is: {}", y);
    y = 15; // Now we can change the value of y because it is mutable
    println!("The value of y after mutation is: {}", y);
}
