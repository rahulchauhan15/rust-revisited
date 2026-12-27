struct Task {
    id: u32,
    title: String,
    completed: bool,
}

fn main() {
    let mut task = Task {
        id: 12,
        title: String::from("Review notes"),
        completed: false,
    };

    println!("Task #{}: {}", task.id, task.title);
    println!("Completed before review: {}", task.completed);
    task.completed = true;
    println!("Completed after review: {}", task.completed);
}
