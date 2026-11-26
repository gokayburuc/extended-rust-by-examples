// ============================================================
// KONU     : İç İçe Döngüler ve Etiketler (Nested Loops & Labels)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-loops.html#loop-labels
// AÇIKLAMA : Bu dosya, iç içe geçmiş döngü yapılarını gösterir. 
//            Bazen bir döngünün içinde hangi döngüyü kontrol ettiğimizi belirtmek için 'etiketler' (labels) kullanmamız gerekir.
// ============================================================

#![allow(unreachable_code)] // Bu örnekte ulaşılmaz kodlar olabileceği için uyarıları kapatıyoruz.
pub fn execute_nested_loop() {
    println!("--- İç İçe Döngü Yapısı Başlıyor ---");

    // Etiket Kullanımı ('outer:'): 'label' ile döngünün kapsamına bir isim verilir (outer).
    'outer: loop { 
        println!("\n[Outer Loop]: Outer döngüsüne girildi."); // Her dış döngü adımında bu yazılır.

        // Etiket Kullanımı ('inner:'): İç içe döngüye de bir etiket verilebilir.
        'inner: loop { 
            println!("  [Inner Loop]: Inner döngüye girildi.");

            // break 'outer; : Hangi döngüyü kontrol etmek istediğimizi belirtmek için etiketi kullanırız.
            break 'outer; // Bu komut, anında dıştaki (outer) döngüden çıkar.
        }

        // NOT: Yukarıdaki `break 'outer` ifadesi nedeniyle, bu satıra asla ulaşılamaz.
        println!("Bu nokta hiçbir zaman ulaşılmayacak!"); 
    }

    println!("\n--- Outer Döngüsü Sonlandı ---");
    println!("Etiket kullanımı sayesinde dış döngüden başarıyla çıkıldı.");
}