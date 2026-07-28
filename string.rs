// A slice is a non-owning view into a contiguous sequence of memory.

use std::mem;

fn main() {
    let numbers = [10, 20, 30, 40, 50];
    let numpart = &numbers[1..4];

    let s = String::from("Hello");
    let part = &s[1..4];

    // Greet Fn handler
    greet(&s);
    greet("Ferris");
    let slice = &s[1..];
    greet(slice);

    println!("slice from number array: {:?}", numpart);
    println!("slice from the string: {:?}", part);

    println!("{}", mem::size_of::<&i32>()); // A normal pointer
    println!("{}", mem::size_of::<&str>()); // A fat pointer
}

fn greet(name: &str) {
    println!("Hello {name}");
}
