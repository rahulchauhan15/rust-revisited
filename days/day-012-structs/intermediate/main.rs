struct Task {
    id: u32,
    title: String,
    completed: bool,
}

fn display_task(task: &Task) {
    let status = if task.completed {
        "completed"
    } else {
        "pending"
    };
    println!("#{} {} ({status})", task.id, task.title);
}

fn mark_completed(task: &mut Task) {
    task.completed = true;
}

fn main() {
    let mut task = Task {
        id: 12,
        title: String::from("Review notes"),
        completed: false,
    };

    display_task(&task);
    mark_completed(&mut task);
    display_task(&task);
}
