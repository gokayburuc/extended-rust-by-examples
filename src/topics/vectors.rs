// ============================================================
// KONU     : Vektörler (Vectors) ve Koleksiyonlar
// KAYNAK   : https://doc.rust-lang.org/book/ch6-13-vectors.html
// AÇIKLAMA : Bu dosya, Rust'ın dinamik dizisini temsil eden `Vec<T>` yapısını kullanmayı 
//            ve koleksiyonlar üzerinde yaygın işlemler (ekleme, silme, birleştirme) yapılmasını gösterir.
// ============================================================

pub fn execute_vector() {
    // Vektör oluşturma: İçinde String tipli elemanlar tutan değiştirilebilir bir vektör (mutable vector).
    let mut cities: Vec<&str> = vec!["Edirne", "Kırklareli", "Tekirdağ", "Çanakkale"];
    println!("Başlangıç Şehir Listesi: {:?}", &cities); // & işaretini kullanmak, sadece okunabilir bir referans gösterir.

    // İterasyon (Iteration) ve Okuma: Vektördeki her elemana tek tek erişmek için döngü kullanılır.
    for city in &cities {
        println!("Şehir Adı : {}", city); // Dereference (*) yapmadan sadece referansı kullanıyoruz.
    }

    // Eleman Ekleme (Push): Vektörün sonuna yeni bir eleman ekler. Bu işlem, vektörün bellekte yeniden boyutlanmasına neden olabilir.
    cities.push("İstanbul"); 
    println!("İstanbul eklendikten sonra: {:?}", &cities); // Yeni boyutu görülür.

    // Eleman Silme (Remove): Belirtilen indeksteki elemanı siler ve o indeksteki tüm elemanları kaydırır.
    let removed_city = cities.remove(3);
    println!("İndeks 3'teki şehir kaldırıldı: {}", removed_city); // Kaldırılan değer geri döndürülür.

    // Yeni bir vektör oluşturulması (manuel örnekleme).
    let second_cities: Vec<&str> = vec!["Konya", "Kayseri", "Aksaray"];

    // Koleksiyonları Birleştirme (Concatenation): İki veya daha fazla koleksiyonu tek bir yeni vektörde toplar.
    // Bu örnekte, hem 'cities'i hem de 'second_cities'i içeren nihai bir yapı oluşturulur.
    let third_cities: Vec<&str> = [cities, second_cities].concat();

    println!("Tüm şehirler birleştirildi (Concat): {:?}", third_cities);
}