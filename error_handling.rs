fn main() {
    // Option<T>
    // Some(Value)
    // None

    let score: Option<i32> = Some(95);

    match score {
        Some(value) => println!("Exist: {}", value),
        None => println!("No score present"),
    }

    // Result<T, E>
    // Ok(value)
    // Err(error)

    // T -> success value type
    // E -> error value type

    let result: Result<i32, &str> = Ok(100);

    match result {
        Ok(value) => println!("Success: {}", value),
        Err(error) => println!("Error: {}", error),
    }

    let number = Some(200).unwrap();
    println!("{}", number);

    let number = Some(20).expect("Value not found");
}
