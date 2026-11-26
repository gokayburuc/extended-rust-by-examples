// ============================================================
// KONU     : Güvenlik Kontrolleri ile Desen Eşleştirme (Match Guards)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-8-match.html#guards
// AÇIKLAMA : Bu dosya, `match` ifadesinin gücünü gösterir. 
//            'if' ile eklenen bu kontrol mekanizmasına 'guard' (koruma) denir. 
//            Guardlar, desen eşleşmesinin gerçekleşmesi *sonrasında* ek bir koşul testi yapılmasına olanak tanır.
// ============================================================

enum Temperature {
    Celsius(i32), // Celsius: Bir i32 değeri tutar.
    Fahrenheit(i32), // Fahrenheit: Bir i32 değeri tutar.
}

/// Sayısal bir değerin belirli koşulları sağlayıp sağlamadığını kontrol eder (Guard kullanımı).
pub fn execute_guard_match() {
    let number: u8 = 4; // Kontrol edilecek örnek sayı.

    // match yapısı, sırayla deseni kontrol eder ve her desen için ayrı bir 'if' koşulu ekleyebiliriz.
    match number {
        // i if i == 0 : Eğer numara tam olarak 0 ise (pattern eşleşmesi) VE aynı zamanda 'i == 0' koşulu sağlanırsa girer.
        i if i == 0 => println!("Sıfır bulundu."), // Bu blok, yalnızca number=0 iken çalışır.

        // i if i > 0 : Eğer numara pozitifse (pattern eşleşmesi) VE aynı zamanda 'i > 0' koşulu sağlanırsa girer.
        i if i > 0 => println!("Sayı sıfırdan büyüktür."), // Bu blok, number=1, 2, 3... iken çalışır.

        // _: Yukarıdaki hiçbir desen eşleşmezse (else gibi davranır).
        _ => unreachable!("Bu bölüme ulaşılması mantıken imkansız olmalıydı çünkü tüm u8 değerleri yukarıda kapsanmıştır."); // Ulaşılamaz bir durum belirtiriz.
    }
}

/// Enum'ların varyantlarına özel koşullar eklemeyi gösterir (Guard kullanımı).
pub fn execute_guard_base() {
    let temperature = Temperature::Celsius(35); // Başlangıç sıcaklığı: 35 Santigrat.

    // match yapısı, önce tipi kontrol eder, sonra da o tip içindeki veriyi kontrol eder.
    match temperature {
        // Tür eşleşmesi (Temperature::Celsius) VE Guard koşulu (if t > 30): İki adımda kontrol yapılır.
        Temperature::Celsius(t) if t > 30 => println!("{}°C, 30 derecenin üzerinde!", t), // Bu blok çalışacak.
        
        // Aynı tür için genel eşleşme: Yukarıdaki koşul sağlanmazsa burası kontrol edilir.
        Temperature::Celsius(t) => println!("{}°C, 30 dereceye eşit veya altındadır.", t),

        // Farklı bir türe geçiş yapılıyor ve aynı guard mekanizması kullanılıyor.
        Temperature::Fahrenheit(t) if t > 86 => println!("{}°F, 86 Fahrenheit'tan yüksektir!", t),
        Temperature::Fahrenheit(t) => println!("{}°F, 86 Fahrenheit'a eşit veya altındadır.", t),
    }
}