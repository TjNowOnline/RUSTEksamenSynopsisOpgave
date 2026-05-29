// Eksempel 3: Performance med Garbage Collection - Java
// Dette viser hvordan GC påvirker performance i Java

import java.util.ArrayList;
import java.util.List;

public class Eksempel3_Performance {
    
    public static void main(String[] args) {
        demonstrateHeapAllocation();
        demonstrateGCPauses();
        demonstrateMemoryOverhead();
        demonstrateGCTuning();
        demonstrateAllocationPressure();
    }
    
    public static void demonstrateHeapAllocation() {
        System.out.println("\n=== Heap Allocation med GC ===");
        
        long start = System.nanoTime();
        
        // Heap allokering - objekter bliver i memory indtil GC kører
        for (int i = 0; i < 100_000; i++) {
            String s = new String("test data");
            int len = s.length();
        }
        
        long duration = (System.nanoTime() - start) / 1_000_000;
        
        System.out.println("Heap allokering: " + duration + " ms");
        System.out.println("Objekter bliver i memory indtil GC kører");
        System.out.println("Uforudsigelig cleanup timing");
    }
    
    public static void demonstrateGCPauses() {
        System.out.println("\n=== GC Pauser ===");
        
        List<Long> timings = new ArrayList<>();
        
        // Måler performance med GC pauser
        for (int i = 0; i < 10; i++) {
            long start = System.nanoTime();
            
            // Allokerer meget memory for at trigge GC
            List<String> data = new ArrayList<>();
            for (int j = 0; j < 100_000; j++) {
                data.add("Data " + j);
            }
            
            int sum = data.size();
            
            long duration = (System.nanoTime() - start) / 1_000_000;
            timings.add(duration);
            
            System.out.println("Iteration " + i + ": " + duration + " ms");
        }
        
        System.out.println("\nBemærk varierende performance pga. GC pauser");
        System.out.println("Nogle iterationer er meget langsommere");
    }
    
    public static void demonstrateMemoryOverhead() {
        System.out.println("\n=== Memory Overhead ===");
        
        // Java objekter har overhead
        class Point {
            double x;
            double y;
        }
        
        // Hver Point har:
        // - Object header (8-16 bytes)
        // - 2 doubles (16 bytes)
        // - Padding
        // Total: ~32 bytes vs 16 bytes for rå data
        
        System.out.println("Java objekter har overhead:");
        System.out.println("- Object header (GC metadata)");
        System.out.println("- Alignment padding");
        System.out.println("- Reference overhead");
        
        long beforeMemory = Runtime.getRuntime().totalMemory() - 
                           Runtime.getRuntime().freeMemory();
        
        List<Point> points = new ArrayList<>();
        for (int i = 0; i < 1_000_000; i++) {
            Point p = new Point();
            p.x = i;
            p.y = i * 2;
            points.add(p);
        }
        
        long afterMemory = Runtime.getRuntime().totalMemory() - 
                          Runtime.getRuntime().freeMemory();
        
        long usedMemory = (afterMemory - beforeMemory) / 1024 / 1024;
        System.out.println("\nMemory brugt for 1M points: ~" + usedMemory + " MB");
        System.out.println("Betydeligt mere end rå data pga. overhead");
    }
    
    public static void demonstrateGCTuning() {
        System.out.println("\n=== GC Tuning Nødvendighed ===");
        
        System.out.println("Java kræver ofte GC tuning for optimal performance:");
        System.out.println("- Valg af GC algoritme (Serial, Parallel, G1, ZGC)");
        System.out.println("- Heap size indstillinger (-Xms, -Xmx)");
        System.out.println("- GC thread count");
        System.out.println("- Pause time goals");
        
        // Vis aktuel GC info
        System.out.println("\nAktuel GC: " + 
            java.lang.management.ManagementFactory.getGarbageCollectorMXBeans()
                .stream()
                .map(gc -> gc.getName())
                .reduce((a, b) -> a + ", " + b)
                .orElse("Unknown"));
    }
    
    public static void demonstrateAllocationPressure() {
        System.out.println("\n=== Allocation Pressure ===");
        
        long start = System.nanoTime();
        long gcCountBefore = getGCCount();
        
        // Høj allocation rate
        for (int i = 0; i < 1_000_000; i++) {
            String temp = "Temporary object " + i;
            // temp bliver straks garbage
        }
        
        long duration = (System.nanoTime() - start) / 1_000_000;
        long gcCountAfter = getGCCount();
        
        System.out.println("Tid: " + duration + " ms");
        System.out.println("GC kørsler: " + (gcCountAfter - gcCountBefore));
        System.out.println("Høj allocation rate trigger GC oftere");
        System.out.println("Dette påvirker performance negativt");
    }
    
    private static long getGCCount() {
        return java.lang.management.ManagementFactory.getGarbageCollectorMXBeans()
            .stream()
            .mapToLong(gc -> gc.getCollectionCount())
            .sum();
    }
    
    public static void demonstrateObjectPooling() {
        System.out.println("\n=== Object Pooling (GC Mitigation) ===");
        
        // Object pooling bruges ofte for at reducere GC pressure
        class ObjectPool {
            private List<StringBuilder> pool = new ArrayList<>();
            
            StringBuilder acquire() {
                if (pool.isEmpty()) {
                    return new StringBuilder();
                }
                return pool.remove(pool.size() - 1);
            }
            
            void release(StringBuilder obj) {
                obj.setLength(0); // Reset
                pool.add(obj);
            }
        }
        
        ObjectPool pool = new ObjectPool();
        
        long start = System.nanoTime();
        
        for (int i = 0; i < 100_000; i++) {
            StringBuilder sb = pool.acquire();
            sb.append("test");
            pool.release(sb);
        }
        
        long duration = (System.nanoTime() - start) / 1_000_000;
        
        System.out.println("Med object pooling: " + duration + " ms");
        System.out.println("Reducerer GC pressure, men tilføjer kompleksitet");
        System.out.println("Ikke nødvendigt i Rust pga. deterministisk cleanup");
    }
    
    public static void demonstrateStringConcatenation() {
        System.out.println("\n=== String Concatenation Performance ===");
        
        // Ineffektiv (mange temporære objekter)
        long start = System.nanoTime();
        String result = "";
        for (int i = 0; i < 10_000; i++) {
            result += "a"; // Opretter nyt String objekt hver gang
        }
        long duration1 = (System.nanoTime() - start) / 1_000_000;
        
        // Effektiv (færre allokeringer)
        start = System.nanoTime();
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < 10_000; i++) {
            sb.append("a");
        }
        String result2 = sb.toString();
        long duration2 = (System.nanoTime() - start) / 1_000_000;
        
        System.out.println("String concatenation: " + duration1 + " ms");
        System.out.println("StringBuilder: " + duration2 + " ms");
        System.out.println("Forskel: " + (duration1 / (duration2 + 1)) + "x");
        System.out.println("Mange temporære objekter belaster GC");
    }
    
    public static void demonstrateEscapeAnalysis() {
        System.out.println("\n=== Escape Analysis Optimization ===");
        
        // Moderne JVM kan stack-allokere objekter der ikke escaper
        long start = System.nanoTime();
        
        for (int i = 0; i < 1_000_000; i++) {
            Point p = new Point(i, i * 2);
            double sum = p.x + p.y; // p escaper ikke
        }
        
        long duration = (System.nanoTime() - start) / 1_000_000;
        
        System.out.println("Tid: " + duration + " ms");
        System.out.println("JVM kan optimere nogle allokeringer væk");
        System.out.println("Men dette er ikke garanteret og kræver JIT warmup");
    }
    
    static class Point {
        double x, y;
        Point(double x, double y) {
            this.x = x;
            this.y = y;
        }
    }
}
