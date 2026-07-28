fn main() {

    // This is Binding
    let num1 = 5;
    let num1 = num1 + 1;

    println!("{num1}");

    // This is mutation
    let mut num2 = 10;
    num2 = 12;

    println!("{num2}");

    // In mutation types should not change, if so then rustc will throw error, but in binding it can change!

    // Scope Shadowing
    let num3: i32 = 16;
    {
        let num3: i32 = 14;
        println!("{num3}");
    }
    println!("{num3}");

    // Pattern Shadowing 
    let num4 = Some(42);

    if let Some(num4) = num4 {
        println!("{num4}");
    }
    println!("{num4:?}");

    // parse and unwrap
    let num5 = "12";
    let num5: i32  = num5.parse().unwrap();
    println!("{}", num5);

    // Logs
     println!("{:p}", &num1);
     println!("{:p}", &num1);
     println!("{:p}", &num2);
}