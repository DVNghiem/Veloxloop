use super::super::state::global_runtime;
use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::Barrier as TokioBarrier;

#[pyclass]
pub struct Barrier {
    inner: Arc<TokioBarrier>,
}

#[pymethods]
impl Barrier {
    #[new]
    fn new(parties: usize) -> PyResult<Self> {
        if parties == 0 {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "barrier parties must be positive",
            ));
        }
        Ok(Self {
            inner: Arc::new(TokioBarrier::new(parties)),
        })
    }

    fn wait(&self, py: Python<'_>) -> PyResult<bool> {
        let barrier = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        Ok(py.detach(|| {
            runtime
                .runtime
                .block_on(async move { barrier.wait().await.is_leader() })
        }))
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Barrier>()?;
    Ok(())
}
