use tokio::sync::{mpsc, oneshot};

enum Command {
    Increment,
    Get { respond_to: oneshot::Sender<i32> },
}

struct CounterActor {
    receiver: mpsc::Receiver<Command>,
    count: i32,
}

impl CounterActor {
    fn new(receiver: mpsc::Receiver<Command>) -> Self {
        CounterActor { receiver, count: 0 }
    }

    async fn run(mut self) {
        while let Some(cmd) = self.receiver.recv().await {
            match cmd {
                Command::Increment => self.count += 1,
                Command::Get { respond_to } => {
                    let _ = respond_to.send(self.count);
                }
            }
        }
    }
}

#[derive(Clone)]
struct CounterHandle {
    sender: mpsc::Sender<Command>,
}

impl CounterHandle {
    fn new() -> Self {
        let (sender, receiver) = mpsc::channel(32);
        let actor = CounterActor::new(receiver);
        tokio::spawn(actor.run()); 
        CounterHandle { sender }
    }

    async fn increment(&self) {
        self.sender.send(Command::Increment).await.unwrap();
    }

    async fn get(&self) -> i32 {
        let (tx, rx) = oneshot::channel();
        self.sender.send(Command::Get { respond_to: tx }).await.unwrap();
        rx.await.unwrap()
    }
}

#[tokio::main]
async fn main() {
    let handle = CounterHandle::new();
    let mut tasks = vec![];

    for _ in 0..5 {
        let handle = handle.clone();
        tasks.push(tokio::spawn(async move {
            handle.increment().await;
        }));
    }

    for t in tasks {
        t.await.unwrap();
    }

    println!("final count: {}", handle.get().await);
}
