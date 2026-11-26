// ============================================================
// KONU     : Tuple'ları Desenlere Ayrıştırma (Destructuring Tuples)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-8-match.html#destructuring-tuples
// AÇIKLAMA : Bu dosya, Rust'ta bir demet (tuple) yapısının içerdiği değerleri 
//            `match` ifadesi içinde desenlerle nasıl ayrıştırılacağını gösterir. 
//            Bu, sabit sayıda ve farklı tiplerde veri içeren yapıları güvenli bir şekilde işler.
// ============================================================

pub fn execute_destructure_tuple() {
    // (0, -2, 3) : Bu, üç farklı tipte değer tutan bir demettir (tuple).
    let triple_tuple: (i32, i32, i32) = (0, -2, 3);

    println!("İncelediğimiz Tuple: {:?}", triple_tuple);

    // match yapısı, tuple'ın elemanlarını sırayla desenlerle eşleştirmeye çalışır.
    match triple_tuple {
        // (0, y, z) : İlk elemanın tam olarak 0 olması durumunu kontrol eder. Son iki elemanı yakalar.
        (0, y, z) => println!("İlk eleman 0 bulundu. İkinci eleman (y): {:?} ve son eleman (z): {:?}", y, z),

        // (1, ..) : İlk elemanın 1 olması durumunu kontrol eder. '..' deseni, kalan tüm elemanları yakalar.
        (1, ..) => println!("İlk eleman 1 bulundu. Geriye kalan elemanların türü önemli değil."),

        // (.., 2) : Tuple'ın son elemanı 2 olduğunda bu bloğa girer. İlk elemanlar için '..' kullanılır.
        (.., 2) => println!("Son eleman 2 olarak tespit edildi ve diğerleri göz ardı edildi."),
        
        // (3, .., 4): Belirli bir başlangıç değeri (3), kalan tüm elemanları (..), ve belirli bir son değer (4) olması durumunu kontrol eder.
        (3, .., 4) => println!("Başlangıç 3, bitiş 4 olarak bulundu ve ortası yakalandı."),

        // _ : Yukarıdaki hiçbir desen eşleşmezse çalışır. Tüm diğer olası durumlar için varsayılan işlem yapılır.
        _ => println!("Verilen tuple yapısı belirlenen hiçbir desene uymadı.")
    }
}