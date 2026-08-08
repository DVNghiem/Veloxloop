use pyo3::prelude::*;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

#[pyclass]
pub struct OneshotSender {
    inner: Arc<Mutex<Option<oneshot::Sender<Py<PyAny>>>>>,
}

#[pymethods]
impl OneshotSender {
    fn send(&self, py: Python<'_>, value: Py<PyAny>) -> PyResult<()> {
        let sender = self
            .inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("oneshot sender poisoned")
            })?
            .take()
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("oneshot value already sent")
            })?;
        let result = py.detach(|| sender.send(value));
        result.map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("oneshot receiver is closed")
        })
    }
}

#[pyclass]
pub struct OneshotReceiver {
    inner: Arc<Mutex<Option<oneshot::Receiver<Py<PyAny>>>>>,
}

#[pymethods]
impl OneshotReceiver {
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let receiver = self
            .inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("oneshot receiver poisoned")
            })?
            .take()
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                    "oneshot receiver already consumed",
                )
            })?;
        let result = py.detach(|| receiver.blocking_recv());
        let value = result.map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("oneshot sender dropped")
        })?;
        Ok(Some(value.into_bound(py)))
    }
}

#[pyfunction]
pub fn oneshot_channel() -> (OneshotSender, OneshotReceiver) {
    let (sender, receiver) = oneshot::channel();
    (
        OneshotSender {
            inner: Arc::new(Mutex::new(Some(sender))),
        },
        OneshotReceiver {
            inner: Arc::new(Mutex::new(Some(receiver))),
        },
    )
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<OneshotSender>()?;
    m.add_class::<OneshotReceiver>()?;
    m.add_function(wrap_pyfunction!(oneshot_channel, m)?)?;
    Ok(())
}
