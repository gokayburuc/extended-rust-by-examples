// ============================================================
// KONU     : Assert Makroları (Assertions)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-1-variables.html#assertions
// AÇIKLAMA : Bu dosya, programın mantıksal olarak doğru olması gereken noktaları 
//            belirleyen `assert!` makrolarını gösterir. Bunlar, kodun sadece belirli koşullar altında 
//            çalışması gerektiğini garanti eden derleme zamanı kontrolleridir (genellikle debug modunda).
// ============================================================

pub fn execute_assert() {
    let x: i32 = 5; // Kontrol edilecek ilk değişken.
    let y: i32 = 3; // Beklenen değer.

    // assert_eq!(bekleneni, beklenen_değer): İki değeri karşılaştırır. Eğer eşit değillerse panik yapar.
    assert_eq!(x, y, "Hata: {} değeri {} olmamalıydı.", x, y); 

    // assert!(koşul): Sadece bir boolean koşulu kontrol eder. Koşul yanlışsa (false) program çöker.
    let has_licence: bool = true; // Varsayalım ki ehliyetimiz var ve bu yüzden assertion başarılı.
    assert!(has_licence, "Hata: Ehliyet yok!");

    // TODO: assert_eq! kullanımı için bir örnek eklenebilir.

    // Farklı değerleri karşılaştırmak için kullanılır. Eğer eşit değilse panik yapar.
    let a = 10;
    let b = 20;
    assert_ne!(a, b, "Değerler birbirine eşit olmamalıydı."); // Bu assert başarılı olur çünkü 10 != 20.

    // TODO: assert_matches! makrosu, daha karmaşık eşleşmeler için kullanılır ve sadece belirli desenlerle çalışır.
}