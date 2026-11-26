// ============================================================
// KONU     : Döngüler (Loops)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#loop
// AÇIKLAMA : Bu dosya, Rust'taki temel döngü mekanizmalarını (`loop`, `while`, `for`) 
//            ve onların kullanım senaryolarını göstermektedir. Döngüler, belirli bir kod bloğunu 
//            belirlenen koşul sağlanana kadar tekrar çalıştırmak için kullanılır.
// ============================================================

/// Sonsuz döngü yapısını (loop) kullanır. Bu yapı, manuel kontrol gerektirir çünkü doğal bir bitiş noktası yoktur.
pub fn loop_execute() {
    let mut count: u32 = 0; // Sayacı başlatıyoruz.

    println!("Sonsuz Döngü Başlatılıyor...");

    loop { // 'loop' anahtar kelimesi ile sonsuz döngü başlar.
        count += 1; // Her turda sayaç artırılır.

        if count == 3 {
            println!("three"); // Bu kısım çalışır.

            // continue: Bu komut, döngünün kalan kodlarını atlar ve hemen bir sonraki iterasyona geçer.
            continue;
        }

        println!("{}", count); // Normal çıktı.

        if count == 5 {
            println!("İşlem tamamlandı (break ile çıkılıyor).");
            // break: Bu komut, döngüden tamamen çıkar ve kodun buradan devam etmesini sağlar.
            break; 
        }
    }
}