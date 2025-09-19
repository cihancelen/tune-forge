# Tune Forge - Proje Mimarisi Şeması

## Genel Mimari

```mermaid
graph TB
    subgraph "Client Layer"
        WEB[Web Frontend]
        MOBILE[Mobile App]
    end
    
    subgraph "API Gateway"
        API[Rust API Server<br/>Port: 3000<br/>Axum Framework]
    end
    
    subgraph "Application Layer"
        subgraph "API Crates"
            HANDLERS[Handlers<br/>auth, projects, render, presets, payment]
            MIDDLEWARE[Middleware<br/>Auth, CORS, Tracing]
            ROUTES[Routes<br/>RESTful Endpoints]
        end
        
        subgraph "Domain Layer"
            ENTITIES[Entities<br/>User, Project, Track, Clip, Preset]
            BUILDERS[Builders<br/>Builder Pattern]
            VALIDATORS[Validators<br/>Business Rules]
        end
        
        subgraph "Infrastructure Layer"
            REPOS[Repositories<br/>Database Access]
            AUTH[Auth Service<br/>JWT + Argon2]
            STORAGE[S3 Storage<br/>MinIO]
            PAYMENT[Payment Service<br/>Stripe]
            EMAIL[Email Service]
        end
        
        subgraph "Render Service"
            RENDER[Audio Renderer<br/>Stub Implementation]
            JOBS[Render Jobs<br/>Background Processing]
        end
    end
    
    subgraph "Data Layer"
        DB[(PostgreSQL<br/>Port: 5432)]
        MINIO[(MinIO<br/>S3 Compatible<br/>Port: 9000)]
    end
    
    subgraph "External Services"
        STRIPE[Stripe API<br/>Payment Processing]
        EMAIL_PROV[Email Provider<br/>SMTP/SendGrid]
    end
    
    %% Client connections
    WEB --> API
    MOBILE --> API
    
    %% API connections
    API --> HANDLERS
    API --> MIDDLEWARE
    API --> ROUTES
    
    %% Layer connections
    HANDLERS --> ENTITIES
    HANDLERS --> BUILDERS
    HANDLERS --> VALIDATORS
    
    ENTITIES --> REPOS
    BUILDERS --> REPOS
    VALIDATORS --> REPOS
    
    REPOS --> DB
    STORAGE --> MINIO
    PAYMENT --> STRIPE
    EMAIL --> EMAIL_PROV
    
    %% Render service connections
    HANDLERS --> RENDER
    RENDER --> JOBS
    RENDER --> STORAGE
```

## Veri Modeli İlişkileri

```mermaid
erDiagram
    USERS {
        uuid id PK
        string handle UK
        string display_name
        string avatar_url
        string bio
        string pw_hash
        timestamp created_at
    }
    
    PROJECTS {
        uuid id PK
        uuid owner_id FK
        string title
        int bpm
        string key
        string time_signature
        boolean is_public
        uuid parent_project_id FK
        timestamp created_at
    }
    
    TRACKS {
        uuid id PK
        uuid project_id FK
        enum track_type
        float volume
        float pan
        boolean mute
        boolean solo
        int order_index
    }
    
    CLIPS {
        uuid id PK
        uuid track_id FK
        int start_bar
        int length_bars
        json pattern_json
    }
    
    PRESETS {
        uuid id PK
        uuid owner_id FK
        string name
        string category
        json data_json
        int price_cents
        boolean is_listed
        timestamp created_at
    }
    
    COMMENTS {
        uuid id PK
        uuid project_id FK
        uuid user_id FK
        string body
        timestamp created_at
    }
    
    LIKES {
        uuid user_id FK
        uuid project_id FK
        timestamp created_at
    }
    
    FOLLOWS {
        uuid follower_id FK
        uuid followee_id FK
        timestamp created_at
    }
    
    ASSETS {
        uuid id PK
        uuid project_id FK
        string kind
        string url
        int duration_sec
        timestamp created_at
    }
    
    PURCHASES {
        uuid id PK
        uuid buyer_id FK
        uuid preset_id FK
        int amount_cents
        string stripe_payment_intent
        timestamp created_at
    }
    
    %% Relationships
    USERS ||--o{ PROJECTS : owns
    USERS ||--o{ PRESETS : creates
    USERS ||--o{ COMMENTS : writes
    USERS ||--o{ LIKES : likes
    USERS ||--o{ FOLLOWS : follows
    USERS ||--o{ PURCHASES : buys
    
    PROJECTS ||--o{ TRACKS : contains
    PROJECTS ||--o{ COMMENTS : receives
    PROJECTS ||--o{ LIKES : receives
    PROJECTS ||--o{ ASSETS : generates
    PROJECTS ||--o{ PROJECTS : forks
    
    TRACKS ||--o{ CLIPS : contains
    
    PRESETS ||--o{ PURCHASES : sold_in
```

## API Endpoints Yapısı

```mermaid
graph LR
    subgraph "Authentication"
        A1[POST /auth/signup]
        A2[POST /auth/login]
        A3[GET /me]
    end
    
    subgraph "Projects"
        P1[POST /projects]
        P2[GET /projects/:id]
        P3[GET /feed]
        P4[POST /projects/:id/tracks]
        P5[POST /tracks/:id/clips]
        P6[POST /projects/:id/like]
        P7[POST /projects/:id/comments]
    end
    
    subgraph "Rendering"
        R1[POST /projects/:id/render]
        R2[GET /render-jobs/:job_id]
    end
    
    subgraph "Presets"
        PR1[GET /presets]
        PR2[POST /presets]
    end
    
    subgraph "Payment"
        PAY1[POST /checkout/preset/:id]
    end
    
    API --> A1
    API --> A2
    API --> A3
    API --> P1
    API --> P2
    API --> P3
    API --> P4
    API --> P5
    API --> P6
    API --> P7
    API --> R1
    API --> R2
    API --> PR1
    API --> PR2
    API --> PAY1
```

## Servis Bağımlılıkları

```mermaid
graph TD
    subgraph "Docker Services"
        API_SVC[API Service<br/>Port 3000]
        DB_SVC[PostgreSQL<br/>Port 5432]
        MINIO_SVC[MinIO<br/>Port 9000/9001]
    end
    
    subgraph "External Dependencies"
        STRIPE_API[Stripe API]
        EMAIL_SVC[Email Service]
    end
    
    API_SVC --> DB_SVC
    API_SVC --> MINIO_SVC
    API_SVC --> STRIPE_API
    API_SVC --> EMAIL_SVC
    
    DB_SVC -.->|Health Check| API_SVC
    MINIO_SVC -.->|Health Check| API_SVC
```

## Crate Yapısı ve Bağımlılıklar

```mermaid
graph TB
    subgraph "Workspace Root"
        ROOT[Cargo.toml<br/>Workspace Configuration]
    end
    
    subgraph "API Crate"
        API_CRATE[api/<br/>Web Server]
        API_DEPS[axum, tower, tokio<br/>utoipa, tracing]
    end
    
    subgraph "Domain Crate"
        DOMAIN_CRATE[domain/<br/>Business Logic]
        DOMAIN_DEPS[serde, uuid<br/>time, common]
    end
    
    subgraph "Infrastructure Crate"
        INFRA_CRATE[infra/<br/>External Services]
        INFRA_DEPS[sqlx, aws-sdk-s3<br/>stripe, argon2]
    end
    
    subgraph "Render Crate"
        RENDER_CRATE[render/<br/>Audio Processing]
        RENDER_DEPS[tokio, serde<br/>common]
    end
    
    subgraph "Common Crate"
        COMMON_CRATE[common/<br/>Shared Types]
        COMMON_DEPS[serde, thiserror<br/>anyhow, uuid]
    end
    
    ROOT --> API_CRATE
    ROOT --> DOMAIN_CRATE
    ROOT --> INFRA_CRATE
    ROOT --> RENDER_CRATE
    ROOT --> COMMON_CRATE
    
    API_CRATE --> DOMAIN_CRATE
    API_CRATE --> INFRA_CRATE
    API_CRATE --> RENDER_CRATE
    API_CRATE --> COMMON_CRATE
    
    DOMAIN_CRATE --> COMMON_CRATE
    INFRA_CRATE --> COMMON_CRATE
    RENDER_CRATE --> COMMON_CRATE
```

## Özellikler ve İşlevler

### 🎵 Müzik Üretimi
- **Proje Oluşturma**: BPM, key, time signature ile
- **Track Yönetimi**: Drums, Bass, Chords, Lead
- **Clip Sistemi**: Pattern JSON ile müzik parçaları
- **Fork/Remix**: Mevcut projeleri kopyalama ve düzenleme

### 🔐 Kimlik Doğrulama
- **JWT Token**: Güvenli oturum yönetimi
- **Argon2**: Güçlü şifre hash'leme
- **Middleware**: Route koruması

### 🛒 Marketplace
- **Preset Satışı**: Kullanıcıların preset'lerini satması
- **Stripe Entegrasyonu**: Güvenli ödeme işlemleri
- **Satın Alma Geçmişi**: Transaction tracking

### 🎧 Audio Rendering
- **Background Jobs**: Asenkron render işlemleri
- **S3 Storage**: Render edilmiş dosyaların saklanması
- **Job Status**: Render durumu takibi

### 📊 Sosyal Özellikler
- **Feed**: Public projelerin listesi
- **Beğeni Sistemi**: Proje beğenme
- **Yorum Sistemi**: Proje yorumları
- **Takip Sistemi**: Kullanıcı takibi

## Teknoloji Stack'i

- **Backend**: Rust (stable), Axum, Tokio
- **Database**: PostgreSQL, SQLx
- **Storage**: MinIO (S3 uyumlu)
- **Authentication**: JWT, Argon2
- **Payment**: Stripe
- **Documentation**: OpenAPI (utoipa)
- **Observability**: tracing, tower-http
- **Containerization**: Docker, Docker Compose
