use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::thread;

struct Shared {
    data: AtomicI32,
    ready: AtomicBool,
}

fn run(store_order: Ordering, load_order: Ordering, label: &str) {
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
    let seen = reader.join().unwrap();
    println!("[{label}] reader saw data = {seen}");
}
