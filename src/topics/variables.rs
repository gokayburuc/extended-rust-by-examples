// ============================================================
// KONU     : Değişkenler (Variables)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-1-variables.html
// AÇIKLAMA : Bu dosya, Rust'taki temel değişken tanımlama kurallarını gösterir. 
//            Değişkenler sabit değerleri tutmak için kullanılır. 'mut' anahtar kelimesi ile değiştirilebilirlik sağlanır.
// ============================================================

pub fn variable_execute() {
    // --- Sabit Değer Tanımlama (Immutable) ---
    let my_first_number: i32 = 5; // Tür belirtmek isteğe bağlıdır, ancak açıkça belirtilmesi iyi bir pratiktir.
    println!("İlk sayı değeri (değişmez): {}", my_first_number);

    // --- Değiştirilebilir Değer Tanımlama (Mutable) ---
    let mut my_second_number: i32 = 25; // 'mut' anahtar kelimesi, değişkenin yeniden atanmasına izin verir.
    println!("Başlangıç değeri: {}", my_second_number);
    my_second_number = 45; // Değer başarıyla değiştirildi.
    println!("Yeni değer: {}", my_second_number);

    // --- Farklı Veri Tipleri (Types) ---
    
    // Float (Kayar Noktalı Sayı): Ondalıklı sayıları tutmak için kullanılır.
    let weather_degree: f32 = 34.45;
    println!("Hava durumu: {} derece", weather_degree);

    // Boolean (Mantıksal Değer): Doğru veya yanlış değerini tutar.
    let drive_licence: bool = true; // Kullanıcının ehliyet sahibi olup olmadığını kontrol eder.
    let engineering_diplom: bool = true; // Akademik bir durumu gösterir.
    println!("Ehliyet Kontrolü: {}", drive_licence);
    println!("Diploma Kontrolü: {}", engineering_diplom);

    // String (Metin): Değişmez metinsel veri tutmak için kullanılır. 
    let firstname: String = String::from("Gökay"); // Bir String örneği oluşturulur.
    let lastname: String = String::from("BURUC"); // Başka bir String örneği.
    println!("Kullanıcı Adı: {} {}", firstname, lastname); // İki string birleştirilerek ekrana yazdırılır.
}