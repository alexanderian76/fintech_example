use sqlx::{sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous}, SqlitePool};
use std::{str::FromStr, time::Duration};

pub async fn init_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let opts = SqliteConnectOptions::from_str(database_url)?
        // WAL — параллельные чтения не блокируют писателя
        .journal_mode(SqliteJournalMode::Wal)
        // NORMAL — достаточный компромисс durable/speed для финтеха с WAL
        .synchronous(SqliteSynchronous::Normal)
        // Если БД занята — ждём, а не падаем
        .busy_timeout(Duration::from_secs(5))
        .create_if_missing(true);

    // SQLite: один писатель за раз. Держим пул небольшим,
    // чтобы не создавать лишнюю конкуренцию за lock.
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(opts)
        .await?;

    sqlx::query("PRAGMA foreign_keys = ON").execute(&pool).await?;

    migrate(&pool).await?;
    Ok(pool)
}

async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // В продакшене — sqlx::migrate!("./migrations"), здесь inline для наглядности.
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
            id         TEXT PRIMARY KEY,
            -- Деньги храним как Decimal-строку: точность без ошибок округления.
            -- Альтернатива — INTEGER в минорных единицах (центы).
            balance    TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            CHECK (balance >= '0')
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS transactions (
            id              TEXT PRIMARY KEY,
            from_account    TEXT NOT NULL REFERENCES accounts(id),
            to_account      TEXT NOT NULL REFERENCES accounts(id),
            amount          TEXT NOT NULL,
            status          TEXT NOT NULL,          -- completed | rejected
            idempotency_key TEXT UNIQUE,            -- уникальность = идемпотентность на уровне БД
            created_at      TEXT NOT NULL DEFAULT (datetime('now')),
            CHECK (amount > '0')
        );
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query("CREATE INDEX IF NOT EXISTS idx_tx_from ON transactions(from_account, created_at);")
        .execute(pool)
        .await?;
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_tx_to ON transactions(to_account, created_at);")
        .execute(pool)
        .await?;

    Ok(())
}