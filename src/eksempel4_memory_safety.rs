// Eksempel 4: Memory Safety i Rust
// Dette viser hvordan Rust forhindrer almindelige memory-fejl på compile-time

use std::rc::Rc;
use std::cell::RefCell;

pub fn demonstrate_no_null_pointers() {
    println!("\n=== Ingen Null Pointers ===");
    
    // Rust har ikke null - i stedet bruges Option<T>
    let some_number: Option<i32> = Some(5);
    let no_number: Option<i32> = None;
    
    // Tvinger eksplicit håndtering af None-casen
    match some_number {
        Some(n) => println!("Har værdi: {}", n),
        None => println!("Ingen værdi"),
    }
    
    // Eller med if let
    if let Some(n) = no_number {
        println!("Har værdi: {}", n);
    } else {
        println!("Ingen værdi - ingen null pointer exception!");
    }
}

pub fn demonstrate_no_use_after_free() {
    println!("\n=== Ingen Use-After-Free ===");
    
    let data = vec![1, 2, 3, 4, 5];
    
    {
        let reference = &data[0];
        println!("Reference: {}", reference);
        // reference går ud af scope her
    }
    
    // data kan stadig bruges sikkert
    println!("Data: {:?}", data);
    
    // Følgende ville give kompileringsfejl:
    // let dangling = {
    //     let temp = vec![1, 2, 3];
    //     &temp[0] // ERROR: temp frigives når blokken slutter
    // };
}

pub fn demonstrate_no_double_free() {
    println!("\n=== Ingen Double Free ===");
    
    let s1 = String::from("hello");
    let s2 = s1; // Ownership flyttes, s1 er ikke længere valid
    
    // s2 frigives automatisk når den går ud af scope
    // s1 frigives IKKE fordi den ikke længere ejer dataen
    println!("s2: {}", s2);
    
    // Rust's ownership system forhindrer double-free automatisk
}

pub fn demonstrate_no_data_races() {
    println!("\n=== Ingen Data Races (Compile-time) ===");
    
    let mut data = vec![1, 2, 3];
    
    // Kan ikke have mutable og immutable reference samtidig
    let r1 = &data;
    // let r2 = &mut data; // ERROR: kan ikke låne som mutable
    // println!("{:?} {:?}", r1, r2);
    
    println!("Immutable: {:?}", r1);
    
    // Nu kan vi lave mutable reference fordi r1 ikke bruges mere
    let r2 = &mut data;
    r2.push(4);
    println!("Mutable: {:?}", r2);
}

pub fn demonstrate_bounds_checking() {
    println!("\n=== Bounds Checking ===");
    
    let v = vec![1, 2, 3, 4, 5];
    
    // Sikker adgang med bounds checking
    match v.get(10) {
        Some(value) => println!("Værdi: {}", value),
        None => println!("Index udenfor bounds - ingen buffer overflow!"),
    }
    
    // Direkte adgang med runtime panic (men ingen undefined behavior)
    // let value = v[10]; // Ville panic, men ikke give undefined behavior
}

struct Resource {
    name: String,
}

impl Resource {
    fn new(name: &str) -> Self {
        println!("Allokerer resource: {}", name);
        Resource {
            name: name.to_string(),
        }
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Frigiver resource: {}", self.name);
    }
}

pub fn demonstrate_raii() {
    println!("\n=== RAII (Resource Acquisition Is Initialization) ===");
    
    {
        let _r1 = Resource::new("Database Connection");
        let _r2 = Resource::new("File Handle");
        
        println!("Bruger resources...");
        
        // Resources frigives automatisk i omvendt rækkefølge
    } // _r2 droppes først, derefter _r1
    
    println!("Resources er frigivet automatisk");
}

pub fn demonstrate_smart_pointers() {
    println!("\n=== Smart Pointers ===");
    
    // Box<T> - heap allokering med enkelt ejer
    let boxed = Box::new(5);
    println!("Boxed value: {}", boxed);
    
    // Rc<T> - reference counting for multiple ejere
    let rc1 = Rc::new(String::from("Shared data"));
    let rc2 = Rc::clone(&rc1);
    let rc3 = Rc::clone(&rc1);
    
    println!("Reference count: {}", Rc::strong_count(&rc1));
    println!("Data: {}", rc2);
    
    drop(rc3);
    println!("Efter drop: {}", Rc::strong_count(&rc1));
}

pub fn demonstrate_interior_mutability() {
    println!("\n=== Interior Mutability ===");
    
    // RefCell<T> tillader mutable borrows checked at runtime
    let data = RefCell::new(vec![1, 2, 3]);
    
    // Kan mutere gennem immutable reference
    data.borrow_mut().push(4);
    
    println!("Data: {:?}", data.borrow());
    
    // Runtime borrow checking
    let _borrow1 = data.borrow();
    // let _borrow2 = data.borrow_mut(); // Ville panic at runtime
}

pub fn demonstrate_option_safety() {
    println!("\n=== Option for Null Safety ===");
    
    let numbers = vec![1, 2, 3, 4, 5];
    
    // Sikker søgning
    let found = find_number(&numbers, 3);
    match found {
        Some(index) => println!("Fundet på index: {}", index),
        None => println!("Ikke fundet"),
    }
    
    // Med unwrap_or for default værdi
    let index = find_number(&numbers, 10).unwrap_or(0);
    println!("Index (eller default): {}", index);
}

fn find_number(numbers: &[i32], target: i32) -> Option<usize> {
    for (i, &num) in numbers.iter().enumerate() {
        if num == target {
            return Some(i);
        }
    }
    None
}

pub fn demonstrate_result_error_handling() {
    println!("\n=== Result for Error Handling ===");
    
    match divide(10, 2) {
        Ok(result) => println!("10 / 2 = {}", result),
        Err(e) => println!("Fejl: {}", e),
    }
    
    match divide(10, 0) {
        Ok(result) => println!("10 / 0 = {}", result),
        Err(e) => println!("Fejl: {} - ingen crash!", e),
    }
}

fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

pub fn demonstrate_move_prevents_issues() {
    println!("\n=== Move Semantics Forhindrer Fejl ===");
    
    let data = vec![1, 2, 3, 4, 5];
    
    // Data flyttes til funktionen
    process_data(data);
    
    // Følgende ville give kompileringsfejl:
    // println!("{:?}", data); // ERROR: value used after move
    
    // Dette forhindrer use-after-free og double-free
}

fn process_data(mut v: Vec<i32>) {
    v.push(6);
    println!("Processed: {:?}", v);
    // v frigives her
}
