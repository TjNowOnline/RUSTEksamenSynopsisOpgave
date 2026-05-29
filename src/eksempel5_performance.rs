// Eksempel 5: Performance Sammenligning - Rust
// Dette viser hvordan Rust's memory model giver forudsigelig performance

use std::time::Instant;

pub fn demonstrate_stack_allocation() {
    println!("\n=== Stack Allocation (Hurtig) ===");
    
    let start = Instant::now();
    
    // Stack allokering er ekstremt hurtig
    for _ in 0..1_000_000 {
        let x = 42;
        let y = x + 1;
        let z = y * 2;
        let _ = z; // Forhindrer optimization
    }
    
    let duration = start.elapsed();
    println!("Stack allokering: {:?}", duration);
    println!("Ingen GC overhead - deterministisk performance");
}

pub fn demonstrate_heap_allocation() {
    println!("\n=== Heap Allocation med Deterministisk Cleanup ===");
    
    let start = Instant::now();
    
    // Heap allokering med øjeblikkelig deallokering
    for _ in 0..100_000 {
        let s = String::from("test data");
        let _ = s.len();
        // s frigives ØJEBLIKKELIGT når den går ud af scope
    }
    
    let duration = start.elapsed();
    println!("Heap allokering med øjeblikkelig cleanup: {:?}", duration);
    println!("Ingen GC pauser - forudsigelig latency");
}

pub fn demonstrate_zero_cost_abstractions() {
    println!("\n=== Zero-Cost Abstractions ===");
    
    let numbers: Vec<i32> = (1..=1_000_000).collect();
    
    let start = Instant::now();
    
    // Høj-niveau iterator kode
    let sum: i32 = numbers.iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * 2)
        .sum();
    
    let duration = start.elapsed();
    
    println!("Iterator sum: {}", sum);
    println!("Tid: {:?}", duration);
    println!("Kompileres til samme maskinkode som manuel loop!");
}

pub fn demonstrate_no_gc_pauses() {
    println!("\n=== Ingen GC Pauser ===");
    
    let mut timings = Vec::new();
    
    // Måler konsistent performance
    for i in 0..10 {
        let start = Instant::now();
        
        let mut data = Vec::new();
        for j in 0..100_000 {
            data.push(j);
        }
        
        let sum: i32 = data.iter().sum();
        let _ = sum;
        
        let duration = start.elapsed();
        timings.push(duration);
        
        println!("Iteration {}: {:?}", i, duration);
    }
    
    println!("\nKonsistent performance - ingen uforudsigelige GC pauser");
}

struct Point {
    x: f64,
    y: f64,
}

pub fn demonstrate_cache_friendly() {
    println!("\n=== Cache-Friendly Memory Layout ===");
    
    // Vec lægger data contiguous i memory (cache-friendly)
    let mut points = Vec::with_capacity(1_000_000);
    for i in 0..1_000_000 {
        points.push(Point {
            x: i as f64,
            y: (i * 2) as f64,
        });
    }
    
    let start = Instant::now();
    
    let sum: f64 = points.iter()
        .map(|p| p.x + p.y)
        .sum();
    
    let duration = start.elapsed();
    
    println!("Sum: {}", sum);
    println!("Tid: {:?}", duration);
    println!("Contiguous memory layout = bedre cache locality");
}

pub fn demonstrate_compile_time_optimization() {
    println!("\n=== Compile-Time Optimization ===");
    
    // Rust kan optimere aggressivt fordi der ingen GC er
    let start = Instant::now();
    
    let result = expensive_computation(1000);
    
    let duration = start.elapsed();
    
    println!("Result: {}", result);
    println!("Tid: {:?}", duration);
    println!("Compiler kan inline og optimere uden at bekymre sig om GC");
}

#[inline]
fn expensive_computation(n: i32) -> i32 {
    (0..n).map(|x| x * x).sum()
}

pub fn demonstrate_memory_overhead() {
    println!("\n=== Minimal Memory Overhead ===");
    
    use std::mem::size_of;
    
    println!("Size of i32: {} bytes", size_of::<i32>());
    println!("Size of String: {} bytes", size_of::<String>());
    println!("Size of Vec<i32>: {} bytes", size_of::<Vec<i32>>());
    
    println!("\nIngen GC metadata overhead");
    println!("Ingen object headers som i Java");
    println!("Præcis kontrol over memory layout");
}

pub fn demonstrate_predictable_latency() {
    println!("\n=== Forudsigelig Latency ===");
    
    let mut max_latency = std::time::Duration::ZERO;
    let mut total_latency = std::time::Duration::ZERO;
    let iterations = 1000;
    
    for _ in 0..iterations {
        let start = Instant::now();
        
        // Simuler arbejde
        let data: Vec<i32> = (0..10_000).collect();
        let _sum: i32 = data.iter().sum();
        
        let latency = start.elapsed();
        total_latency += latency;
        
        if latency > max_latency {
            max_latency = latency;
        }
    }
    
    let avg_latency = total_latency / iterations;
    
    println!("Gennemsnitlig latency: {:?}", avg_latency);
    println!("Maksimal latency: {:?}", max_latency);
    println!("Meget forudsigelig - ingen GC spikes");
}

pub fn demonstrate_move_optimization() {
    println!("\n=== Move Optimization ===");
    
    let start = Instant::now();
    
    for _ in 0..100_000 {
        let data = vec![1, 2, 3, 4, 5];
        let moved_data = data; // Move, ikke kopi
        let _ = moved_data.len();
    }
    
    let duration = start.elapsed();
    
    println!("Move operations: {:?}", duration);
    println!("Move er billigt - kun pointer kopieres");
    println!("Ingen deep copy som standard");
}

pub fn demonstrate_borrowing_performance() {
    println!("\n=== Borrowing Performance ===");
    
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    let start = Instant::now();
    
    for _ in 0..1_000_000 {
        let _len = calculate_sum(&data); // Borrowing, ingen kopi
    }
    
    let duration = start.elapsed();
    
    println!("Borrowing operations: {:?}", duration);
    println!("Ingen overhead - kun pointer passing");
}

fn calculate_sum(data: &Vec<i32>) -> i32 {
    data.iter().sum()
}

pub fn demonstrate_allocation_patterns() {
    println!("\n=== Smart Allocation Patterns ===");
    
    // Pre-allokering undgår re-allocations
    let start = Instant::now();
    
    let mut vec = Vec::with_capacity(1_000_000);
    for i in 0..1_000_000 {
        vec.push(i);
    }
    
    let duration = start.elapsed();
    
    println!("Pre-allokeret Vec: {:?}", duration);
    
    // Sammenlign med uden pre-allokering
    let start = Instant::now();
    
    let mut vec2 = Vec::new();
    for i in 0..1_000_000 {
        vec2.push(i);
    }
    
    let duration2 = start.elapsed();
    
    println!("Uden pre-allokering: {:?}", duration2);
    println!("Pre-allokering giver bedre performance");
}
