// Question: How can we get two completely independent Strings?

// Clone - Rust allocates a brand new heap allocation.

// By contrast, a move only copies the small String metadata (pointer, length, capacity), making it much cheaper.

fn main() {
    let s1 = String::from("Rust");
    let s2 = s1.clone(); // A a deep copy is being created

    println!("{s1}");
    println!("{s2}");

    // Proof both are present on different heap location, so ownership rule did not gets voilated
    println!("{:p}", s1.as_ptr());
    println!("{:p}", s2.as_ptr());
}