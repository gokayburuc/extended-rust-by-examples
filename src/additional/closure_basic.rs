// ============================================================
// KONU     : Temel Kapamalar (Açıklamalı)
// KAYNAK   : https://doc.rust-lang.org/rust-by-example/fn/closures.html
// AÇIKLAMA : Kapamaların ne olduğunu ve nasıl çalıştığını adım adım
//            Türkçe açıklamalarla ele alan genişletilmiş bir örnektir.
// ============================================================

/// Tek bir parametre alan ve bu parametreyi karesini hesaplayan bir kapama oluşturur.
pub fn execute_closure_square() {
    // | parameter | - Kapamanın alacağı parametrenin tipini belirtir.
    let square = |x| x * x; 
    // Kapamayı çağırarak çıktıyı ekrana yazdırır. (Bu örnekte 5*5=25 olacaktır.)
    println!("{}", square(5));
}

/// İki adet i32 parametre alan ve bu iki sayının toplamını hesaplayan bir kapama oluşturur.
pub fn execute_closure_sum() {
    // | a, b | - Kapamanın iki ayrı parametresi olduğunu belirtir.
    let addition = |a, b| a + b; // 'addition' adında, iki girdi alan ve toplamı döndüren bir kapama tanımlanır.
    // Kapamayı çağırarak çıktıyı ekrana yazdırır. (Bu örnekte 10+20=30 olacaktır.)
    println!("{}", addition(10, 20));
}

/// Standart fonksiyon yapısıdır ve herhangi bir kapanma özelliğini göstermez. Sadece referans için tutulmuştur.
pub fn execute_normal_addition(a: i32, b: i32) -> i32 {
    // İki sayıyı toplar.
    a + b
}

/// Kapanmanın çevre değişkenlerini (environment variables) nasıl yakaladığını gösterir.
pub fn execute_closure_string() {
    // 'first_name' bir çevre değişkenidir; kapama oluşturulduğunda değeri yakalanır.
    let first_name = String::from("Gökay");

    // Aşağıdaki kapama (greetings), oluşturulduğu anda 'first_name' değişkenine referans alır 
    // ve bu sayede o değişkenin değerini kullanabilir (closure capture).
    let greetings = || {
        println!("Merhaba {}", first_name); // Yakalanan çevre değişkeni kullanılıyor.
    };

    greetings(); // Kapamayı çağırdığımızda, yakaladığı 'first_name' değeri kullanılır.

    // WARN:  first_name still available - Bu satır, kapamanın kapsamı sona erse bile, 
    // çevre değişkeninin bellekte hala erişilebilir olduğunu gösterir (capture mekanizmasının kanıtıdır).
    println!("{}", first_name);
}

/// Kapamaların durumu koruma özelliğini (state retention) gösterir.
pub fn execute_closure_counter() {
    // 'sayac' adında bir mutabakat değişkeni tanımlanır ve bu, kapanmanın "durumu" olacaktır.
    let mut sayac = 0;

    // Aşağıdaki kapama ('increase'), dışarıdaki 'sayac' değişkenine referans alır ve onu değiştirebilir (mutable capture).
    let mut increase = || {
        sayac += 1; // Her çağrıldığında, önceki değeri artırılır.
    };

    // Kapamayı üç kez çağırarak sayacın durumunu değiştiriyoruz.
    increase();
    increase();
    increase();

    // Döngü tamamlandığında 'sayac' değişkeninin nihai değerini ekrana yazdırır (3).
    println!("{}", sayac);
}

/// Tür belirtilmiş bir kapama örneğidir. Parametrenin i32 olması gerektiğini açıkça belirtir.
pub fn execute_closure_squre_type() {
    // Kapamanın parametre tipini (: i32) ve dönüş tipini -> i32 ile belirtiyoruz.
    let square = |x: i32| -> i32 { x * x }; 
    println!("{}", square(5)); // Çıktı: 25
}

/// Hem parametre hem de dönüş türü belirlenmiş bir kapama örneğidir.
pub fn execute_closure_multiple_type() {
    // İki adet i32 alan ve i32 döndüren kapama tanımlanır.
    let multiply = |a: i32, b: i32| -> i32 { a * b }; 
    println!("{}", multiply(5, 4)); // Çıktı: 20
}