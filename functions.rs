fn main() {
    let greeting: String = greet_people(String::from("Mehul"));
    println!("{}", greeting);

    // automatic drop -> rs handles this
    {
        let msg: String = String::from("Mehul");
        println!("{}", msg);
    }

    let msg: String = String::from("Mehul");
    println!("{}", msg);

    drop(msg); //explicit drop

    // This will did'nt work
    // println!("{}", msg)

}

fn greet_people(name: String) -> String {
    String::from(format!("Hello, {name}"))
}