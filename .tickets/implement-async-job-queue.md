# Implement a minimal async job queue in Rust

## Goal

Lee independently implements and explains an interview-ready, in-memory async
job queue in `job_queues/async_interview/`, with step-by-step guidance.
Use `job_queues/JOB_QUEUES.md` and `job_queues/async_job_queue.rs` as references,
not code to copy. Leave the completed demo unchanged.

## Proposed scope

- One producer and one async worker.
- A concrete job payload and a simple async handler; no generic job framework.
- Bounded FIFO input: submission waits when the queue is full rather than dropping jobs.
- Each accepted job is handled once during normal execution.
- A handler error is reported without stopping subsequent jobs; no retries yet.
- Graceful shutdown: close submissions, drain accepted jobs, and await worker exit.
- Use Tokio in the nested crate, following the root dependency conventions.

## Lab passes

1. Explain producer, queue, and worker roles; trace a few jobs by hand.
2. Define the job payload and handler, then connect submission to one worker.
3. Add graceful draining and surface worker task failures.
4. Add focused checks and explain ownership, ordering, resource limits, and failure behavior.

Lee writes the exercise logic. Introduce Rust syntax as needed, one small step at
a time; do not paste the reference implementation or prefill the solution.

## Acceptance criteria

- [ ] Multiple jobs are handled in submission order, without overlap or duplicates.
- [ ] Full input applies backpressure; accepted jobs are not silently dropped.
- [ ] A handler error does not prevent the next job from running.
- [ ] Closing an empty queue exits; closing with pending jobs drains them before exit.
- [ ] The caller awaits the worker and observes task failure rather than detaching it.
- [ ] Focused tests cover ordering, backpressure, handler errors, and shutdown.
- [ ] Lee can explain queued → running → completed/failed, who owns each job,
      what bounds memory, and what happens if the process crashes.

Run from the repository root:

```sh
devenv shell -- cargo run --manifest-path job_queues/async_interview/Cargo.toml
devenv shell -- cargo test --manifest-path job_queues/async_interview/Cargo.toml
```

## Explicitly deferred

Multiple workers, retries/backoff/jitter, delayed scheduling, DLQ, job status
handles, deduplication, persistence, cancellation, and distributed guarantees.
The input capacity bounds queued jobs, not an unbounded payload size; jobs are
lost on process exit, and handlers must finish for graceful draining to finish.
