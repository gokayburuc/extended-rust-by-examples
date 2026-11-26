// ============================================================
// KONU     : Döngülerden Değer Döndürme (Returning from Loops)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#break-and-continue
// AÇIKLAMA : Bu dosya, `loop` yapısının sadece bir kontrol mekanizması olmadığını, 
//            aynı zamanda döngüden bir değer döndürme (return) aracı olarak kullanılabileceğini gösterir.
// ============================================================

/// 'loop' yapısı ile çalışır ve bu yapıdan bir değer döndürerek (break kullanarak) 
/// fonksiyonun ana akışını kontrol eder.
pub fn execute_return_from_loop() {
    let mut counter: u32 = 0; // Sayaç başlangıç değeri.

    // 'loop' yapısı sonsuz döngü demektir ve bir 'break' ile sonlandırılmazsa derleme hatası verir.
    let result: u32 = loop {
        counter += 1; // Sayacı artırıyoruz (Her turda bu çalışacak).

        if counter == 10 {
            // break ifadesi, sadece döngüyü durdurmakla kalmaz, aynı zamanda parantez içindeki değeri de döndürür.
            println!("Döngü 10'a ulaştı ve sonlanıyor...");
            break counter * 2; // Döndürülen değer (10 * 2 = 20) 'result' değişkenine atanır.
        }
        
        // Bu kod satırı, döngüden çıkılmadığı sürece çalışmaya devam eder.
    };

    // Sonuç: 'break' ile döndürülen değer burada yakalanır ve tipinden çıkarılır (u32).
    println!("Döngüden geri dönen nihai sonuç: {}", result);

    // Doğrulama: Döngünün beklendiği gibi 20 değeri verdiğini kontrol ederiz.
    assert_eq!(result, 20); // Bu assertion'un geçmesi, döngünün doğru çalıştığını gösterir.
}