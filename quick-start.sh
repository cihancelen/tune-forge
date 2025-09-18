#!/bin/bash

# Basit Tune Forge Başlatma Scripti
echo "🚀 Tune Forge başlatılıyor..."

# Environment dosyasını kontrol et
if [ ! -f ".env" ] && [ -f "env.example" ]; then
    echo "📝 .env dosyası oluşturuluyor..."
    cp env.example .env
fi

# Servisleri başlat
echo "🐳 Docker servisleri başlatılıyor..."
docker-compose down 2>/dev/null || true
docker-compose up -d

echo "⏳ Servislerin hazır olması bekleniyor..."
sleep 10

echo ""
echo "✅ Uygulama başlatıldı!"
echo "🌐 API: http://localhost:3000"
echo "📚 Dokümantasyon: http://localhost:3000/docs"
echo "📦 MinIO: http://localhost:9001 (minioadmin/minioadmin)"
echo ""
echo "Servisleri durdurmak için: docker-compose down"
