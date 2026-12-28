use std::thread;

// In this snippet of code the main
// function ends before any of the
// threads, therefore some prints
// are missing.

fn foo() {
    println!("Hellow from another thread!");

    let id = thread::current().id();
    println!("Thread id: {:?}", id);
}

fn main() {
    thread::spawn(foo);
    thread::spawn(foo);

    println!("Hellow from main thread!");
}
