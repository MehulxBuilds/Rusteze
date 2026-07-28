fn hello() -> i32 {
    let x: i32 = 5;
    x
}

// Every functions gets memory inside stack

fn main() {
    let x: i32 = hello();
    println!("{}", x);

    // This gets stored in heap
    let mut name = String::from("Mehul");  // name var is stack but 'mehul' is in heap -> in stack  name = { ptr = x03274..., len = 5, cap = 5 }
    name.push('!');
    println!("{}", name);

    // Ownership 3 Rule
    // - Every value has exactly one owner.
    // - Only one owner. Not two. Not three. One.
    // - When the owner goes out of scope Rust automatically calls drop()

    // Ownership code
    {
        let name = String::from("Rust");

        println!("{name}");

    } // <- drop(name)

    println!("Done");

    // Proof that compiler calls drop()
    {
        let user = User {
            name: String::from("Mehul"),
        };

        println!("User created");
    }

    println!("End");

}

struct User {
    name: String,
}

impl Drop for User {
    fn drop(&mut self) {
        println!("Dropping {}", self.name);
    }
}