pub fn shadowing_demo() {
    let x = 5;
    println!("The value of x is: {}", x);

    // Shadowing x with a new value
    let x = x + 1; // shadowing x with a new value, which is 6
    // x = x + 1; // This would cause an error because x is immutable,
    println!("The value of x after shadowing is: {}", x);

    // Shadowing x again with a new value
    let x = x * 2;
    println!("The value of x after shadowing again is: {}", x);

    // shadowing basically allows a user to change the type of a variable, which is not possible with mutability/immutability.
    let spaces = "   ";
    println!("The value of spaces is: '{}'", spaces);
    let spaces = spaces.len(); // shadowing spaces with a new value, which is the length of the string, which is 3
    println!("The value of spaces after shadowing is: {}", spaces);

    let z = 5;

    println!("The value of z is: {}", z);

    {
        let z = "Hello"; // shadowing z with a new value, which is a string
        println!("The value of z in the inner scope is: {}", z);
    }

    println!("The value of z after the inner scope is: {}", z);
}
