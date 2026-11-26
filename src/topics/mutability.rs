// ============================================================
// KONU     : Değiştirilebilirlik (Mutability)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-1-variables.html#mutability
// AÇIKLAMA : Rust, varsayılan olarak tüm değişkenleri 'immutable' (değişmez) yapar. 
//            Bu özellik, programın daha güvenli olmasını sağlar. Değerin değiştirilebilmesi için 
//            açıkça `mut` anahtar kelimesini kullanmamız gerekir.
// ============================================================

pub fn execute_mutability() {
    // --- Immutable Binding (Değişmez Bağlama) ---
    let _immutable_binding: i32 = 1; // 'mut' kullanılmadığı için bu değişken sabittir.
    println!("Sabit değer (Immutable): {}", _immutable_binding);

    // --- Mutable Binding (Değiştirilebilir Bağlama) ---
    let mut mutable_binding: i32 = 1; // 'mut' anahtar kelimesi, değişkenin yeniden atanmasına izin verir.
    println!("Başlangıç değeri (Mutable): {}", mutable_binding);

    // Değer başarıyla değiştirilebiliyor.
    mutable_binding += 1; // Yeni değer: 2
    println!("Değiştirilmiş değer: {}", mutable_binding);

    // HATA ÖRNEĞİ YORUMU: Aşağıdaki satır derleme zamanında hata verir çünkü 'immutable' değişkenler değiştirilemez.
    // _immutable_binding += 1; // Bu satırı kaldırmadığınız takdirde, derleyici bunu reddeder.
}