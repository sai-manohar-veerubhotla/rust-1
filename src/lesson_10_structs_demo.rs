pub fn structs_demo() {
    // tuple
    let rect = (30, 50);
    println!(
        "The area of the rectangle is {} square pixels.",
        rect.0 * rect.1
    );

    // struct
    struct Rectangle {
        width: u32,
        height: u32,
    }

    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.width * rect1.height
    );

    // create instances from other instances
    let rect2 = Rectangle {
        width: rect1.width / 2,
        ..rect1
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect2.width * rect2.height
    );

    // tuple struct
    struct Color(u8, u8, u8);
    let black = Color(0, 0, 0);
    let white = Color(255, 255, 255);
    println!("Black color RGB: ({}, {}, {})", black.0, black.1, black.2);
    println!("White color RGB: ({}, {}, {})", white.0, white.1, white.2);

    // unit-like struct
    struct AlwaysEqual;
    let subject = AlwaysEqual;
    println!(
        "This is a unit-like struct: {:?}",
        std::any::type_name::<AlwaysEqual>()
    );
}
