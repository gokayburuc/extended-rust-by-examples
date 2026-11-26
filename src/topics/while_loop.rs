// ============================================================
// KONU     : while Döngüsü (While Loop)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#while-loops
// AÇIKLAMA : Bu dosya, bir koşul doğru olduğu sürece çalışmaya devam eden 
//            temel 'while' döngüsünü gösterir. Kullanımı çok basittir: 
//            Koşul doğru olduğu sürece bloğu tekrar çalıştırır ve manuel olarak durdurulmalıdır.
// ============================================================

/// Sayı aralığı üzerinde FizzBuzz oyununu klasik while döngüsü ile oynatır.
pub fn execute_while() {
    let mut n: u32 = 1; // Sayaç değişkenini başlatıyoruz. 'mut' olması gerekir, çünkü değerimiz değişecek.

    println!("--- Klasik While Döngüsü Çalışıyor ---");

    // while (koşul): Parantez içindeki koşul doğru olduğu sürece döngü devam eder.
    while n < 101 { // Kontrol: Sayaç 100'e ulaşana kadar çalışsın.
        if n % 15 == 0 {
            println!("FizzBuzz (15'e bölündü)");
        } else if n % 3 == 0 {
            // Koşul kontrolü yapılır.
            println!("fizz");
        } else if n % 5 == 0 {
            // Farklı bir koşul kontrolü.
            println!("Buzz");
        } else {
            // Yukarıdaki koşulların hiçbiri sağlanmazsa, sadece sayıyı yazdırır.
            println!("{}", n);
        }

        // EN ÖNEMLİ KISIM: Döngünün kendiliğinden bitmemesi için, 
        // döngü gövdesinin sonunda sayaç değişkenini elle artırmalıyız.
        n += 1; // Bu adım olmazsa, sonsuz bir döngüye gireriz (infinite loop).
    }

    println!("\nDöngü başarıyla sona erdi!");
}