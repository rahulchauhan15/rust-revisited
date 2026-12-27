struct Task {
    id: u32,
    title: String,
    completed: bool,
}

fn print_counts(tasks: &[Task]) {
    let mut completed = 0;
    for task in tasks {
        if task.completed {
            completed += 1;
        }
    }
    let pending = tasks.len() - completed;
    println!("Completed: {completed}, pending: {pending}");
}

fn complete_by_id(tasks: &mut [Task], target_id: u32) {
    for task in tasks {
        if task.id == target_id {
            if task.completed {
                println!("#{target_id} is already complete.");
            } else {
                task.completed = true;
                println!("Completed #{target_id}: {}", task.title);
            }
            return;
        }
    }
    println!("Task #{target_id} not found.");
}

fn archive_task(task: Task) {
    let title = task.title;
    // println!("{}", task.title); // E0382: title now owns the text.
    println!("Archived #{}: {title}", task.id);
}

fn main() {
    let mut tasks = [
        Task {
            id: 10,
            title: String::from("Draft notes"),
            completed: true,
        },
        Task {
            id: 12,
            title: String::from("Review notes"),
            completed: false,
        },
        Task {
            id: 15,
            title: String::from("Share notes"),
            completed: false,
        },
    ];

    print_counts(&tasks);
    complete_by_id(&mut tasks, 12);
    complete_by_id(&mut tasks, 12);
    complete_by_id(&mut tasks, 99);
    print_counts(&tasks);

    // The tracker is closing, so we can give up ownership of the array.
    for task in tasks {
        if task.completed {
            archive_task(task);
        }
    }
}
