use std::thread;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use std::time::Duration;

static GLOBAL_THREADS_COUNT: AtomicUsize = AtomicUsize::new(0);

fn main() {
    GLOBAL_THREADS_COUNT.fetch_add(1, Ordering::Relaxed);

    thread::scope(|s| {
        for _ in 0..40 {
            s.spawn(|| {
                GLOBAL_THREADS_COUNT.fetch_add(1, Ordering::Relaxed);
                std::thread::sleep(Duration::from_secs(1));
            });
        }
    });

    dbg!(&GLOBAL_THREADS_COUNT);
}
