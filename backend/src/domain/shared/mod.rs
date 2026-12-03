//! コンテキスト横断の共有カーネル（ID・列挙型マクロ・ページング・リポジトリエラー・イベントディスパッチャ）。

pub mod event_dispatcher;
pub mod macros;
pub mod pagination;
pub mod repository;

pub use event_dispatcher::EventDispatcher;
pub use pagination::{Page, Paginated};
pub use repository::RepositoryError;
