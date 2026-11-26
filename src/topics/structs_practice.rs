// ============================================================
// KONU     : Struct Yapılandırma ve Ayrıştırma Pratiği (Struct Practice)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-structs.html#destructuring-structs
// AÇIKLAMA : Bu dosya, özel struct'lar oluşturmayı, bu yapıların içinde 
//            veri tutmayı ve en önemlisi, `match` ifadesi içinde 
//            yapı üyelerine göre desenlere ayrıştırmayı (destructuring) gösterir.
// ============================================================

pub fn execute_struct_practice() {
    // --- Yapı Tanımlama (Struct Definition) ---
    // Struct'lar, belirli bir yapıyı temsil etmek için kullanılır. Bu yapı veriyi gruplar.
    struct Foo { // 'Foo' adında bir veri yapısı tanımlanıyor.
        x: (u32, u32), // İlk üyemiz bir demet (tuple) içerir.
        y: u32,       // İkinci üyemiz sadece bir tamsayıdır.
    }

    // Yapı örneği oluşturuluyor ve 'foo' değişkenine atanıyor.
    let foo = Foo { x: (1, 2), y: 3 };

    println!("--- Struct Pattern Matching ---");
    
    // match ile yapıyı ayrıştırma: Bu yapıdaki gibi eşleştirme, her bir üyeyi tek tek yakalama imkanı verir.
    match foo {
        // [İlk Üye Değeri] : (x'in ilk elemanı=1) ve kalanlar...
        Foo { x: (1, b), y } => println!("Eşleşme 1: 'x'in ilk bileşeni 1, ikinci bileşeni '{}', 'y' değeri ise {}", b, y),
        // Tüm yapı üyelerini yakalar. '*' ile belirtilen alanlar eşleşirken yok sayılır.
        Foo { x: i, y } => println!("Eşleşme 2: 'x' komple ({:?}) ve y = {}", i, y),
        // Bu desen sadece 'y' değerine odaklanır ve diğer üyeleri önemsemez (wildcard).
        Foo { y, .. } => println!("Eşleşme 3: Y değeri {} bulundu. X içeriği önemli değil.", y),
    }

    let faa = Foo { x: (1, 2), y: 3 }; // Tekrar kullanılabilmesi için aynı yapıdaki bir örnek oluşturulur.

    // Destructuring (Yapıdan Değer Çekme): 'let' ile yapının üyeleri doğrudan değişkenlere atanabilir.
    let Foo { x: x0, y: y0 } = faa; 

    println!("\n--- Yapı Üyelerinden Değer Alma ---");
    // Sonuç olarak çıkarılan değerler (x0 ve y0) artık bu kapsamda kullanılabilir değişkenlerdir.
    println!("Dışarıda yakalanan x bileşeni: {:?}, y değeri: {}", x0, y0);

    // İç içe yapı (Nested Structure): Bir struct'ın içinde başka bir struct kullanıldığında destructuring nasıl yapılır?
    struct Bar { // 'Bar' adlı ikinci bir yapımız var.
        foo: Foo, // Üyesi, daha önce tanımladığımız Foo tipinde.
    }

    let bar = Bar { foo: faa }; // 'bar' örneği oluşturulur.

    // İç içe destructuring: Hem dışarıdaki (Bar) hem de içerideki (Foo) üyeleri yakalamak gerekir.
    let Bar {
        foo: Foo { // Önce Bar yapısını, sonra Foo yapısını açıyoruz.
            x: nested_x, // Foo'nun x üyesini yakalıyoruz.
            y: nested_y, // Foo'nun y üyesini yakalıyoruz.
        },
    } = bar;

    println!("İç İçe Ayrıştırma Başarılı: İlk bileşen (nested_x) = {:?}, ikinci bileşen (nested_y) = {:?}", nested_x, nested_y);
}