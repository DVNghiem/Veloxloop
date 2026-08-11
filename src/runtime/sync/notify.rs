use super::super::state::global_runtime;
use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::Notify as TokioNotify;

#[pyclass]
pub struct Notify {
    inner: Arc<TokioNotify>,
}

#[pymethods]
impl Notify {
    #[new]
    fn new() -> Self {
        Self {
            inner: Arc::new(TokioNotify::new()),
        }
    }

    fn wait(&self, py: Python<'_>) -> PyResult<()> {
        let notify = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        py.detach(|| {
            runtime.runtime.block_on(async move {
                notify.notified().await;
            });
        });
        Ok(())
    }

    fn notify_one(&self) {
        self.inner.notify_one();
    }

    fn notify_all(&self) {
        self.inner.notify_waiters();
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Notify>()?;
    Ok(())
}
