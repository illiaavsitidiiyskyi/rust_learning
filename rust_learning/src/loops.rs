pub fn run() {
    let mut i = 0;
    loop {
        if i == 3 {
            break;
        }
        println!("loop: {}", i);
        i += 1;
    }

    let mut j = 0;
    while j < 3 {
        println!("while: {}", j);
        j += 1;
    }

    for n in 0..3 {
        println!("for: {}", n);
    }

    let numbers = vec![10, 20, 30, 40];
    for n in &numbers {
        println!("vec: {}", n);
    }

    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("doubled: {:?}", doubled);
}
