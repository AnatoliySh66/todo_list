#[derive(Debug)]
struct Task {
    title: String,
    completed: bool,
}

fn print_tasks(tasks: &Vec<Task>) {
    for task in tasks {
        let status = if task.completed { "✅" } else { "❌" };
        println!("{} {}", status, task.title);
    }
}

fn main_01() {
    let tasks = vec![
        Task {
            title: "Выучить Rust".to_string(),
            completed: false,
        },
        Task {
            title: "Написать To-Do List".to_string(),
            completed: true,
        },
    ];

    println!("Мои задачи:");
    print_tasks(&tasks);
}
