use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn run(store: Ordering, load: Ordering) -> (bool, bool) {
    let x = Arc::new(AtomicBool::new(false));
    let y = Arc::new(AtomicBool::new(false));

    let x1 = Arc::clone(&x);
    let y1 = Arc::clone(&y);

    let t1 = thread::spawn(move || {
        x1.store(true, store);
        y1.load(load)
    });

    let x2 = Arc::clone(&x);
    let y2 = Arc::clone(&y);

    let t2 = thread::spawn(move || {
        y2.store(true, store);
        x2.load(load)
    });

    (t1.join().unwrap(), t2.join().unwrap())
}

fn main() {
    for _ in 0..1_000_000 {
        let (r1, r2) = run(Ordering::SeqCst, Ordering::SeqCst);

        if !r1 && !r2 {
            println!("SeqCst broke: false, false");
            return;
        }
    }

    println!("SeqCst: false, false never occurred");

    for _ in 0..1_000_000 {
        let (r1, r2) = run(Ordering::Release, Ordering::Acquire);

        if !r1 && !r2 {
            println!("Acquire/Release: false, false!");
            return;
        }
    }

    println!("Acquire/Release: false, false not observed");
}
