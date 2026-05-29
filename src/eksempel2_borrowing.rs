// Eksempel 2: Borrowing og References i Rust
// Dette viser hvordan Rust tillader midlertidig adgang uden at flytte ownership

pub fn demonstrate_immutable_borrowing() {
    println!("\n=== Immutable Borrowing ===");
    
    let s1 = String::from("hello");
    
    // Låner s1 immutabelt - flere immutable references er tilladt
    let len = calculate_length(&s1);
    
    println!("Længden af '{}' er {}", s1, len);
    // s1 er stadig tilgængelig fordi vi kun lånte den
}

fn calculate_length(s: &String) -> usize {
    s.len()
    // s går ud af scope, men den ejer ikke dataen, så intet frigives
}

pub fn demonstrate_multiple_immutable_borrows() {
    println!("\n=== Flere Immutable Borrows ===");
    
    let data = String::from("Rust memory safety");
    
    let r1 = &data;
    let r2 = &data;
    let r3 = &data;
    
    println!("r1: {}, r2: {}, r3: {}", r1, r2, r3);
    // Alle immutable references kan eksistere samtidig
}

pub fn demonstrate_mutable_borrowing() {
    println!("\n=== Mutable Borrowing ===");
    
    let mut s = String::from("hello");
    
    change(&mut s);
    
    println!("Efter ændring: {}", s);
}

fn change(text: &mut String) {
    text.push_str(", world");
}

pub fn demonstrate_borrow_rules() {
    println!("\n=== Borrowing Regler ===");
    
    let mut s = String::from("test");
    
    // Regel 1: Kun én mutable reference ad gangen
    let r1 = &mut s;
    r1.push_str("!");
    println!("r1: {}", r1);
    
    // Nu kan vi lave en ny mutable reference fordi r1 ikke bruges mere
    let r2 = &mut s;
    r2.push_str("!");
    println!("r2: {}", r2);
    
    // Følgende ville give fejl (kan ikke blande mutable og immutable):
    // let r3 = &mut s;
    // let r4 = &s;
    // println!("{} {}", r3, r4); // ERROR
}

pub fn demonstrate_no_dangling_references() {
    println!("\n=== Ingen Dangling References ===");
    
    // Rust forhindrer dangling references på compile-time
    // let reference_to_nothing = dangle(); // Ville give kompileringsfejl
    
    let valid_string = no_dangle();
    println!("Valid reference: {}", valid_string);
}

// Denne funktion ville give kompileringsfejl:
// fn dangle() -> &String {
//     let s = String::from("hello");
//     &s // ERROR: s frigives når funktionen slutter
// }

fn no_dangle() -> String {
    let s = String::from("hello");
    s // Returnerer ownership i stedet
}

pub fn demonstrate_slice_borrowing() {
    println!("\n=== Slice Borrowing ===");
    
    let s = String::from("hello world");
    
    let hello = &s[0..5];
    let world = &s[6..11];
    
    println!("Første ord: {}, andet ord: {}", hello, world);
    println!("Original streng stadig tilgængelig: {}", s);
}

pub fn demonstrate_borrow_checker_safety() {
    println!("\n=== Borrow Checker Safety ===");
    
    let mut data = vec![1, 2, 3, 4, 5];
    
    // Immutable borrow
    let first = &data[0];
    println!("Første element: {}", first);
    
    // Nu kan vi mutere fordi first ikke bruges mere
    data.push(6);
    
    // Følgende ville give fejl hvis first blev brugt efter push:
    // let first = &data[0];
    // data.push(6); // ERROR: kan ikke låne som mutable mens immutable borrow eksisterer
    // println!("First: {}", first);
    
    println!("Data efter push: {:?}", data);
}

struct Book {
    title: String,
    pages: u32,
}

pub fn demonstrate_struct_borrowing() {
    println!("\n=== Struct Borrowing ===");
    
    let mut book = Book {
        title: String::from("Rust Programming"),
        pages: 500,
    };
    
    // Låner immutabelt
    print_book(&book);
    
    // Låner mutabelt
    add_pages(&mut book, 50);
    
    print_book(&book);
}

fn print_book(book: &Book) {
    println!("Bog: {}, {} sider", book.title, book.pages);
}

fn add_pages(book: &mut Book, additional: u32) {
    book.pages += additional;
}
