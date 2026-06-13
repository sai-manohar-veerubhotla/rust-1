// ownership, borrowing, and references

// what is ownership?
// ownership is a set of rules that govern how a Rust program manages memory.
// ownership is a unique feature of Rust that allows it to manage memory without a garbage collector.
// ownership is based on three rules:
// 1. Each value in Rust has a variable that’s called its owner.
// 2. There can only be one owner at a time.
// 3. When the owner goes out of scope, the value will be dropped.

// 1. Each value in Rust has a variable that’s called its owner.
pub fn ownership_demo() {
    let s = String::from("rust 🦀"); // s is the owner of the string "rust"
    println!("s: {}", s);
    let s2 = s; // s2 is now the owner of the string "rust", s is no longer the owner
    println!("s2: {}", s2);
    // println!("s: {}", s); // this will not compile because s is no longer the owner of the string "rust"

    let s3 = s2.clone(); // s3 is now the owner of a new string "rust", s2 is still the owner of the original string "rust"
    println!("s3: {}", s3);
    println!("s2: {}", s2);

    let s4 = &s2; // s4 is a reference to the string "rust", s2 is still the owner of the string "rust"
    println!("s4: {}", s4);
    println!("s2: {}", s2);

    // when s2 goes out of scope, the string "rust" will be dropped and the
    // memory will be freed. when s3 goes out of scope, the string "rust" will be dropped and the memory will be freed.
    // when s4 goes out of scope, nothing happens because s4 is a reference and does not own any memory.
}
