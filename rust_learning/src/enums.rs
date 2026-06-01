enum Direction {
    Up,
    Down,
    Left,
    Right,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

pub fn run() {
    let dir = Direction::Up;

    match dir {
        Direction::Up    => println!("Going up!"),
        Direction::Down  => println!("Going down!"),
        Direction::Left  => println!("Going left!"),
        Direction::Right => println!("Going right!"),
    }

    let msg = Message::Move { x: 10, y: 20 };

    match msg {
        Message::Quit        => println!("Quit!"),
        Message::Move {x, y} => println!("Moving to x={} y={}", x, y),
        Message::Say(text)   => println!("Says: {}", text),
    }
}

pub fn run_option() {
    let some_number: Option<i32> = Some(42);
    let no_number: Option<i32> = None;

    match some_number {
        Some(n) => println!("Got a number: {}", n),
        None    => println!("Nothing here"),
    }

    match no_number {
        Some(n) => println!("Got a number: {}", n),
        None    => println!("Nothing here"),
    }
}
