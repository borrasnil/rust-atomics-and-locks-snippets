use std::thread;

// ------ 1. Move closure ------
// Instead of calling a function
// we can instead use a closure.
//
// We use the `move` keyword to 
// pass the ownership of `nums`
// to the new thread.
//
// Otherwise our program wouldnt
// compile since the newly spawned
// thread could outlive the nums
// reference the spawn function
// has a 'static lifetime.
//
// -- 2. Returning from closure --
// Getting a value back from the 
// thread is done by returng from
// the closure. Then you can
// obtain it from the `.join()` 
// result.
//
// Keep in mind we cant use `nums`
// again since the first thread
// has ownership of it, thats why
// i created `values`.
//
// ---- EXTRA Thread Builder ----
// The `.spawn()` function all it
// acctually does is call
// `std::thread::Builder::new().spawn().unwrap()`
// this builder lets you set the
// name of the thread and the
// stack size of it.
//
// It also returns `srd::io::Result`
// and lets you handle extra errors
// like if there is no memory
// left to spawn the thread.
//
// The `.spawn()` function would
// panic in these cases.

fn main() {

    // 1. Move closure
    let nums = vec![1, 2, 3, 4, 5];

    thread::spawn(move || {
        for n in &nums {
            println!("{}", n);
        }
    }).join().unwrap();

    // 2. Returning from closure
    let values = vec![10, 20, 30, 40, 50];

    let t = thread::spawn(move || {
        let len = values.len();
        let sum = values.iter().sum::<usize>();

        sum / len
    });

    let average = t.join().unwrap();
    println!("Average: {}", average);
}
