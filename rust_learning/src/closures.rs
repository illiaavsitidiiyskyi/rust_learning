pub fn run() {
    let add = |a, b| a + b;
    println!("3 + 5 = {}", add(3, 5));

    let multiplier = 3;
    let multiply = |x| x * multiplier;
    println!("4 * 3 = {}", multiply(4));

    let numbers = vec![1, 2, 3, 4, 5, 6];

    let evens: Vec<i32> = numbers.iter().filter(|x| *x % 2 == 0).cloned().collect();
    println!("evens: {:?}", evens);

    let squared: Vec<i32> = numbers.iter().map(|x| x * x).collect();
    println!("squared: {:?}", squared);

    let sum: i32 = numbers.iter().sum();
    println!("sum: {}", sum);
}
