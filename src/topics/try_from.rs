// ============================================================
// KONU     : TryFrom Trait (Başarılı Dönüşüm Denemesi)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-4-trait-from.html#try-from
// AÇIKLAMA : Bu dosya, bir dönüşümün başarılı olup olmadığını güvenli bir şekilde kontrol etmeyi 
//            gösterir. `TryFrom` trait'i, dönüştürülebilirliği garanti etmediği için 
//            sonucu mutlaka bir 'Result<T, E>' türü içinde döndürür. Bu, çalışma zamanı hatalarını önler.
// ============================================================

use std::convert::{TryFrom, TryInto}; // Gerekli trait'leri içe aktarıyoruz.

/// Sadece çift sayıların tutulabileceği bir özel tür tanımlanır. 
#[derive(Debug, PartialEq)]
struct EvenNumber(i32); // Bu yapı sadece çift sayılar için kullanılır.

// Implementasyon: i32 tipinden EvenNumber'a nasıl dönüştürüleceğini tanımlıyoruz.
impl TryFrom<i32> for EvenNumber {
    type Error = (); // Hata türümüz (basitçe boş bir tuple kullanıldı).

    /// Dönüşüm denemesi yapılır. Gelen değer çift ise başarı başarılı (Ok) olur, değilse hata (Err) döner.
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value % 2 == 0 {
            // Başarılı dönüşüm: Ok() ile bir değer döndürülür.
            Ok(EvenNumber(value))
        } else {
            // Başarısız dönüşüm: Err(()) ile hata durumu bildirilir.
            Err(())
        }
    }
}

/// `try_into` metodunu kullanarak, dönüştürmenin başarılı olup olmadığını kontrol ederiz.
pub fn execute_tryfrom() {
    println!("--- 1. Başarılı Dönüşüm Örneği ---");
    // Bu değer çift olduğu için dönüşüm başarılı olur ve Result<EvenNumber, ()> içinde sarılır.
    let result: Result<EvenNumber, ()> = 8i32.try_into();
    assert_eq!(result, Ok(EvenNumber(8))); // Başarılı bir şekilde açılımı kontrol ediyoruz.
    println!("'8' başarıyla çift sayıya dönüştürüldü.");

    println!("\n--- 2. Başarısız Dönüşüm Örneği ---");
    // Bu değer tek olduğu için dönüşüm başarısız olur ve Err(()) döner.
    let result: Result<EvenNumber, ()> = 5i32.try_into();
    assert_eq!(result, Err(())); // Hata durumu yakalandı.
    println!("'5' çift sayıya dönüştürülemedi (Hata başarılı bir şekilde yakalandı).");

    // .ok() veya ? operatörü ile Result tipini güvenli bir şekilde açabiliriz.
}