//! SQLite 接続とマイグレーション（Laravel の `database/migrations` + `php artisan migrate` 相当）

use std::str::FromStr;

use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

/// `backend/database/migrations/*.sql` をビルド時に埋め込む。起動時に未適用のものだけを適用する。
static MIGRATOR: Migrator = sqlx::migrate!("./database/migrations");

/// `file:./dev.db` / `sqlite:...` / 素のパス / `:memory:` を接続し、マイグレーションを適用して返す。
pub async fn connect(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let in_memory = database_url.contains(":memory:");
    let options = SqliteConnectOptions::from_str(&normalize_url(database_url))?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        // インメモリ DB は接続ごとに別 DB になるため 1 接続に固定する
        .max_connections(if in_memory { 1 } else { 5 })
        // 接続が再作成されるとインメモリ DB が消えるため、寿命による再作成を無効化する
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_with(options)
        .await?;
    migrate(&pool).await?;
    Ok(pool)
}

/// 未適用のマイグレーションを適用する。
pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    MIGRATOR.run(pool).await.map_err(sqlx::Error::from)
}

fn normalize_url(database_url: &str) -> String {
    if let Some(path) = database_url.strip_prefix("file:") {
        format!("sqlite://{path}")
    } else if database_url.starts_with("sqlite:") {
        database_url.to_string()
    } else {
        format!("sqlite://{database_url}")
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_url;
    use meetup_test_macros::describe;

    describe!("データベース接続", {
        test!(
            "DATABASE_URL の各形式を sqlx の URL にそろえる",
            {
                assert_eq!(normalize_url("file:./dev.db"), "sqlite://./dev.db");
                assert_eq!(normalize_url("sqlite::memory:"), "sqlite::memory:");
                assert_eq!(normalize_url("data/app.db"), "sqlite://data/app.db");
            }
        );
    });
}
