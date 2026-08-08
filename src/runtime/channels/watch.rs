use super::super::state::global_runtime;
use pyo3::prelude::*;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

type WatchValue = Arc<Py<PyAny>>;

#[pyclass]
pub struct WatchSender {
    inner: watch::Sender<WatchValue>,
}

#[pymethods]
impl WatchSender {
    fn send(&self, value: Py<PyAny>) {
        self.inner.send_replace(Arc::new(value));
    }

    fn subscribe(&self) -> WatchReceiver {
        WatchReceiver {
            inner: Arc::new(Mutex::new(self.inner.subscribe())),
        }
    }
}

#[pyclass]
pub struct WatchReceiver {
    inner: Arc<Mutex<watch::Receiver<WatchValue>>>,
}

#[pymethods]
impl WatchReceiver {
    fn borrow<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let value = self
            .inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("watch receiver poisoned")
            })?
            .borrow()
            .clone();
        Ok(value.as_ref().clone_ref(py).into_bound(py))
    }

    fn changed<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let receiver = Arc::clone(&self.inner);
        let runtime = Arc::clone(global_runtime()?);
        let value = py.detach(move || {
            runtime.runtime.block_on(async move {
                let mut receiver = receiver.lock().map_err(|_| "watch receiver poisoned")?;
                receiver
                    .changed()
                    .await
                    .map_err(|_| "watch channel closed")?;
                Ok::<WatchValue, &str>(receiver.borrow().clone())
            })
        });
        let value =
            value.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(value.as_ref().clone_ref(py).into_bound(py))
    }

    fn clone_receiver(&self) -> PyResult<Self> {
        let receiver = self
            .inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("watch receiver poisoned")
            })?
            .clone();
        Ok(Self {
            inner: Arc::new(Mutex::new(receiver)),
        })
    }
}

#[pyfunction]
pub fn watch_channel(initial: Py<PyAny>) -> (WatchSender, WatchReceiver) {
    let (sender, receiver) = watch::channel(Arc::new(initial));
    (
        WatchSender { inner: sender },
        WatchReceiver {
            inner: Arc::new(Mutex::new(receiver)),
        },
    )
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<WatchSender>()?;
    m.add_class::<WatchReceiver>()?;
    m.add_function(wrap_pyfunction!(watch_channel, m)?)?;
    Ok(())
}
