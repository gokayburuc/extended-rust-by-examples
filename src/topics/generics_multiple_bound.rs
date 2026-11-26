// ============================================================
// KONU     : Çoklu Genel Tür Sınırları (Multiple Generic Bounds)
// KAYNAK   : https://doc.rust-lang.org/book/ch10-2-traits.html#multiple-trait-bounds
// AÇIKLAMA : Bu dosya, bir fonksiyonun birden fazla farklı trait'i aynı anda 
//            gerektiren parametreleri nasıl alacağını gösterir. Bu, tür güvenliğini 
//            artırmak için güçlü bir mekanizmadır.
// ============================================================

use std::fmt::{Debug, Display}; // Gerekli iki temel trait'i import ediyoruz.

/// Bu fonksiyon, aldığı tip (T) hem 'Debug' özelliğine sahip olmalı hem de 'Display' özelliğine sahip olmalıdır.
fn compare_prints<T: Debug + Display>(t: &T) {
    // Eğer T, hem Debug hem de Display trait'lerini uyguluyorsa, bu satırlar derlenir ve çalışır.
    println!("Debug (Hata Ayıklama): {:?}", t); // {:?} kullanılarak debug formatında yazdırılır.
    println!("Display (Gösterim): {}", t);      // {} kullanılarak standart formatta yazdırılır.
}

/// Bu fonksiyon, iki farklı türün (T ve U) her ikisinin de Debug özelliğine sahip olmasını zorunlu kılar.
fn compare_types<T: Debug, U: Debug>(t: &T, u: &U) {
    // Her iki parametre için de ayrı ayrı hata ayıklama çıktısı alınır.
    println!("İlk değer (t): {:?}", t); 
    println!("İkinci değer (u): {:?}", u);
}

/// Bu fonksiyon, farklı veri tiplerinde çoklu trait kısıtlamalarının nasıl çalıştığını gösterir.
pub fn execute_generic_multiple_bound() {
    // Örnek veriler: Farklı türlerde ama gerekli trait'lere sahip örnekler.
    let sample_string = "kelimeler"; // &str, hem Debug hem de Display uygular.
    let sample_array = [1, 2, 3];   // Diziler genellikle gerekli trait'leri içerir.
    let sample_vec = vec![1, 2, 3];  // Vec<T> de benzer şekilde davranır.

    // 1. Trait Kısıtlaması Testi (Debug ve Display):
    compare_prints(&sample_string); // String hem Debug hem de Display'ı uygular.
    
    println("\n============================\n");

    // 2. İki Ayrı Tür için Trait Kısıtlaması Testi:
    compare_types(&sample_array, &sample_vec); // Her ikisi de Debug uygulanmıştır.
}