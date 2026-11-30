use std::time::{Duration, Instant};

// define a data structure
struct TokenBucket {
    capacity: f64,
    tokens: f64,
    rate: f64,
    last_updated: Instant,
}

impl TokenBucket {
    // no self parameter because this is a constructor function
    fn new(rate: f64, capacity: f64, now: Instant) -> Result<Self, &'static str> {
        if !(rate.is_finite() && rate > 0.0) {
            Err("Rate must be finite and positive")
        } else if !(capacity.is_finite() && capacity >= 1.0) {
            Err("capacity must be finite and at least 1.0")
        } else {
            // this is a struct literal
            Ok(Self {
                rate,
                capacity,
                tokens: capacity,
                last_updated: now,
            })
        }
    }

    // try to acquire a token, return true/false
    fn try_acquire(&mut self, now: Instant) -> bool {
        self.refill(now);
        // spending tokens only needs to check if there are enough to spend
        if self.tokens >= 1.0 {
            // spend token
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    fn refill(&mut self, now: Instant) {
        let elapsed = now.duration_since(self.last_updated).as_secs_f64();
        let added_tokens = self.rate * elapsed;
        let balance = self.tokens + added_tokens;
        self.tokens = self.capacity.min(balance);
        self.last_updated = now;
    }

    // a request costs one token so we need to wait missing / rate if we can't spend a token.
    fn wait_seconds(&self) -> f64 {
        if self.tokens >= 1.0 {
            0.0
        } else {
            let missing_tokens = 1.0 - self.tokens;
            missing_tokens / self.rate
        }
    }

    // an asynchronous method that waits until it can spend one token
    async fn acquire(&mut self) {
        loop {
            if self.try_acquire(Instant::now()) {
                return;
            } else {
                let wait: f64 = self.wait_seconds();
                tokio::time::sleep(Duration::from_secs_f64(wait)).await;
            }
        }
    }
}

// use the conconcurency flavor over the multi-threaded flavor
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // create bucket and empty it
    let now = Instant::now();
    let mut empty_bucket = TokenBucket::new(2.0, 3.0, now).unwrap();
    // loop three times (zero to three exclusive)
    for _ in 0..3 {
        assert!(empty_bucket.try_acquire(now));
    }
    assert_eq!(empty_bucket.tokens, 0.0);

    // test async acquire and waiting heartbeat
    let begining = Instant::now();
    // create a future with these statements but do not execute them
    let heartbeat = async {
        // run ten (one through three inclusive) ticks at 10 per second
        for tick in 1..=10 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            println!("Heartbeat {tick}");
        }
    };
    // run both futures concurrently
    tokio::join!(empty_bucket.acquire(), heartbeat);
    println!(
        "Remaining tokens : {:.6} after {:.3}",
        empty_bucket.tokens,
        begining.elapsed().as_secs_f64()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_three_requests_then_rejects() {
        let start = Instant::now();

        let mut bucket = TokenBucket::new(2.0, 3.0, start).unwrap();
        assert!(bucket.try_acquire(start));
        assert!(bucket.try_acquire(start));
        assert!(bucket.try_acquire(start));
        assert!(!bucket.try_acquire(start));
        assert_eq!(bucket.tokens, 0.0);
    }

    #[test]
    fn reject_refill_when_half_token_is_available() {
        let start = Instant::now();

        let mut bucket = TokenBucket::new(2.0, 3.0, start).unwrap();
        bucket.tokens = 0.5;
        assert!(!bucket.try_acquire(start));
        assert_eq!(bucket.tokens, 0.5);
    }

    #[test]
    fn refill_over_time_without_exceeding_capacity() {
        let start = Instant::now();
        let mut bucket = TokenBucket::new(2.0, 3.0, start).unwrap();
        bucket.tokens = 0.5;
        let later = bucket.last_updated + Duration::from_millis(250);
        assert!(bucket.try_acquire(later));
        assert_eq!(bucket.tokens, 0.0);
        assert!(!bucket.try_acquire(later));
        assert_eq!(bucket.tokens, 0.0);
        let after_idle = later + Duration::from_secs(10);
        assert!(bucket.try_acquire(after_idle));
        assert!(bucket.try_acquire(after_idle));
        assert!(bucket.try_acquire(after_idle));
        assert!(!bucket.try_acquire(after_idle));
        assert_eq!(bucket.tokens, 0.0);
    }

    #[test]
    fn calculates_wait_from_missing_tokens() {
        let start = Instant::now();
        let mut bucket = TokenBucket::new(2.0, 3.0, start).unwrap();
        bucket.tokens = 0.0;
        assert_eq!(bucket.wait_seconds(), 0.5);
        bucket.tokens = 0.5;
        assert_eq!(bucket.wait_seconds(), 0.25);
        bucket.tokens = 1.0;
        assert_eq!(bucket.wait_seconds(), 0.0);
    }
}
