/// メールアドレスの最大長（RFC 5321 の実質上限）
pub const EMAIL_MAX_CHARS: usize = 254;

/// メールアドレス（値オブジェクト）。ASCII の大文字を小文字にそろえて保持する。
///
/// 大文字小文字違いの重複登録を防ぎ、ログインでも同じ値で照合する。
/// DB 側の照合に使う SQLite の `lower()` も ASCII のみを変換するため、範囲をそろえて ASCII に限る。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidEmail;

impl Email {
    pub fn parse(value: &str) -> Result<Self, InvalidEmail> {
        if Self::is_valid(value) {
            Ok(Self(value.to_ascii_lowercase()))
        } else {
            Err(InvalidEmail)
        }
    }

    /// 永続化済みの値から復元する（検証済みの値として扱う）。
    pub fn from_trusted(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `local@domain.tld` の最小限の形式検査（空白なし・`@` は 1 つ・ドメインにドット）。
    pub fn is_valid(value: &str) -> bool {
        let Some((local, domain)) = value.split_once('@') else {
            return false;
        };
        value.chars().count() <= EMAIL_MAX_CHARS
            && !local.is_empty()
            && !domain.is_empty()
            && !domain.contains('@')
            && !value.chars().any(char::is_whitespace)
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    }
}
