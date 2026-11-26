// ============================================================
// KONU     : Metotlar ve Implementasyon Blokları (Methods & Impl Blocks)
// KAYNAK   : https://doc.rust-lang.org/book/ch15-3-closures.html#methods
// AÇIKLAMA : Bu dosya, bir veri yapısına ait fonksiyonel davranışlar 
//            tanımlamayı (metotları) gösterir. Metotlar, doğrudan struct veya enum üzerinde çağrılır.
// ============================================================

// Bir nokta koordinatlarını tutan basit bir yapı.
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    /// Statik (Associated) Metot: Yeni bir örnek oluşturmak için kullanılan factory metodu gibidir. 
    /// Bir instance'a bağlı değildir, sadece struct adına bağlanır.
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 } // Köken noktası (0.0, 0.0) döndürülür.
    }

    /// Yeni bir Point örneği oluşturan yapıcı metot (constructor).
    fn new(x: f64, y: f64) -> Point {
        Point { x, y } // Parametrelerle yeni bir örnek oluşturulur.
    }
}

// Dikdörtgen yapısı: İki nokta (p1 ve p2) ile tanımlanır.
struct Rectangle {
    p1: Point, // Birinci köşe noktası.
    p2: Point, // Karşıt köşeyi belirleyen ikinci nokta.
}

impl Rectangle {
    // Metot 1: Alan Hesaplama. Sadece &self (referans) aldığı için orijinal objeyi değiştirmez.
    fn area(&self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1; // Destructuring yapılıyor.
        let Point { x: x2, y: y2 } = self.p2;
        // Alan formülü: |x1 - x2| * |y1 - y2|
        (x1 - x2).abs() * (y1 - y2).abs()
    }

    // Metot 2: Çevre Hesaplama.
    fn perimeter(&self) -> f64 {
        let Point { x: x1, y: y1 } = self.p1;
        let Point { x: x2, y: y2 } = self.p2;
        // Çevre formülü: 2 * (|x1 - x2| + |y1 - y2|)
        2.0 * ((x1 - x2).abs() + (y1 - y2).abs())
    }

    /// Mutasyona neden olan bir metot (self). Koordinatları öteleme işlemi yapar.
    fn translate(&mut self, x: f64, y: f64) {
        // 'mut' olması gerektiği için &mut self alıyoruz. Bu işlem objenin kendisini değiştirir.
        self.p1.x += x;
        self.p2.x += x;
        self.p1.y += y;
        self.p2.y += y; // Tüm köşeleri aynı miktarda öteledik.
    }
}

// Bir elemanın sahipliğini transfer eden (move) bir yapıdır.
struct Pair(Box<i32>, Box<i32>);

impl Pair {
    /// Bu metod, sahip olduğu veriyi yok ederken ekranda ne yaptığını bildirir.
    fn destroy(self) {
        // 'self' parametresinin çağrılması, Pair yapısının sahipliğini tüketerek (consume) 
        // içerisindeki Box değerlerine erişim sağlar ve sonunda onları bırakır.
        let Pair(first, second) = self; 
        println!("Pair ({:?}, {:?}) yok ediliyor.", first, second);
    }
}

/// Metotları kullanarak tüm işlemleri gösterir.
pub fn execute_method() {
    // 1. Örnek Oluşturma: Köken noktası ve (3.0, 4.0) noktasını kullanarak bir dikdörtgen oluşturulur.
    let mut rectangle = Rectangle {
        p1: Point::origin(),
        p2: Point::new(3.0, 4.0),
    };

    // Metot çağrımı: &self kullanıldığı için sadece okuma yapılır (değişmez).
    println!("Başlangıç Alanı: {:?}", rectangle.area());
    println!("Başlangıç Çevresi: {:?}", rectangle.perimeter());

    // Mutasyonlu metot çağırma: 'mut' olduğu için objeyi değiştirir ve yeni bir alan/çevre hesaplar.
    rectangle.translate(1.0, 1.0); // Koordinatları (1, 1) kadar ötele.

    println!("Yeni Alan (Taşındıktan Sonra): {:?}", rectangle.area());
    println!("Yeni Çevre: {:?}", rectangle.perimeter());

    // Ownership transfer örneği: Pair yapısı oluşturulur ve ardından 'destroy' metodu çağrılarak verisi tüketilir.
    let pair = Pair(Box::new(1), Box::new(2));
    pair.destroy(); // Bu çağrısıyla, pair'ın sahibi yok olur ve değerleri kullanılır.
}