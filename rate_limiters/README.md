# Token Bucket Rate Limiter — Lab Report

## Goal and outcome

The [ticket](../.tickets/implement_rate_limiter.md) asks for a Rust token bucket,
using the existing async implementation as a reference while Lee implements the
lab step by step. It does not require shared concurrent callers or full feature
parity with the reference.

We built the algorithm from synchronous spending and refill, then added async
waiting with Tokio. Lee wrote the implementation and extracted its checks into
unit tests with step-by-step assistance. This is a completed guided lab;
reconstruction without looking at the code has not been assessed. This report
does not change the ticket's status.

## Files and runnable targets

| File | Purpose |
| --- | --- |
| [`token_bucket/src/main.rs`](token_bucket/src/main.rs) | Lee's implementation, heartbeat demonstration, and four unit tests |
| [`token_bucket/src/demo_async.rs`](token_bucket/src/demo_async.rs) | Moved reference implementation, with its own eight tests |
| [`token_bucket/Cargo.toml`](token_bucket/Cargo.toml) | Separate package configuration and binary registration |

Cargo automatically discovers `src/main.rs` as the `token_bucket` binary. An
explicit `[[bin]]` entry registers `src/demo_async.rs` as `demo_async`.
`default-run = "token_bucket"` keeps the lab as the default executable. This is
not a `mod demo_async` declaration: the reference is a separate executable.

Run these commands **from the repository root**, through its devenv environment.

Run the lab:

```sh
devenv shell -- cargo run --manifest-path rate_limiters/token_bucket/Cargo.toml
```

Run only the lab's unit tests:

```sh
devenv shell -- cargo test --manifest-path rate_limiters/token_bucket/Cargo.toml --bin token_bucket
```

Run the reference:

```sh
devenv shell -- cargo run --manifest-path rate_limiters/token_bucket/Cargo.toml --bin demo_async
```

Run the reference's tests:

```sh
devenv shell -- cargo test --manifest-path rate_limiters/token_bucket/Cargo.toml --bin demo_async --features tokio/test-util
```

The reference uses paused Tokio time in its tests. The package currently does
not enable `test-util` in a dev-dependency, so the last command enables it
explicitly. An unqualified `cargo test` for this package also compiles the
reference tests and needs that feature. Dependencies from the root package do
not automatically apply to this nested package.

## Algorithm: state, rules, and formulas

A token is permission to perform a request. Each request costs **one whole
token**. Completing a request does not return that token; elapsed time earns new
tokens instead.

| Field | Meaning |
| --- | --- |
| `capacity` | Maximum balance; permits a burst after idle time |
| `tokens` | Current accounted balance, including fractional credit |
| `rate` | Tokens earned per second |
| `last_updated` | Timestamp through which refill has been accounted for |

`new(rate, capacity, now)` validates the settings and starts the bucket full.
Rate must be finite and positive. Capacity must be finite and at least `1.0`,
because our fixed-cost requests could never fit in a smaller bucket.

### Spending

`try_acquire(now)` refills first, then checks whether at least `1.0` token is
available. On success it subtracts one and returns `true`. Otherwise it returns
`false` without spending anything.

A balance greater than zero is not sufficient: spending one token from `0.5`
would make the balance negative. Refill limits the maximum balance; spending
checks whether there is enough credit.

### Refilling

```text
elapsed      = now - last_updated
added tokens = elapsed seconds × tokens per second
new balance  = min(capacity, old balance + added tokens)
```

For valid settings, balances, and chronological timestamps, the invariant is:

```text
0 ≤ tokens ≤ capacity
```

We derived the arithmetic from three rules: earn credit for elapsed time, keep
the previous credit, and cap the total. There is no requirement that refill be
written without branches. `capacity.min(balance)` expresses the same choice as
an `if` that selects capacity when the calculated balance is too large.

**Always advance `last_updated` after accounting for elapsed time.** This includes
refills followed by rejection. Starting empty at two tokens per second:

- At 250 ms, refill credits `0.5` tokens and acquisition is rejected.
- At 500 ms, only the next 250 ms should contribute another `0.5` tokens.
- Leaving the timestamp unchanged would credit the earlier interval again,
  incorrectly producing `1.5` tokens instead of `1.0`.

Rejection means no token was spent, not that refill left all state unchanged.
There is no background worker updating the balance; refill is calculated when
requested.

### Calculating a wait

`wait_seconds(&self)` only reads the current accounted balance. It does not
refill, spend, or sleep.

```text
if at least one token is available: wait = 0
otherwise: wait = (1 - available tokens) / tokens per second
```

At two tokens per second:

| Available balance | Missing tokens | Wait in seconds |
| --- | --- | --- |
| `0.0` | `1.0` | `0.5` |
| `0.5` | `0.5` | `0.25` |
| `1.0` | `0.0` | `0.0` |

Inside `acquire`, `try_acquire` has just refilled before this calculation is used.
A standalone call to `wait_seconds` does not account for time since the last
refill.

### Async acquisition

The acquisition loop is:

```text
try acquiring at the current time
  success → return
  rejection → calculate wait → await timer → retry
```

Sleeping does not itself update the balance or guarantee acquisition. The next
attempt refills using the actual elapsed time and only returns after spending a
token. Waiting was first implemented with `thread::sleep`, then changed to
`tokio::time::sleep(...).await` so it would not block the runtime thread.

Each refill and acquisition attempt takes **O(1) work and O(1) extra space**.
The waiting method can perform multiple attempts, and its wall-clock duration
depends on the shortage and scheduling; it is not a constant-time wait.

## Rust concepts practiced

- **Structs and fields:** `TokenBucket` groups the settings and mutable state.
- **Borrowing:** `&mut self` permits changing the balance and timestamp. The
  caller needs a mutable binding such as `let mut bucket`. `&self` suffices for
  the read-only wait calculation.
- **Associated constructor function:** `new` has no `self` parameter because it
  creates a bucket. `Result<Self, &'static str>` returns either a bucket or a
  fixed error message.
- **Struct literals:** `TokenBucket { ... }` constructs directly and does not
  invoke `new`. `last_updated: now` assigns the argument to that field. Field-init
  shorthand such as `rate,` means `rate: rate,`.
- **Validation logic:** a valid rate is finite **and** positive. Rejecting
  `!(rate.is_finite() && rate > 0.0)` keeps that English requirement visible.
  It also rejects the same inputs as the non-finite **or** non-positive form.
- **Return values:** `try_acquire` returns a boolean suitable for `assert!`.
  `acquire` returns unit, `()`, after success, so it is called with `.await`, not
  placed inside a boolean assertion.
- **Control flow:** `return` exits the function; `break` exits the nearest loop.
  Either works in the current acquisition method because nothing follows its
  loop.
- **Test structure:** `assert!` and `assert_eq!` stayed the same when checks moved
  out of `main`. `#[test]` registers each test, `#[cfg(test)]` gates the test
  module, and `use super::*` imports the parent module's items. Child unit tests
  can access private fields to arrange a particular balance.

## What the async demonstration shows

`main` constructs a full bucket at two tokens per second with capacity three,
then spends the three initial tokens at one timestamp. This uses the constructor
without changing its full-start contract.

`#[tokio::main(flavor = "current_thread")]` creates a single-threaded async
runtime. An async block defines the heartbeat future. `tokio::join!` then runs
acquisition and the heartbeat concurrently in the same task; it does not spawn
threads.

The current heartbeat performs **ten 100 ms sleeps**, printing after each one.
The expected sequence is:

| Approximate elapsed time | Acquisition | Heartbeat |
| --- | --- | --- |
| Start | Empty bucket; awaiting refill time | Awaiting first tick |
| 0.5 seconds | Refills, spends one token, and returns | Around tick five |
| 1 second | Already complete; not restarted | Tenth tick, then completes |

`join!` returns only after **both** futures complete. Completion order follows
their progress and timing, not their argument order. The final elapsed-time
print therefore measures the whole demonstration, not acquisition alone.

A small remaining fraction is expected: sleeping and scheduling can take
slightly longer than the calculated minimum, earning slightly more than one
token before acquisition spends one. Printed precision can hide that extra
time. No refill is called after acquisition completes, so the final stored
balance does not include the remaining heartbeat interval.

This is async **timer waiting**, not network I/O. Switching to a multi-threaded
runtime would not by itself make the two `join!` branches run in parallel.

## Tests and verification

Each unit test has independent setup. Explicit `Instant` values and added
`Duration`s represent elapsed time without real sleeps or an async runtime.
Setting `bucket.tokens = 0.5` arranges the fractional-balance case; it does not
change the one-token request cost.

| Lab test | Behavior checked |
| --- | --- |
| `allow_three_requests_then_rejects` | Three immediate successes, fourth rejection, balance zero |
| `reject_refill_when_half_token_is_available` | Despite its current name, checks request rejection at half a token and no spending |
| `refill_over_time_without_exceeding_capacity` | Quarter-second refill, no additional credit at the same timestamp, capacity-capped burst after ten seconds |
| `calculates_wait_from_missing_tokens` | Empty, half-token, and sufficient balances give the expected waits |

Verification while preparing this report:

- Lab target: **4 tests passed, 0 failed**.
- Reference target with `tokio/test-util`: **8 tests passed, 0 failed**. These are
  reference tests, not additional coverage of Lee's implementation.
- Lab executable: printed all ten heartbeats and completed normally. One run
  ended with `Remaining tokens : 0.004085 after 1.013`. Timing and the fractional
  remainder vary; this is an observation, not an exact timing assertion.

The heartbeat is a demonstration of progress during the wait, not an automated
regression test for that behavior. The reference executable itself was not run
as part of this report's verification.

## Scope, limitations, and possible follow-up

The lab covers a local bucket with a fixed one-token request cost. It does not
implement the reference's variable request costs, shared concurrent callers,
mode overrides, or structured rate-limit errors. Those are extensions, not
missing acceptance criteria from this ticket.

Known boundaries:

- Constructor validation has been implemented but does not yet have dedicated
  tests in the lab target.
- Async acquisition has a runnable demonstration, but no automated async test
  in the lab target.
- Explicit timestamps must move forward or stay equal. The lab does not reject
  backwards timestamps; moving the accounting timestamp backwards can lead to
  counting time twice.
- `acquire` uses `Duration::from_secs_f64`, which can panic for an unrepresentable
  wait. A tiny accepted positive rate such as `1e-300` can produce such a wait
  after the bucket is emptied. Checked conversion and error propagation would
  be needed to handle that case.
- State is process-local. The exclusive mutable borrow is not a shared-bucket
  synchronization mechanism for multiple callers.

A later reconstruction without looking at the implementation would assess
independent recall and reasoning. It is separate from this guided completion;
no claim of independent mastery is made here.
