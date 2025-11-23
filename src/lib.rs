use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};

pub enum Config {
    Add { description: String },
    Update { id: u32, description: String },
    Delete { id: u32 },
    MarkInProgress { id: u32 },
    MarkDone { id: u32 },
    List { filter: Option<TaskStatus> },
}

fn next_arg(
    args: &mut impl Iterator<Item = String>,
    message: &'static str,
) -> Result<String, Box<dyn Error>> {
    match args.next() {
        Some(arg) => Ok(arg),
        None => Err(message.into()),
    }
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Self, Box<dyn Error>> {
        args.next();

        let action = next_arg(&mut args, "Didn't get an action")?;

        match action.as_str() {
            "add" => {
                let description = next_arg(&mut args, "Didn't get a task description")?;
                Ok(Self::Add { description })
            }
            "update" => {
                let id = next_arg(&mut args, "Didn't get a task ID")?.parse::<u32>()?;
                let description = next_arg(&mut args, "Didn't get a task description")?;
                Ok(Self::Update { id, description })
            }
            "delete" => {
                let id = next_arg(&mut args, "Didn't get a task ID")?.parse::<u32>()?;
                Ok(Self::Delete { id })
            }
            "mark-in-progress" => {
                let id = next_arg(&mut args, "Didn't get a task ID")?.parse::<u32>()?;
                Ok(Self::MarkInProgress { id })
            }
            "mark-done" => {
                let id = next_arg(&mut args, "Didn't get a task ID")?.parse::<u32>()?;
                Ok(Self::MarkDone { id })
            }
            "list" => {
                let filter = next_arg(&mut args, "Didn't get a filter")
                    .ok()
                    .and_then(|filter| match filter.as_str() {
                        "todo" => Some(TaskStatus::ToDo),
                        "in-progress" => Some(TaskStatus::InProgress),
                        "done" => Some(TaskStatus::Done),
                        _ => None,
                    });
                Ok(Self::List { filter })
            }
            _ => Err(format!("Invalid action: {}", action).into()),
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
        Config::Update { id, description } => {
            update_task(id, &description, &mut task_list)?;
            save_tasks(&task_list)?;
            Ok(())
        }
        Config::Delete { id } => {
            delete_task(id, &mut task_list)?;
            save_tasks(&task_list)?;
            Ok(())
        }
        Config::MarkInProgress { id } => {
            mark_in_progress_task(id, &mut task_list)?;
            save_tasks(&task_list)?;
            Ok(())
        }
        Config::MarkDone { id } => {
            mark_done_task(id, &mut task_list)?;
            save_tasks(&task_list)?;
            Ok(())
        }
        Config::List { filter } => list_tasks(&task_list, filter),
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

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    #[serde(rename = "to-do")]
    ToDo,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "done")]
    Done,
}

impl TaskStatus {
    pub fn to_string(&self) -> String {
        match self {
            TaskStatus::ToDo => "to-do".to_string(),
            TaskStatus::InProgress => "in-progress".to_string(),
            TaskStatus::Done => "done".to_string(),
        }
    }
}

fn generate_unique_id(task_list: &Vec<Task>) -> u32 {
    let mut id = 1;
    while task_list.iter().any(|task| task.id == id) {
        id += 1;
    }
    id
}

fn add_task(description: &str, task_list: &mut Vec<Task>) -> Result<(), Box<dyn Error>> {
    let id = generate_unique_id(task_list);
    let new_task = Task::new(id, description.to_string());
    task_list.push(new_task);

    println!("Task added successfully: (ID: {})", id);
    Ok(())
}

fn update_task(
    id: u32,
    description: &str,
    task_list: &mut Vec<Task>,
) -> Result<(), Box<dyn Error>> {
    let task = task_list.iter_mut().find(|task| task.id == id);
    if let Some(task) = task {
        task.description = description.to_string();
        task.updated_at = Local::now();
        println!("Task updated successfully: (ID: {})", id);
        Ok(())
    } else {
        Err(format!("Task with ID {} not found", id).into())
    }
}

fn delete_task(id: u32, task_list: &mut Vec<Task>) -> Result<(), Box<dyn Error>> {
    let index = task_list.iter().position(|task| task.id == id);
    if let Some(index) = index {
        task_list.remove(index);
        println!("Task deleted successfully: (ID: {})", id);
        Ok(())
    } else {
        Err(format!("Task with ID {} not found", id).into())
    }
}

fn mark_in_progress_task(id: u32, task_list: &mut Vec<Task>) -> Result<(), Box<dyn Error>> {
    let task = task_list.iter_mut().find(|task| task.id == id);
    if let Some(task) = task {
        task.status = TaskStatus::InProgress;
        task.updated_at = Local::now();
        println!("Task marked as in progress successfully: (ID: {})", id);
        Ok(())
    } else {
        Err(format!("Task with ID {} not found", id).into())
    }
}

fn mark_done_task(id: u32, task_list: &mut Vec<Task>) -> Result<(), Box<dyn Error>> {
    let task = task_list.iter_mut().find(|task| task.id == id);
    if let Some(task) = task {
        task.status = TaskStatus::Done;
        task.updated_at = Local::now();
        println!("Task marked as done successfully: (ID: {})", id);
        Ok(())
    } else {
        Err(format!("Task with ID {} not found", id).into())
    }
}

fn list_tasks(task_list: &Vec<Task>, filter: Option<TaskStatus>) -> Result<(), Box<dyn Error>> {
    task_list
        .iter()
        .filter(|task| match &filter {
            Some(status) => &task.status == status,
            None => true,
        })
        .for_each(|task| {
            println!(
                "Task ID: {}\nDescription: {}\nStatus: {}\nCreated At: {}\nUpdated At: {}\n",
                task.id,
                task.description,
                task.status.to_string(),
                task.created_at.format("%Y-%m-%d %H:%M:%S"),
                task.updated_at.format("%Y-%m-%d %H:%M:%S")
            );
        });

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

    #[test]
    fn test_update_task() {
        let mut task_list = Vec::new();
        let description = "Buy groceries";
        add_task(description, &mut task_list).unwrap();
        let id = task_list[0].id;
        let new_description = "Buy groceries and vegetables";
        update_task(id, new_description, &mut task_list).unwrap();
        assert_eq!(task_list[0].description, new_description);
        assert!(task_list[0].updated_at > task_list[0].created_at);
    }

    #[test]
    fn test_delete_task() {
        let mut task_list = Vec::new();
        add_task("Buy groceries", &mut task_list).unwrap();
        add_task("Buy vegetables", &mut task_list).unwrap();
        add_task("Buy fruits", &mut task_list).unwrap();
        delete_task(task_list[0].id, &mut task_list).unwrap();
        assert_eq!(task_list.len(), 2);
        assert_eq!(task_list[0].description, "Buy vegetables");
        assert_eq!(task_list[1].description, "Buy fruits");
    }

    #[test]
    fn test_mark_in_progress_task() {
        let mut task_list = Vec::new();
        add_task("Buy groceries", &mut task_list).unwrap();
        mark_in_progress_task(task_list[0].id, &mut task_list).unwrap();
        assert_eq!(task_list[0].status, TaskStatus::InProgress);
        assert!(task_list[0].updated_at > task_list[0].created_at);
    }

    #[test]
    fn test_mark_done_task() {
        let mut task_list = Vec::new();
        add_task("Buy groceries", &mut task_list).unwrap();
        mark_done_task(task_list[0].id, &mut task_list).unwrap();
        assert_eq!(task_list[0].status, TaskStatus::Done);
        assert!(task_list[0].updated_at > task_list[0].created_at);
    }
}
