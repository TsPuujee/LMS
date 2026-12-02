# Library Management System - Laravel Rust helpers
# Run `make` or `make help` to list the targets.

SHELL := /bin/bash
.DEFAULT_GOAL := help

# rustup installs cargo in ~/.cargo/bin; find it even when the shell profile
# doesn't add it to PATH (npm run dev runs `cargo` too, so export it).
export PATH := $(HOME)/.cargo/bin:$(PATH)
CARGO := $(or $(shell command -v cargo 2>/dev/null),$(wildcard $(HOME)/.cargo/bin/cargo),cargo)

DB       := docker compose -f compose.yml
PROD     := docker compose -f compose.prod.yml --env-file .env.production
PROD_ENV := .env.production
APP      = $(CARGO) run --quiet --

cmd ?=

.PHONY: help
help: ## Энэ тусламжийг харуулна
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z0-9_-]+:.*?## / {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2} /^## / {printf "\n\033[1m%s\033[0m\n", substr($$0, 4)}' $(MAKEFILE_LIST)

## ---- Анх удаа (dev) -------------------------------------------------------

.PHONY: tools
tools:
	@test -x "$(CARGO)" || command -v $(CARGO) >/dev/null || { echo "Rust суугаагүй байна: https://rustup.rs"; exit 1; }
	@command -v npm >/dev/null || { echo "Node.js суугаагүй байна: https://nodejs.org"; exit 1; }

.PHONY: init
init: tools ## Dev орчныг анх удаа бэлдэнэ: Postgres, npm install, key, migrate+seed
	@test -f .env || cp .env.example .env
	$(DB) up -d --wait
	npm install
	@grep -q '^APP_KEY=base64' .env || { \
		KEY="$$($(APP) key:generate --show | tail -1)"; \
		sed "s|^APP_KEY=.*|APP_KEY=$$KEY|" .env > .env.tmp && mv .env.tmp .env; \
		echo "APP_KEY үүслээ."; }
	$(APP) migrate --force
	$(APP) db:seed --force
	@echo ""
	@echo "Бэлэн: make dev  ->  http://localhost:8000  (admin@lms.local / password)"

## ---- Dev ---------------------------------------------------------------------

.PHONY: dev
dev: tools ## App (cargo, автоматаар дахин эхэлнэ) + Vite-ийг асаана
	$(DB) up -d --wait
	npm run dev

.PHONY: db-up
db-up: ## Dev Postgres-ийг асаана
	$(DB) up -d --wait

.PHONY: db-down
db-down: ## Dev Postgres-ийг зогсооно (өгөгдөл хадгалагдана)
	$(DB) down

.PHONY: db-destroy
db-destroy: ## Dev Postgres + volume-ийг бүрэн устгана
	@read -p "Dev өгөгдлийн санг бүрэн устгах уу? [y/N] " ans && [ "$$ans" = y ]
	$(DB) down -v

.PHONY: app
app: ## App команд:  make app cmd="route:list"
	$(APP) $(cmd)

.PHONY: migrate
migrate: ## Шинэ migration-уудыг ажиллуулна
	$(APP) migrate

.PHONY: fresh
fresh: ## DB-г цэвэрлээд migrate + demo өгөгдөл (dev only)
	$(APP) migrate:fresh --seed

.PHONY: librarian
librarian: ## Номын санч нэмэх / нууц үг шинэчлэх
	$(APP) library:librarian

.PHONY: test
test: ## Rust тестүүд (Postgres хэрэгтэй)
	$(DB) up -d --wait
	$(CARGO) test $(cmd)

.PHONY: lint
lint: ## Rust + JS/Vue форматыг засна
	$(CARGO) fmt
	$(CARGO) clippy --all-targets --fix --allow-dirty --allow-staged
	npm run check:fix

.PHONY: check
check: ## Lint + type check + тест (CI-тэй адил)
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings
	npm run types:check
	npm run check
	$(MAKE) test

.PHONY: build-assets
build-assets: ## Front-end-ийг production горимоор build хийнэ (public/build)
	npm run build

## ---- Production ----------------------------------------------------------------

.PHONY: prod-env
prod-env:
	@test -f $(PROD_ENV) || { echo "$(PROD_ENV) байхгүй. Эхлээд: cp .env.production.example $(PROD_ENV)"; exit 1; }

.PHONY: prod-key
prod-key: prod-env ## .env.production-д APP_KEY үүсгэнэ (хоосон бол)
	@if grep -q '^APP_KEY=base64' $(PROD_ENV); then \
		echo "APP_KEY аль хэдийн тохируулагдсан байна."; \
	else \
		KEY="base64:$$(openssl rand -base64 32)"; \
		sed "s|^APP_KEY=.*|APP_KEY=$$KEY|" $(PROD_ENV) > $(PROD_ENV).tmp && mv $(PROD_ENV).tmp $(PROD_ENV); \
		echo "APP_KEY үүслээ."; \
	fi

.PHONY: prod-build
prod-build: prod-env ## Prod image-ийг build хийнэ
	$(PROD) build --pull

.PHONY: prod-up
prod-up: prod-env ## Prod стекийг асаана
	$(PROD) up -d --remove-orphans

.PHONY: prod-migrate
prod-migrate: prod-env ## Prod DB дээр migration ажиллуулна
	$(PROD) run --rm app /app/lms migrate --force

.PHONY: prod-seed
prod-seed: prod-env ## Анхны номын санч + үндсэн ангиллуудыг үүсгэнэ (нэг удаа)
	$(PROD) run --rm app /app/lms db:seed production --force

.PHONY: prod-deploy
prod-deploy: prod-env ## build -> migrate -> up (git pull-ийн дараа энэ нэг команд)
	$(PROD) build --pull
	$(PROD) up -d postgres --wait
	$(PROD) run --rm app /app/lms migrate --force
	$(PROD) up -d --remove-orphans --wait
	$(PROD) ps

.PHONY: prod-down
prod-down: prod-env ## Prod контейнеруудыг зогсоож устгана (volume хадгалагдана)
	$(PROD) down

.PHONY: prod-restart
prod-restart: prod-env ## Prod app-ийг дахин асаана
	$(PROD) restart app

.PHONY: prod-ps
prod-ps: prod-env ## Prod контейнеруудын төлөв
	$(PROD) ps

.PHONY: prod-logs
prod-logs: prod-env ## Prod логийг дагаж харна
	$(PROD) logs -f --tail=200

.PHONY: prod-shell
prod-shell: prod-env ## Prod app контейнер руу sh-аар орно
	$(PROD) exec app sh

.PHONY: prod-app
prod-app: prod-env ## Prod дээр app команд:  make prod-app cmd="library:librarian"
	$(PROD) exec app /app/lms $(cmd)

.PHONY: prod-backup
prod-backup: prod-env ## Prod DB-ийн нөөц -> backups/lms-YYYYmmdd-HHMMSS.dump
	@mkdir -p backups
	@FILE=backups/lms-$$(date +%Y%m%d-%H%M%S).dump; \
	$(PROD) exec -T postgres sh -c 'exec pg_dump -Fc -U "$$POSTGRES_USER" "$$POSTGRES_DB"' > $$FILE \
		&& echo "Нөөц: $$FILE"

.PHONY: prod-restore
prod-restore: prod-env ## Нөөцөөс сэргээнэ:  make prod-restore file=backups/xxx.dump
	@test -n "$(file)" && test -f "$(file)" || { echo "file= заана уу"; exit 1; }
	@read -p "Prod DB-г $(file)-аас сэргээх үү? Одоогийн өгөгдөл дарагдана. [y/N] " ans && [ "$$ans" = y ]
	$(PROD) exec -T postgres sh -c 'exec pg_restore --clean --if-exists --no-owner -U "$$POSTGRES_USER" -d "$$POSTGRES_DB"' < $(file)
