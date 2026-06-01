pub fn run() {
    let x = 5;
    println!("x = {}", x);

    let mut y = 10;
    println!("y = {}", y);
    y = 20;
    println!("y = {}", y);
}

pub fn types() {
    let a: i32 = -10;
    let b: u32 = 10;

    let c: f64 = 3.14;

    let d: bool = true;

    let e: char = 'Z';

    println!("{} {} {} {} {}", a, b, c, d, e);
}