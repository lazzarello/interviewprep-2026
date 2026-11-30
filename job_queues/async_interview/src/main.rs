use tokio::sync::mpsc;

struct Job {
    id: u64,
    payload: String,
}

impl Job {
    // define a job handler
    async fn process(self) -> Result<(), String> {
        if self.payload.is_empty() {
            Err(String::from("Empty payload"))
        } else {
            println!("Job ID: {} with payload: {}", self.id, self.payload);
            Ok(())
        }
    }
}

async fn run_worker(mut rx: mpsc::Receiver<Job>) -> usize {
    let mut counter: usize = 0;

    // loop over jobs to receive async. Here job is a Job type from the rx channel
    while let Some(job) = rx.recv().await {
        // conditionally process job async or return an error
        if let Err(error) = job.process().await {
            eprintln!("Job failed: {error}");
        }
        counter += 1;
    }
    counter
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), String> {
    // create a bounded channel with tokio multi-producer, single-consumer for Queue
    let (tx, rx) = mpsc::channel::<Job>(2);
    let worker = tokio::spawn(run_worker(rx));
    // Producer loop
    // Send five jobs! one with an error.
    for id in 1..=5 {
        let payload = if id == 3 { "" } else { "Hello World" };
        // use a static struct constructor
        let job = Job {
            id,
            payload: String::from(payload),
        };
        // await when the tx handle's shared buffer is full
        tx.send(job).await.map_err(|error| error.to_string())?;
    }
    // tx.send(job).await.map_err(|error| error.to_string())?;
    drop(tx);
    // await for the worker for finish or error
    worker.await.map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn empty_payload_is_rejected() {
        let job = Job {
            id: 1,
            payload: String::from(""),
        };
        let result = job.process().await;
        assert_eq!(result, Err(String::from("Empty payload")));
    }

    #[tokio::test]
    async fn nonempty_payload_succeeds() {
        let job = Job {
            id: 1,
            payload: String::from("Hello World"),
        };
        let result = job.process().await;
        assert_eq!(result, Ok(()));
    }

    #[tokio::test]
    async fn worker_exits_when_empty_channel_is_closed() {
        let (tx, rx) = mpsc::channel::<Job>(2);
        let worker = tokio::spawn(run_worker(rx));
        drop(tx);
        worker.await.expect("worker should exit without panicking");
    }

    #[tokio::test]
    async fn queued_jobs_are_drained_after_error_handler() {
        let (tx, rx) = mpsc::channel::<Job>(2);
        for id in 1..=2 {
            let payload = if id == 1 { "" } else { "Hello World" };
            let job = Job {
                id,
                payload: String::from(payload),
            };
            tx.send(job).await.expect("reciever should still be open");
        }
        drop(tx);
        let worker = tokio::spawn(run_worker(rx));
        let count = worker.await.expect("worker should not panic");
        assert_eq!(count, 2);
    }
}
