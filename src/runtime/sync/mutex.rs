use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::{Mutex as TokioMutex, OwnedMutexGuard};

type MutexValue = Py<PyAny>;

#[pyclass]
pub struct Mutex {
    inner: Arc<TokioMutex<MutexValue>>,
}

#[pyclass]
pub struct MutexGuard {
    guard: Option<OwnedMutexGuard<MutexValue>>,
}

#[pymethods]
impl Mutex {
    #[new]
    fn new(value: Py<PyAny>) -> Self {
        Self {
            inner: Arc::new(TokioMutex::new(value)),
        }
    }

    fn lock(&self, py: Python<'_>) -> MutexGuard {
        let mutex = Arc::clone(&self.inner);
        let guard = py.detach(|| mutex.blocking_lock_owned());
        MutexGuard { guard: Some(guard) }
    }

    fn try_lock(&self) -> Option<MutexGuard> {
        self.inner
            .clone()
            .try_lock_owned()
            .ok()
            .map(|guard| MutexGuard { guard: Some(guard) })
    }
}

#[pymethods]
impl MutexGuard {
    fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.guard
            .as_ref()
            .map(|guard| guard.clone_ref(py).into_bound(py))
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mutex guard is released")
            })
    }

    fn set(&mut self, value: Py<PyAny>) -> PyResult<()> {
        self.guard
            .as_mut()
            .map(|guard| {
                **guard = value;
            })
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mutex guard is released")
            })
    }

    fn __enter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.get(py)
    }

    fn __exit__(
        &mut self,
        _exc_type: Option<Py<PyAny>>,
        _exc_value: Option<Py<PyAny>>,
        _traceback: Option<Py<PyAny>>,
    ) -> bool {
        self.guard = None;
        false
    }

    fn release(&mut self) {
        self.guard = None;
    }
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Mutex>()?;
    m.add_class::<MutexGuard>()?;
    Ok(())
}
