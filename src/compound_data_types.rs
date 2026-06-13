// arrays, tuples, structs and strings, slices

pub fn arrays_demo() {
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    // display fmt: {:?} is used to display the array in a readable format
    println!("The array is: {:?}", arr);
    // ^^^ expected integer, found floating-point number
    // let mixed_arr = [1, 2.5, 'A', true];
    // println!("The mixed array is: {:?}", mixed_arr);

    let fruits: [&str; 3] = ["Apple", "Banana", "Cherry"];
    println!("The first fruit is: {}", fruits[0]);

    // tuples
    let person: (&str, i32) = ("Alice", 30);
    println!("Name: {}, Age: {}", person.0, person.1);

    let human: (String, i32, bool) = (String::from("Bob"), 25, true);
    println!(
        "Name: {}, Age: {}, Is Student: {}",
        human.0, human.1, human.2
    );

    let human2: (String, i32, bool) = ("Charlie".to_string(), 40, false);
    println!(
        "Name: {}, Age: {}, Is Student: {}",
        human2.0, human2.1, human2.2
    );

    let mix_tuple = ("Hello", 3.14, 'A', [1, 2, 3]);
    println!("Mixed Tuple: {:?}", mix_tuple);

    // slices
    let arr2: [i32; 5] = [10, 20, 30, 40, 50];
    let slice: &[i32] = &arr2[1..4]; // slice from index 1 to 3
    println!("The slice is: {:?}", slice);

    // string slice
    let s: &str = "Hello, Rust!";
    println!("String slice: {}", s);

    let animals: [&str; 4] = ["Dog", "Cat", "Rabbit", "Hamster"];
    let animal_slice: &[&str] = &animals[2..4]; // slice from index 0 to 1
    println!("Animal slice: {:?}", animal_slice);

    // strings are growable, so we can use String type
    // string slice is immutable, so we cannot modify it

    
}
