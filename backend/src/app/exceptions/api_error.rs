use ferro::HttpResponse;
use http::StatusCode;
use serde_json::json;

/// API エラー。`{ "code": "...", "message": "..." }` 形式の HTTP レスポンスに変換される。
///
/// controller・FormRequest・Policy が `?` で返し、ドメイン / ユースケースのエラーは
/// `handler.rs` の `From` 実装でここに変換する（Laravel の例外ハンドラの `render` 相当）。
/// ferro のハンドラは `Result<HttpResponse, HttpResponse>` を返すため、`From<ApiError> for HttpResponse`
/// で `?` がそのまま使える。ferro 自身のエラー（`{ "message" }` 形式・詳細を含み得る）は外に出さない。
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", message)
    }

    pub fn invalid_json() -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "INVALID_JSON",
            "Request body is not valid JSON",
        )
    }

    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Authentication required",
        )
    }

    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "この操作を行う権限がありません",
        )
    }

    /// 形の壊れたリクエスト（クエリ・パスのデコード失敗）
    pub fn bad_request() -> Self {
        Self::new(StatusCode::BAD_REQUEST, "BAD_REQUEST", "Bad request")
    }

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "NOT_FOUND", "Resource not found")
    }

    /// 内部エラー。詳細はレスポンスに含めず、種別だけをログに残す。
    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            "Internal server error",
        )
    }
}

impl ApiError {
    pub fn into_response(self) -> HttpResponse {
        HttpResponse::json(json!({ "code": self.code, "message": self.message }))
            .status(self.status.as_u16())
    }
}

impl From<ApiError> for HttpResponse {
    fn from(error: ApiError) -> Self {
        error.into_response()
    }
}
