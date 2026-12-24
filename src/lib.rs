use std::{sync::{Arc, Mutex, mpsc::{self, Receiver, Sender, channel}}, thread};

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

type Job = Box<dyn FnOnce() -> () + Send + 'static>;

pub struct ThreadPool {
    n: usize,
    workers: Vec<Worker>,
    sender: Sender<Job>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<Receiver<Job>>>) -> Self {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();

                println!("Worker {id} executing a job");

                job()
            }
        });
        Self { id, thread}
    }
}

impl ThreadPool {
    pub fn new(n: usize) -> Self {
       assert!(n > 0);
       let (sender, receiver) = channel();
       let receiver = Arc::new(Mutex::new(receiver));

       let mut workers = Vec::with_capacity(n);
       for id in 0..n {
          workers.push(Worker::new(id, Arc::clone(&receiver))) 
       }

       Self {n, workers, sender} 
    }

    pub fn execute<F>(&self, f: F) 
    where 
        F: FnOnce() -> () + Send + 'static    
    {
        let job = Box::new(f);
        self.sender.send(job).unwrap();

    }
}
