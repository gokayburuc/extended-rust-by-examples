// ============================================================
// KONU     : Dizileri Desenlere Ayrıştırma (Destructuring Arrays)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-8-match.html#destructuring-arrays
// AÇIKLAMA : Bu dosya, bir dizinin içeriğini `match` ifadesi içinde 
//            desenlerle (patterns) nasıl ayrıştırılacağını gösterir. 
//            Bu, dizi elemanlarına güvenli ve okunabilir bir şekilde erişmenin bir yoludur.
// ============================================================

pub fn execute_destructive_array() {
    let array: [i32; 3] = [1, -2, 6]; // Kontrol edilecek örnek dizi.

    // match yapısı, dizinin elemanlarını sırayla desenlerle eşleştirmeye çalışır.
    match array {
        // [0, second, third]: Dizenin ilk elemanı tam olarak 0 ise (pattern), geri kalan iki elemanı yakalar ve onlara isim verir.
        [0, second, third] => println!("array[0] = 0 bulunuyor. İkinci eleman: {}, Son eleman: {}", second, third),

        // [1, _, third]: Eğer ilk eleman 1 ise, ikinci elemanı (_) ile görmezden geliriz (ignore).
        // Üçüncü elemana 'third' adını veririz.
        [1, _, third] => println!(
            "array[0] = 1 bulundu. İkinci eleman yok sayıldı. Son eleman: {}",
            third
        ),

        // WARN:  .. : Eğer ilk eleman -1 ise. Buradaki '..' (dot-dot) deseni, kalan tüm elemanları bir koleksiyon olarak yakalar.
        [-1, second, ..] => println!(
            "array[0] = -1 bulundu. İkinci eleman: {}. Kalan diğer elemanlar desenle atlandı.",
            second
        ),

        // [3, second, tail @ ..]: Eğer ilk eleman 3 ise. Bu, ikinci elemanı 'second' olarak yakalar ve kalan tüm elemanları (tail) bir koleksiyon olarak yakalar.
        [3, second, tail @ ..] => println!(
            "array[0] = 3 bulundu. İkinci eleman: {} ve diğerleri: {:?}",
            second, tail
        ),

        // [first, middle @ .., last]: Bu, genel bir desendir. İlk elemana 'first', kalan tüm elemanlara (middle) ve son elemana (last) erişim sağlar.
        [first, middle @ .., last] => println!(
            "Genel Ayrıştırma: array[0] = {}, ortadaki grup {:?}, array[2] = {}",
            first, middle, last
        ),
    }
}