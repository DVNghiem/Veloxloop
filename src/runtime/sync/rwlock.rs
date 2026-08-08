use super::super::state::global_runtime;
use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::{OwnedRwLockReadGuard, OwnedRwLockWriteGuard, RwLock as TokioRwLock};

type LockValue = Py<PyAny>;

#[pyclass]
pub struct RwLock {
    inner: Arc<TokioRwLock<LockValue>>,
}

#[pyclass]
pub struct RwLockReadGuard {
    guard: Option<OwnedRwLockReadGuard<LockValue>>,
}

#[pyclass]
pub struct RwLockWriteGuard {
    guard: Option<OwnedRwLockWriteGuard<LockValue>>,
}

#[pymethods]
impl RwLock {
    #[new]
    fn new(value: Py<PyAny>) -> Self {
        Self {
            inner: Arc::new(TokioRwLock::new(value)),
        }
    }

    fn read(&self, py: Python<'_>) -> PyResult<RwLockReadGuard> {
        let lock = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        let guard = py.detach(|| runtime.runtime.block_on(lock.read_owned()));
        Ok(RwLockReadGuard { guard: Some(guard) })
    }

    fn write(&self, py: Python<'_>) -> PyResult<RwLockWriteGuard> {
        let lock = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        let guard = py.detach(|| runtime.runtime.block_on(lock.write_owned()));
        Ok(RwLockWriteGuard { guard: Some(guard) })
    }

    fn try_read(&self) -> Option<RwLockReadGuard> {
        self.inner
            .clone()
            .try_read_owned()
            .ok()
            .map(|guard| RwLockReadGuard { guard: Some(guard) })
    }

    fn try_write(&self) -> Option<RwLockWriteGuard> {
        self.inner
            .clone()
            .try_write_owned()
            .ok()
            .map(|guard| RwLockWriteGuard { guard: Some(guard) })
    }
}

#[pymethods]
impl RwLockReadGuard {
    fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.guard
            .as_ref()
            .map(|guard| guard.clone_ref(py).into_bound(py))
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("rwlock read guard is released")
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

#[pymethods]
impl RwLockWriteGuard {
    fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.guard
            .as_ref()
            .map(|guard| guard.clone_ref(py).into_bound(py))
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("rwlock write guard is released")
            })
    }

    fn set(&mut self, value: Py<PyAny>) -> PyResult<()> {
        self.guard
            .as_mut()
            .map(|guard| {
                **guard = value;
            })
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("rwlock write guard is released")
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
    m.add_class::<RwLock>()?;
    m.add_class::<RwLockReadGuard>()?;
    m.add_class::<RwLockWriteGuard>()?;
    Ok(())
}
