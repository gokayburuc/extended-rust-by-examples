// ============================================================
// KONU     : Kapanmanın Tür Anonimliği (Closure Type Anonymity)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-3-closures.html#closure-type-anonymity
// AÇIKLAMA : Bu dosya, bir fonksiyonun parametresi veya dönüş değeri olarak 
//            kullanılan kapamaların (closure) türlerinin nasıl anonim (isim verilmemiş) 
//            olabileceğini gösterir. Rust bu anonim tipler için `impl Trait` kullanır.
// ============================================================

/// Bir fonksiyon, parametre olarak bir kapama bekler. Bu örnekte, bu kapamanın tipinin 
/// derleyici tarafından çıkarıldığı (anonim) bir durumu göstermek için 'FnOnce' trait'i kullanılır.
fn apply_type_anonymity<F>(f: F)
where
    // INFO:  F only can be used once - Burada FnOnce kısıtlaması verilmiştir. 
    // Bu, fonksiyonun parametresi olan kapamanın yalnızca bir kere çağrılabileceği anlamına gelir.
    F: FnOnce(),
{
    f(); // Kapama burada çağrılır ve kaynakları tüketilir (consumed).
}

pub fn execute_closure_type_anonymity() {
    // 'x' çevre değişkenidir ve fonksiyonun kapsamı içinde tanımlıdır.
    let x: i32 = 7;

    // TODO: why impl Fn() type used here for my_print? - Buradaki yorum, kapamanın türünün neden bir parametre olarak kullanıldığını sorguluyor.
    // 'my_print', anonim bir kapama oluşturur ve bu kapama, dışarıdaki 'x' değişkenini yakalar (capture eder).
    let my_print = || println!("Bu gizli değeri gösteriyorum: {}", x);

    // apply_type_anonymity fonksiyonu, 'my_print' kapamasını parametre olarak alır. 
    // Burada, derleyici `impl FnOnce()` türünü çıkarır ve bu sayede anonim bir tip kullanılır.
    apply_type_anonymity(my_print); // Kapamanın çağrılmasıyla birlikte (FnOnce), çevre değişkeni 'x' de tüketilir/kullanılır.
}