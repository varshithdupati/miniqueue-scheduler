use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: u32,
    pub label: String,
}

#[derive(Default)]
pub struct Scheduler {
    queue: VecDeque<Job>,
}

impl Scheduler {
    pub fn enqueue(&mut self, job: Job) {
        self.queue.push_back(job);
    }

    pub fn run_next(&mut self) -> Option<Job> {
        self.queue.pop_front()
    }

    pub fn depth(&self) -> usize {
        self.queue.len()
    }
}

#[cfg(test)]
mod tests {
    use super::{Job, Scheduler};

    #[test]
    fn fifo_order_is_preserved() {
        let mut scheduler = Scheduler::default();
        scheduler.enqueue(Job { id: 1, label: "first".into() });
        scheduler.enqueue(Job { id: 2, label: "second".into() });

        assert_eq!(scheduler.run_next().unwrap().id, 1);
        assert_eq!(scheduler.run_next().unwrap().id, 2);
    }

    #[test]
    fn depth_reflects_queue_state() {
        let mut scheduler = Scheduler::default();
        assert_eq!(scheduler.depth(), 0);

        scheduler.enqueue(Job { id: 10, label: "compile".into() });
        assert_eq!(scheduler.depth(), 1);
    }
}
