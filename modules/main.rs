mod calculator;

use calculator::{add, sub, mul, div};

fn main() {
    println!("{}", add(12, 10));
    println!("{}", sub(12, 10));
    println!("{}", mul(12, 10));
    println!("{}", div(12, 10));
}