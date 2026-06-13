// Primitive Data Types in Rust
// int, float, char, bool

// int
// signed integers: i8, i16, i32, i64, i128,
// unsigned integers: u8, u16, u32, u64, u128

pub fn ints_demo() {
    let x: i32 = 10;
    println!("The value of x is: {}", x);
    let y: i64 = -121;
    println!("The value of y is: {}", y);
    let z: u8 = 255;
    println!("The value of z an unsigned integer is: {}", z);
}

pub fn floats_demo() {
    let a: f32 = 3.14;
    println!("The value of a is: {}", a);
    let b: f64 = 2.71828;
    println!("The value of b is: {}", b);
}

pub fn chars_demo() {
    let c: char = 'A';
    println!("The value of c is: {}", c);
    let d: char = '😊';
    println!("The value of d is: {}", d);
}

pub fn bool_demo() {
    let is_rust_fun: bool = true;
    println!("Is Rust fun? {}", is_rust_fun);
    let is_sky_blue: bool = false;
    println!("Is the sky blue? {}", is_sky_blue);
}
