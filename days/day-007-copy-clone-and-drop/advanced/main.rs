struct Job {
    name: String,
}

impl Drop for Job {
    fn drop(&mut self) {
        println!("Dropping job {}", self.name);
    }
}

fn main() {
    {
        let job = Job {
            name: String::from("backup"),
        };
        println!("Job created: {}", job.name);
        let transferred_job = job;
        println!("Job ownership transferred: {}", transferred_job.name);
        // `job` cannot be used now. The Job remains alive as `transferred_job`.
    } // The current owner leaves scope; the Drop implementation runs here.

    let explicit = Job {
        name: String::from("cleanup"),
    };
    drop(explicit); // std::mem::drop consumes the value and drops it now.
}
