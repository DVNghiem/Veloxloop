use pyo3::prelude::*;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

#[pyclass]
pub struct BroadcastSender {
    inner: Arc<broadcast::Sender<Arc<Py<PyAny>>>>,
}

#[pymethods]
impl BroadcastSender {
    fn send(&self, value: Py<PyAny>) -> PyResult<usize> {
        self.inner.send(Arc::new(value)).map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("broadcast has no subscribers")
        })
    }

    fn subscribe(&self) -> BroadcastReceiver {
        BroadcastReceiver {
            inner: Arc::new(Mutex::new(self.inner.subscribe())),
        }
    }

    fn receiver_count(&self) -> usize {
        self.inner.receiver_count()
    }
}

#[pyclass]
pub struct BroadcastReceiver {
    inner: Arc<Mutex<broadcast::Receiver<Arc<Py<PyAny>>>>>,
}

#[pymethods]
impl BroadcastReceiver {
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let receiver = Arc::clone(&self.inner);
        let result = py.detach(move || {
            receiver
                .lock()
                .map_err(|_| "broadcast receiver poisoned")?
                .blocking_recv()
                .map_err(|error| match error {
                    broadcast::error::RecvError::Lagged(count) => {
                        format!("broadcast receiver lagged by {count} messages")
                    }
                    broadcast::error::RecvError::Closed => {
                        "broadcast channel is closed".to_string()
                    }
                })
        });
        let value =
            result.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(value.as_ref().clone_ref(py).into_bound(py))
    }
}

#[pyfunction]
pub fn broadcast_channel(capacity: usize) -> PyResult<BroadcastSender> {
    if capacity == 0 {
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "broadcast channel capacity must be positive",
        ));
    }
    let (sender, _) = broadcast::channel(capacity);
    Ok(BroadcastSender {
        inner: Arc::new(sender),
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<BroadcastSender>()?;
    m.add_class::<BroadcastReceiver>()?;
    m.add_function(wrap_pyfunction!(broadcast_channel, m)?)?;
    Ok(())
}
