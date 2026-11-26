// ============================================================
// KONU     : Ayrılmaz Fonksiyonlar (Diverging Functions)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-3-closures.html#diverging-functions
// AÇIKLAMA : Bu dosya, bir fonksiyonun veya ifadenin geri dönüş yapmayacağını 
//            (yani her zaman panikleyeceğini veya sonsuz döngüde kalacağını) 
//            nasıl belirlediğimizi gösterir. Bu, derleyiciye o bloğun asla sonlanmayacağını söyler.
// ============================================================

/// Ayrılmaz fonksiyonlar (diverging functions), çağrıldıklarında hiçbir zaman geri dönmezler.
fn diverging_func() -> ! {
    // panic! makrosu bir panik yaratır ve programı anında çöker, bu nedenle asla geri dönemez.
    panic!("Bu çağrı asla geri dönmeyecek."); 
}

/// Normal bir fonksiyon örneğidir; bu örnekten sonra kod çalışmaya devam eder.
fn some_func() {
    // Bu fonksiyonda herhangi bir dönüş yapılmadığı için, sonunda varsayılan bir () değeri döndürülmüş gibi kabul edilir.
    ()
}

/// Standart akış kontrolünü gösterir: Fonksiyonun çağrılmasının ardından kodun devam ettiğini kanıtlar.
pub fn execute_this() {
    // some_func'ı çağırıyoruz ve sonucunu bir değişkene atıyoruz (değeri önemsiz olduğu için _ kullanıldı).
    let _a: () = some_func();
    println!("Bu fonksiyon geri döndü ve aşağıdaki kod çalışmaya devam ediyor.");
}

/* 
// NOTE: #[feature(never_type)] - Bu özellik, Rust'ta "asla ulaşılamayacak" tipler tanımlamaya izin verir. 
fn execute_also_this() {
    // Örnekte yorum satırı olarak bırakılmıştır çünkü bu özellik bazen 'cargo' sürümüne bağlı olabilir.
    // let x: ! = panic!("Bu çağrı asla geri dönmeyecek."); // Bu, derleyiciye bir "diverging" tip sinyali verir.
    // println!("Bu satıra asla ulaşılmamalı!");
}
*/

/// Belirli bir matematiksel işlemi gerçekleştiren ve sonuç üreten fonksiyon.
pub fn execute_this_last() {
    // sum_odd_numbers: 0'dan 'up_to - 1'e kadar olan tek sayıların toplamını bulur.
    fn sum_odd_numbers(up_to: u32) -> u32 {
        let mut acc = 0; // Toplamı tutacak accumulator (biriktirici).
        for i in 0..up_to { // 0'dan başlayarak up_to - 1'e kadar döngü yapar.
            // Kontrol: 'i % 2 == 1' ifadesi bir boolean değeri verir.
            let addition: u32 = match i % 2 == 1 {
                true => i, // Eğer tek sayı ise (true), o sayıyı al.
                false => continue, // Eğer çift sayı ise (false), döngünün geri kalanını atla (continue).
            };
            acc += addition; // Tek sayıyı toplama ekle.
        }
        acc
    }
    // Fonksiyon çağrılır ve sonucu yazdırılır. Bu, fonksiyonun normal şekilde çalıştığını gösterir.
    println!(
        "9'a kadar olan tek sayıların toplamı (dahil değil): {}",
        sum_odd_numbers(9) // 1 + 3 + 5 + 7 = 16
    );
}