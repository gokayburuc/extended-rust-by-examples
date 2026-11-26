// ============================================================
// KONU     : Tür Sınırları (Trait Bounds) ile Genel Fonksiyonlar
// KAYNAK   : https://doc.rust-lang.org/book/ch10-2-traits.html#trait-bounds
// AÇIKLAMA : Bu dosya, Rust'ta genel fonksiyonlar ve struct'lar tanımlarken 
//            hangi türlerin hangi özelliklere sahip olması gerektiğini (Trait Bounds) 
//            nasıl kısıtlayacağımızı gösterir. Bu, tip güvenliğini sağlamanın temel yollarından biridir.
// ============================================================

// std::fmt içindeki Debug trait'ini projeye dahil ediyoruz.
use std::fmt::Debug;

// Rectangle yapısı (struct) tanımlanıyor ve #[derive(Debug)] ile otomatik Debug implementasyonu sağlanıyor.
#[derive(Debug)] // Derleyiciye, bu struct'ın standart hata ayıklama çıktısına sahip olduğunu söyleriz.
struct Rectangle {
    length: f64,
    height: f64,
}

// Oval yapısı (Struct) tanımlanır. Bu yapı sadece örnek amaçlıdır ve bir trait kısıtlaması örneği olarak kullanılabilir.
struct Oval {
    radius: f64,
    second_radius: f64,
}

// Kullanılmayan kod uyarılarını engellemek için #[allow(dead_code)] eklenmiş Triangle yapısı.
#[allow(dead_code)]
struct Triangle {
    length: f64,
    height: f64,
}

/// Bir yüzey alanına sahip olma yeteneğini tanımlayan özel bir trait oluşturulur. 
/// Bu trait, herhangi bir türün (T) bu özelliği uygulaması gerektiğini belirtir.
trait HasArea {
    // Fonksiyon imzası: Alanı hesaplayan ve f64 döndüren bir metot tanımlanır.
    fn area(&self) -> f64;
}

// Implementasyon: Rectangle yapısına, alanı hesaplama yeteneğini (HasArea trait'ini) ekliyoruz.
impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.length * self.height // Alan formülünü kullanıyoruz.
    }
}

// Genel Fonksiyon 1: Debug Trait Bound kullanımı.
/// T tipindeki bir değeri kabul eder, ancak bu değerin 'Debug' özelliğine sahip olmasını zorunlu kılar.
fn print_debug<T: Debug>(t: &T) {
    // Derleyici, yalnızca Debug trait'ini uygulayan tiplerle çağrılabilir.
    println!("Hata ayıklama çıktısı (Debug): {:?}", t);
}

// Genel Fonksiyon 2: HasArea Trait Bound kullanımı.
/// T tipindeki bir nesnenin 'HasArea' özelliğini uygulaması zorunludur. Bu sayede güvenli alan hesaplaması yapılır.
fn area<T: HasArea>(t: &T) -> f64 {
    // Derleyici, 'area()' metodunun varlığını garanti eder.
    t.area()
}

// Ana çalıştırma fonksiyonu
pub fn execute_generic_bounds() {
    // 1. Nesne oluşturma ve kullanım (Trait Bound gerektirir)
    let rectangle = Rectangle {
        length: 3.0, // Genişlik
        height: 4.0, // Yükseklik
    };

    // Örnek bir Triangle nesnesi (sadece yapı tanımı için)
    let _triangle = Triangle {
        length: 3.0,
        height: 4.0,
    };

    // print_debug çağrısı: Rectangle'ın Debug trait'ine sahip olması sayesinde çalışır.
    print_debug(&rectangle);

    // area çağrısı: Sadece HasArea özelliğini uygulayan türler kullanılabilir.
    println!("Hesaplanan Alan: {}", area(&rectangle));
}