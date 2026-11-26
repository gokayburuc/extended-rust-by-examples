// ============================================================
// KONU     : Match İfadesi (Match Expression)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-match.html#matching-numbers
// AÇIKLAMA : Bu dosya, Rust'ın güçlü eşleştirme yapısı olan `match` ifadesini gösterir. 
//            Bu yapı, bir değerin birden fazla olası durumunu (enumlar, sayılar vb.) 
//            güvenli ve okunabilir bir şekilde kontrol etmenin en iyi yoludur.
// ============================================================

pub fn execute_match() {
    let number: i32 = 14; // Test edilecek sayı değeri.

    println!("--- Sayı Değerini Kontrol Etme ---");
    
    // match yapısı, 'number' değerini alır ve sırasıyla verilen desenlerle eşleştirmeye çalışır.
    match number {
        // Tam eşleşme: Eğer sayı tam olarak 1 ise bu blok çalışır.
        1 => println!("Bir!"),

        // Bir grup deseni: Bu bloğa, sayının 2 ile 6 arasında (dahil) olması durumunda girilir.
        2 | 3 | 4 | 5 | 6 => println!("Optimus Prime!"),

        // Aralık Deseni: Eğer sayı 7'den büyük ve 20'ye eşit veya küçükse bu blok çalışır.
        7..=20 => println!("Autobot!"),

        // Varsayılan Durum: Yukarıdaki hiçbir desen eşleşmezse (match'te 'else' gibi davranır).
        _ => println!("Özel bir durum yok."), // Eğer sayı 1, 2-6 aralığında değilse ve 7-20 arasında değilse burası çalışır.
    }

    println!("\n--- Boolean Değerini Kontrol Etme ---");
    let sample_boolean = true; // Test edilecek boolean değer.

    // match yapısı, bir 'bool' tipinin iki olası durumunu kontrol eder (true veya false).
    let binary_match = match sample_boolean {
        false => 0,  // Eğer false ise, 0 değeri atanır.
        true => 1,   // Eğer true ise, 1 değeri atanır.
    };

    println!("Boolean Kontrolü: {} -> {}", sample_boolean, binary_match); // Sonuç olarak bir sayı elde edildi.
}