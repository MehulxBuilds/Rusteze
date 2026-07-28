// Notice something incredible.

// The reference points to the String object on the stack, not directly to the heap buffer.

// The String object then points to the heap.

// So there are actually two levels of indirection.

// Many readers OR one writer. Never both at the same time.

// This is the core invariant behind the borrow checker.

// for &mut T rust has a golden rule -> You may have either: Many readers OR One writer

fn print_name(name: &String) {
    println!("{name}");
}

fn main() {
    // Borrow fundamentals
    let name = String::from("Mehul");

    print_name(&name);

    println!("{name}");

    // r did not store 42, but it stores address(x)
    let x = 42;

    let r = &x;

    println!("x = {:p}", &x);

    println!("r = {:p}", r);

    // To get value of r we use Dereferencing
    // * -> Go to the address stored inside the pointer/reference and read the value.
    println!("{}", *r);

    // mutable borrow &mut T
    let mut n = 100;

    let r1 = &mut n;

    *r1 += 10;

    let r2 = &n;

    println!("{r2}");
}
