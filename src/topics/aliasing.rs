// ============================================================
// KONU     : Alias Kullanımı (Tür Takma Adları)
// KAYNAK   : https://doc.rust-lang.org/book/ch10-02-using-type-aliases.html
// AÇIKLAMA : Bu dosya, Rust'ta karmaşık veya sık kullanılan veri tiplerini 
//            kolayca yeniden adlandırmak için 'typedef' benzeri bir yapı olan 
//            `type` anahtar kelimesinin kullanımını gösterir.
// ============================================================

// Tür takma adları tanımlanır. Bu, uzun isimleri kısaltmak ve kodun amacını daha iyi belirtmek içindir.
// Örneğin, `u64` yerine doğrudan `U64` kullanmak, bu değerin spesifik bir bağlamda (örneğin zaman ölçümü) 
// kullanıldığını anında belli edebilir.

type NanoSecond = u64; // Zaman bilgisini temsil eden tür takma adı: nano saniye için u64 kullanılır.
type Inch = u64;       // Uzunluk birimini temsil eden tür takma adı: inç için u64 kullanılır.
type U64 = u64;        // Genel amaçlı 64-bit doğal sayı tipi için genel bir takma ad.

pub fn execute_aliasing() {
    // Tür takma adları kullanılarak değişkenler tanımlanır. Bu, kodun amacını daha açık hale getirir.
    let nanoseconds: NanoSecond = 5 as u64; // 'nanoseconds' değişkeni artık bir NanoSecond tipindedir (u64).
    let inches: Inch = 2 as U64;           // 'inches' değişkeni de bir Inch tipindedir (u64).

    println!(
        "{} nano saniye + {} inç = {} birim?", // Çıktıda kullanılan birim takma adları ile daha anlamlıdır.
        nanoseconds,
        inches,
        nanoseconds + inches // Tip sistemi sayesinde derleyici, bu iki farklı "birimi" toplamanıza izin verebilir (ama fiziksel olarak hatalıdır).
    );
}