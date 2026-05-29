// Eksempel 3: Lifetimes i Rust
// Dette viser hvordan Rust sikrer at references altid er gyldige

pub fn demonstrate_basic_lifetime() {
    println!("\n=== Basic Lifetime ===");
    
    let string1 = String::from("lang streng");
    let string2 = String::from("kort");
    
    let result = longest(&string1, &string2);
    println!("Længste streng: {}", result);
}

// Lifetime annotation 'a fortæller at returværdien lever lige så længe
// som den korteste af de to input-references
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

pub fn demonstrate_lifetime_scope() {
    println!("\n=== Lifetime Scope ===");
    
    let string1 = String::from("outer scope");
    let result;
    
    {
        let string2 = String::from("inner scope");
        result = longest(&string1, &string2);
        println!("I inner scope: {}", result);
    }
    
    // Følgende ville give fejl fordi string2 ikke lever længe nok:
    // println!("Udenfor scope: {}", result); // ERROR
    
    // Dette virker fordi begge lever længe nok:
    let string3 = String::from("another outer");
    let result2 = longest(&string1, &string3);
    println!("Begge i outer scope: {}", result2);
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

pub fn demonstrate_struct_lifetime() {
    println!("\n=== Struct Lifetime ===");
    
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    
    println!("Excerpt: {}", excerpt.part);
    
    // excerpt kan ikke leve længere end novel
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    // Lifetime elision: compiler kan udlede lifetimes
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {}", announcement);
        self.part
    }
}

pub fn demonstrate_method_lifetime() {
    println!("\n=== Method Lifetime ===");
    
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    
    let level = excerpt.level();
    println!("Level: {}", level);
    
    let returned = excerpt.announce_and_return_part("Breaking news!");
    println!("Returned: {}", returned);
}

pub fn demonstrate_static_lifetime() {
    println!("\n=== Static Lifetime ===");
    
    // 'static betyder at referencen kan leve hele programmets levetid
    let s: &'static str = "Jeg har en static lifetime";
    println!("{}", s);
    
    // String literals har altid 'static lifetime
    let another: &'static str = "Hardcoded i binary";
    println!("{}", another);
}

fn longest_with_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: std::fmt::Display,
{
    println!("Announcement: {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

pub fn demonstrate_generic_lifetime() {
    println!("\n=== Generic med Lifetime ===");
    
    let string1 = String::from("abcd");
    let string2 = String::from("xyz");
    
    let result = longest_with_announcement(
        &string1,
        &string2,
        "Sammenligner strenge!",
    );
    
    println!("Længste: {}", result);
}

pub fn demonstrate_lifetime_elision() {
    println!("\n=== Lifetime Elision ===");
    
    // Compiler kan udlede lifetimes i simple tilfælde
    let my_string = String::from("hello world");
    let word = first_word(&my_string);
    println!("Første ord: {}", word);
}

// Ingen eksplicit lifetime nødvendig - compiler udleder det
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]
}

struct Context<'a>(&'a str);

struct Parser<'a> {
    context: &'a Context<'a>,
}

impl<'a> Parser<'a> {
    fn parse(&self) -> Result<(), &str> {
        println!("Parsing: {}", self.context.0);
        Ok(())
    }
}

pub fn demonstrate_complex_lifetime() {
    println!("\n=== Kompleks Lifetime ===");
    
    let context = Context("some context data");
    let parser = Parser { context: &context };
    
    match parser.parse() {
        Ok(_) => println!("Parsing successful"),
        Err(e) => println!("Parsing failed: {}", e),
    }
}
