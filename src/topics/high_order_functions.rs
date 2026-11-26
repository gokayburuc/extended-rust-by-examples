// ============================================================
// KONU     : Yüksek Mertebeden Fonksiyonlar (Higher-Order Functions)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-2-closures.html#higher-order-functions
// AÇIKLAMA : Bu dosya, fonksiyonların parametre olarak başka fonksiyonları (veya kapamaları - closures) 
//            alabileceğini ve bu fonksiyonların de değer döndürebileceğini gösterir.
//            Bu, Rust'ta çok esnek kod yazmanın temelidir.
// ============================================================

/// Bir sayının tek olup olmadığını kontrol eden yardımcı bir fonksiyondur.
fn is_odd(n: u32) -> bool {
    n % 2 == 1 // Mod alma operatörü ile parite kontrol edilir.
}


/// Bu fonksiyon, hem geleneksel (imperative) döngü yapısını kullanır hem de 
/// Rust'ın güçlü akış (functional) yöntemlerini kullanarak aynı işlemi yapar ve sonuçları karşılaştırır.
pub fn execute_high_order_function() {
    println!("------------------------------------------");
    println!("Tek kareleri toplayan sayıların toplamını bulalım (<1000)");

    let upper: u32 = 1000; // Sınır değerimiz.
    let mut acc = 0;      // Toplamı tutacak biriktirici (accumulator).

    // ---------------------------
    // 1. İMPERATIVE YÖNTEM (Geleneksel Döngü)
    // Bu yöntem, 'for' döngüsü ile manuel olarak durumu yönetmeyi içerir.
    println!("--- Geleneksel Yöntem ---");
    for n in 0.. { // Sonsuz bir sayı dizisi üzerinde döneriz ve kendimiz durma koşulu ekleriz.
        let n_squared = n * n;

        // Kontrol: Döngüyü ne zaman sonlandıracağımızı manuel olarak kontrol etmeliyiz (break).
        if n_squared >= upper {
            break; // Koşul sağlanmazsa, döngüden çıkılır.
        } else if is_odd(n_squared) {
            // Eğer kare sayı tek ise, kök değerini toplama ekleriz.
            acc += n; 
        }
    }

    println!("Geleneksel Yöntem Toplamı: {}", acc); // Sonuç burada gösterilir.

    // ---------------------------
    // 2. FONKSİYONEL YÖNTEM (Iterator/Akış)
    // Bu yöntem, Rust'ın iterator trait'i sağladığı yüksek seviyeli metodları kullanır.
    println!("\n--- Fonksiyonel Yöntem (Iterator Chain) ---");

    let sum: u32 = (0..) // 0'dan başlayarak sonsuz bir sayı dizisi yaratır.
        // .take_while(): Döngüyü, verilen koşul DOĞRU olduğu sürece sınırlar.
        .take_while(|&n| n * n < upper)
        // .filter(): Sadece belirli bir şartı sağlayan elemanları tutar (filtreler).
        .filter(|&n| is_odd(n * n)) // Burada filtreleme yapılıyor: Kare tek ise geç.
        // .sum(): Filtrelenen tüm elemanların toplamını hesaplar ve sonucu verir. Bu, son adımdır.
        .sum();

    println!("Fonksiyonel Yöntem Toplamı: {}", sum); // Sonuç burada gösterilir.
}