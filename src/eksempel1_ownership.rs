// Eksempel 1: Ownership og Move Semantics i Rust
// Dette eksempel viser hvordan Rust håndterer hukommelse gennem ownership-systemet

pub fn demonstrate_ownership() {
    println!("\n=== Eksempel 1: Ownership ===");
    
    // String allokeres på heap
    let s1 = String::from("Hej fra Rust");
    println!("s1: {}", s1);
    
    // Ownership flyttes fra s1 til s2 (move semantics)
    let s2 = s1;
    println!("s2: {}", s2);
    
    // Følgende ville give kompileringsfejl:
    // println!("s1: {}", s1); // ERROR: value borrowed after move
    
    // s2 bliver automatisk frigivet når den går ud af scope
}

pub fn demonstrate_copy_vs_move() {
    println!("\n=== Copy vs Move ===");
    
    // Primitive typer implementerer Copy trait
    let x = 42;
    let y = x; // x kopieres, ikke flyttes
    println!("x: {}, y: {}", x, y); // Begge er tilgængelige
    
    // Heap-allokerede typer flyttes
    let s1 = String::from("data");
    let s2 = s1; // s1 flyttes til s2
    // println!("{}", s1); // Ville give fejl
    println!("s2: {}", s2);
}

pub fn demonstrate_clone() {
    println!("\n=== Eksplicit Kloning ===");
    
    let s1 = String::from("Original");
    let s2 = s1.clone(); // Dyb kopi - begge ejer deres egen data
    
    println!("s1: {}, s2: {}", s1, s2); // Begge tilgængelige
    
    // Både s1 og s2 bliver frigivet når de går ud af scope
}

struct Person {
    navn: String,
    alder: u32,
}

pub fn demonstrate_struct_ownership() {
    println!("\n=== Ownership med Structs ===");
    
    let person1 = Person {
        navn: String::from("Anna"),
        alder: 25,
    };
    
    // Hele struct'en flyttes
    let person2 = person1;
    println!("Person: {} er {} år", person2.navn, person2.alder);
    
    // person1 er ikke længere tilgængelig
    // println!("{}", person1.navn); // ERROR
}

pub fn demonstrate_function_ownership() {
    println!("\n=== Ownership og Funktioner ===");
    
    let s = String::from("hello");
    takes_ownership(s); // s flyttes ind i funktionen
    // println!("{}", s); // ERROR: s er ikke længere tilgængelig
    
    let x = 5;
    makes_copy(x); // x kopieres
    println!("x er stadig tilgængelig: {}", x); // OK
}

fn takes_ownership(text: String) {
    println!("Funktion modtog: {}", text);
    // text frigives når funktionen slutter
}

fn makes_copy(num: i32) {
    println!("Funktion modtog kopi: {}", num);
}

pub fn demonstrate_return_ownership() {
    println!("\n=== Returnering af Ownership ===");
    
    let s1 = gives_ownership();
    println!("Modtog ownership: {}", s1);
    
    let s2 = String::from("test");
    let s3 = takes_and_gives_back(s2);
    println!("Fik ownership tilbage: {}", s3);
    // s2 er ikke længere tilgængelig
}

fn gives_ownership() -> String {
    String::from("din")
}

fn takes_and_gives_back(text: String) -> String {
    text // Returnerer ownership
}
