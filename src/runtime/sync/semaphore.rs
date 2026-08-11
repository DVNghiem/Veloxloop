use super::super::state::global_runtime;
use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore as TokioSemaphore};

#[pyclass]
pub struct Semaphore {
    inner: Arc<TokioSemaphore>,
}

#[pyclass]
pub struct SemaphorePermit {
    permit: Option<OwnedSemaphorePermit>,
}

#[pymethods]
impl Semaphore {
    #[new]
    fn new(permits: usize) -> PyResult<Self> {
        Ok(Self {
            inner: Arc::new(TokioSemaphore::new(permits)),
        })
    }

    fn acquire(&self, py: Python<'_>) -> PyResult<SemaphorePermit> {
        let semaphore = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        let permit = py.detach(|| {
            runtime
                .runtime
                .block_on(semaphore.acquire_owned())
                .map_err(|_| "semaphore is closed")
        });
        let permit =
            permit.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(SemaphorePermit {
            permit: Some(permit),
        })
    }

    fn acquire_many(&self, permits: usize, py: Python<'_>) -> PyResult<SemaphorePermit> {
        if permits == 0 || permits > u32::MAX as usize {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "acquire_many requires a positive permit count",
            ));
        }
        let semaphore = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        let permit = py.detach(|| {
            runtime
                .runtime
                .block_on(semaphore.acquire_many_owned(permits as u32))
                .map_err(|_| "semaphore is closed")
        });
        let permit =
            permit.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(SemaphorePermit {
            permit: Some(permit),
        })
    }

    fn try_acquire(&self) -> Option<SemaphorePermit> {
        self.inner
            .clone()
            .try_acquire_owned()
            .ok()
            .map(|permit| SemaphorePermit {
                permit: Some(permit),
            })
    }

    fn try_acquire_many(&self, permits: usize) -> PyResult<Option<SemaphorePermit>> {
        if permits == 0 || permits > u32::MAX as usize {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "try_acquire_many requires a positive permit count",
            ));
        }
        Ok(self
            .inner
            .clone()
            .try_acquire_many_owned(permits as u32)
            .ok()
            .map(|permit| SemaphorePermit {
                permit: Some(permit),
            }))
    }

    fn add_permits(&self, permits: usize) {
        self.inner.add_permits(permits);
    }

    fn available_permits(&self) -> usize {
        self.inner.available_permits()
    }

    fn close(&self) {
        self.inner.close();
    }

    fn is_closed(&self) -> bool {
        self.inner.is_closed()
    }
}

#[pymethods]
impl SemaphorePermit {
    fn release(&mut self) {
        self.permit = None;
    }

    fn __enter__(&self) {}

    fn __exit__(
        &mut self,
        _exc_type: Option<Py<PyAny>>,
        _exc_value: Option<Py<PyAny>>,
        _traceback: Option<Py<PyAny>>,
    ) -> bool {
        self.release();
        false
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Semaphore>()?;
    m.add_class::<SemaphorePermit>()?;
    Ok(())
}
