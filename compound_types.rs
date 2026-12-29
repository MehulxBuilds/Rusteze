fn main() {
    // Tuples
    let new_tuple = (12, "mehul", 23.0);
    println!("{}", new_tuple.0);
    println!("{:?}", new_tuple);

    // Array
    let mut new_array: [i32; 5] = [1, 2, 3, 4, 5];
    new_array[0] = 20;
    println!("{:?}", new_array);   
}