//! サーバの起動（Laravel の `php artisan serve` 相当）

use std::net::SocketAddr;

use meetup_backend::config::Config;
use meetup_backend::infrastructure::database;
use meetup_backend::{AppState, Application};

/// 起動時の失敗は理由だけを表示して終了する（fail-fast）
fn exit_with(message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    std::process::exit(1);
}

#[tokio::main]
async fn main() {
    // 必須の設定（JWT_SECRET など）は起動時に検証する。既定値へのフォールバックは認証バイパスになるため置かない
    let config = Config::from_env().unwrap_or_else(|message| exit_with(message));

    let pool = database::connect(&config.database.url)
        .await
        .unwrap_or_else(|_| exit_with("データベースに接続できませんでした"));

    let kernel = Application::configure(AppState::new(pool, config.auth.jwt_secret))
        .with_throttle(config.app.throttle)
        .with_frontend(config.app.frontend_dist)
        .create();

    let port = config.app.port;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|_| exit_with(format!("ポート {port} をバインドできませんでした")));
    println!("Server running on http://localhost:{port}");
    kernel.serve(listener, shutdown_signal()).await;
}

/// Ctrl+C / SIGTERM で新しい接続の受け付けをやめる
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}
