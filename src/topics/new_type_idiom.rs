// ============================================================
// KONU     : Yeni Tür Idiomları (New Type Idioms)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-4-trait-from.html#new-types
// AÇIKLAMA : Bu dosya, birim farklılıklarını modellemek için 
//            özel türler (New Types) tanımlamayı ve bu yeni tiplerle 
//            işlem yapmak için trait'leri nasıl kullanacağımızı gösterir. 
//            Bu, sadece veri tipini değil, aynı zamanda o verinin 
//            hangi *anlamda* kullanıldığını da derleyiciye öğretir.
// ============================================================

// Miles ve Kilometers: Bu iki yapımız, temel olarak f64 tutsalar bile, 
// farklı birimleri temsil ettikleri için ayrı türler olarak tanımlanır.
struct Miles(f64);
struct Kilometers(f64);

impl Miles {
    /// Mil'i kilometreye dönüştüren metot (Conversion logic).
    pub fn to_kilometers(&self) -> Kilometers {
        // Dönüşüm katsayısı kullanılarak yeni bir Kilometers türü örneği oluşturulur.
        Kilometers(self.0 * 1.609344)
    }
}

impl Kilometers {
    /// Kilometreyi mile dönüştüren metot (Conversion logic).
    pub fn to_miles(&self) -> Miles {
        // Ters dönüşüm katsayısı kullanılır.
        Miles(self.0 / 1.609344)
    }
}

/// Bir mesafenin maraton olup olmadığını kontrol eden fonksiyon. Bu, sadece 'Miles' türü için bir mantık kurallarını temsil eder.
fn is_a_marathon(distance: &Miles) -> bool {
    // Güvenli bir karşılaştırma yapılır; burada tip güvenliği kritik rol oynar.
    distance.0 >= 26.2
}

/// Yeni türleri kullanarak mesafeleri hesaplayan ana örnek fonksiyonu.
pub fn execute_new_type_idiom() {
    // Başlangıç verisi: 30 mil (Miles tipi) ile başlıyoruz.
    let distance = Miles(30.0);
    
    // Tür dönüşümü yapılıyor: Mil -> Kilometre.
    let distance_km = distance.to_kilometers();

    println!("------------------------------------------");
    println!("Başlangıç Mesafesi (Mil): {:.2}", distance.0);
    
    // 1. Örnek Kontrolü: Orijinal türle kontrol yapılıyor.
    println!("Bu, maraton mu? {}", is_a_marathon(&distance)); // Çıktı: true (30 mil > 26.2)

    // Dönüşüm sonrası yeni türe göre kontrol yapma örneği.
    let distance_miles_from_km = distance_km.to_miles();
    println!("Dönüştürülmüş Mesafeyi Kontrol Etme: {}", is_a_marathon(&distance_miles_from_km));

    // TODO: method implementation of the code below - Bu kısım, Kilometers türüne özel bir metod eklenerek tamamlanabilir.
}

/// Bir mesafeyi hem doğrudan değeriyle (primitive) hem de yeni tip olarak kullanma farkını gösterir.
pub fn execute_new_type_idiom_second() {
    let distance = Miles(42.0); // Başlangıç: Miles tipi.

    // 1. Primitive Tipi Kullanmak: .0 ile doğrudan f64 değerine erişilir. Bu, tip güvenliğini kaybeder!
    let distance_as_primitive_1: f64 = distance.0;
    println!("Sadece ham veri (f64): {}", distance_as_primitive_1);

    // 2. Pattern Matching ile Çıkarma: Bu daha güvenlidir, çünkü 'Miles' yapısının bir kopyası veya sahipliği alınır.
    let Miles(distance_as_primitive_2) = distance; // Destructuring (Pattern matching).
    println!("Destructure edilmiş veri (yakalanmış): {}", distance_as_primitive_2);
}