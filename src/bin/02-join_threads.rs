use std::thread;

// In this snippet we fixed the
// last issue where the program
// didnt want for thread execution
// by joining the threads.
// Using `.join()` returns a result
// and waits for that thread's 
// execution.

fn foo() {
    println!("Hellow from another thread!");

    let id = thread::current().id();
    println!("Thread id: {:?}", id);
}

fn main() {
    let t1 = thread::spawn(foo);
    let t2 = thread::spawn(foo);

    println!("Hellow from main thread!");

    t1.join().unwrap();
    t2.join().unwrap();
}
