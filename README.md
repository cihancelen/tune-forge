# SoundBuilder - Rust MVP

Kısa besteler (30-60 sn) üretme, paylaşma, remix (fork) ve preset marketplace uygulaması.

## Özellikler

- 🎵 Kısa müzik besteleri oluşturma
- 🔄 Projeleri fork/remix etme
- 🛒 Preset marketplace
- 🎧 Audio rendering (stub implementasyon)
- 🔐 JWT tabanlı authentication
- 💳 Stripe entegrasyonu
- 📦 S3 uyumlu dosya depolama (MinIO)
- 📚 OpenAPI dokümantasyonu

## Mimari

Bu proje Cargo workspace kullanarak modüler bir yapıda organize edilmiştir:

- `crates/api` - Axum web server, routes ve handlers
- `crates/domain` - Business logic, entities ve Builder pattern
- `crates/infra` - Repository pattern, SQLx queries, S3, Stripe, email
- `crates/render` - Audio rendering servisleri (stub)
- `crates/common` - Paylaşılan types, config, error handling

## Teknolojiler

- **Backend**: Rust (stable), Axum, Tokio
- **Database**: PostgreSQL, SQLx
- **Storage**: MinIO (S3 uyumlu)
- **Authentication**: JWT, Argon2
- **Payment**: Stripe
- **Documentation**: OpenAPI (utoipa)
- **Observability**: tracing, tower-http

## Hızlı Başlangıç 🚀

### Tek Komutla Başlatma

Uygulamayı tek komutla başlatmak için:

```bash
# Detaylı başlatma scripti (önerilen)
./start.sh

# Veya hızlı başlatma
./quick-start.sh
```

Bu scriptler:
- ✅ Gerekli araçları kontrol eder
- ✅ Environment dosyasını oluşturur
- ✅ Tüm servisleri başlatır
- ✅ Servislerin hazır olmasını bekler
- ✅ Kullanım bilgilerini gösterir

## Manuel Kurulum

### Gereksinimler

- Rust 1.75+
- Docker & Docker Compose
- PostgreSQL (Docker ile gelir)
- MinIO (Docker ile gelir)

### 1. Repository'yi klonlayın

```bash
git clone <repository-url>
cd tune-forge
```

### 2. Environment dosyasını oluşturun

```bash
cp env.example .env
```

`.env` dosyasını düzenleyerek gerekli konfigürasyonları yapın.

### 3. Docker Compose ile servisleri başlatın

```bash
docker-compose up -d db minio
```

### 4. Database migration'larını çalıştırın

```bash
# SQLx CLI'yi yükleyin (eğer yoksa)
cargo install sqlx-cli

# Migration'ları çalıştırın
sqlx migrate run
```

### 5. Seed data'yı yükleyin

```bash
cargo run --bin seed
```

### 6. API server'ı başlatın

```bash
cargo run --bin api
```

API server `http://localhost:3000` adresinde çalışacaktır.

## Docker ile Geliştirme

### Tüm servisleri başlatın

```bash
docker-compose up
```

### Sadece geliştirme için API'yi başlatın (hot reload ile)

```bash
docker-compose up api-dev
```

## API Dokümantasyonu

API dokümantasyonu Swagger UI ile `http://localhost:3000/docs` adresinde mevcuttur.

## Test Çalıştırma

```bash
# Tüm testleri çalıştır
cargo test

# Sadece domain testleri
cargo test -p domain

# Sadece API testleri
cargo test -p api
```

## API Endpoints

### Authentication
- `POST /auth/signup` - Kullanıcı kaydı
- `POST /auth/login` - Giriş
- `GET /me` - Mevcut kullanıcı bilgileri

### Projects
- `POST /projects` - Proje oluştur
- `GET /projects/:id` - Proje detayları
- `GET /feed` - Public projeler feed'i
- `POST /projects/:id/tracks` - Track ekle
- `POST /tracks/:id/clips` - Clip ekle
- `POST /projects/:id/like` - Projeyi beğen
- `POST /projects/:id/comments` - Yorum ekle

### Rendering
- `POST /projects/:id/render` - Render job başlat
- `GET /render-jobs/:job_id` - Render job durumu

### Presets
- `GET /presets` - Listed presets
- `POST /presets` - Preset oluştur

### Payment
- `POST /checkout/preset/:id` - Stripe payment intent oluştur

## Database Schema

### Ana Tablolar
- `users` - Kullanıcı bilgileri
- `projects` - Müzik projeleri
- `tracks` - Proje içindeki track'ler
- `clips` - Track içindeki clip'ler
- `presets` - Preset marketplace
- `likes` - Proje beğenileri
- `comments` - Proje yorumları
- `assets` - Render edilmiş dosyalar
- `purchases` - Preset satın alımları

## Builder Pattern

Domain katmanında Builder pattern kullanılarak entity'ler oluşturulur:

```rust
// Clip oluşturma
let clip = ClipBuilder::new()
    .start_bar(0)
    .length_bars(4)
    .pattern_json(pattern_data)
    .build()?;

// Track oluşturma
let track = TrackBuilder::new(TrackType::Drums)
    .volume(0.8)
    .pan(-0.5)
    .order_index(1)
    .add_clip(clip)
    .build()?;

// Project oluşturma
let project = SoundProjectBuilder::new("My Song".to_string())
    .bpm(120)
    .key("C".to_string())
    .time_signature("4/4".to_string())
    .is_public(true)
    .add_track(track)
    .build()?;
```

## Geliştirme Notları

### Render Service
Şu anda render service stub implementasyon kullanıyor. Gerçek audio rendering için:
- `fundsp` veya `kira` crate'leri kullanılabilir
- Pattern JSON'dan WAV dosyası oluşturma pipeline'ı eklenebilir

### Test Coverage
- Domain builder pattern testleri
- Validation testleri  
- API happy path testleri (mock implementasyon)

### Production Hazırlığı
- Environment variables'ları production değerleriyle değiştirin
- JWT secret'ı güçlü bir değerle değiştirin
- Database connection pooling ayarlarını optimize edin
- Rate limiting ekleyin
- Monitoring ve logging'i genişletin

## Lisans

MIT License
