fn main() {

    // integer u/i
    let num1: u16 = 12; // live in stack
    let num2: u16 = 13;

    // floats
    let float1: f64 = 99.99;
    let float2: f64 = 12.2;

    // String mut/not-mut
    let str1 = String::from("Hello"); // live inside heap
    let str2 = "World"; // live inside stack

    // booleans
    let bool1 = true;

    // Mutable variables
    let mut count = 0; // if 'mut' is not used rustc will give error
    count += 1;
    println!("{}", count);

    // variables destructuring
    let (x, y) = (10, 20);
    println!("{x}");
    println!("{y}");

    // variables destructuring + ignoring
    let (_, a) = (30, 40);
    println!("{a}");

    // Logs and Operations
    println!("{}", num1);
    println!("{}", str1);
    println!("{}", str2);
    println!("{}", bool1);
     println!("{num1}");

    // Additon
    println!("{}", num1 + num2);
    println!("{}", float1 + float2);

    println!("Hello Carb"); 
}