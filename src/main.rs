use miniqueue_scheduler::{Job, Scheduler};

fn main() {
    let mut scheduler = Scheduler::default();
    scheduler.enqueue(Job { id: 1, label: "Warm up worker".into() });
    scheduler.enqueue(Job { id: 2, label: "Process queue".into() });

    println!("MiniQueue demo starting ({} jobs)", scheduler.depth());
    while let Some(job) = scheduler.run_next() {
        println!("running job #{}: {}", job.id, job.label);
    }
}
