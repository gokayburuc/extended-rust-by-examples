// ============================================================
// KONU     : Koşullu İfadeler (Conditionals)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-2-match.html#if-else
// AÇIKLAMA : Bu dosya, Rust'taki temel 'if/else if/else' yapısının nasıl 
//            kullanıldığını gösterir. Bir bloğun (block) her zaman bir değer döndürmesi gerektiğini vurgular.
// ============================================================

pub fn execute_conditionals() {
    let n = 5; // Kontrol edilecek örnek bir sayı değişkeni.

    // if-else if-else yapısı: Bu yapı, akış kontrolü için kullanılır ve her zaman bir değer döndürmelidir.
    if n < 0 {
        println!("{} negatiftir (negative)", n); // Eğer 'n' negatifse bu blok çalışır.
    } else if n > 0 {
        // Bu koşul, yukarıdaki 'if' bloğundan sonra kontrol edilir.
        println!("{} pozitiftir (positive)", n); // Eğer 'n' pozitifse bu blok çalışır.
    } else {
        // Yukarıdaki hiçbir koşul sağlanmazsa çalışır (yani n == 0 ise).
        println!("{} sıfırdır (zero)", n); // Bu, sadece n=0 olduğunda çalışır.
    }

    // if-else blokları değer döndürebilir. Bu, 'let' ile yakalanarak bir değişkene atanabilir.
    let big_n = if n < 10 && n > -10 {
        // Koşul doğruysa: Bir çıktı verilir ve bu ifade (yani "...") değeri olarak döner.
        println!(", ve küçük bir sayı, on katına çıkar");
        10 * n // Dönülecek değer burada belirlenir.
    } else {
        // Koşul yanlışsa (else kısmı): Farklı bir çıktı verilir ve bu değer döner.
        println!(", ve büyük bir sayı, sayının yarısı alınır");

        n / 2 // Döndürülecek ikinci değer.
    };

    // Sonuç: 'let' ile yakalanan son değeri yazdırırız. Bu yapı, bloğun bir *değer* döndürdüğünü kanıtlar.
    println!("Sonuç: {} -> {}", n, big_n);
}