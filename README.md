# Task CLI

A simple command-line task management application written in Rust. Manage your tasks with ease - add, update, delete, and track the status of your tasks.

> This project is based on the [Task Tracker project](https://roadmap.sh/projects/task-tracker) from roadmap.sh.

## Features

- ✅ **Add tasks** - Create new tasks with descriptions
- ✏️ **Update tasks** - Modify task descriptions
- 🗑️ **Delete tasks** - Remove tasks by ID
- 📊 **Status management** - Mark tasks as to-do, in-progress, or done
- 📋 **List tasks** - View all tasks or filter by status
- 💾 **Persistent storage** - Tasks are saved to `tasks.json`
- ⏰ **Timestamps** - Automatic tracking of creation and update times

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- Cargo (comes with Rust)

### Build from Source

```bash
# Clone the repository (if applicable)
# git clone <repository-url>
# cd task-cli

# Build the project
cargo build --release

# The executable will be in target/release/task-cli (or task-cli.exe on Windows)
```

### Run Directly

```bash
# Run without building
cargo run -- <command> [arguments]
```

## Usage

### Add a Task

Create a new task with a description.

```bash
cargo run -- add "Buy groceries"
# or if built:
./target/release/task-cli add "Buy groceries"
```

**Output:**
```
Task added successfully: (ID: 1)
```

### Update a Task

Update the description of an existing task by its ID.

```bash
cargo run -- update <id> "New description"
```

**Example:**
```bash
cargo run -- update 1 "Buy groceries and vegetables"
```

**Output:**
```
Task updated successfully: (ID: 1)
```

### Delete a Task

Remove a task by its ID.

```bash
cargo run -- delete <id>
```

**Example:**
```bash
cargo run -- delete 1
```

**Output:**
```
Task deleted successfully: (ID: 1)
```

### Mark Task as In Progress

Change a task's status to "in-progress".

```bash
cargo run -- mark-in-progress <id>
```

**Example:**
```bash
cargo run -- mark-in-progress 1
```

**Output:**
```
Task marked as in progress successfully: (ID: 1)
```

### Mark Task as Done

Mark a task as completed.

```bash
cargo run -- mark-done <id>
```

**Example:**
```bash
cargo run -- mark-done 1
```

**Output:**
```
Task marked as done successfully: (ID: 1)
```

### List Tasks

View all tasks or filter by status.

```bash
# List all tasks
cargo run -- list

# Filter by status (todo, in-progress, or done)
cargo run -- list todo
cargo run -- list in-progress
cargo run -- list done
```

**Example Output:**
```
Task ID: 1
Description: Buy groceries
Status: to-do
Created At: 2025-11-23 17:12:02
Updated At: 2025-11-23 17:43:46

Task ID: 2
Description: Laundry clothes
Status: done
Created At: 2025-11-23 17:43:14
Updated At: 2025-11-23 18:12:45
```

## Task Status

Tasks can have one of three statuses:

- **to-do** - Newly created tasks (default)
- **in-progress** - Tasks currently being worked on
- **done** - Completed tasks

## Data Storage

Tasks are stored in a JSON file named `tasks.json` in the current working directory. The file is automatically created on first use.

**Example task structure:**
```json
{
  "id": 1,
  "description": "Buy groceries",
  "status": "to-do",
  "createdAt": "2025-11-23T17:12:02.726148500+07:00",
  "updatedAt": "2025-11-23T17:43:46.283439900+07:00"
}
```

## Testing

Run the test suite:

```bash
cargo test
```

The project includes tests for:
- Adding tasks
- Updating tasks
- Deleting tasks
- Marking tasks as in-progress
- Marking tasks as done

## Project Structure

```
task-cli/
├── Cargo.toml          # Project dependencies and metadata
├── Cargo.lock          # Locked dependency versions
├── README.md           # This file
├── src/
│   ├── main.rs         # Entry point
│   └── lib.rs          # Core library code
└── tasks.json          # Task storage (created at runtime)
```

## Dependencies

- **chrono** (0.4.42) - Date and time handling with serde support
- **serde** (1.0.228) - Serialization framework
- **serde_json** (1.0.145) - JSON serialization/deserialization

## Error Handling

The application provides clear error messages for common issues:

- Missing arguments
- Invalid task IDs
- Task not found errors
- File I/O errors

## License

This project is open source and available for personal and educational use.

## Contributing

Contributions are welcome! Feel free to submit issues or pull requests.

