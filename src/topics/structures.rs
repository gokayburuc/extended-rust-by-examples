// ============================================================
// KONU     : Yapılar ve Destructuring (Structs & Destructuring)
// KAYNAK   : https://doc.rust-lang.org/book/ch6-4-structs.html#destructuring-structs
// AÇIKLAMA : Bu dosya, özelleştirilmiş veri yapıları (Struct) tanımlamayı ve 
//            bu struct'ların üyelerine erişmek için desenlere ayrıştırma (destructuring) 
//            nasıl yapılacağını gösterir. Yapılar, veriyi gruplamak için kullanılır.
// ============================================================

// Person: Bir kişinin temel bilgilerini tutan yapımız.
#[derive(Debug)]
struct Person {
    name: String, // Kişinin adı (String türünde).
    age: u8,      // Yaşı (u8 tipinde).
}

// Unit: Hiçbir veri taşımayan ancak bir tür olarak varlık gösteren yapıdır.
struct Unit; 

// Point: Koordinat sistemindeki bir noktayı temsil eder.
#[derive(Debug)]
struct Point {
    x: f32, // X koordinatı.
    y: f32, // Y koordinatı.
}

// Rectangle: İki nokta kullanarak bir dikdörtgen tanımlanır.
#[derive(Debug)]
struct Rectangle {
    top_left: Point,  // Sol üst köşe noktası.
    bottom_right: Point, // Sağ alt köşe noktası.
}

// Pair: Farklı türden iki değeri gruplayan basit bir yapıdır (Tuple struct).
#[derive(Debug)]
struct Pair(i32, f32);


fn execute_sturcture() {
    // 1. Person Yapısı Kullanımı: Veri atama ve kullanma örneği.
    let name = String::from("Peter"); // String'i manuel olarak oluşturulur.
    let age = 27;
    let peter = Person { name, age };

    // Debug Printout: Struct'ın tüm içeriğini ekrana yazdırır.
    println!("Yapı (Struct) ile kişi bilgisi: {:?}", peter);

    // 2. Nokta Yapısı Kullanımı: Koordinatları manuel olarak oluşturma.
    let first_point: Point = Point { x: 5.2, y: 0.4 };
    let second_point = Point { x: 10.3, y: 0.2 };

    println!("Birinci Nokta Koordinatları: ({}, {})", first_point.x, first_point.y);

    // Struct Destructuring (Partial Struct Update): Bir yapıyı diğerine kopyalarken
    // '.' operatörü ile bazı alanları başka bir yapıdan alıp güncelleyebiliriz. Bu, kod tekrarını azaltır.
    let bottom_point = Point {
        x: 10.3, // x değerini manuel atadık.
        ..second_point // '..' (spread operator): second_point'in diğer tüm alanlarını kopyalayıp kullan.
    };

    println!("Güncellenmiş ikinci nokta: ({}, {})", bottom_point.x, bottom_point.y);

    // 3. Yapı Üzerinde Destructuring (Destructuring in Match):
    let _rectangle: Rectangle = Rectangle {
        top_left: Point {
            x: 5.2, // Sabit bir değerle başlar.
            y: 0.4,
        },
        bottom_right: bottom_point, // Yukarıda güncellediğimiz nokta kullanılıyor.
    };

    // 4. Unit Yapısı ve Tuple Struct: Veri tutmayan yapılar veya tuple benzeri yapıları temsil ederiz.
    let _unit = Unit;
    let pair = Pair(1, 0.1); // Pair struct'ı oluşturuldu.

    println!("Pair içeriği (Yapı): {:?}", pair);

    // Destructuring in Tuple Struct: Yapıyı açarak içerisindeki elemanlara ayrı ayrı erişilir.
    let Pair(integer, decimal) = pair;

    println!("Ayrıştırılmış değerler: Tam sayı = {}, Ondalık = {}", integer, decimal);
}