// ============================================================
// KONU     : İteratörler ile Kontrol (Iterator::any())
// KAYNAK   : https://doc.rust-lang.org/book/ch16-2-iterators.html#iterator-methods
// AÇIKLAMA : Bu dosya, bir koleksiyon üzerinde belirli bir koşulun sağlanıp 
//            sağlanmadığını kontrol eden `any()` metodunu kullanmayı gösterir. 
//            Bu metot, tüm elemanları tek tek kontrol eder ve ilk eşleşmeyi bulduğu anda durur (short-circuiting).
// ============================================================

pub fn execute_iterator_any() {
    let first_vector = vec![1, 2, 3];
    let second_vector = vec![1, 2, 3];

    println!("--- Vektör Üzerinde 'any()' ---");
    // .iter().any(|&x| x == 2): Bu, veriyi &i32 olarak yakalar (referans). 
    // Lambda fonksiyonu (&x) ile elemana erişilir ve bir boolean değer döndürülür.
    println!(
        "first_vector'da 2 var mı? {}", // Sonuç: true/false
        first_vector.iter().any(|&x| x == 2)
    );

    // .into_iter().any(|x| x == 2): Bu sefer sahiplik (ownership) geçilir, bu yüzden eleman doğrudan tip olarak alınır (x).
    println!(
        "second_vector'da 2 var mı? {}", // Sonuç: true/false
        second_vector.into_iter().any(|x| x == 2)
    );

    // Vektörün uzunluğunu kontrol etmek için sadece .len() kullanmak daha yaygındır, ancak bu da bir örnek olarak bırakılmıştır.
    println!("\nfirst_vector eleman sayısı: {}", first_vector.len());

    println!("--- Dizi Üzerinde 'any()' ---");
    // Diziler üzerinde iterasyon yapılırken de aynı prensipler geçerlidir.
    let first_array = [1, 2, 3];
    let second_array = [4, 5, 6];

    // İlk dizide (referansla) kontrol.
    println!("first_array'de 2 var mı? {}", first_array.iter().any(|&x| x == 2));
    // İkinci dizide (sahiplikle/copy ile - çünkü i32 kopyalanabilir) kontrol.
    println!(
        "second_array'de 2 var mı? {}",
        second_array.into_iter().any(|x| x == 2)
    );
}