pub fn collections_demo() {
    println!("This is the collections demo function.");
}

// vectors
// more than one value of the same type in a single data structure
// growable, heap-allocated, ordered list of elements
// Vec<T> - generic type, T is the type of elements in the vector
// Vec::new() - creates a new empty vector
// vec![1, 2, 3] - creates a new vector with initial values
// push() - adds an element to the end of the vector
// pop() - removes the last element from the vector and returns it
// len() - returns the number of elements in the vector
// indexing - access elements by index, starts at 0
// iterating - for loop, iter() method, into_iter() method
// slices - reference to a contiguous sequence of elements in a vector, &[T]

fn random_vector(size: usize, lower: i128, upper: i128) -> Vec<i32> {
    use rand::RngExt;
    let mut rng = rand::rng();
    let mut vec = Vec::new();
    for _ in 0..size {
        vec.push(rng.gen_range(lower..=upper) as i32);
    }
    vec
}
