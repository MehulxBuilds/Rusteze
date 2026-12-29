use std::collections::HashMap;

fn main() {

    // HashMap
    let mut score = HashMap::new();
    score.insert("Mehul", 80);
    score.insert("Sakshi", 90);
    score.insert("Elon", 70);
    
    // to update, make an entry with the an existing key and diff value also .remove() -> for removing an entry with a matching key, few more in-build fn are -> contains_key()

    println!("{:?}", score.get("Mehul"));

    println!("{:?}", score);

    // Vector
    let mut number = vec![10, 20, 30];
    number[1] = 85;
    number.push(100);
    println!("{:?}", number);
    println!("{}", number[1]);
}