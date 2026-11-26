// ============================================================
// KONU     : Generics İçinde Trait Implementasyonu (Generic Implementation)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-generics.html#impl-for-generic-type
// AÇIKLAMA : Bu dosya, bir yapının (struct) üyelerinin veya genel fonksiyonların 
//            birden fazla farklı tür için nasıl davranacağını tanımlamayı gösterir.
//            Bu mekanizma, aynı yapıya farklı tiplerle özelleşmiş davranışlar eklememizi sağlar.
// ============================================================

// S: Trait implementasyonlarında kullanılan somut bir yardımcı yapıdır.
struct S;

// GenericVal<T>: Bu genel yapı, T tipinde herhangi bir değer tutabilir (Wrapper).
struct GenericVal<T>(T);

// --- Özel Implementasyonlar ---

// 1. <f32> ile Kısıtlı Impl: YALNIZCA T tipi f32 ise bu implementasyon çalışır.
impl GenericVal<f32> {} // Bu, sadece float değerleri için bir "placeholder" implementasyonu yapar.

// 2. S'ye özgü Implementasyon: 'S' tipine özel davranış tanımlanabilir.
impl GenericVal<S> {} // Bu ise yalnızca 'S' tipini tutan yapılar için geçerlidir.

// 3. Tüm T tipleri için Genel Implementasyon: En geniş kapsamlı implementasyondur.
impl<T> GenericVal<T> {} // <T>: Bu impl, T hangi tip olursa olsun (i32, f64, String vb.) çalışır.


// --- Yapı Üzerinde Metotlar (Method on Structs) ---

// Val yapısı: İçindeki 'val' alanı her zaman bir f64 olacaktır.
struct Val {
    val: f64,
}

impl Val {
    /// Bu metod, sadece kendisine çağrılan örnek (self) üzerindeki değeri okuyan ve 
    /// bu değeri referans olarak geri döndüren bir metottur.
    fn value(&self) -> &f64 {
        // &self.val: Bellekten kopyalama yapmadan (reference) veriye erişiyoruz. Bu, performanstan ödün vermemizi sağlar.
        &self.val
    }
}

// --- Generic Yapı Üzerinde Metotlar ---

// GenVal<T> struct'ının tüm varyantları için genel bir metot tanımlıyoruz.
impl<T> GenericVal<T> {
    /// Bu metod, hangi tipte olursa olsun (T), sadece içindeki değeri referans olarak okur.
    fn value(&self) -> &T {
        // &self.gen_val: T tipinde bir değerin referansını döner.
        &self.gen_val
    }
}

pub fn execute_generic_implementation() {
    println!("--- Yapı Üzerindeki Metot Kullanımı ---");
    
    // 'Val' somut yapımızdan bir örnek oluşturulur.
    let x = Val { val: 3.0 };

    // Method çağrısı: &self kullanıldığı için, yalnızca okuma yaparız ve x objesi kullanılabilir kalır.
    // Sonuç olarak sadece referansın değerini yazdırırız.
    println!("Val::value() sonucu (referans): {}", x.value()); // Çıktı: 3.0

    println!("\n--- Generic Yapı Üzerinde Metot Kullanımı ---");
    
    // Tip çıkarımı ile bir örnek oluşturulur ve generic metodu çağrılır.
    let y = GenericVal { gen_val: 3i32 }; // T tipi burada i32 olarak tahmin edildi.

    // Genelleştirilmiş metod çalışır, hangi tipte olduğumuz önemli değil (T).
    println!("GenericVal::value() sonucu (referans): {:?}", y.value()); 
}