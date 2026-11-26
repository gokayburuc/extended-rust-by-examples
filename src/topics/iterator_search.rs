// ============================================================
// KONU     : İteratörlerde Arama (Iterator::find / position)
// KAYNAK   : https://doc.rust-lang.org/book/ch16-2-iterators.html#search
// AÇIKLAMA : Bu dosya, bir koleksiyon üzerinde belirli bir koşulu sağlayan ilk elemanı bulmak için 
//            iki ana metodu gösterir: `find()` (değeri bulur) ve `position()` (indeksi bulur).
//            `Iterator::any()` ile karıştırılmaması gereken temel farkları anlamak önemlidir.
// ============================================================

pub fn execute_iterator_search() {
    // İki vektör oluşturuluyor: Biri referansla, diğeri sahiplikle döngüye girilecek.
    let first_vec: Vec<i32> = vec![1, 2, 3];
    let second_vec: Vec<i32> = vec![4, 5, 6];

    // --- find() Kullanımı (Değeri bulur) ---
    println!("--- 'find()' ile Değer Araması ---");

    // .iter().find(|&&x| x == 2): &i32 referansı yakalar. Lambda'nın parametresi &&x şeklinde olmalı.
    let found_in_first = first_vec.iter().find(|&&x| x == 2); // İlk eşleşen değeri (Some(2)) bulur ve burada bir referans olarak döner.
    println!("1. Vektörde 2 bulundu mu? {:?}", found_in_first);

    // .into_iter().find(|&x| x == 2): Sahiplik geçildiğinden, eleman doğrudan tip (i32) ile yakalanır (&x yerine sadece &x kullanılır).
    let found_in_second = second_vec.into_iter().find(|&x| x == 2); // Bu örnekte bulunamaz çünkü ikinci vektörde 2 yok.
    println!("2. Vektörde 2 bulundu mu? {:?}", found_in_second);

    // --- position() Kullanımı (İndeksi bulur) ---
    println!("\n--- 'position()' ile İndeks Araması ---");
    let my_first_array = [1, 2, 3]; // Dizi üzerinde de aynı mantık geçerlidir.
    
    // .iter().position(|&x| x == 2): Koşulu sağlayan ilk elemanın indeksini verir.
    let index_of_first_even_number = my_first_array.iter().position(|&x| x == 2);

    // Sonuç Some(1) olmalıdır (indeks).
    println!("'my_first_array'de 2'nin indeksi: {:?}", index_of_first_even_number); 

    // --- ownership farkı testi ---
    let sample_vec = vec![1, 9, 3, 3, 13, 2]; // Bu vektörün sahipliği (ownership) alınacak.

    // .position(|x| x < 0): Sahiplik alındığı için bu arama yapıldıktan sonra 'sample_vec' artık kullanılamaz.
    let index_of_rist_negative_number = sample_vec.iter().position(|&x| x < 0);

    // Bu örnekte negatif sayı olmadığı için None dönecektir, ancak en önemlisi:
    // Eğer bu kodun sonunda 'sample_vec' değişkenini kullanmaya çalışırsak derleyici hata verir (ownership nedeniyle).
    println!("Negatif bir sayı bulundu mu? {:?}", index_of_rist_negative_number); 
}