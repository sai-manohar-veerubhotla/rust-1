use std::fmt;

pub fn enums_demo() {
    let eight = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    println!("Eight: {:?}, Six: {:?}", eight, six);
}

/*

#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

*/

// or

enum IpAddrKind {
    V4,
    V6,
}

// there is no need to implement Debug trait for the enum if we use the first approach with #[derive(Debug)]
// we will learn about life time and traits soon.
impl fmt::Debug for IpAddrKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IpAddrKind::V4 => write!(f, "IPv4"),

            IpAddrKind::V6 => write!(f, "IPv6"),
        }
    }
}
