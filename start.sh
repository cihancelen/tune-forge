#!/bin/bash

# Tune Forge Uygulamasını Başlatma Scripti
# Bu script uygulamayı tam olarak çalışır duruma getirir

set -e  # Hata durumunda scripti durdur

# Renkli çıktı için
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logo ve başlık
echo -e "${BLUE}"
echo "╔══════════════════════════════════════════════════════════════╗"
echo "║                        TUNE FORGE                          ║"
echo "║                   Müzik Prodüksiyon Uygulaması              ║"
echo "╚══════════════════════════════════════════════════════════════╝"
echo -e "${NC}"

# Fonksiyonlar
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Gerekli araçları kontrol et
check_requirements() {
    print_status "Gerekli araçlar kontrol ediliyor..."
    
    if ! command -v docker &> /dev/null; then
        print_error "Docker yüklü değil! Lütfen Docker'ı yükleyin."
        exit 1
    fi
    
    if ! command -v docker-compose &> /dev/null; then
        print_error "Docker Compose yüklü değil! Lütfen Docker Compose'u yükleyin."
        exit 1
    fi
    
    if ! command -v cargo &> /dev/null; then
        print_warning "Cargo bulunamadı. Rust yüklü olmayabilir."
    fi
    
    print_success "Gerekli araçlar mevcut!"
}

# Environment dosyasını kontrol et ve oluştur
setup_environment() {
    print_status "Environment dosyası kontrol ediliyor..."
    
    if [ ! -f ".env" ]; then
        if [ -f "env.example" ]; then
            print_status "env.example dosyasından .env dosyası oluşturuluyor..."
            cp env.example .env
            print_success ".env dosyası oluşturuldu!"
        else
            print_warning ".env dosyası bulunamadı ve env.example da yok!"
        fi
    else
        print_success ".env dosyası mevcut!"
    fi
}

# Docker servislerini başlat
start_services() {
    print_status "Docker servisleri başlatılıyor..."
    
    # Önce servisleri durdur (eğer çalışıyorsa)
    print_status "Mevcut servisler durduruluyor..."
    docker-compose down 2>/dev/null || true
    
    # Servisleri başlat
    print_status "Servisler başlatılıyor (PostgreSQL, MinIO, API)..."
    docker-compose up -d
    
    print_success "Servisler başlatıldı!"
}

# Servislerin hazır olmasını bekle
wait_for_services() {
    print_status "Servislerin hazır olması bekleniyor..."
    
    # PostgreSQL'in hazır olmasını bekle
    print_status "PostgreSQL bağlantısı kontrol ediliyor..."
    timeout=60
    while [ $timeout -gt 0 ]; do
        if docker-compose exec -T db pg_isready -U postgres >/dev/null 2>&1; then
            print_success "PostgreSQL hazır!"
            break
        fi
        sleep 2
        timeout=$((timeout - 2))
    done
    
    if [ $timeout -le 0 ]; then
        print_error "PostgreSQL başlatılamadı!"
        exit 1
    fi
    
    # MinIO'nun hazır olmasını bekle
    print_status "MinIO bağlantısı kontrol ediliyor..."
    timeout=60
    while [ $timeout -gt 0 ]; do
        if curl -s http://localhost:9000/minio/health/live >/dev/null 2>&1; then
            print_success "MinIO hazır!"
            break
        fi
        sleep 2
        timeout=$((timeout - 2))
    done
    
    if [ $timeout -le 0 ]; then
        print_warning "MinIO başlatılamadı, ancak devam ediliyor..."
    fi
}

# API'nin hazır olmasını bekle
wait_for_api() {
    print_status "API servisinin hazır olması bekleniyor..."
    
    timeout=120
    while [ $timeout -gt 0 ]; do
        if curl -s http://localhost:3000/health >/dev/null 2>&1; then
            print_success "API servisi hazır!"
            break
        fi
        sleep 3
        timeout=$((timeout - 3))
    done
    
    if [ $timeout -le 0 ]; then
        print_warning "API servisi henüz hazır değil, ancak devam ediliyor..."
    fi
}

# Servis durumlarını göster
show_status() {
    print_status "Servis durumları:"
    echo ""
    docker-compose ps
    echo ""
}

# Kullanıcıya bilgi ver
show_info() {
    echo -e "${GREEN}╔══════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${GREEN}║                    UYGULAMA BAŞLATILDI!                     ║${NC}"
    echo -e "${GREEN}╚══════════════════════════════════════════════════════════════╝${NC}"
    echo ""
    echo -e "${BLUE}🌐 API Endpoint:${NC} http://localhost:3000"
    echo -e "${BLUE}📚 API Dokümantasyonu:${NC} http://localhost:3000/docs"
    echo -e "${BLUE}🗄️  PostgreSQL:${NC} localhost:5432 (postgres/password)"
    echo -e "${BLUE}📦 MinIO Console:${NC} http://localhost:9001 (minioadmin/minioadmin)"
    echo ""
    echo -e "${YELLOW}📋 Yararlı Komutlar:${NC}"
    echo -e "   • Servisleri durdur: ${BLUE}docker-compose down${NC}"
    echo -e "   • Logları görüntüle: ${BLUE}docker-compose logs -f${NC}"
    echo -e "   • Servis durumları: ${BLUE}docker-compose ps${NC}"
    echo -e "   • Veritabanı shell: ${BLUE}docker-compose exec db psql -U postgres -d soundbuilder${NC}"
    echo ""
    echo -e "${GREEN}✨ Uygulama başarıyla başlatıldı! Artık kullanmaya başlayabilirsiniz.${NC}"
}

# Ana fonksiyon
main() {
    echo ""
    print_status "Tune Forge uygulaması başlatılıyor..."
    echo ""
    
    check_requirements
    setup_environment
    start_services
    wait_for_services
    wait_for_api
    show_status
    show_info
}

# Scripti çalıştır
main "$@"
