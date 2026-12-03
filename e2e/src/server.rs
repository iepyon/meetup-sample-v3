//! テスト対象のサーバ。backend を同一プロセスで起動し、ビルド済み SPA を同一オリジンで配信する。
//!
//! テストごとにインメモリ SQLite と空きポート（127.0.0.1:0）を使うため、
//! `d dev` の 3000 / 5173 番や他のテストとは衝突しない。

use std::path::PathBuf;

use meetup_backend::config::ThrottleConfig;
use meetup_backend::infrastructure::database;
use meetup_backend::{AppState, Application};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

/// E2E 専用の固定 JWT シークレット（32 バイト以上。本番では使わない）
const JWT_SECRET: &str = "e2e-only-fixed-value-not-for-production-0123";

/// `trunk build --dist` の出力先。`E2E_FRONTEND_DIST` で上書きできる
pub fn frontend_dist() -> PathBuf {
    std::env::var_os("E2E_FRONTEND_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/e2e-dist"))
}

pub struct TestServer {
    pub base_url: String,
    /// drop で HTTP カーネルが新しい接続の受け付けをやめる
    _shutdown: oneshot::Sender<()>,
}

impl TestServer {
    pub async fn spawn() -> Self {
        let dist = frontend_dist();
        assert!(
            dist.join("index.html").is_file(),
            "{} に SPA がありません。先に frontend で `trunk build --dist ../target/e2e-dist` を実行してください（`d e2e` は自動で行う）",
            dist.display()
        );
        let pool = database::connect("sqlite::memory:")
            .await
            .expect("インメモリ SQLite に接続できること");
        let kernel = Application::configure(AppState::new(pool, JWT_SECRET))
            .with_throttle(ThrottleConfig::disabled())
            .with_frontend(Some(dist.to_string_lossy().into_owned()))
            .create();
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("空きポートをバインドできること");
        let addr = listener
            .local_addr()
            .expect("バインド先アドレスを取得できること");
        let (shutdown, stopped) = oneshot::channel::<()>();
        tokio::spawn(kernel.serve(listener, async {
            let _ = stopped.await;
        }));
        Self {
            base_url: format!("http://{addr}"),
            _shutdown: shutdown,
        }
    }
}
