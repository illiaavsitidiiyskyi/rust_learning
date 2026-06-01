pub fn run() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("s2 = {}", s2);

    let s3 = String::from("world");
    print_string(&s3);
    println!("s3 still lives: {}", s3);
}

fn print_string(s: &String) {
    println!("A line: {}", s);
}
