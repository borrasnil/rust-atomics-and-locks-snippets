use std::thread;
use std::rc::Rc;
use std::sync::Arc;

// ---------- 1. Statics -----------    
// There are multiple ways to sharing
// data that is not owned by any thread
// the easiest one is using a static.
//
// Static values are owned by the whole
// program making any thread access it
// but not modify it.
// 
// ---------- 2. Leaking ----------- 
// Another way to sharing data between
// multiple threads is using `Box::leak`
// this method drops the ownership of 
// the inner value of the Box promissing
// to never drop it.
//
// But this leads to new allocations each
// time we want to share the data.
//
// ----- 3. Reference Counting -----
// To make sure that our shared data
// is dropped and dealocated and avoid
// new allocations we can use `Rc` (reference counted)
//
// This type lets us have multiple owners 
// of the same data and drop the value 
// when the inner owner count reaches 0.
//
// But this type has an issue, its not safe
// to send between threads safely, since multiple
// threads might want to change the inner owner count.
//  Thats where `Arc` (atomic reference counted) comes in.
//
// `Arc` works exactly the same way as `Rc` but 
// uses an atomic counter instead.
// Each time we need to share an `Arc` we 
// need to clone it, but it doesnt require
// extra allocations.

static NAME: &'static str = "Nil Borras";

fn main() {
    
    // ---------- 1. Statics -----------    
    thread::spawn(move || dbg!(&NAME));
    thread::spawn(move || dbg!(&NAME));

    // ---------- 2. Leaking ----------- 
    let leak: &'static [i32;3] = Box::leak(Box::new([1, 2, 3]));

    thread::spawn(move || dbg!(leak));
    thread::spawn(move || dbg!(leak));

    // ----- 3. Reference Counting -----
    let counted         = Rc::new([1, 2, 3]);
    let atomic_counted  = Arc::new([1, 2, 3]);

    // PANIC: not safe to Send
    // thread::spawn(move || dbg!(couted));   
    // thread::spawn(move || dbg!(couted));   

    thread::spawn({
        let atomic_counted = atomic_counted.clone();
        move || { 
            dbg!(atomic_counted); 
        }
    });   
    thread::spawn({
        let atomic_counted = atomic_counted.clone();
        move || { 
            dbg!(atomic_counted); 
        }
    });   

}
