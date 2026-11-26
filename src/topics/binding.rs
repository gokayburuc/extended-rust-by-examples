// ============================================================
// KONU     : Bağlama (Binding) ve Pattern Matching
// KAYNAK   : https://doc.rust-lang.org/book/ch6-1-match.html
// AÇIKLAMA : Bu dosya, Rust'ta 'match' ifadesinin gücünü gösterir. 
//            Bu yapı, değerleri desenlerle (patterns) eşleştirerek 
//            kodun akışını kontrol etmemizi sağlar ve enumlar ile sayılarla çalışmada çok kullanışlıdır.
// ============================================================

/// Yaş bilgisini döndüren fonksiyon. Bu, bir 'binding' örneği olarak kullanılabilir.
fn age() -> u32 {
    15 // Örnek amaçlı sabit değer verildi. Gerçek uygulamada dinamik olmalıdır.
}

#[allow(unreachable_patterns)]
/// Farklı yaş aralıklarını 'match' ifadesi kullanarak kontrol eder. Bu, bir enumarasyon (enum) benzeri mantık kurar.
pub fn execute_binding() {
    println!("Lütfen ne tür bir kişi olduğunuzu söyleyin");

    // match: Sağdaki değeri alır ve sağdan sola doğru belirtilen desenlerle eşleştirmeye çalışır.
    match age() {
        // 0 ile eşleşirse (Pattern Matching): 0 yaşındaki biri için mesaj verilir.
        0 => println!("Henüz birinci yaş günümü kutlayamadım"),
        
        // n @ 1..=12: Eğer 'n' değeri 1 ile 12 arasındaysa bu bloğa girer. '@' deseni yakalanan değeri değişken olarak saklar.
        n @ 1..=12 => println!("Ben {} yaşında bir çocuğum.", n),
        
        // n @ 13..=19: Eğer 'n' değeri 13 ile 19 arasındaysa bu bloğa girer.
        n @ 13..=19 => println!("Ben {} yaşında bir ergenim.", n),

        // WARN: this is unreachable - Bu desene yakalanmak imkansızdır, çünkü yukarıdaki aralıklar tüm u32 değerlerini kapsar (veya hata verir).
        n @ (1 | 7 | 15 | 13) => println!("Ben {} yaşında bir ergenim. (Bu blok teorik olarak ulaşılamaz)", n),
        
        // Son desen: Yukarıdaki hiçbir şarta uymayan tüm diğer durumları kapsar. Bu, 'default' veya 'else' gibi davranır.
        n => println!("Ben {} yaşındaki bir büyüğüm.", n),
    }
}

/// Bir değerin Option<u32> olabileceğini simüle eder. Bu, değeri garanti etmeyen durumlarda (None) kullanışlıdır.
fn some_number() -> Option<u32> {
    Some(42) // Başarıyla bir değer döndürülüyor.
}

/// 'match' ifadesini kullanarak bir Option tipindeki değeri güvenli bir şekilde açar.
pub fn execute_enum_binding() {
    // match ile Option<T> üzerinde işlem yapmak, programın çökmesini engeller (panic) çünkü None durumunu da ele alırız.
    match some_number() {
        // Some(n @ 42): Eğer değer 'Some' ise VE değeri tam olarak 42 ise bu blok çalışır.
        Some(n @ 42) => println!("Cevap: {}!", n),
        
        // Some(n): Yukarıdaki eşleşme olmazsa, herhangi bir diğer Some değeri için burası çalışır.
        Some(n) => println!("İlginç değil... {}", n),
        
        // _: Bu, None durumunu yakalar (match'teki 'else' gibi davranır).
        _ => (), // Hiçbir şey yap (no operation)
    }
}