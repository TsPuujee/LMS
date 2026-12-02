# Номын сангийн удирдлагын систем (LMS)

Номын санчид зориулсан вэб систем. Номыг ангиллаар бүртгэж, хувь тус бүрийг бүртгэлийн дугаартай хадгална. Уншигчдад ном зээлүүлж буцааж авна, одоо аль ном хэнд байгааг нэг дороос харна.

**Stack:** [Laravel Rust](https://laravel.com/rust/docs) 0.1 (beta, Axum + Tokio) · Inertia 3 + Vue 3 + TypeScript · Tailwind 4 (shadcn-vue) · PostgreSQL 18 · Docker

> Laravel Rust нь 2026-12-01-нд beta-гаар гарсан. 1.0 хүртэл API өөрчлөгдөж болно. Хувилбарыг `Cargo.lock` түгжиж байгаа.

## Боломжууд

| Хэсэг               | Юу хийдэг вэ                                                                                   |
| ------------------- | ---------------------------------------------------------------------------------------------- |
| Хянах самбар        | Номын тоо, зээлд байгаа, хугацаа хэтэрсэн, ойрын 3 хоногт буцаах зээлүүд                       |
| Ном                 | Нэр, зохиогч, ISBN, бүртгэлийн дугаараар хайх. Ангилал, байгаа эсэхээр шүүх                    |
| Хувь                | Нэг номын олон биет хувь (`INV-000001`). Төлөв: байгаа, зээлсэн, гэмтсэн, алдагдсан, хасагдсан |
| Ангилал             | Ангилал нэмэх, засах. Номтой ангиллыг устгахгүй                                                |
| Уншигч              | Үнэмлэхний дугаар (`M-00001`) автоматаар үүснэ. Идэвхгүй болгох боломжтой                      |
| Ном зээлүүлэх       | Уншигч, хувийг хайж сонгоно. Буцаах огноо анхдагчаар 14 хоног                                  |
| Хэнд ямар ном байна | Одоо зээлд байгаа бүх ном, хугацаа хэтэрсэн нь улаанаар. Эндээс буцааж авах, сунгах            |
| Зээлийн түүх        | Бүх зээл огноо, төлөвөөр шүүгдэнэ                                                              |

Зээлийн дүрэм:

- Нэг хувь нэг зэрэг зөвхөн нэг хүнд байна. Үүнийг өгөгдлийн сангийн partial unique index бас хамгаална.
- Идэвхгүй уншигч ном зээлэхгүй.
- Нэг уншигч зэрэг 5-аас олон ном зээлэхгүй.
- Хугацаа хэтэрсэн зээлийг сунгавал өнөөдрөөс эхэлж тоолно.
- Буцааж авахдаа хувийг «гэмтсэн» эсвэл «алдагдсан» гэж тэмдэглэж болно.

Дүрмийн тоонуудыг `.env` дотор өөрчилнө:

```dotenv
LIBRARY_LOAN_DAYS=14
LIBRARY_RENEW_DAYS=7
LIBRARY_MAX_ACTIVE_LOANS=5
LIBRARY_TIMEZONE=Asia/Ulaanbaatar
```

Laravel Rust бүх цагийг UTC-ээр хадгалдаг. «Өнөөдөр», буцаах огноо, хугацаа хэтэрсэн эсэхийг `LIBRARY_TIMEZONE`-оор тооцно.

Зөвхөн номын санч нэвтэрнэ. Өөрөө бүртгүүлэх боломжгүй. Уншигчид систем рүү нэвтрэхгүй, зөвхөн бүртгэл болж хадгалагдана.

Хоёр шатлалт баталгаажуулалт (2FA) одоогоор байхгүй. Laravel Rust-д бэлэн хэрэгсэл гараагүй тул PHP хувилбараас хасагдсан.

## Хөгжүүлэлт (dev)

Компьютер дээр хэрэгтэй зүйлс:

- [Rust](https://rustup.rs) 1.99+
- Node.js 24
- Docker (зөвхөн PostgreSQL-д)
- make

```bash
make init     # анх удаа: Postgres, npm install, APP_KEY, migrate + demo өгөгдөл
make dev      # app + Vite асаана; Rust код хадгалахад app дахин build хийгдэж асна
```

| Хаяг                  |                               |
| --------------------- | ----------------------------- |
| http://localhost:8000 | Систем                        |
| http://localhost:5173 | Vite dev server (HMR)         |
| `localhost:5432`      | PostgreSQL (`lms` / `secret`) |

Нэвтрэх: `admin@lms.local` / `password`

Анхны `cargo build` хэдэн минут болно. Дараагийн build-ууд хурдан.

### Түгээмэл командууд

```bash
make help                    # бүх командын жагсаалт
make fresh                   # DB-г цэвэрлээд demo өгөгдөл дахин үүсгэх
make test                    # Rust тестүүд (тест бүр тусдаа DB хуулбар дээр)
make check                   # fmt + clippy + type check + lint + тест (CI-тэй адил)
make lint                    # cargo fmt, clippy --fix, vp check --fix
make app cmd="route:list"    # app-ийн дурын команд (artisan-ийн оронд)
make db-down
```

[Laravel CLI](https://laravel.com/rust/docs/installation) суусан бол `laravel dev`, `laravel migrate`, `laravel route:list` зэргийг шууд ажиллуулж болно.

## Production

Сервер дээр Docker, make, git байхад хангалттай. Image-ийг сервер дээр build хийнэ.

### Анх удаа суулгах

```bash
git clone <repo-url> lms && cd lms
cp .env.production.example .env.production
# .env.production дотор APP_URL, DB_PASSWORD, ADMIN_* утгуудыг бөглөнө
make prod-key        # APP_KEY үүсгэнэ
make prod-deploy     # build -> migrate -> асаана
make prod-seed       # анхны номын санч + үндсэн ангиллууд (нэг удаа)
```

Систем `APP_PORT` (анхдагч 80) дээр HTTP-ээр ажиллана. HTTPS-ийг урд талын reverse proxy (Caddy, Traefik, nginx) хариуцна. `.env.production` дотор `APP_URL`-ийг `https://...` гэж бичиж, `TRUSTED_PROXIES`-д proxy-г заана.

Prod image нь нэг Rust binary (`/app/lms`) бөгөөд `public/` доторх статик файлуудыг өөрөө үйлчилдэг тул nginx контейнер хэрэггүй. Migration-ууд binary дотор compile хийгдсэн байдаг.

### Шинэчлэх

```bash
git pull
make prod-backup     # заавал биш, гэхдээ зөвлөмж
make prod-deploy
```

### Бусад

```bash
make prod-logs
make prod-ps
make prod-shell
make prod-app cmd="migrate:status"
make prod-backup                              # backups/lms-YYYYmmdd-HHMMSS.dump
make prod-restore file=backups/lms-....dump   # асуулт асууж баталгаажуулна
make prod-down                                # өгөгдөл (volume) устахгүй
```

### MySQL-ээс шилжих

PHP хувилбар MySQL ашигладаг байсан. Хуучин өгөгдлийг шилжүүлэх бол шинэ Postgres DB дээр `make prod-migrate` ажиллуулсны дараа `categories`, `books`, `book_copies`, `members`, `loans`, `users` хүснэгтүүдийг (жишээ нь [pgloader](https://pgloader.io)-оор) хуулна. MySQL-ийн `loans.open_copy_id` багана шаардлагагүй.

## Номын санч нэмэх

Бүртгүүлэх хуудас хаалттай тул шинэ номын санчийг командаар нэмнэ. Мөн мартсан нууц үгийг энэ командаар солино.

```bash
make librarian                                   # dev
make prod-app cmd="library:librarian"            # production
```

## Кодын бүтэц

```
src/
  app.rs                        тохиргоо: migration, auth, route, middleware
  config/library.rs             зээлийн дүрэм, цагийн бүс, анхны номын санч
  models/                       Book, BookCopy, Category, Member, Loan, User, CopyStatus
  services/loans.rs             зээл олгох / буцаах / сунгах (бүх дүрэм энд)
  http/handlers/                books, book_copies, categories, members, loans, lookups, ...
  http/resources/               Vue хуудсуудад очих JSON хэлбэрүүд
  http/middleware/              HandleInertiaRequests (хуваалцсан props)
  routes/web.rs                 бүх route
  console/library_librarian.rs  номын санч нэмэх команд
database/migrations/            PostgreSQL migration-ууд (Rust)
database/seeders/mod.rs         admin_user, categories, demo, production
resources/views/app.html        Inertia root view
resources/js/pages/             books/, categories/, members/, loans/, Dashboard.vue
resources/js/routes/index.ts    typed route helper-үүд (books.show(id), loans.renew(id), ...)
tests/                          HTTP болон LoanService тестүүд
Dockerfile                      node build -> rust build -> slim runtime
compose.yml / compose.prod.yml  dev Postgres / production стек
```

Шинэ route нэмбэл `src/routes/web.rs`-д бүртгээд, frontend-д ашиглах бол `resources/js/routes/index.ts`-д мөн нэмнэ.
