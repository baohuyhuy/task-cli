use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};

pub enum Config {
    Add { description: String },
}

fn next_arg(
    args: &mut impl Iterator<Item = String>,
    message: &'static str,
) -> Result<String, &'static str> {
    match args.next() {
        Some(arg) => Ok(arg),
        None => Err(message),
    }
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        args.next();

        let action = next_arg(&mut args, "Didn't get an action")?;

        match action.as_str() {
            "add" => {
                let description = next_arg(&mut args, "Didn't get a task description")?;
                Ok(Self::Add { description })
            }
            _ => Err("Invalid action"),
        }
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let mut task_list = load_tasks()?;

    match config {
        Config::Add { description } => {
            add_task(&description, &mut task_list)?;
            save_tasks(&task_list)?;
            Ok(())
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Task {
    id: u32,
    description: String,
    status: TaskStatus,
    created_at: DateTime<Local>,
    updated_at: DateTime<Local>,
}

impl Task {
    pub fn new(id: u32, description: String) -> Self {
        let now = Local::now();
        Self {
            id,
            description,
            status: TaskStatus::ToDo,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
enum TaskStatus {
    #[serde(rename = "to-do")]
    ToDo,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "done")]
    Done,
}

fn add_task(description: &str, task_list: &mut Vec<Task>) -> Result<(), Box<dyn Error>> {
    let id = task_list.len() as u32 + 1;
    let new_task = Task::new(id, description.to_string());
    task_list.push(new_task);

    println!("Task added successfully: (ID: {})", id);
    Ok(())
}

fn load_tasks() -> Result<Vec<Task>, Box<dyn Error>> {
    let mut task_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open("tasks.json")?;

    let metadata = task_file.metadata()?;
    if metadata.len() == 0 {
        // File is empty, insert JSON array
        task_file.write_all(b"[]")?;
        // Seek back to start for reading downstream
        task_file.seek(SeekFrom::Start(0))?;
    }

    let task_list: Vec<Task> = serde_json::from_reader(task_file)?;

    Ok(task_list)
}

fn save_tasks(task_list: &[Task]) -> Result<(), Box<dyn Error>> {
    let task_file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open("tasks.json")?;
    serde_json::to_writer_pretty(task_file, task_list)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut task_list = Vec::new();
        let description = "Buy groceries";
        add_task(description, &mut task_list).unwrap();
        assert_eq!(task_list.len(), 1);
        assert_eq!(task_list[0].description, description);
    }
}
