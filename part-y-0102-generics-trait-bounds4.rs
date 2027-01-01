use std::{fmt::Display, ops::Add}; //To print a generic value with {} the type must implement Display

fn main() {

    sum(-3.21, 12.99);

    sum(-500, 400);
}

fn sum<T>(x: T, y: T) 

where 
    T: Add<Output = T>,
    T: Copy,
    T: Display

{
    println!("{} + {} = {}", x, y,  x + y)
}

// -3.21 + 12.99 = 9.780000000000001
// -500 + 400 = -100
