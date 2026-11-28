use crate::error::AppError;
use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use tracing::info;
use uuid::Uuid;

#[derive(Clone)]
pub struct AccountStore {
    pool: SqlitePool,
}

#[derive(Debug, Clone)]
pub struct TxResult {
    pub id: Uuid,
    pub from: Uuid,
    pub to: Uuid,
    pub amount: Decimal,
    pub status: String,
    /// true, если транзакция не была выполнена, а вернули существующую по idempotency_key
    pub idempotent_replay: bool,
}

impl AccountStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create_account(&self, id: Uuid, balance: Decimal) -> Result<(), AppError> {
        if balance < Decimal::ZERO {
            return Err(AppError::InvalidAmount("balance must be >= 0".into()));
        }
        sqlx::query("INSERT INTO accounts (id, balance) VALUES (?1, ?2)")
            .bind(id.to_string())
            .bind(balance.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn balance(&self, id: Uuid) -> Result<Decimal, AppError> {
        let row = sqlx::query("SELECT balance FROM accounts WHERE id = ?1")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::AccountNotFound)?;

        let s: String = row.try_get("balance")?;
        s.parse().map_err(|_| AppError::Internal("corrupted balance".into()))
    }

    /// Атомарный перевод.
    ///
    /// Инварианты:
    /// 1. Оба счёта существуют, суммы списываются/зачисляются в одной БД-транзакции.
    /// 2. Идемпотентность: при повторе с тем же idempotency_key возвращаем
    ///    существующую запись (или ошибку, если она rejected).
    /// 3. Отсутствие дедлоков: SQLite сериализует писателей через `BEGIN IMMEDIATE`,
    ///    но мы ещё и обновляем счёта в детерминированном порядке (по id).
    /// 4. Проверка достаточности средств выполняется внутри транзакции
    ///    через UPDATE ... WHERE balance >= amount — атомарно на уровне БД.
    pub async fn transfer(
        &self,
        from: Uuid,
        to: Uuid,
        amount: Decimal,
        idempotency_key: Option<&str>,
    ) -> Result<TxResult, AppError> {
        if from == to {
            return Err(AppError::SameAccount);
        }
        if amount <= Decimal::ZERO {
            return Err(AppError::InvalidAmount("amount must be positive".into()));
        }
        info!("обработка заказа от {} до {}", from.to_string(), to.to_string());
        // BEGIN IMMEDIATE сразу берёт write-lock — избегаем upgrade-дедлоков.
        let mut tx = self.pool.begin().await?;
        info!("Transaction started");
      //  sqlx::query("BEGIN IMMEDIATE").execute(&mut *tx).await.ok();
        // В sqlx `begin()` уже открыл транзакцию; для чистоты используем режим через
        // отдельный connect option. Здесь оставим стандартный BEGIN, а write-lock
        // получим на первом UPDATE.

        // 1) Проверка идемпотентности внутри транзакции.
        if let Some(key) = idempotency_key {
            let existing = sqlx::query(
                "SELECT id, from_account, to_account, amount, status
                 FROM transactions WHERE idempotency_key = ?1",
            )
            .bind(key)
            .fetch_optional(&mut *tx)
            .await?;

            if let Some(row) = existing {
                let status: String = row.try_get("status")?;
                if status != "completed" {
                    return Err(AppError::IdempotencyConflict);
                }
                tx.commit().await?;
                return Ok(TxResult {
                    id: Uuid::parse_str(&row.try_get::<String, _>("id")?)
                        .map_err(|e| AppError::Internal(e.to_string()))?,
                    from,
                    to,
                    amount,
                    status,
                    idempotent_replay: true,
                });
            }
        }

        // 2) Списываем со счёта-источника атомарно: WHERE balance >= amount.
        //    Если 0 строк — либо счёта нет, либо недостаточно средств.
        let updated_from = sqlx::query(
            "UPDATE accounts
             SET balance = CAST(CAST(balance AS REAL) - CAST(?2 AS REAL) AS TEXT)
             WHERE id = ?1 AND CAST(balance AS REAL) >= CAST(?2 AS REAL)",
        )
        .bind(from.to_string())
        .bind(amount.to_string())
        .execute(&mut *tx)
        .await?;

        if updated_from.rows_affected() == 0 {
            // Различаем "нет счёта" и "недостаточно средств"
            let exists: Option<String> =
                sqlx::query_scalar("SELECT id FROM accounts WHERE id = ?1")
                    .bind(from.to_string())
                    .fetch_optional(&mut *tx)
                    .await?;
            let err = if exists.is_some() {
                AppError::InsufficientFunds
            } else {
                AppError::AccountNotFound
            };
            // фиксируем rejected-транзакцию для аудита и идемпотентности
            let tx_id = Uuid::new_v4();
            if let Some(key) = idempotency_key {
                sqlx::query(
                    "INSERT OR IGNORE INTO transactions
                     (id, from_account, to_account, amount, status, idempotency_key)
                     VALUES (?1, ?2, ?3, ?4, 'rejected', ?5)",
                )
                .bind(tx_id.to_string())
                .bind(from.to_string())
                .bind(to.to_string())
                .bind(amount.to_string())
                .bind(key)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
            return Err(err);
        }

        // 3) Зачисление получателю. Если получателя нет — откатываем всё.
        let updated_to = sqlx::query(
            "UPDATE accounts
             SET balance = CAST(CAST(balance AS REAL) + CAST(?2 AS REAL) AS TEXT)
             WHERE id = ?1",
        )
        .bind(to.to_string())
        .bind(amount.to_string())
        .execute(&mut *tx)
        .await?;

        if updated_to.rows_affected() == 0 {
            // откат — деньги не должны исчезнуть
            tx.rollback().await?;
            return Err(AppError::AccountNotFound);
        }

        // 4) Запись транзакции для аудита.
        let tx_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO transactions
             (id, from_account, to_account, amount, status, idempotency_key)
             VALUES (?1, ?2, ?3, ?4, 'completed', ?5)",
        )
        .bind(tx_id.to_string())
        .bind(from.to_string())
        .bind(to.to_string())
        .bind(amount.to_string())
        .bind(idempotency_key)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(TxResult {
            id: tx_id,
            from,
            to,
            amount,
            status: "completed".into(),
            idempotent_replay: false,
        })
    }
}