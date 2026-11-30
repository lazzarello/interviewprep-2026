# Lab report: minimal async job queue

## Goal and scope

Build an interview-ready Rust job queue incrementally, with guidance and compiler
feedback rather than copying the completed demo. This lab covers one producer,
a bounded FIFO channel, one async worker, handler errors, and graceful draining.
It is not yet an independent reconstruction exercise.

References:
- [Lab ticket](../../.tickets/implement-async-job-queue.md)
- [Job queue guide](../JOB_QUEUES.md)
- [Full retry/DLQ demo](../async_job_queue.rs)

## Architecture

```text
Producer loop → tx → [channel buffer: capacity 2] → rx → Worker task
                                                          |
                                                   Job::process()
```

| Component | Responsibility |
| --- | --- |
| Producer | The `for` loop in `main` constructs and submits jobs. |
| Queue | Tokio's bounded `mpsc` channel stores waiting jobs. |
| `tx` | Sending handle used by the producer. |
| `rx` | Receiving handle owned exclusively by the worker. |
| Worker | `run_worker` receives jobs, awaits processing, and reports errors. |
| Handler | `Job::process` validates the payload and performs the job's work. |

The producer is not `tx`, and the queue is not `rx`: those are handles to the
same channel. MPSC means **multiple producers, single consumer**, although this
lab uses only one producer.

### Capacity and backpressure

Capacity 2 means two **waiting** jobs, not two running jobs. The worker awaits
one handler before receiving another, so at most one job is being processed.

If A is running and B and C fill the buffer, submitting D waits. When the worker
finishes A and takes B, a slot opens for D. D's submission can then finish; D's
processing still waits behind B and C.

`send(job).await` suspends the producer task when capacity is unavailable, not
the whole runtime thread. The pending send holds D; our sequential producer
cannot advance to E until that send finishes. There is no separate producer
queue. Arbitrarily many producer tasks could hold additional pending jobs, so
bounded channel capacity alone would not bound all producer memory.

### Ownership and async execution

- `Job` owns its payload as a `String`; a literal such as `"Hello World"` is a
  borrowed `&str`. `String::from(...)` explicitly creates the owned value.
- Sending transfers ownership of a job through the channel to the receiver.
- `recv(&mut self)` requires `mut rx`. Sending uses `&self`, so `tx` needs no `mut`.
- `run_worker(rx)` takes ownership of the receiver and returns a future.
  `tokio::spawn` schedules that future and returns a task handle.
- Awaiting the task handle gives a `Result` containing the worker's return value;
  the handle itself is not that value.
- The current-thread runtime supports cooperative tasks without a worker thread
  per job. The current handler only validates and prints; it has no internal
  suspension point and does not demonstrate concurrent I/O.

### Errors and shutdown

The handler returns `Result<(), String>`: empty payloads fail, others print and
succeed. The worker uses `if let Err(error)` to log failures and continue, rather
than propagating a job error with `?` and stopping the loop. Its returned count
includes **all completed handler attempts**, successful or failed.

Normal shutdown is:

```text
start worker → submit jobs → drop(tx) → drain buffer → await worker exit
```

Dropping the last sender closes submissions but preserves buffered jobs. The
receive loop ends only when all senders are gone and the buffer is empty.
Awaiting the worker prevents normal early exit and surfaces task failure,
including a panic. Main converts send/task errors to its `String` error type.

## Rust lessons from the implementation

- `if` is an expression: choose the differing payload first, then construct and
  send the job once instead of duplicating both branches.
- `job.process().await` is already an expression; wrapping it in parentheses is
  unnecessary. `Err(error)` uses parentheses as part of its matching pattern.
- `.await` obtains an async operation's result; `?` then propagates an error.
  The worker deliberately handles job errors locally instead.
- Extracting the receive loop into `run_worker` lets main and tests exercise the
  same implementation without introducing a generic job framework.

## Verification

Run from the repository root:

```sh
devenv shell -- cargo run --manifest-path job_queues/async_interview/Cargo.toml
devenv shell -- cargo test --manifest-path job_queues/async_interview/Cargo.toml
```

Both commands were run when writing this report. **All four tests passed.**

| Test | What it checks |
| --- | --- |
| `empty_payload_is_rejected` | Empty input returns the expected handler error. |
| `nonempty_payload_succeeds` | Valid input returns `Ok(())`. |
| `worker_exits_when_empty_channel_is_closed` | A closed, empty channel allows the worker task to exit without panicking. |
| `queued_jobs_are_drained_after_error_handler` | Two buffered jobs, invalid then valid, produce a handled count of 2 after closure. |

The last test intentionally sends both jobs **before starting the worker**, then
drops `tx`. Capacity 2 allows both sends to finish. This guarantees that the
worker starts with buffered work and closed input, testing draining and continued
processing after an error. The assertion observes the count, not individual IDs
or handler results.

In contrast, the demo starts the worker **before sending five jobs**, so a full
buffer cannot prevent execution from ever reaching the consumer. The verified
demo printed successful jobs 1, 2, 4, and 5 and reported an empty-payload error
for the configured invalid job 3. Success messages use stdout and errors use
stderr; their merged display order is not a reliable processing-order trace.

## Limits and remaining checks

- FIFO/no-overlap behavior follows from the channel and sequential receive loop;
  there is not yet a focused assertion of processed IDs, order, or duplicates.
- The demo shows progress beyond buffer capacity, but there is no focused test
  proving that a full channel's send stays pending until space becomes available.
- Worker panic propagation is implemented but not directly tested.
- The input capacity bounds waiting job count, not payload bytes. Payloads remain
  unbounded, and graceful shutdown waits indefinitely if a handler never finishes.
- The handler's printing is synchronous; blocking work would stall this runtime's
  sole thread rather than yield simply because the function is declared async.
- Jobs are in-memory and lost on process exit. There is no crash recovery or
  durable exactly-once guarantee.
- Multiple workers, retries, backoff, DLQ, persistence, deduplication, cancellation,
  and distributed behavior remain explicitly outside this lab's scope.

The current tests cover handler outcomes and shutdown/draining. They do not yet
cover every acceptance criterion in the ticket; no completion status was changed.
