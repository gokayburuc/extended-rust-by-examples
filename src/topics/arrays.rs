// ============================================================
// KONU     : Diziler (Arrays) ile Çalışma
// KAYNAK   : https://doc.rust-lang.org/book/ch10-5-arrays.html
// AÇIKLAMA : Bu dosya, Rust'taki sabit boyutlu dizilerin (array) nasıl 
//            tanımlandığını, elemanlara nasıl erişildiğini ve 
//            mutasyonlarının (değer değiştirmenin) nasıl yapıldığını gösterir.
// ============================================================

pub fn execute_array() {
    // --- Dizi Tanımlama ve Kullanımı ---
    // [i32; 3] - Bu, tam olarak 3 adet i32 tipinde eleman tutacak sabit boyutlu bir dizidir. Rust'ta dizi boyutu derleme zamanında bellidir.
    let mut my_array: [i32; 3] = [33, 44, 55];

    // print array - Dizi içeriğini konsola yazdırma. {:?} debug formatıyla tüm elemanlar gösterilir.
    println!("My Array: {:?}", my_array);

    // print first item - Dizinin ilk elemanına erişim (indeksleme). Rust'ta indeksler 0'dan başlar.
    println!("First {}", my_array[0]);

    // assign new value to item index 0 - Dizi bir 'mut' değişken olduğu için, belirli bir indeksteki değeri değiştirebiliriz.
    my_array[0] = 32;

    println!("My Array after change: {:?}", my_array);

    // --- Mutasyon (Değer Değiştirme) ve Borç Alma (Borrowing) ---
    // make array mutable - Dizi üzerindeki mutasyona izin veren bir tür oluşturulur. 
    // &mut i32; - Bu, dizinin elemanlarının değiştirilebilir referanslarını tutar.
    let second_array: [&mut i32; 3] = my_array.each_mut();

    // *second_array[2] = 333; - Burada 'dereference' (*) operatörü kullanılır. Bu, dizinin üçüncü elemanına (indeks 2)
    // doğrudan erişip değerini değiştirir. Böylece derleyiciye mutasyon yetkimizi kanıtlarız.
    *second_array[2] = 333;
    println!("Second Array: {:?}", second_array);
}