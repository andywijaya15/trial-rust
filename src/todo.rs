pub struct Todo {
    pub task: String,
    pub done: bool,
}

impl Todo {
    pub fn new(task: &str) -> Self {
        Todo {
            task: task.to_string(),
            done: false,
        }
    }

    pub fn complete(&mut self) {
        self.done = true;
    }

    pub fn display(&self, index: usize) {
        let status = if self.done { "✔" } else { " " };
        println!("{} [{}] {}", index, status, self.task);
    }
}
