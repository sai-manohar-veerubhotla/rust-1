// To import a function from a Rust file in another Rust file, A function has to be made public with keyboard `pub`.
// In the Rust file which we are trying to import the function, Use mod keyword to import the file, which is mod file name;
// In the next line, you would use the rust file name:: the function you want to import;
mod hello;
use hello::hello_func;

mod primitives;
use primitives::bool_demo;
use primitives::chars_demo;
use primitives::floats_demo;
use primitives::ints_demo;

mod compound_data_types;
use compound_data_types::arrays_demo;

mod functions_fun;
use functions_fun::hello_world;
use functions_fun::random_arr;

mod ownership_fun;
use ownership_fun::ownership_demo;

mod lesson_5_borrowing_fun;
use lesson_5_borrowing_fun::borrowing_demo;

mod lesson_6_variables_and_mutability;
use lesson_6_variables_and_mutability::variables_and_mutability_demo;

mod lesson_7_constants_demo;
use lesson_7_constants_demo::constants_demo;

mod lesson_8_shadowing_demo;
use lesson_8_shadowing_demo::shadowing_demo;

mod lesson_9_control_flow;
use lesson_9_control_flow::control_flow_demo;

mod lesson_10_structs_demo;
use lesson_10_structs_demo::structs_demo;

mod lesson_11_enums_demo;
use lesson_11_enums_demo::enums_demo;

mod lesson_12_error_handling;
use lesson_12_error_handling::error_handling_demo;

mod lesson_13_collections_demo;
use lesson_13_collections_demo::collections_demo;

fn main() {
    println!("Hello 🦀, world!");
    hello_func();
    ints_demo();
    floats_demo();
    chars_demo();
    bool_demo();
    arrays_demo();
    hello_world();

    let random_arr = random_arr(5);
    println!("Random array: {:?}", random_arr);

    ownership_demo();
    borrowing_demo();

    variables_and_mutability_demo();
    constants_demo();

    shadowing_demo();
    control_flow_demo();

    structs_demo();

    enums_demo();

    error_handling_demo();

    collections_demo();
}
