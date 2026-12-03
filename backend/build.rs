//! `sqlx::migrate!` は stable の Rust ではマイグレーションの追加を検知しないため、
//! ディレクトリの変更で再ビルドさせる（`sqlx migrate build-script` 相当）。
fn main() {
    println!("cargo:rerun-if-changed=database/migrations");
}
