// If a type implements Copy, then assignments copy the value instead of moving ownership.

// int, char, float, bool static array -> implements Copy traits

fn main() {
    let a = 100;
    let arr = [1, 2, 3];

    let arr2 = arr;

    let b = a;

    println!("{a}");
    println!("{b}");

    println!("{:?}", arr);
    println!("{:?}", arr2);
}