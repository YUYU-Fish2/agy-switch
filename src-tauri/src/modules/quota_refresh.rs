//! Coalesce concurrent explicit requests for the current CLI session.
use futures::{
    future::{BoxFuture, Shared},
    FutureExt,
};
use std::{future::Future, sync::Mutex};

type SharedRefresh<T> = Shared<BoxFuture<'static, Result<T, String>>>;

struct Flight<T> {
    generation: u64,
    pending: Option<(u64, SharedRefresh<T>)>,
}
pub(crate) struct SingleFlight<T> {
    state: Mutex<Flight<T>>,
}
impl<T> SingleFlight<T> {
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(Flight {
                generation: 0,
                pending: None,
            }),
        }
    }
}
impl<T: Clone + Send + Sync + 'static> SingleFlight<T> {
    /// Concurrent requests share an in-flight batch, including failures.
    pub async fn run<F, Fut>(&self, action: F) -> Result<T, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, String>> + Send + 'static,
    {
        let (generation, pending) = {
            let mut state = self
                .state
                .lock()
                .map_err(|_| "quota_refresh_lock_unavailable")?;
            if let Some((generation, pending)) = &state.pending {
                (*generation, pending.clone())
            } else {
                state.generation += 1;
                let pending = action().boxed().shared();
                let generation = state.generation;
                state.pending = Some((generation, pending.clone()));
                (generation, pending)
            }
        };
        let result = pending.await;
        if let Ok(mut state) = self.state.lock() {
            if state
                .pending
                .as_ref()
                .is_some_and(|(current, _)| *current == generation)
            {
                state.pending = None;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    #[tokio::test]
    async fn manual_refresh_joins_an_existing_query_and_errors_can_retry() {
        let gate = SingleFlight::<usize>::new();
        let calls = Arc::new(AtomicUsize::new(0));
        let (send, receive) = tokio::sync::oneshot::channel();
        let first_calls = calls.clone();
        let automatic = gate.run(|| async move {
            first_calls.fetch_add(1, Ordering::SeqCst);
            receive.await.unwrap();
            Ok(5)
        });
        tokio::pin!(automatic);
        assert!(futures::poll!(&mut automatic).is_pending());
        let manual = gate.run(|| async { panic!("must join existing batch") });
        tokio::pin!(manual);
        assert!(futures::poll!(&mut manual).is_pending());
        send.send(()).unwrap();
        assert_eq!(automatic.await, Ok(5));
        assert_eq!(manual.await, Ok(5));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            gate.run(|| async { Err("synthetic failure".into()) }).await,
            Err("synthetic failure".into())
        );
        assert_eq!(gate.run(|| async { Ok(4) }).await, Ok(4));
    }
}
