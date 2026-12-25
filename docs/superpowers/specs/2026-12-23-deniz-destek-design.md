# Deniz Destek - Tasarım (onaylandı: 2026-12-23)

## Amaç
Deniz Kırtasiye'nin müşterilerine, müşteri bilgisayar başındayken ve verdiği kodla uzaktan destek vermek.

## Kapsam
- Müşteri programı: kurulumsuz tek Windows exe, Türkçe, logolu. Kod, tek kullanımlık şifre, 0312 442 58 60. Yalnızca gelen bağlantı.
- Müşteri her bağlantıda "Kabul et"e basar ve istediği an keser. Program kapanınca erişim biter.
- Ana program: yalnızca işletme sahibinde. Kodla bağlanma, ekran kontrolü, dosya gönderme, sohbet, kayıtlı müşteri listesi.
- Sunucu: hbbs + hbbr (RustDesk Server OSS), CasaOS üzerinde Docker.

## Kapsam dışı / olmaması gerekenler
- Kullanıcı başında yokken erişim, kalıcı şifre, servis olarak kurulum, gizli çalışma.
- Sunucunun özel anahtarı hiçbir programa veya depoya konmaz; programlarda yalnızca açık anahtar bulunur.

## Yaklaşımlar
1. RustDesk açık kaynak + kendi derlememiz (SEÇİLDİ): ücretsiz, olgun; AGPL gereği kaynak erişilebilir tutulur.
2. RustDesk Pro üretici: kolay, sürekli ücretli.
3. Sıfırdan yazmak: görüntü, NAT geçişi, UAC ve şifreleme yeniden yapılır; riskli.

## Kısıtlar
- Dışarıdan erişilebilir IP ve port yönlendirme (TCP 21115-21117, UDP 21116). CGNAT varsa küçük VPS.
- Programlara IP değil alan adı gömülür; sunucu taşınırsa programlar değişmez.
- İmza sertifikası yoksa Windows "bilinmeyen yayıncı" uyarısı verebilir.
- Marka: "Deniz Destek"; RustDesk adı/logosu ürün adı olarak kullanılmaz, lisans bildirimi korunur.
