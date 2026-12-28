use std::thread;

// In this snippet we use `thead::scope` which
// lets us spawn threads that will not outlive
// the scope of the closure we pass to that 
// function. 
//
// Making it possible to safely borrow local variables.
//
// Our closure is executed with an argument `s`
// representing the scope. We use `s` to spawn 
// the threads.

fn main() {
    let nums = vec![1, 2, 3, 4, 5];

    thread::scope(|s| {
        s.spawn(|| {
            println!("lenght: {}", nums.len());
        });
        s.spawn(|| {
            for n in &nums {
                println!("{}", n);
            }
        });
    });
}
