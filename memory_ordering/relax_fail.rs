fn main() {
    let mut zeros = 0;

    for _ in 0..1_000_000 {
        if run(Ordering::Relaxed, Ordering::Relaxed) == 0 {
            zeros += 1;
        }
    }

    println!("Saw data = 0: {zeros} times");
}

fn run(store_order: Ordering, load_order: Ordering) -> i32 {
    let shared = Arc::new(Shared {
        data: AtomicI32::new(0),
        ready: AtomicBool::new(false),
    });

    let s = Arc::clone(&shared);
    let writer = thread::spawn(move || {
        s.data.store(42, Ordering::Relaxed);
        s.ready.store(true, store_order);
    });

    let s2 = Arc::clone(&shared);
    let reader = thread::spawn(move || {
        while !s2.ready.load(load_order) {
            std::hint::spin_loop();
        }
        s2.data.load(Ordering::Relaxed)
    });

    writer.join().unwrap();
    reader.join().unwrap()
}
