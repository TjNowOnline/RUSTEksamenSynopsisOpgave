mod eksempel1_ownership;
mod eksempel2_borrowing;
mod eksempel3_lifetimes;
mod eksempel4_memory_safety;
mod eksempel5_performance;

fn main() {
    println!("{}", "=".repeat(60));
    println!("RUST MEMORY MANAGEMENT EKSEMPLER");
    println!("Eksamenssynopse: Sammenligning af Rust og Java");
    println!("{}", "=".repeat(60));

    println!("\n\n### EKSEMPEL 1: OWNERSHIP ###");
    eksempel1_ownership::demonstrate_ownership();
    eksempel1_ownership::demonstrate_copy_vs_move();
    eksempel1_ownership::demonstrate_clone();
    eksempel1_ownership::demonstrate_struct_ownership();
    eksempel1_ownership::demonstrate_function_ownership();
    eksempel1_ownership::demonstrate_return_ownership();

    println!("\n\n### EKSEMPEL 2: BORROWING ###");
    eksempel2_borrowing::demonstrate_immutable_borrowing();
    eksempel2_borrowing::demonstrate_multiple_immutable_borrows();
    eksempel2_borrowing::demonstrate_mutable_borrowing();
    eksempel2_borrowing::demonstrate_borrow_rules();
    eksempel2_borrowing::demonstrate_no_dangling_references();
    eksempel2_borrowing::demonstrate_slice_borrowing();
    eksempel2_borrowing::demonstrate_borrow_checker_safety();
    eksempel2_borrowing::demonstrate_struct_borrowing();

    println!("\n\n### EKSEMPEL 3: LIFETIMES ###");
    eksempel3_lifetimes::demonstrate_basic_lifetime();
    eksempel3_lifetimes::demonstrate_lifetime_scope();
    eksempel3_lifetimes::demonstrate_struct_lifetime();
    eksempel3_lifetimes::demonstrate_method_lifetime();
    eksempel3_lifetimes::demonstrate_static_lifetime();
    eksempel3_lifetimes::demonstrate_generic_lifetime();
    eksempel3_lifetimes::demonstrate_lifetime_elision();
    eksempel3_lifetimes::demonstrate_complex_lifetime();

    println!("\n\n### EKSEMPEL 4: MEMORY SAFETY ###");
    eksempel4_memory_safety::demonstrate_no_null_pointers();
    eksempel4_memory_safety::demonstrate_no_use_after_free();
    eksempel4_memory_safety::demonstrate_no_double_free();
    eksempel4_memory_safety::demonstrate_no_data_races();
    eksempel4_memory_safety::demonstrate_bounds_checking();
    eksempel4_memory_safety::demonstrate_raii();
    eksempel4_memory_safety::demonstrate_smart_pointers();
    eksempel4_memory_safety::demonstrate_interior_mutability();
    eksempel4_memory_safety::demonstrate_option_safety();
    eksempel4_memory_safety::demonstrate_result_error_handling();
    eksempel4_memory_safety::demonstrate_move_prevents_issues();

    println!("\n\n### EKSEMPEL 5: PERFORMANCE ###");
    eksempel5_performance::demonstrate_stack_allocation();
    eksempel5_performance::demonstrate_heap_allocation();
    eksempel5_performance::demonstrate_zero_cost_abstractions();
    eksempel5_performance::demonstrate_no_gc_pauses();
    eksempel5_performance::demonstrate_cache_friendly();
    eksempel5_performance::demonstrate_compile_time_optimization();
    eksempel5_performance::demonstrate_memory_overhead();
    eksempel5_performance::demonstrate_predictable_latency();
    eksempel5_performance::demonstrate_move_optimization();
    eksempel5_performance::demonstrate_borrowing_performance();
    eksempel5_performance::demonstrate_allocation_patterns();

    println!("\n\n{}", "=".repeat(60));
    println!("ALLE EKSEMPLER FULDFØRT");
    println!("Se README.md for detaljeret forklaring");
    println!("{}", "=".repeat(60));
}
