# Dropit — Uygulama ve Geliştirme Planı (Implementation Plan)

## 1. Proje Amacı (Project Goal)
**Dropit**, yerel ağ (LAN) üzerindeki cihazlar arasında üçüncü taraf bulut servislerine, harici internet bant genişliğine veya merkezi sunuculara bağımlı kalmadan; güvenli, hızlı, kriptografik doğrulamalı ve onay tabanlı uçtan uca dosya aktarımı sağlayan modern bir açık kaynak Rust uygulamasıdır.

## 2. Mevcut Durum (Current State)
- Proje dizin yapısı, Git sürüm kontrolü, Memory Bank ve teknik dokümantasyon temelleri kuruldu.
- Temel mimari katmanları, güvenlik kriterleri (100% safe Rust, sıfır warning politikası) ve protokol çerçevesi tanımlandı.

## 3. Mimari Yapı (Architecture)

```text
UI / CLI Katmanı (Desktop Arayüzü / Terminal Komutları)
   ↓ (Asenkron Olaylar ve İstekler)
Uygulama Motoru / Engine (Orkestrasyon, Oturum Yönetimi, Onay Kanalı)
   ↓
Transfer Alanı / Domain (Durum Makinesi, Kuyruk, İlerleme & Hız Hesabı)
   ↓
Protokol Katmanı (Uzunluk Önekli Çerçeveleme, Tipleştirilmiş Mesajlar)
   ↓
Ağ Katmanı (TCP Akışları, UDP Yayın Keşfi)
   ↓
Dosya Sistemi / OS (Yol Doğrulama / Kum Havuzu, Parçalı Akış, Atomik Yeniden Adlandırma)
```

## 4. Modüller ve Sorumlulukları (Modules)

1. **`src/identity/`**:
   - Kalıcı cihaz kimliği (`device_id`: UUID v4), görünen isim (`display_name`) ve yerel yapılandırma depolaması (`~/.config/dropit/identity.json`).
   - Cihaz adresi, oturum kimliği ve transfer kimliği birbirinden bağımsız tipler olarak ele alınır.

2. **`src/discovery/`**:
   - UDP yayını (broadcast / multicast) ve dinleyicisi ile sıfır konfigürasyonlu yerel ağ eş keşfi.
   - Eşlerin canlılık takibi (heartbeat / TTL), çoklu ağ arayüzü desteği ve çevrimdışı eşlerin temizlenmesi.

3. **`src/protocol/`**:
   - Uzunluk önekli (length-delimited) ikili/JSON çerçeveleme codec'i (`tokio-util::codec`).
   - Tipleştirilmiş protokol mesajları: `Hello`, `TransferRequest`, `TransferResponse`, `FileStart`, `DataChunk`, `FileEnd`, `TransferComplete`, `Cancel`, `Error`.

4. **`src/filesystem/`**:
   - Güvenli yol doğrulama ve kum havuzu (`PathSanitizer`): `..` üst dizine çıkma saldırıları, mutlak yollar, gizli dosyalar ve null byte kontrolleri.
   - Sınırlı bellek tamponlu (bounded buffer - 64 KiB parçalar) asenkron okuma ve yazma.
   - Dosyaların geçici `.part` uzantısıyla yazılması ve SHA-256 bütünlüğü doğrulandıktan sonra atomik olarak hedef konuma taşınması.

5. **`src/transfer/`**:
   - Transfer durum makinesi (`TransferState`): `Discovered`, `Negotiating`, `WaitingForApproval`, `Accepted`, `Preparing`, `Transferring`, `Verifying`, `Completed`, `Cancelled`, `Failed`.
   - İlerleme takibi: Aktarılan bayt, aktarım hızı (MB/s), tahmini kalan süre (ETA) ve yüzdelik oran.

6. **`src/engine/`**:
   - Keşif, TCP dinleyicisi ve giden aktarım yöneticisini birleştiren ana asenkron motor.
   - Kullanıcı etkileşimi için `EngineEvent` yayınlama kanalı ve onay yönetimi.

7. **`src/cli/`**:
   - `dropit devices`, `dropit send <file> <peer>`, `dropit receive` komutlarını çalıştıran komut satırı arayüzü.

## 5. Güvenlik Modeli (Security Model)
- **100% Safe Rust**: Uygulama seviyesinde hiçbir `unsafe` blok bulunmaz.
- **Dizin Aşımı Koruması (Path Traversal Protection)**: Karşı taraftan gelen göreceli dosya yolları katı bir şekilde filtrelenir; hedef indirme dizini dışına çıkış imkansızdır.
- **Sabit Bellek Kullanımı**: Dosya boyutu ne olursa olsun (ör. 50 GB) bellek tüketimi 64 KiB'lık tamponlarla sınırlıdır.
- **Kriptografik Bütünlük Doğrulaması**: Dosyalar yalnızca SHA-256 kontrol toplamı tam olarak eşleştiğinde geçerli kabul edilir; uyuşmazlık durumunda geçici veriler derhal silinir.
- **Varsayılan Olarak Kapalı (Fail Closed)**: Ağ kopması, bilinmeyen mesaj veya doğrulama hatası durumunda işlem güvenli şekilde iptal edilir.

## 6. Test ve Doğrulama Planı (Testing & Verification)
- **Birim Testleri (Unit Tests)**:
  - Protokol serileştirme/deserileştirme ve çerçeve ayrıştırma.
  - Transfer durum makinesi geçişleri.
  - `PathSanitizer` ile kötü niyetli yolların (`../../etc/passwd`, `/root`, `..\\windows`) reddedilmesi.
  - Parçalı SHA-256 doğrulayıcı testleri.
- **Entegrasyon Testleri (Integration Tests)**:
  - Yerel soketler üzerinden uçtan uca sahte eş aktarımı: İstek -> Onay -> 64 KiB Akış -> Bütünlük Doğrulama -> Atomik Yazma.
  - Transfer iptal ve ret senaryolarının test edilmesi.
  - Bozuk veri (corrupted payload) ve hash uyuşmazlığı durumlarının test edilmesi.
- **Kod Kalite Kontrolleri**:
  - `cargo check`
  - `cargo build`
  - `cargo test --workspace`
  - `cargo fmt --check`
  - `cargo clippy --workspace --all-targets`

## 7. Uygulama Aşamaları (Implementation Phases)
1. **Aşama 1**: Cargo yapılandırması, hata hiyerarşisi (`DropitError`), temel konfigürasyon.
2. **Aşama 2**: Cihaz kimliği (`DeviceIdentity`) ve kalıcı saklama.
3. **Aşama 3**: Protokol mesajları ve `LengthDelimitedCodec` çerçeveleyicisi.
4. **Aşama 4**: Dosya sistemi kum havuzu, akış okuyucu/yazıcı ve SHA-256 doğrulayıcı.
5. **Aşama 5**: Transfer durum makinesi ve oturum yöneticisi.
6. **Aşama 6**: UDP Beacon ile LAN eş keşif servisi.
7. **Aşama 7**: Dropit motoru (TCP sunucu & istemci orkestrasyonu).
8. **Aşama 8**: CLI arayüzü ve entegrasyon testleri.
9. **Aşama 9**: Doğrulama ve ilk commit hazırlığı.

