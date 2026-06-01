struct Player {
    name: String,
    health: i32,
    level: u32,
}

impl Player {
    fn new(name: &str) -> Player {
        Player {
            name: String::from(name),
            health: 100,
            level: 1,
        }
    }

    fn status(&self) {
        println!("{} | HP: {} | Level: {}", self.name, self.health, self.level);
    }

    fn level_up(&mut self) {
        self.level += 1;
        println!("{} leveled up! Now level {}", self.name, self.level);
    }
}

pub fn run() {
    let mut player = Player::new("Illia");
    player.status();
    player.level_up();
    player.status();
}
