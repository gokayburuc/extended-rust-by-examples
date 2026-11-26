// ============================================================
// KONU     : where Kısıtlamaları (Where Clauses)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-match.html#where-clauses
// AÇIKLAMA : Bu dosya, bir trait'in yalnızca belirli koşullar sağlandığında 
//            uygulanabileceğini (implement edilebileceğini) gösterir. 'where' anahtar kelimesi, 
//            bir türün hangi kısıtlamalara sahip olması gerektiğini belirtmek için kullanılır.
// ============================================================

use std::fmt::Debug; // Debug trait'ini kullanmak için gerekli.

// Trait tanımı: Bir özelliğe sahip olmak için bir temel gereksinim (trait bound) tanımlarız.
trait PrintInOption {
    /// Bu metod, sadece kendisine 'self' değerini veren türler üzerinde kullanılabilir.
    fn print_in_option(self); 
}

// Trait Uygulama: Burada 'where' yan tümcesi kullanılıyor.
// <T> - Genel parametre.
// where Option<T>: Bu implementasyon, sadece T tipinde bir değerin `Option` sarmalayıcısı olabilmesi koşuluyla geçerlidir.
impl<T> PrintInOption for T
where
    // Kısıtlama: 'Option<T>' tipinin Debug trait'ini uygulaması zorunludur ki bu yüzden hata ayıklanabilsin.
    Option<T>: Debug, 
{
    fn print_in_option(self) {
        // self değeri bir Option olduğu için, println! makrosu içinde doğrudan kullanılabilir.
        println!("Bu tipte bir değer bulundu: {:?}", self); // Tip güvenliği sayesinde burası derlenir ve çalışır.
    }
}

/// 'where' ile kısıtlanmış trait implementasyonunun kullanıldığı fonksiyon.
pub fn execute_where_clause() {
    let vec = vec![1, 2, 3]; // Vec<i32> tipinde bir vektör oluşturulur.

    // Vektörün elemanları üzerinde 'print_in_option' metodunu çağırabiliriz, çünkü Vec<i32> türü,
    // Option<T> gereksinimini karşılayan başka bir yapıyla (yani `Option<&i32>` ile) çalıştırılabilir.
    println!("Vektör üzerinde trait metodu çağrılıyor.");
    vec.print_in_option(); // Derleyici, bu çağrıyı geçerli kabul eder çünkü gerekli kısıtlamalar sağlanmıştır.
}