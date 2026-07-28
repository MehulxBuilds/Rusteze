fn main() {
    let x = 10;

    let y = x; // a copy of x, but always present in different loc

    println!("{x}");
    println!("{y}");

    println!("{:p}", &x);
    println!("{:p}", &y);

    // move in the string obj
    let s1 = String::from("Rust");

    println!("Address of String struct: {:p}", &s1);
    println!("Heap ptr = {:p}", s1.as_ptr());

    let s2 = s1; // From here onwards the owner of "Rust" String is s2 not s1 if we try to print s1 we will get an error

    println!("Address of new String struct: {:p}", &s2);
    println!("Heap ptr = {:p}", s2.as_ptr());
}