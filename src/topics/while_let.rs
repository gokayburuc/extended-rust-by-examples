// ============================================================
// KONU     : while let Döngüsü (While Let)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#while-let
// AÇIKLAMA : Bu dosya, Rust'taki `while let` yapısını gösterir. 
//            Bu yapı, bir değerin belirli bir desen eşleşmesi sağladığı sürece döngüye devam etmeyi sağlar. 
//            Bu, özellikle 'Option' veya 'Result' gibi opsiyonel yapılarda kodun akışını basitleştirir ve güvenliği artırır.
// ============================================================

/// Bir Option<T> değeri varken (Some) ne zaman döngüye devam edeceğimizi kontrol eder.
pub fn execute_while_let() {
    // Başlangıç değeri: 'optional' değişkenine Some(0) atıyoruz. Bu, döngünün başlaması için gereklidir.
    let mut optional: Option<u32> = Some(0);

    println!("--- while let ile Döngü ---");
    
    // while let Some(i) = optional: 
    // 1. 'optional' değişkeninin değeri kontrol edilir.
    // 2. Eğer bu değer None değilse (Some ise), eşleşme başarılı olur ve içindeki değere 'i' adıyla erişilir.
    while let Some(i) = optional {
        println!("Şu anda i değeri: {}", i);

        if i > 9 {
            // Koşul sağlanmadığında döngüden çıkılır (kullanıcıya bildirme amaçlı).
            println!("\nDeğer 9'dan büyük, döngü sonlanıyor!");
            break; 
        } else {
            // Değeri artırıyoruz ve 'optional' değişkenine yeni değeri atayarak döngünün devam etmesini sağlıyoruz.
            println!("i değerini artırılıyor.");
            optional = Some(i + 1); // ÖNEMLİ: Bir sonraki tur için 'optional' güncellenmelidir.
        }
    }

    // Döngüden çıkıldıktan sonra kontrol:
    match optional {
        None => println!("Döngü, None değeri ile sonlandı."),
        Some(val) => println!("Son döngüde kalan değer: {}", val),
    }
}