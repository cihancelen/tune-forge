.PHONY: help build test clean dev up down migrate seed

help: ## Show this help message
	@echo "Available commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

build: ## Build the project
	cargo build

test: ## Run tests
	cargo test

clean: ## Clean build artifacts
	cargo clean

dev: ## Start development environment with hot reload
	docker-compose up api-dev

up: ## Start all services
	docker-compose up -d

down: ## Stop all services
	docker-compose down

migrate: ## Run database migrations (the API also runs them on startup; needs sqlx-cli)
	sqlx migrate run

seed: ## Run seed data
	cargo run --bin seed

setup: ## Initial setup (migrate + seed)
	$(MAKE) migrate
	$(MAKE) seed

logs: ## Show logs
	docker-compose logs -f

restart: ## Restart all services
	docker-compose restart

db-shell: ## Connect to database shell
	docker-compose exec db psql -U postgres -d soundbuilder

minio-console: ## Open MinIO console
	@echo "MinIO console available at: http://localhost:9001"
	@echo "Username: minioadmin"
	@echo "Password: minioadmin"

api-docs: ## Open API documentation
	@echo "API documentation available at: http://localhost:3000/docs"

check: ## Run cargo check --workspace --all-targets
	cargo check --workspace --all-targets

clippy: ## Run clippy
	cargo clippy --workspace --all-targets

fmt: ## Format code
	cargo fmt

all-checks: check clippy test ## Run all checks (check + clippy + test)
