// ============================================================
// KONU     : let-else İfadesi (let-else)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-5-match.html#if-else
// AÇIKLAMA : Bu dosya, bir 'let' bağlamının içine yerleştirilen 
//            bir 'if/else' yapısını gösterir. Bu yapı, bir değeri hesaplayıp 
//            o hesaplanan değeri doğrudan yeni bir değişkene atayarak (binding) kullanılmasını sağlar.
// ============================================================

use std::str::FromStr; // String'den başka tiplere dönüşüm için gerekli trait.

/// Bir girdi stringinden, ilk sayıyı ve ikinci kelimeyi ayıklamaya çalışan fonksiyon.
fn get_count_item(s: &str) -> (u64, &str) {
    // 1. Adım: String'i boşluklara göre bölen bir iterator oluşturulur.
    let mut it = s.split(' ');

    // Güvenli eşleştirme (Safe Pattern Matching): Bu ifade, iteratörden iki değer almayı dener.
    // 'else' bloğu (match'teki ? yerine) bu deseni yakalayamazsa panik yapar.
    let (Some(count_str), Some(item)) = (it.next(), it.next()) else {
        panic!("Veri parçalama hatası: '{}' formatında bir 'sayı kelime' çifti bulunamadı.", s);
    };

    // 2. Adım: Sayısal dönüşüm. Buradaki `let Ok(...) = ...` yapısı, hata yönetimini gösterir.
    let Ok(count): u64 = u64::from_str(count_str) else {
        panic!("Sayıya dönüştürme hatası: '{count_str}' geçerli bir tam sayı değil.");
    };

    // Başarılı dönüşüm sonrası, hem sayıyı (u64) hem de kelimeyi (&str) içeren bir tuple döndürülür.
    (count, item)
}

/// 'let-else' yapısının kullanımını test eder: Bir fonksiyon çağrılır ve dönen değeri bir değişkene bağlarız.
pub fn execute_get_count_item() {
    // assert_eq!: Bu, beklenen sonucu kontrol eden bir test makrosudur. Çalışmaması derleme zamanında hata verir.
    assert_eq!(get_count_item("3 chairs"), (3, "chairs")); // Beklenen tuple: (3u64, "chairs") olmalı.
}