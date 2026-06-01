pub fn run() {
    greet("Illia");
    let result = add(5, 10);
    println!("5 + 10 = {}", result);
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
