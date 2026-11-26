// ============================================================
// KONU     : Enum'ları Desenlere Ayrıştırma (Destructuring Enums)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-8-match.html#destructuring-enums
// AÇIKLAMA : Bu dosya, bir enum türünün hangi varyantının bulunduğu 
//            ve bu varyantların içindeki verilerin (tuple) nasıl yakalanacağını 
//            gösterir. Bu yapı, programın farklı durumları güvenli bir şekilde işlemesini sağlar.
// ============================================================

/// Farklı renk bileşenlerini tutan bir enum tanımlıyoruz. 
/// Bazı varyantlar sadece bir değer beklerken (Red), bazıları ise 
/// birden fazla parametre (tuple) bekleyebilir.
#[derive(Debug)] // Debug trait'i eklemek, yazdırma işlemleri için kullanışlıdır.
enum Color {
    Red,         // Parametresiz varyant (yalnızca bir etiket).
    Blue,        // Parametresiz varyant.
    Green,       // Parametresiz varyant.

    RGB(u32, u32, u32), // Üç adet u32 parametresi alan tuple yapısı.
    HSV(u32, u32, u32), // Hue, Saturation, Value değerlerini tutar.
    HSL(u32, u32, u32), // Hue, Saturation, Lightness değerlerini tutar.
    CMY(u32, u32, u32), // Cyan, Magenta, Yellow bileşenleri.
    CMYK(u32, u32, u32, u32), // Dördüncü bir kanal (Black/Siyah) eklenmiş hali.
}

/// 'match' ifadesini kullanarak Color enum'ının hangi varyantı olduğunu kontrol eder 
/// ve o varyanta özel işlemler yapar. Bu, güvenli programlama için kritiktir.
pub fn execute_destructure_enums() {
    // Örnek olarak RGB yapısında bir renk oluşturuyoruz (R:122, G:17, B:40).
    let color = Color::RGB(122, 17, 40);

    println!("Hangi renkten bahsediyoruz?");

    match color {
        // Parametresiz eşleşme: Eğer renk doğrudan 'Red' ise bu bloğa girer.
        Color::Red => println!("Renk Kırmızı! (Red)"),
        
        // Yine parametresiz varyantlar için kontrol yapılır.
        Color::Blue => println!("Renk Mavi."),
        Color::Green => println!("Renk Yeşil."),

        // Tuple Destructuring: Eğer varyant RGB ise, eşleşme sırasında içerisindeki üç değer 
        // sırasıyla r, g ve b değişkenlerine atanır (destructure).
        Color::RGB(r, g, b) => println!("Kırmızı bileşen: {:#?}, yeşil: {:#?}, mavi: {:#?}!", r, g, b),

        // Farklı bir tuple yapısı için eşleşme.
        Color::HSV(h, s, v) => println!("Ton (Hue): {}, doygunluk (Saturation): {}, parlaklık (Value): {}!{}", h, s, v),
        Color::HSL(h, s, l) => println!("Ton: {}, doygunluk: {}, açıklık: {}!", h, s, l),
        Color::CMY(c, m, y) => println!("Cyan: {:#?}, Magenta: {:#?}, Yellow: {:#?}!", c, m, y),
        // 4 bileşenli tuple için eşleşme.
        Color::CMYK(c, m, y, k) => println!(
            "Cyan: {:#?}, magenta: {:#?}, yellow: {:#?} ve siyah (key): {:#?}!",
            c, m, y, k
        ),
    };
}