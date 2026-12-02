use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan};

use crate::config::Library;
use crate::models::{Book, BookCopy, Category, CopyStatus, Member, User};
use crate::services;

/// Seed a development database: the first librarian, the default
/// categories, and demo books, members and loans.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin_user().await?;
    categories().await?;

    if laravel::config().app.env.is_local() {
        demo().await?;
    }

    Ok(())
}

/// What a fresh production database needs: the first librarian and the
/// default categories. Safe to run more than once.
#[seeder]
pub async fn production() -> laravel::Result<()> {
    admin_user().await?;
    categories().await?;

    Ok(())
}

/// The first librarian, from `ADMIN_NAME`, `ADMIN_EMAIL` and `ADMIN_PASSWORD`.
#[seeder]
pub async fn admin_user() -> laravel::Result<()> {
    let library = Library::get();
    let email = library.admin_email.to_lowercase();

    User::first_or_create(
        User::email.eq(&email),
        create!(User {
            name: library.admin_name.as_str(),
            password: library.admin_password.as_str(),
            email_verified_at: laravel::now(),
            ..
        }),
    )
    .await?;

    Ok(())
}

pub const CATEGORIES: [(&str, &str); 10] = [
    ("Уран зохиол", "Роман, өгүүллэг, яруу найраг, жүжиг"),
    ("Түүх", "Монголын болон дэлхийн түүх, намтар"),
    ("Шинжлэх ухаан", "Байгалийн ухаан, математик, физик, биологи"),
    ("Мэдээллийн технологи", "Програмчлал, компьютер, сүлжээ"),
    ("Эдийн засаг, бизнес", "Санхүү, менежмент, маркетинг"),
    ("Сэтгэл зүй, өөрийгөө хөгжүүлэх", "Сэтгэл зүй, зуршил, амжилт"),
    ("Хүүхдийн ном", "Үлгэр, зурагт ном, хүүхдийн уран зохиол"),
    ("Сурах бичиг", "Ерөнхий боловсролын болон их сургуулийн сурах бичиг"),
    ("Лавлах ном", "Толь бичиг, нэвтэрхий толь, атлас"),
    ("Урлаг, соёл", "Уран зураг, хөгжим, кино, ёс заншил"),
];

#[seeder]
pub async fn categories() -> laravel::Result<()> {
    for (name, description) in CATEGORIES {
        Category::first_or_create(Category::name.eq(name), create!(Category { description, .. })).await?;
    }

    Ok(())
}

const BOOKS: [(&str, &str, &str, Option<i32>, i64); 20] = [
    ("Тунгалаг Тамир", "Ч. Лодойдамба", "Уран зохиол", Some(1962), 3),
    ("Учиртай гурван толгой", "Д. Нацагдорж", "Уран зохиол", Some(1934), 2),
    (
        "Бяцхан ханхүү",
        "Антуан де Сент-Экзюпери",
        "Хүүхдийн ном",
        Some(1943),
        3,
    ),
    (
        "Гэмт хэрэг ба шийтгэл",
        "Фёдор Достоевский",
        "Уран зохиол",
        Some(1866),
        2,
    ),
    (
        "Өвгөн загасчин ба тэнгис",
        "Эрнест Хемингуэй",
        "Уран зохиол",
        Some(1952),
        2,
    ),
    ("Алхимич", "Пауло Коэльо", "Уран зохиол", Some(1988), 3),
    (
        "Зуун жилийн ганцаардал",
        "Габриэль Гарсиа Маркес",
        "Уран зохиол",
        Some(1967),
        1,
    ),
    ("1984", "Жорж Оруэлл", "Уран зохиол", Some(1949), 2),
    ("Дайн ба энх", "Лев Толстой", "Уран зохиол", Some(1869), 1),
    (
        "Шерлок Холмсын адал явдал",
        "Артур Конан Дойл",
        "Уран зохиол",
        Some(1892),
        2,
    ),
    (
        "Гарри Поттер ба шидийн чулуу",
        "Ж. К. Роулинг",
        "Хүүхдийн ном",
        Some(1997),
        3,
    ),
    ("Монголын нууц товчоо", "Зохиогч тодорхойгүй", "Түүх", None, 3),
    (
        "Чингис хаан ба орчин үеийн ертөнц",
        "Жек Уэзерфорд",
        "Түүх",
        Some(2004),
        2,
    ),
    (
        "Sapiens: Хүн төрөлхтний товч түүх",
        "Юваль Ноа Харари",
        "Түүх",
        Some(2011),
        2,
    ),
    (
        "Баян аав, ядуу аав",
        "Роберт Кийосаки",
        "Эдийн засаг, бизнес",
        Some(1997),
        2,
    ),
    (
        "Атомын дадал",
        "Жеймс Клир",
        "Сэтгэл зүй, өөрийгөө хөгжүүлэх",
        Some(2018),
        3,
    ),
    (
        "Сэтгэхүйн хурдан ба удаан",
        "Даниел Канеман",
        "Сэтгэл зүй, өөрийгөө хөгжүүлэх",
        Some(2011),
        1,
    ),
    ("Цэвэр код", "Роберт С. Мартин", "Мэдээллийн технологи", Some(2008), 2),
    ("Цагийн товч түүх", "Стивен Хокинг", "Шинжлэх ухаан", Some(1988), 1),
    ("Зүйлийн үүсэл", "Чарльз Дарвин", "Шинжлэх ухаан", Some(1859), 1),
];

const GIVEN_NAMES: [&str; 20] = [
    "Батболд",
    "Сарангэрэл",
    "Төмөрбаатар",
    "Номин",
    "Ганбаатар",
    "Оюунчимэг",
    "Энхжаргал",
    "Мөнхбат",
    "Анударь",
    "Билгүүн",
    "Хулан",
    "Тэмүүлэн",
    "Солонго",
    "Эрдэнэбат",
    "Номуун",
    "Ариунаа",
    "Дөлгөөн",
    "Цэцэгмаа",
    "Бат-Эрдэнэ",
    "Уянга",
];

const INITIALS: [&str; 12] = ["Б", "Д", "Г", "Ц", "Н", "О", "Э", "Т", "С", "Ж", "А", "М"];

/// Demo books, members and loans for local development.
#[seeder]
pub async fn demo() -> laravel::Result<()> {
    categories().await?;

    let library = Library::get();
    let today = library.today()?;

    for (index, (title, author, category, year, copies)) in BOOKS.into_iter().enumerate() {
        if Book::query()
            .filter(Book::title.eq(title) & Book::author.eq(author))
            .exists()
            .await?
        {
            continue;
        }

        let category = Category::first_where(Category::name.eq(category))
            .await?
            .ok_or_else(|| laravel::Error::msg("missing category"))?;
        let shelf = format!("{}-{}", category.name.chars().next().unwrap_or('A'), index % 20 + 1);

        let book = create!(Book {
            category: &category,
            title,
            author,
            published_year: year,
            language: "Монгол",
        })
        .await?;

        for _ in 0..copies {
            let mut copy = create!(BookCopy {
                book: &book,
                status: CopyStatus::Available,
                shelf: shelf.as_str(),
                acquired_at: today,
            })
            .await?;
            copy.number_if_missing().await?;
        }
    }

    if Member::query().exists().await? {
        // The demo loans were already created.
        return Ok(());
    }

    let mut members = Vec::new();

    for (index, name) in GIVEN_NAMES.into_iter().enumerate() {
        let mut member = create!(Member {
            name: format!("{}. {name}", INITIALS[index % INITIALS.len()]),
            phone: format!("9{:07}", 1_100_000 + index * 37_919),
            is_active: index + 1 < GIVEN_NAMES.len(),
        })
        .await?;
        member.number_if_missing().await?;
        members.push(member);
    }

    let librarian = User::query().order_by(User::id).first().await?;
    let available = BookCopy::query()
        .filter(BookCopy::status.eq(CopyStatus::Available))
        .order_by(BookCopy::id)
        .get()
        .await?;
    let active = members.len() - 1;

    // 15 open loans: a third overdue, a third due in the next few days.
    for (index, copy) in available.iter().take(15).enumerate() {
        let member = &members[index % active];
        let mut loan = services::loans::issue(&library, copy.id, member.id, None, librarian.as_ref(), None).await?;

        let days_ago: i64 = match index % 3 {
            0 => 18 + (index as i64 % 12),
            1 => 10 + (index as i64 % 4),
            _ => index as i64 % 6,
        };

        update!(loan {
            borrowed_at: laravel::now()
                .minus(days_ago.days())
                .minus((index as i64 % 8).hours())
                .timestamp(),
            due_at: today.minus(days_ago.days()).plus(library.loan_days.days()),
        })
        .await?;
    }

    // Returned loans for the history pages.
    for (index, copy) in available.iter().skip(15).take(12).enumerate() {
        let member = &members[(index + 5) % active];
        let loan = services::loans::issue(&library, copy.id, member.id, None, librarian.as_ref(), None).await?;
        let status = if index == 0 {
            CopyStatus::Damaged
        } else {
            CopyStatus::Available
        };
        let mut loan = services::loans::return_copy(loan.id, librarian.as_ref(), status, None).await?;

        let days_ago = 20 + (index as i64 * 7) % 70;
        let kept = 3 + index as i64 % 14;

        update!(loan {
            borrowed_at: laravel::now().minus(days_ago.days()).timestamp(),
            due_at: today.minus(days_ago.days()).plus(library.loan_days.days()),
            returned_at: laravel::now().minus((days_ago - kept).days()).timestamp(),
        })
        .await?;
    }

    Ok(())
}
