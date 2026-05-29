// Eksempel 2: Memory Safety Issues i Java
// Dette viser almindelige memory-relaterede problemer i Java

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;

public class Eksempel2_MemorySafety {
    
    public static void main(String[] args) {
        demonstrateNullPointers();
        demonstrateNullPointerException();
        demonstrateOptional();
        demonstrateArrayBounds();
        demonstrateConcurrentModification();
    }
    
    public static void demonstrateNullPointers() {
        System.out.println("\n=== Null Pointer Problem ===");
        
        String text = null; // Null er tilladt i Java
        
        // Dette vil kaste NullPointerException at runtime
        try {
            int length = text.length();
            System.out.println("Length: " + length);
        } catch (NullPointerException e) {
            System.out.println("NullPointerException: " + e.getMessage());
            System.out.println("Dette er en runtime fejl - ikke fanget ved kompilering!");
        }
    }
    
    static class Book {
        String title;
        Author author; // Kan være null
        
        Book(String title) {
            this.title = title;
        }
    }
    
    static class Author {
        String name;
        
        Author(String name) {
            this.name = name;
        }
    }
    
    public static void demonstrateNullPointerException() {
        System.out.println("\n=== Null Pointer Chain ===");
        
        Book book = new Book("Java Programming");
        // book.author er null
        
        try {
            // Dette kaster NullPointerException
            String authorName = book.author.name;
            System.out.println("Author: " + authorName);
        } catch (NullPointerException e) {
            System.out.println("NullPointerException ved adgang til author.name");
        }
        
        // Defensiv programmering nødvendig
        if (book.author != null) {
            System.out.println("Author: " + book.author.name);
        } else {
            System.out.println("Ingen author - manuel null check nødvendig");
        }
    }
    
    public static void demonstrateOptional() {
        System.out.println("\n=== Optional (Moderne Java) ===");
        
        // Optional er Java's svar på Rust's Option
        Optional<String> someValue = Optional.of("Hello");
        Optional<String> noValue = Optional.empty();
        
        // Tvinger eksplicit håndtering
        someValue.ifPresent(v -> System.out.println("Værdi: " + v));
        
        String result = noValue.orElse("Default værdi");
        System.out.println("Result: " + result);
        
        // Men Optional er ikke påkrævet - null kan stadig bruges
        String nullableString = null; // Stadig tilladt
    }
    
    static String findUser(int id) {
        if (id == 1) {
            return "Alice";
        }
        return null; // Kan returnere null - ikke tydeligt i signaturen
    }
    
    static Optional<String> findUserSafe(int id) {
        if (id == 1) {
            return Optional.of("Alice");
        }
        return Optional.empty(); // Tydeligt at der måske ikke er en værdi
    }
    
    public static void demonstrateArrayBounds() {
        System.out.println("\n=== Array Bounds Checking ===");
        
        int[] numbers = {1, 2, 3, 4, 5};
        
        // Java checker bounds at runtime
        try {
            int value = numbers[10]; // ArrayIndexOutOfBoundsException
            System.out.println("Value: " + value);
        } catch (ArrayIndexOutOfBoundsException e) {
            System.out.println("ArrayIndexOutOfBoundsException - runtime fejl!");
        }
        
        // Sikker adgang kræver manuel check
        int index = 10;
        if (index >= 0 && index < numbers.length) {
            System.out.println("Value: " + numbers[index]);
        } else {
            System.out.println("Index udenfor bounds - manuel check nødvendig");
        }
    }
    
    public static void demonstrateConcurrentModification() {
        System.out.println("\n=== Concurrent Modification ===");
        
        List<String> list = new ArrayList<>();
        list.add("A");
        list.add("B");
        list.add("C");
        
        try {
            // Dette kaster ConcurrentModificationException
            for (String item : list) {
                if (item.equals("B")) {
                    list.remove(item); // Modificerer under iteration
                }
            }
        } catch (Exception e) {
            System.out.println("ConcurrentModificationException - runtime fejl!");
        }
    }
    
    static class Resource {
        String name;
        boolean closed = false;
        
        Resource(String name) {
            this.name = name;
            System.out.println("Resource åbnet: " + name);
        }
        
        void use() {
            if (closed) {
                throw new IllegalStateException("Resource er lukket!");
            }
            System.out.println("Bruger resource: " + name);
        }
        
        void close() {
            System.out.println("Lukker resource: " + name);
            closed = true;
        }
    }
    
    public static void demonstrateManualResourceManagement() {
        System.out.println("\n=== Manuel Resource Management ===");
        
        Resource resource = new Resource("Database");
        
        try {
            resource.use();
        } finally {
            resource.close(); // Manuel cleanup nødvendig
        }
        
        // Use-after-close er muligt (runtime fejl)
        try {
            resource.use();
        } catch (IllegalStateException e) {
            System.out.println("Fejl: " + e.getMessage());
            System.out.println("Java forhindrer ikke use-after-close ved kompilering");
        }
    }
    
    public static void demonstrateTryWithResources() {
        System.out.println("\n=== Try-With-Resources ===");
        
        // Moderne Java har try-with-resources
        class AutoResource implements AutoCloseable {
            String name;
            
            AutoResource(String name) {
                this.name = name;
                System.out.println("AutoResource åbnet: " + name);
            }
            
            void use() {
                System.out.println("Bruger: " + name);
            }
            
            @Override
            public void close() {
                System.out.println("AutoResource lukket automatisk: " + name);
            }
        }
        
        try (AutoResource res = new AutoResource("File")) {
            res.use();
        } // Automatisk lukket her
        
        System.out.println("Resource lukket automatisk");
    }
    
    static class MutableData {
        int value;
        
        MutableData(int value) {
            this.value = value;
        }
    }
    
    public static void demonstrateMutability() {
        System.out.println("\n=== Mutability Issues ===");
        
        final MutableData data = new MutableData(10);
        
        // 'final' betyder kun at referencen ikke kan ændres
        // data = new MutableData(20); // Fejl
        
        // Men objektet selv kan stadig modificeres
        data.value = 20; // OK!
        System.out.println("Data modificeret trods 'final': " + data.value);
        
        // Ingen immutability garantier som i Rust
    }
    
    public static void demonstrateDataRaces() {
        System.out.println("\n=== Data Race Mulighed ===");
        
        class Counter {
            int count = 0;
            
            void increment() {
                count++; // Ikke thread-safe
            }
        }
        
        Counter counter = new Counter();
        
        // I multi-threaded kode kan dette give data races
        // Java forhindrer ikke dette ved kompilering
        
        System.out.println("Java tillader data races - kræver manuel synkronisering");
        System.out.println("Ingen compile-time garanti for thread safety");
    }
}
