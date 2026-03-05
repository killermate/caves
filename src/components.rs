#[derive(Debug)]
pub struct Health {
    current: i32,
    max: i32,
}

impl Health {
    pub fn new(max: i32) -> Self {
        Self { current: max, max }
    }

    pub fn damage(&mut self, amount: i32) {
        self.current -= amount;

        if self.current < 0 {
            self.current = 0;
        }
    }

    pub fn health(&mut self, amount: i32) {
        self.current += amount;

        if self.current < 0 {
            self.current = 0;
        }
    }

    pub fn is_dead(&self) -> bool {
        self.current == 0
    }
}
