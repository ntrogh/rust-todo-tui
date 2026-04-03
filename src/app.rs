use std::fs;
use std::path::PathBuf;

use crate::task::Task;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputMode {
    Splash,
    Normal,
    Adding,
}

pub struct App {
    pub tasks: Vec<Task>,
    pub selected: usize,
    pub input: String,
    pub input_mode: InputMode,
    pub splash_frame: u32,
    next_id: u64,
}

impl App {
    pub fn new() -> Self {
        let mut app = Self {
            tasks: Vec::new(),
            selected: 0,
            input: String::new(),
            input_mode: InputMode::Splash,
            splash_frame: 0,
            next_id: 1,
        };
        app.load_tasks();
        app
    }

    /// Advance the splash animation by one tick (~50ms).
    pub fn tick(&mut self) {
        if self.input_mode == InputMode::Splash {
            self.splash_frame = self.splash_frame.saturating_add(1);
            // Auto-dismiss after ~4 seconds (80 ticks × 50 ms)
            if self.splash_frame >= 80 {
                self.input_mode = InputMode::Normal;
            }
        }
    }

    fn data_file() -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("rust-todo-tui");
        fs::create_dir_all(&path).ok();
        path.push("tasks.json");
        path
    }

    pub fn load_tasks(&mut self) {
        let path = Self::data_file();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(&data) {
                self.next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                self.tasks = tasks;
            }
        }
    }

    pub fn save_tasks(&self) {
        let path = Self::data_file();
        if let Ok(data) = serde_json::to_string_pretty(&self.tasks) {
            fs::write(path, data).ok();
        }
    }

    pub fn add_task(&mut self) {
        if !self.input.trim().is_empty() {
            let task = Task::new(self.next_id, self.input.trim().to_string());
            self.tasks.push(task);
            self.next_id += 1;
            self.input.clear();
            self.save_tasks();
        }
    }

    pub fn next(&mut self) {
        if !self.tasks.is_empty() {
            self.selected = (self.selected + 1) % self.tasks.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.tasks.is_empty() {
            self.selected = self.selected.checked_sub(1).unwrap_or(self.tasks.len() - 1);
        }
    }

    pub fn toggle_selected(&mut self) {
        if let Some(task) = self.tasks.get_mut(self.selected) {
            task.toggle();
            self.save_tasks();
        }
    }

    pub fn delete_selected(&mut self) {
        if !self.tasks.is_empty() {
            self.tasks.remove(self.selected);
            if self.selected >= self.tasks.len() && self.selected > 0 {
                self.selected -= 1;
            }
            self.save_tasks();
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
