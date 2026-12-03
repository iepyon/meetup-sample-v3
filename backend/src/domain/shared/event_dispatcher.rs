use std::sync::RwLock;

type Listener<E> = Box<dyn Fn(&E) + Send + Sync>;

/// インメモリのドメインイベントディスパッチャ（Laravel の `Event::dispatch` / `Event::listen` 相当）。
///
/// コンテキスト間の副作用（通知など）をリスナーとして登録し、UseCase は発行だけを行う。
/// リスナーは同期的に登録順で呼ばれる。
pub struct EventDispatcher<E> {
    listeners: RwLock<Vec<Listener<E>>>,
}

impl<E> Default for EventDispatcher<E> {
    fn default() -> Self {
        Self {
            listeners: RwLock::new(Vec::new()),
        }
    }
}

impl<E> EventDispatcher<E> {
    pub fn listen(&self, listener: impl Fn(&E) + Send + Sync + 'static) {
        if let Ok(mut listeners) = self.listeners.write() {
            listeners.push(Box::new(listener));
        }
    }

    pub fn dispatch(&self, event: &E) {
        if let Ok(listeners) = self.listeners.read() {
            for listener in listeners.iter() {
                listener(event);
            }
        }
    }
}
