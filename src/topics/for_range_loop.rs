// ============================================================
// KONU     : For Döngüsü ile Yineleme (For Loop Iteration)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#for-loops
// AÇIKLAMA : Bu dosya, Rust'ta döngü yapılarını (`for` loop) kullanarak
//            sayılar üzerinde gezinmeyi ve koleksiyonlar (Vec gibi) üzerinde işlem yapmayı gösterir.
// ============================================================

/// Belirli sayı aralıkları üzerinde geleneksel FizzBuzz oyununu oynar.
pub fn execute_for_range_loop() {
    println!("--- Standart Sayı Aralığı Döngüsü (1'den 100'e) ---");
    // for n in 1..101: Bu, 1'den başlayıp (dahil), 101'e kadar (hariç) tüm sayıları döner.
    for n in 1..=100 {
        // Not: Aralığın sonu dahil olduğu için ..= kullanılması daha doğrudur.
        if n % 15 == 0 {
            // 15'e bölünen sayılar için bir eylem gerçekleştirilir (burada boş bırakılmıştır).
        } else if n % 3 == 0 {
            println!("fizz"); // Üç'e bölünüyorsa "fizz" yazdır.
        } else if n % 5 == 0 {
            println!("buzz"); // Beşe bölünüyorsa "buzz" yazdır.
        } else {
            // Yukarıdaki hiçbir koşul sağlanmazsa, sayının kendisi yazdırılır.
            println!("{}", n);
        }
    }
}

/// Geriye doğru döngü yapmayı gösterir.
pub fn execute_reverse_range_loop() {
    println!("\n--- Ters Aralık Döngüsü (10'dan 1 dahil değil) ---");
    // (1..10).rev(): Bu, 9'dan başlayıp (dahil), 1'e kadar (hariç) geriye doğru iterasyon yapar.
    for i in (1..=10).rev() {
        // Örnekte hep 10 dahil olması amaçlanmıştır.
        // WARN: 10 not included - Bu yorum, başlangıç aralığının sınırlarını belirtiyor.
        println!("{} fizzbuzz", i);
    }
}

/// Bir `Vec<T>` (Vektör) üzerinde sadece okuma işlemi yapan döngü örneği.
pub fn execute_for_iter() {
    let names = vec!["Hans", "Tony", "Frank", "Herkel"]; // Başlangıç verisi.

    println!("\n--- Okunabilir Döngü (Iterator) ---");
    // .iter(): Vektörün her bir elemanına değiştirilemez referans (&str) ile döneriz.
    for name in names.iter() {
        match name {
            &"Tony" => println!("{} - Aramızda bir rustacean var!", name), // & işaretini kullanmak, değeri yakaladığımızı gösterir.
            _ => println!("Merhaba {}", name), // Diğer tüm isimler için genel karşılama mesajı.
        }
    }

    println!("Orijinal names vektörü: {:?}", names); // Vektörün kendisi değişmediği görülür.
}

/// Ownership'i (Sahipliği) geçiren döngü örneği.
/// Bu işlemde, elemanlar koleksiyondan çıkarılır (consumed).
pub fn execute_into_iter() {
    let names = vec!["Hans", "Tony", "Frank", "Herkel"]; // Başlangıç verisi.

    println!("\n--- Sahiplik Geçiren Döngü (into_iter) ---");
    // .into_iter(): Vektörün elemanlarının sahipliğini alarak iterasyon yapar.
    for name in names.into_iter() {
        match name {
            "Frank" => println!("Aramızda bir rustacean var!"), // 'name' burada String (veya &str) olarak sahiplik kazanır.
            _ => println!("Merhaba {}", name), // Her eleman işlendikten sonra koleksiyondan çıkarılır.
        }
    }

    // !!! DİKKAT: Bu noktada names değişkeni artık kullanılamaz çünkü sahip olduğu veriyi döngüye verdiğimiz için yok edildi (consumed).
    // println!("names: {:?}", names); // Hata verir!
}

/// Değiştirilebilir bir kopyalama yapma örneği.
pub fn execute_into_mut() {
    let mut names = vec!["Hans", "Tony", "Frank", "Herkel"];

    println!("\n--- Değiştirilebilir Döngü (iter_mut) ---");
    // .iter_mut(): Vektörün elemanlarına değiştirilebilir referanslar (&mut &str) verir.
    for name in names.iter_mut() {
        // *name: Dereference (Referansı çözme) işlemi yapılır ve değeri güncellenir.
        *name = match name {
            &mut "Hans" => "Aramızda bir rustacean var!", // Bu eşleşmede, referansın içeriği değiştiriliyor.
            _ => "Merhaba",                               // Diğer elemanlar için yeni değer atanır.
        }
    }

    println!("Değiştirilmiş names vektörü: {:?}", names);
}

