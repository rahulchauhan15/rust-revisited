fn print_task(task: &str) {
    println!("Task: {task}");
}

// Capacity belongs to the String's buffer.
fn spare_bytes(task: &String) -> usize {
    task.capacity() - task.len()
}

fn mark_urgent(task: &mut String) {
    task.push_str(" (urgent)");
}

fn into_reminder(mut task: String) -> String {
    task.push_str(" due today");
    task
}

fn main() {
    let mut task = String::from("Review notes");
    print_task("Call Mira");
    print_task(&task);
    print_task(&task[..6]);

    println!("Spare bytes: {}", spare_bytes(&task));
    mark_urgent(&mut task);
    print_task(&task);

    let reminder = into_reminder(task);
    // println!("{task}"); // E0382: into_reminder took ownership of task.
    println!("Reminder: {reminder}");
}
