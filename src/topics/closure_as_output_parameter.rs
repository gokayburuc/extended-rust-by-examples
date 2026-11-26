// ============================================================
// KONU     : Kapamalar Çıktı Parametresi Olarak (Closure as Output Parameter)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-13-closures.html
// AÇIKLAMA : Bu dosya, bir fonksiyonun sadece bir değer değil, 
//            bir "kapama" (closure) nesnesi döndürebileceğini gösterir. 
//            Rust'taki `impl Trait` yapısı ile bu mümkündür.
// ============================================================

/// Bir kapama nesnesi (Fn trait implementasyonu) döndüren fonksiyon.
fn create_a_fn() -> impl Fn() {
    // 'text', çevre değişkenidir ve kapanma tarafından yakalanır.
    let text = "Fn".to_owned();

    // move || println!("This is a: {}", text) - 'move' anahtar kelimesi, 
    // kapanmanın, kullandığı tüm çevre değişkenlerini (burada 'text') sahiplenmesini sağlar.
    // Fn trait'i implemente eden bir kapama döndürülür; bu kapama çağrıldığında sadece okuma yapar.
    move || println!("This is a: {}", text)
}

/// Değiştirilebilir (mutable) bir çevre değişkenini kullanan ve onu geri döndüren fonksiyon.
fn create_fn_mut() -> impl FnMut() {
    // 'text' burada bir çevre değişkenidir. Fonksiyon, bu değişkene erişim hakkı verir ancak sahipliğini vermez.
    let text = "FnMut".to_owned();

    // FnMut trait'i implemente eden kapama döner. Bu, kapanmanın çağrıldığında 
    // içindeki çevre değişkenini değiştirebileceği anlamına gelir.
    move || println!("This is a: {}", text)
}

/// Sadece bir defa kullanılabilen (one-time use) bir kapama döndüren fonksiyon.
fn create_fn_once() -> impl FnOnce() {
    // 'text' burada çevre değişkenidir. Bu değeri yakalayan kapama, 
    // çağrıldıktan sonra artık kullanılamaz hale gelecektir.
    let text = "FnOnce".to_owned();

    // FnOnce trait'i implemente eden bir kapama döner. Bir kere çağrıldığında sahipliği bitmiş olur.
    move || println!("This is a: {}", text)
}

/// Bu fonksiyon, farklı türdeki kapanmaları döndüren ve bunları sırayla çağıran ana yapıdır.
pub fn execute_closure_output_parameter() {
    // 1. Fn (Immutable): Sadece okunabilir bir çevre değişkeni yakalanır. Çağrıldığında sadece okuma yapar.
    let fn_plain = create_a_fn();
    println!("--- İlk Kapama (Fn) ---");
    fn_plain(); // Çıktı: This is a: Fn

    // 2. FnMut (Mutable): Değiştirilebilir bir çevre değişkeni yakalanır. Çağrılırken değeri değiştirme izni vardır.
    let mut fn_mut = create_fn_mut();
    println!("\n--- İkinci Kapama (FnMut) ---");
    // Gerçek uygulamada, bu noktada 'text' değişkenini değiştirebiliriz.
    // Örneğin: fn_mut = move || { text = "Yeni Değer"; println!("{}", text) }; // Bu bir örnek olabilir.
    fn_mut(); // Çıktı: This is a: FnMut

    // 3. FnOnce (One-Time Use): Kapama çağrıldıktan sonra, yakaladığı kaynaklar yok edilmiş olur.
    let fn_once = create_fn_once();
    println!("\n--- Üçüncü Kapama (FnOnce) ---");
    fn_once(); // Çıktı: This is a: FnOnce

    // Eğer şimdi fn_once'u tekrar çağırmaya çalışsaydık, derleyici bir hata verirdi çünkü kaynak zaten kullanıldı.
}