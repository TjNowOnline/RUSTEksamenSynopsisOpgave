// Eksempel 1: Garbage Collection i Java
// Dette viser hvordan Java håndterer hukommelse gennem automatisk garbage collection

public class Eksempel1_GarbageCollection {
    
    public static void main(String[] args) {
        demonstrateBasicGC();
        demonstrateReferences();
        demonstrateObjectLifecycle();
        demonstrateMemoryLeaks();
    }
    
    public static void demonstrateBasicGC() {
        System.out.println("\n=== Basic Garbage Collection ===");
        
        // Objekt allokeres på heap
        String s1 = new String("Hej fra Java");
        System.out.println("s1: " + s1);
        
        // Reference kopieres - begge peger på samme objekt
        String s2 = s1;
        System.out.println("s2: " + s2);
        
        // Begge references er stadig gyldige
        System.out.println("s1 stadig tilgængelig: " + s1);
        
        // Når ingen references peger på objektet, bliver det garbage collected
        s1 = null;
        s2 = null;
        
        // Objektet er nu eligible for GC, men vi ved ikke hvornår det frigives
        System.out.println("Objektet kan nu garbage collectes (på et tidspunkt)");
    }
    
    public static void demonstrateCopyVsReference() {
        System.out.println("\n=== Primitiver vs Referencer ===");
        
        // Primitive typer kopieres
        int x = 42;
        int y = x;
        y = 100;
        System.out.println("x: " + x + ", y: " + y); // x er uændret
        
        // Objekter deler reference
        StringBuilder sb1 = new StringBuilder("data");
        StringBuilder sb2 = sb1; // Begge peger på samme objekt
        sb2.append("!");
        System.out.println("sb1: " + sb1); // Begge viser ændringen
        System.out.println("sb2: " + sb2);
    }
    
    public static void demonstrateReferences() {
        System.out.println("\n=== Multiple References ===");
        
        String data = "Shared data";
        String ref1 = data;
        String ref2 = data;
        String ref3 = data;
        
        // Alle references peger på samme objekt (eller interned string)
        System.out.println("ref1: " + ref1);
        System.out.println("ref2: " + ref2);
        System.out.println("ref3: " + ref3);
        
        // Objektet frigives først når ALLE references er væk
    }
    
    static class Person {
        String navn;
        int alder;
        
        Person(String navn, int alder) {
            this.navn = navn;
            this.alder = alder;
            System.out.println("Person oprettet: " + navn);
        }
        
        @Override
        protected void finalize() throws Throwable {
            // Kaldes af GC før objektet frigives (deprecated i moderne Java)
            System.out.println("Person garbage collected: " + navn);
            super.finalize();
        }
    }
    
    public static void demonstrateObjectLifecycle() {
        System.out.println("\n=== Object Lifecycle ===");
        
        Person person1 = new Person("Anna", 25);
        Person person2 = person1; // Deler reference
        
        System.out.println("Person: " + person1.navn + " er " + person1.alder + " år");
        
        person1 = null; // Én reference fjernet
        System.out.println("person1 sat til null, men objektet lever stadig");
        System.out.println("person2: " + person2.navn); // Stadig tilgængelig
        
        person2 = null; // Nu er objektet eligible for GC
        
        // Foreslå GC (ikke garanteret at køre med det samme)
        System.gc();
        
        try {
            Thread.sleep(100); // Giv GC tid
        } catch (InterruptedException e) {
            e.printStackTrace();
        }
    }
    
    public static void demonstrateFunctionReferences() {
        System.out.println("\n=== References og Funktioner ===");
        
        String s = "hello";
        modifyReference(s);
        System.out.println("Efter funktion: " + s); // Uændret (String er immutable)
        
        StringBuilder sb = new StringBuilder("hello");
        modifyObject(sb);
        System.out.println("Efter funktion: " + sb); // Ændret!
    }
    
    static void modifyReference(String text) {
        text = text + " world"; // Opretter nyt objekt, ændrer ikke original
        System.out.println("I funktion: " + text);
    }
    
    static void modifyObject(StringBuilder text) {
        text.append(" world"); // Modificerer samme objekt
        System.out.println("I funktion: " + text);
    }
    
    static class Node {
        String data;
        Node next;
        
        Node(String data) {
            this.data = data;
        }
    }
    
    public static void demonstrateMemoryLeaks() {
        System.out.println("\n=== Potentielle Memory Leaks ===");
        
        // Cirkulære referencer kan forhindre GC i ældre systemer
        Node node1 = new Node("Node 1");
        Node node2 = new Node("Node 2");
        
        node1.next = node2;
        node2.next = node1; // Cirkulær reference
        
        System.out.println("Cirkulære referencer oprettet");
        
        // Moderne Java GC håndterer dette, men det kan stadig være et problem
        // hvis references holdes i collections eller static fields
        
        node1 = null;
        node2 = null;
        
        // Moderne GC kan frigive disse trods cirkulær reference
        System.out.println("References fjernet - GC kan frigive objekterne");
    }
}
