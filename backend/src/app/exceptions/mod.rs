//! 例外ハンドラ（エラー → HTTP レスポンス）

mod api_error;
mod handler;

pub use api_error::{ApiError, ApiResult};
