// ============================================================
// KONU     : İfadeler (Expressions)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-3-expressions.html
// AÇIKLAMA : Rust'ta her şey bir ifadedir! Bu dosya, fonksiyon gövdesi içindeki 
//            ifadenin değer döndürme özelliğini ve bu değerlerin nasıl yakalandığını gösterir.
//            Bu yapı, sadece yan etki (side-effect) yaratmak için değil, aynı zamanda 
//            bir değeri hesaplamak ve o değeri kullanmak için de kullanılır.
// ============================================================

pub fn execute_expressions() {
    let x: u32 = 5; // İşlemde kullanılacak başlangıç değerimiz.

    // Blok İfadeleri (Block Expressions): {} süslü parantezler içinde bir ifade bloğu oluşturulur.
    let y = {
        // Bu blok içindeki tüm satırlar çalışır, yan etkiler yaratır (println).
        let x_squared = x * x; // Yerel sabit (const) tanımlama veya hesaplama.
        let x_cubed = x_squared * x; // Önceki sonuç kullanılarak yeni bir değer hesaplanır.
        
        // printout: Bu satırlar yan etki yaratır, ancak bu bloktan çıkan nihai değer sadece son ifadedir.
        println!("x kare değeri (yan etki): {}", x_squared); 
        println!("x küp değeri (yan etki): {}", x_cubed);
    }; // <-- Blok bittiği anda, bloğun en son ifadesinin sonucu 'y' değişkenine atanır. Bu örnekte bu, 'x_cubed' değeridir.

    // Basit bir ifade ataması: { 2 * x } - Süslü parantezler içinde tek bir hesaplama yapmak için kullanılır.
    let z = { 2 * x }; // Hesaplama yapılır ve sonuç (10) 'z' değişkenine atanır.

    println!("-------------------------------");
    // Sonuçları kontrol ediyoruz:
    println!("Orijinal x değeri: {:?}", x);
    println!("Blok ile hesaplanan y değeri (x küpü): {:?}", y); 
    println!("Basit blok ile hesaplanan z değeri (2*x): {:?}", z);
}