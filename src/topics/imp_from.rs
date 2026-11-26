// ============================================================
// KONU     : From Trait (Dönüştürme)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-4-trait-from.html
// AÇIKLAMA : Bu dosya, bir tipin başka bir tipe nasıl dönüştürülebileceğini 
//            `std::convert::From` trait'ini kullanarak gösterir. Bu mekanizma, 
//            bir değerden başka bir türe güvenli bir dönüşüm (conversion) yapılmasını sağlar.
// ============================================================

use std::convert::From; // Dönüşüm mekanizması için From trait'ini içe aktarıyoruz.

/// Kendi özel yapımızı temsil eder. Bu struct, veri tutar ve bu veriyi başka tiplerden dönüştürecek bir konteyner görevi görür.
#[derive(Debug)]
struct Number {
    value: i32, // İçerdiği değer (veri).
}

// IMPLEMENTATION BLOKU: Bu blok, `i32` tipinden `Number` yapısına nasıl dönüşüleceğini tanımlar.
impl From<i32> for Number {
    // fn from(item: i32) -> Self: Bu fonksiyon imzası zorunludur. 
    // Rust derleyicisi, bu imza sayesinde 'From' trait'ini otomatik olarak uygular.
    fn from(item: i32) -> Self {
        Number { value: item } // Dönüşüm sırasında yeni bir Number nesnesi oluşturulur.
    }
}

/// Bu fonksiyon, `from` anahtar kelimesiyle dönüşüm işlemini gerçekleştirir.
pub fn execute_from() {
    // 1. Yöntem (explicit): Açıkça `Number::from()` çağrısı yapılır ve i32 -> Number dönüşümü manuel olarak belirtilir.
    let num = Number::from(30);
    println!("Manuel Dönüşüm: Benim sayım {:?}", num);

    // 2. Yöntem (Implicit/Yaygın): Rust, 'From' trait'ini uygulamış olduğu için, 
    // doğrudan `Number` yapısını başlatırken dönüştürme yapılabilir. Bu en yaygın yoldur.
    let another_num: Number = 50.into(); // .into() metodu, hangi From trait'inin kullanılacağını otomatik tahmin eder.
    println!("Implicit Dönüşüm (.into()): Benim sayım {:?}", another_num);
}