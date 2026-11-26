// ============================================================
// KONU     : if let İfadesi (if let)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-8-match.html#iflet
// AÇIKLAMA : Bu dosya, `if let` yapısını kullanmayı gösterir. 
//            Bu yapı, yalnızca bir değeri belirli bir desen eşleşmesi sağladığı sürece 
//            bir kod bloğunu çalıştırmak istediğimiz durumlarda çok kullanışlıdır. 
//            'match' ifadesinin daha temiz ve kısası bir alternatifidir.
// ============================================================

// Örnek Enum tanımlamaları
enum Foo { // 'Foo' adlı bir enum tanımlanır, farklı durumları temsil eder.
    Bar,     // Parametresiz varyant 1.
    Baz,     // Parametresiz varyant 2.
    Qux(u32), // Bir tamsayı değeri taşıyan (tuple) varyant.
}

pub fn execute_iflet() {
    // --- Option<T> ile Kullanım ---
    // Bu yapıda bir değerin varlığı kontrol edilir ve varsa, o değer 'i' değişkenine bağlanır.
    let number: Option<i32> = Some(7); // Başarılı bir örnek (Some değeri).

    // if let Some(i) = number: Sadece 'number' Some olduğunda bu blok çalışır.
    if let Some(i) = number {
        println!("Değer bulundu ve eşleşti! Değeri: {}", i); // Çıktı: 7
    }

    // if let None = letter: Eğer değer 'None' ise (hiçbir şey yoksa), bu blok çalışır.
    let letter: Option<i32> = None;
    if let Some(i) = letter {
        println!("Bu satıra ulaşılamaz.");
    } else {
        // Else bloğu, if let'in alternatif akışını sağlar.
        println!("Değer yok (None). Alternatif mesaj veriliyor!"); 
    }

    // --- Bool Değeri ile Kullanım ---
    let i_like_letters: bool = false; // Test etmek için yanlış bir değer atandı.

    // if let Some(i) = emoticon: Eğer 'emoticon' değeri Some olsaydı çalışırdı, ama None olduğu için else bloğu çalışır.
    if let Some(i) = None {
        println!("Bu satıra ulaşılamaz.");
    } else if i_like_letters {
        // Bu koşul yalnızca `i_like_letters` true ise çalışır.
        println!("Harfleri seviyorum!");
    } else {
        // Hem 'emoticon' None olduğu hem de 'i_like_letters' false olduğu için burası çalışır.
        println!("Ne harfler ne de emojiler sebebiyle bir mesaj verilemiyor.");
    }
}

/// Enum varyantlarına özel koşullu kontrol yapma örneği (Guard ile birlikte kullanılabilir).
pub fn execute_if_let_second() {
    // Yapı örnekleri oluşturulur.
    let a = Foo::Bar;
    let b = Foo::Baz;
    let c = Foo::Qux(100);

    println!("\n--- Enum ile if let ---");

    // 1. Basit Eşleştirme: Sadece varyantın adını kontrol eder.
    if let Foo::Bar = a {
        println!("a, Bar varyantıdır."); // Bu çalışır çünkü 'a' gerçekten bir Foo::Bar tipidir.
    }

    // WARN: Eğer bu blokta sadece `if let Foo::Bar` yazılırsa ve 'b' farklı bir şeyse (Baz), 
    // derleyici hata verir, çünkü b kesinlikle Bar olmadığını bilir. Bu yüzden `if let` kullanmak güvenlidir.
    if let Foo::Bar = b {
        println!("Bu satıra ulaşılmaz.");
    }

    // Tuple ile eşleştirme: Değeri yakalayıp bir değişken adı (value) verilir.
    if let Foo::Qux(value) = c {
        println!("c, Qux varyantıdır ve değeri: {}", value); // 'value' değişkeni artık 100 değerini tutar.
    }

    // Pattern Guard kullanımı: hem desen eşleşmesi yapılır hem de ek koşul kontrol edilir.
    if let Foo::Qux(_value @ 100) = c {
        println!("c, tam olarak 100 değeri taşıyor."); // Bu blok çalışır.
    }
}