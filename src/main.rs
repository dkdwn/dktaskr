use rand::Rng;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

fn tasks_path() -> PathBuf {
    let dir = dirs::data_dir().expect("no data dir").join("dktaskr");
    fs::create_dir_all(&dir).expect("cannot create data dir");
    dir.join("tasks.json")
}

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: u32,
    title: String,
    desc: String,
    status: Status,
    priority: String,
}

#[derive(Serialize, Deserialize, Debug)]
enum Status {
    Todo,
    Done,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut action = args.next();
    let mut tasks = load_tasks();

    match action.as_deref() {
        Some("add") => {
            let Some(title) = args.next() else {
                eprintln!("Title not specified, usage: dktaskr add <title>");
                std::process::exit(1);
            };
            let mut desc = None;
            let mut priority = None;
            while let Some(flag) = args.next() {
                match flag.as_str() {
                    "--desc" => desc = args.next(),
                    "--priority" => priority = args.next(),
                    other => {
                        eprintln!("Unknown option");
                        std::process::exit(1);
                    }
                }
            }
            let desc = desc.unwrap_or_default();
            let priority = priority.unwrap_or_else(|| "medium".into());
            let n: u32 = rand::random();
            let mut task = Task {
                id: { n },
                title: { title },
                desc: { desc },
                priority: { priority },
                status: Status::Todo,
            };
            println!("Task {} added:\n {task:#?}", task.title);
            tasks.push(task);
            save_tasks(&tasks);
        }
        Some("done") => {
            let Some(id) = args.next().and_then(|s| s.parse::<u32>().ok()) else {
                eprintln!("Usage: dktaskr done <id>");
                std::process::exit(1);
            };
            let Some(task) = tasks.iter_mut().find(|t| t.id == id) else {
                eprintln!("Not task with id: {id}");
                std::process::exit(1);
            };
            task.status = Status::Done;
            println!("The task id: {id} was marked Done succesfully !");
            save_tasks(&tasks);
        }
        Some("list") => {
            if tasks.is_empty() {
                println!(
                    "No tasks yet, add one: dktaskr add <title> --desc <description> --priority <priority>"
                );
                return;
            }
            for t in &tasks {
                let mark = match t.status {
                    Status::Todo => "[ ]",
                    Status::Done => "[x]",
                };
                println!(
                    "Id: {:>3}\n {mark} {}\n Description: {}",
                    t.id, t.title, t.desc
                );
            }
        }
        Some("search") => {
            let Some(query) = args.next() else {
                eprintln!("Usage: dktaskr search <query>");
                std::process::exit(1);
            };
            let query = query.to_lowercase();

            let results: Vec<&Task> = tasks
                .iter()
                .filter(|t| t.title.to_lowercase().contains(&query))
                .collect();
            if results.is_empty() {
                println!("The requested task was not found");
            };
            for t in results {
                println!(
                    "Task found:\n ID: {:>3}\n Title: {}\n Description: {}",
                    t.id, t.title, t.desc
                );
            }
        }
        Some("delete") => {}
        None => {
            help();
            std::process::exit(1);
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            help();
            std::process::exit(1);
        }
    }
}

fn help() {
    println!(
        "Dktaskr\n\
         \n\
         dktaskr is a minimalist Rust CLI tool to create tasks and organize them with various parameters.\n\
         \n\
         Usage:\n  \
           dktaskr add <title> --priority high|medium|low\n\
         \n\
         New tasks are marked as Todo by default. To mark one as done:\n  \
           dktaskr task list       # get the task id\n  \
           dktaskr done <id>"
    );
}

fn load_tasks() -> Vec<Task> {
    match fs::read_to_string(tasks_path()) {
        Ok(content) => serde_json::from_str(&content).expect("tasks.json is corrupted"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(), // premier lancement
        Err(e) => panic!("cannot read tasks.json: {e}"),
    }
}

fn save_tasks(tasks: &[Task]) {
    let json = serde_json::to_string_pretty(tasks).expect("serialization failed");
    fs::write(tasks_path(), json).expect("cannot write tasks.json");
}
