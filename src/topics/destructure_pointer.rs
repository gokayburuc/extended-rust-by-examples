// ============================================================
// KONU     : Pointer ve Referanslar (Destructuring Pointers)
// KAYNAK   : https://doc.rust-lang.org/book/ch10-4-references-ownership.html#referencing-data
// AÇIKLAMA : Bu dosya, Rust'taki referanslara (`&` ve `&mut`) 
//            ve bu referanslar üzerinden veri yakalama (destructuring) işlemlerini gösterir. 
//            Bu, veriye dolaylı yoldan güvenli erişim sağlamak için önemlidir.
// ============================================================

pub fn execute_destructure_pointer() {
    println!("--- Referans ve Değer Yakalama ---");
    
    let reference: &i32 = &4; // 'reference' adında, 4 değerine işaret eden bir sabit referans oluşturulur.

    // 1. Pattern Matching ile Referans Ayrıştırma:
    match reference {
        &val => println!("Referanstan Değer Yakalama (Pattern Match): {:?}. (&val)", val), // &val kullanmak, değeri yakalar ve bize değerin kendisini verir.
    }

    // 2. Dereferencing ile Erişim: Bir referansı dereference (*) kullanarak doğrudan değerine ulaşırız.
    match *reference {
        val => println!("Dereference ile Değer Yakalama (*ref): {:?}", val), // *reference, sadece değeri verir.
    }

    println!("\n--- Farklı Türlerden Referans Alma ---");
    // 3. Sadece değerin kendisi: Bu bir referans değildir (copy edilmiş değeri).
    let _not_a_reference = 3; 

    // 4. Mutlu Referans: Değiştirilebilirlik gerektiren durumlar için '&mut' kullanılır.
    let mut_value = 6; // 'mut' ile değiştirilebilir bir değişken tanımlandı.
    println!("Başlangıç değeri: {}", mut_value);

    // match blok içinde &mut kullanımı: Bu, bize değiştirilebilir bir referans verir.
    match mut_value {
        ref mut m => {
            *m += 10; // Dereference (*) ile değerin kendisi üzerinde değişiklik yapıyoruz.
            println!("Değer başarıyla değiştirildi (Dereferenced &mut): {}", *m);
        }
    } // 'm' burada kapsam dışı kalır, ancak orijinal `mut_value` da güncellenmiş olur.

    // 5. Okunabilir Referans: Sadece okuma izni verir.
    let value = 5;
    match value {
        ref r => println!("Sadece okunabilir referans ile değer yakalandı: {:?}", r), // Burası sadece değeri gösterir.
    }
}