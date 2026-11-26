// ============================================================
// KONU     : Genel Türler (Generics)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-generics.html
// AÇIKLAMA : Bu dosya, Rust'taki genel programlama yapısını gösterir. 
//            Generic parametreler (`<T>`) sayesinde, bir fonksiyon veya yapı, 
//            hangi tipte veriyle çalışacağını derleme zamanında belirleyebilir, 
//            bu da kodun yeniden kullanılabilirliğini artırır.
// ============================================================

// A: Basit bir 'concrete' (somut) yapıdır. Bu yapı sadece bu dosya içinde ve spesifik durumlarda kullanılır.
struct A; 

// Single: Sadece 'A' tipini tutmak üzere tasarlanmış wrapper struct.
struct Single(A); // Yapının içine A tipi sarılır (Wrapper).

// SingleGen: Birden fazla, genel (generic) türü kabul eden bir yapıdır.
struct SingleGen<T>(T); // <T> parametresi sayesinde bu yapı, T tipinden herhangi bir veri tutabilir.

fn execute_generics_sample() {
    println!("--- Generic Yapı Örneği ---");
    
    // 1. Concrete Tip Kullanımı: Bu yapının sadece 'A' ile kullanılması gerektiğini gösterir.
    let _s = Single(A); // Sadece A tipini içeren bir örnek oluşturuldu.

    // 2. Explicit Parametre Belirtme (Explicit Type Parameter): Hangi türü kullandığımızı açıkça belirtiyoruz.
    // Bu, derleyiciye T'nin char olduğunu söylüyoruz.
    let _char: SingleGen<char> = SingleGen('a'); // Tek bir karakter (char) tutar.

    // 3. Implicit Parametre Belirtme (Implicit Type Parameter): Derleyici, argümandan yola çıkarak T tipini tahmin eder ve bunu kullanır.
    let _t = SingleGen(A); // Tip A olarak çıkarım yapıldı.
    let _number = SingleGen(6); // Tip i32 olarak çıkarım yapıldı.

    // Farklı tiplerle kullanım: Genel yapımızın esnekliğini gösterir.
    let _character_wrapper = SingleGen('a'); 
    let _option_wrapper = SingleGen(true);
}