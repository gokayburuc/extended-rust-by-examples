// ============================================================
// KONU     : Genel Trait'ler (Generic Traits)
// KAYNAK   : https://doc.rust-lang.org/book/ch10-2-traits.html#defining-your-own-trait
// AÇIKLAMA : Bu dosya, kendi özel trait'lerimizi tanımlamayı ve 
//            bu trait'leri genel fonksiyonlar (generic functions) ile kısıtlamayı gösterir. 
//            Bu, Rust'ta en güçlü soyutlama mekanizmalarından biridir.
// ============================================================

/// Bu bir placeholder yapıdır. Trait örneklemesi için kullanılacaktır.
struct Empty; // Boş yapılar, trait implementasyonu için bazen gereklidir.
struct Null;   // Başka bir boş yapı örneği.

/// DoubleDrop adlı özel bir trait tanımlanır. 
/// <T> parametresi ile bu trait'in T tipine bağımlı olduğunu belirtiriz.
trait DoubleDrop<T> {
    // double_drop fonksiyonu: Kendisini (self) ve bir referans (T) alır, ardından hiçbir şey yapmaz.
    fn double_drop(self, _: T);
}

/// Trait Implementasyonu: Bu 'impl', hangi türlerin bu trait'i uygulayabileceğini söyler.
// <T, U>: Burada iki parametreye bağımlı bir implementasyon yaptık. 
// Yani, DoubleDrop<T> özelliğini uygulamak için hem T hem de U'nun var olması gerekir.
impl<T: Debug + Copy, U> DoubleDrop<T> for U {
    fn double_drop(self, _: T) {
        // Bu metodun gövdesinde hiçbir işlem yapmadık (boş bırakıldı). 
        // Amacımız sadece bu trait'i uygulamak ve bunu bir kısıtlama olarak kullanmaktır.
        println!("Trait uygulandı: DoubleDrop başarıyla çağrıldı.");
    }
}

/// Genel fonksiyon örneği: Bu fonksiyon, hangi tür olursa olsun (T), 
/// eğer o tip 'DoubleDrop<T>' trait'ini uygulamışsa derlenir ve çalışır.
fn execute_generic_trait() {
    let empty = Empty; // Trait implementasyonunda kullanılacak ilk örnek.
    let null = Null;   // Trait implementasyonunda kullanılacak ikinci örnek.

    // Fonksiyon çağrılır: Derleyici, 'Empty' tipinin DoubleDrop<T> trait'ini uygulayıp uygulamadığını kontrol eder.
    empty.double_drop(null); 
}