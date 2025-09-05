# MiniQueue Scheduler (September 2025)

Systems-focused Rust project that models a tiny FIFO scheduler used by worker services.

## Features
- FIFO queue abstraction with enqueue/dequeue semantics.
- Minimal executable to simulate job processing.
- Unit tests validating ordering and queue depth.
- Linting and CI checks for Rust quality gates.

## Architecture
```
[main.rs demo] --> [Scheduler lib] --> [VecDeque<Job>]
                       |
                       +--> [queue depth + run_next]
```

## Setup
```bash
cargo build
```

## Usage
```bash
cargo run
```

## Tests
```bash
cargo test
```

## Demo
```bash
make demo
```

## Future Work
- Add priority queues and delayed jobs.
- Add worker thread pool simulation.
- Add metrics export for queue depth.
