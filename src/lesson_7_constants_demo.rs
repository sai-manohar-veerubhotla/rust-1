const PI: f64 = 3.14159; // This is a constant declaration. The type of the constant is f64, and its value is 3.14159.
pub fn constants_demo() {
    // difference between constants and variables is
    //  that constants are always immutable, and they must have a type annotation.
    // Constants can be declared in any scope, including the global scope,
    // and they can be accessed from anywhere in the code.
    // Variables, on the other hand, can be mutable or immutable,
    // and they do not require a type annotation if the type can be inferred from the context.

    // To declare a constant, we use the `const` keyword, followed by the name of the constant,
    // an equals sign, and the value of the constant.
    // The type of the constant must be specified, and the value must be a compile-time

    const MAX_POINTS: u32 = 100_000; // This is a constant declaration. The type of the constant is u32, and its value is 100,000.
    println!("The maximum points are: {}", MAX_POINTS);
    println!("The value of PI is: {}", PI);
}
