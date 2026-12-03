//! 設定（環境変数の読み取り）
use std::collections::HashMap;

use meetup_backend::config::Config;
use meetup_test_macros::describe;

fn config(pairs: &[(&str, &str)]) -> Result<Config, String> {
    let env: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    Config::from_lookup(|key| env.get(key).cloned())
}

const SECRET: (&str, &str) = ("JWT_SECRET", "0123456789abcdef0123456789abcdef");

describe!("設定", {
    test!("JWT_SECRET がなければ起動を拒否する", {
        assert!(config(&[]).is_err());
        assert!(config(&[("JWT_SECRET", "short")]).is_err());
    });

    test!("省略した値は既定値になる", {
        let config = config(&[SECRET]).unwrap();
        assert_eq!(config.app.port, 3000);
        assert_eq!(config.app.frontend_dist, None);
        assert!(config.app.throttle.enabled);
        assert!(!config.app.throttle.trust_proxy);
        assert_eq!(config.database.url, "file:./dev.db");
    });

    test!("環境変数で上書きできる", {
        let config = config(&[
            SECRET,
            ("PORT", "8080"),
            ("FRONTEND_DIST", "frontend/dist"),
            ("RATE_LIMIT_DISABLED", "true"),
            ("TRUST_PROXY", "true"),
            ("DATABASE_URL", "sqlite::memory:"),
        ])
        .unwrap();
        assert_eq!(config.app.port, 8080);
        assert_eq!(config.app.frontend_dist.as_deref(), Some("frontend/dist"));
        assert!(!config.app.throttle.enabled);
        assert!(config.app.throttle.trust_proxy);
        assert_eq!(config.database.url, "sqlite::memory:");
    });

    test!("署名鍵はデバッグ出力に含めない", {
        let config = config(&[SECRET]).unwrap();
        assert!(!format!("{config:?}").contains(SECRET.1));
    });
});
