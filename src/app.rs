use std::fs;
use std::path::PathBuf;

use crate::task::Task;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputMode {
    Splash,
    Normal,
    Adding,
}

enum UndoAction {
    AddTask { id: u64 },
    DeleteTask { task: Task, index: usize },
    ToggleTask { id: u64 },
}

pub struct App {
    pub tasks: Vec<Task>,
    pub selected: usize,
    pub input: String,
    pub input_mode: InputMode,
    pub splash_frame: u32,
    next_id: u64,
    undo_stack: Vec<UndoAction>,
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
            undo_stack: Vec::new(),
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
            let id = task.id;
            self.tasks.push(task);
            self.next_id += 1;
            self.input.clear();
            self.undo_stack.push(UndoAction::AddTask { id });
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
            let id = task.id;
            task.toggle();
            self.undo_stack.push(UndoAction::ToggleTask { id });
            self.save_tasks();
        }
    }

    pub fn delete_selected(&mut self) {
        if !self.tasks.is_empty() {
            let index = self.selected;
            let task = self.tasks.remove(index);
            self.undo_stack.push(UndoAction::DeleteTask { task, index });
            if self.selected >= self.tasks.len() && self.selected > 0 {
                self.selected -= 1;
            }
            self.save_tasks();
        }
    }

    pub fn undo(&mut self) {
        if let Some(action) = self.undo_stack.pop() {
            match action {
                UndoAction::AddTask { id } => {
                    self.tasks.retain(|t| t.id != id);
                    if self.selected >= self.tasks.len() && self.selected > 0 {
                        self.selected -= 1;
                    }
                }
                UndoAction::DeleteTask { task, index } => {
                    let insert_at = index.min(self.tasks.len());
                    self.tasks.insert(insert_at, task);
                    self.selected = insert_at;
                }
                UndoAction::ToggleTask { id } => {
                    if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
                        task.toggle();
                    }
                }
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
