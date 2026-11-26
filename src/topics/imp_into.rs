// ============================================================
// KONU     : Into Trait (Giriş Dönüşümü)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-4-trait-from.html#into
// AÇIKLAMA : Bu dosya, bir tipin başka bir tipe dönüşümünü (`Into` trait'i ile) 
//            nasıl yapacağımızı gösterir. `From` ve `Into` arasındaki temel fark şudur:
//            - From<T> for U: T'den U'ya dönüşümü tanımlar.
//            - Into<U> for T: T'yi U tipine dönüştürme yeteneğini sağlar (genellikle .into() metodu ile çağrılır).
// ============================================================

use std::convert::Into; // Dönüşüm mekanizması için Into trait'ini içe aktarıyoruz.

/// Kendi özel yapımızı temsil eder. Bu struct, veri tutar ve bu veriyi başka tiplerden dönüştürecek bir konteyner görevi görür.
#[derive(Debug)]
struct Number {
    value: i32, // İçerdiği değer (veri).
}

// IMPLEMENTATION BLOKU: Bu blok, `i32` tipinden `Number` yapısına nasıl dönüşüleceğini tanımlar. 
// 'Into' trait'ini uygulamak için genellikle 'From' uygulanır, ancak .into() metodunu kullanabilmek için bunu sağlamalıyız.
impl Into<Number> for i32 {
    fn into(self) -> Number {
        // Dönüşüm sırasında yeni bir Number nesnesi oluşturulur.
        Number { value: self } 
    }
}

/// Bu fonksiyon, `.into()` metodunu kullanarak basit ve temiz bir tip dönüşümü örneği sunar.
pub fn execute_into() {
    let int: i32 = 5; // Başlangıç tipi i32'dir.

    // .into(): Rust derleyicisi, bu değeri Number tipine dönüştürebileceğini bilir 
    // çünkü biz `impl Into<Number> for i32` bloğunu tanımladık. Bu, en temiz yöntemdir.
    let num: Number = int.into(); 
    println!("Başarıyla dönüştürülen sayı: {:?}", num);
}