use pyo3::prelude::*;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

#[pyclass]
pub struct MpscSender {
    inner: Arc<mpsc::Sender<Py<PyAny>>>,
}

#[pymethods]
impl MpscSender {
    fn send(&self, py: Python<'_>, value: Py<PyAny>) -> PyResult<()> {
        let sender = Arc::clone(&self.inner);
        let result = py.detach(|| sender.blocking_send(value));
        result.map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mpsc channel is closed")
        })
    }

    fn clone_sender(&self) -> Self {
        Self {
            inner: Arc::new((*self.inner).clone()),
        }
    }

    fn is_closed(&self) -> bool {
        self.inner.is_closed()
    }
}

#[pyclass]
pub struct MpscReceiver {
    inner: Arc<Mutex<mpsc::Receiver<Py<PyAny>>>>,
}

#[pyclass]
pub struct UnboundedMpscSender {
    inner: Arc<mpsc::UnboundedSender<Py<PyAny>>>,
}

#[pymethods]
impl UnboundedMpscSender {
    fn send(&self, py: Python<'_>, value: Py<PyAny>) -> PyResult<()> {
        let sender = Arc::clone(&self.inner);
        let result = py.detach(|| sender.send(value));
        result.map_err(|_| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mpsc channel is closed")
        })
    }

    fn clone_sender(&self) -> Self {
        Self {
            inner: Arc::new((*self.inner).clone()),
        }
    }

    fn is_closed(&self) -> bool {
        self.inner.is_closed()
    }
}

#[pyclass]
pub struct UnboundedMpscReceiver {
    inner: Arc<Mutex<mpsc::UnboundedReceiver<Py<PyAny>>>>,
}

#[pymethods]
impl UnboundedMpscReceiver {
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let receiver = Arc::clone(&self.inner);
        let result: Result<Option<Py<PyAny>>, &str> = py.detach(move || {
            let value = receiver
                .lock()
                .map_err(|_| "mpsc receiver poisoned")?
                .blocking_recv();
            Ok(value)
        });
        let value =
            result.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(value.map(|value| value.into_bound(py)))
    }

    fn close(&self) -> PyResult<()> {
        self.inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mpsc receiver poisoned")
            })?
            .close();
        Ok(())
    }
}

#[pymethods]
impl MpscReceiver {
    fn recv<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyAny>>> {
        let receiver = Arc::clone(&self.inner);
        let result: Result<Option<Py<PyAny>>, &str> = py.detach(move || {
            let value = receiver
                .lock()
                .map_err(|_| "mpsc receiver poisoned")?
                .blocking_recv();
            Ok(value)
        });
        let value =
            result.map_err(|message| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message))?;
        Ok(value.map(|value| value.into_bound(py)))
    }

    fn close(&self) -> PyResult<()> {
        self.inner
            .lock()
            .map_err(|_| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("mpsc receiver poisoned")
            })?
            .close();
        Ok(())
    }
}

#[pyfunction]
pub fn mpsc_channel(capacity: usize) -> PyResult<(MpscSender, MpscReceiver)> {
    if capacity == 0 {
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "mpsc channel capacity must be positive",
        ));
    }
    let (sender, receiver) = mpsc::channel(capacity);
    Ok((
        MpscSender {
            inner: Arc::new(sender),
        },
        MpscReceiver {
            inner: Arc::new(Mutex::new(receiver)),
        },
    ))
}

#[pyfunction]
pub fn unbounded_mpsc_channel() -> (UnboundedMpscSender, UnboundedMpscReceiver) {
    let (sender, receiver) = mpsc::unbounded_channel();
    (
        UnboundedMpscSender {
            inner: Arc::new(sender),
        },
        UnboundedMpscReceiver {
            inner: Arc::new(Mutex::new(receiver)),
        },
    )
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<MpscSender>()?;
    m.add_class::<MpscReceiver>()?;
    m.add_class::<UnboundedMpscSender>()?;
    m.add_class::<UnboundedMpscReceiver>()?;
    m.add_function(wrap_pyfunction!(mpsc_channel, m)?)?;
    m.add_function(wrap_pyfunction!(unbounded_mpsc_channel, m)?)?;
    Ok(())
}
