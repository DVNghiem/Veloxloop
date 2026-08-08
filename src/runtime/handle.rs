use super::cancellation::CancellationToken;
use super::registry::{TaskControl, TaskRegistry};
use crossbeam_channel::{Receiver, RecvTimeoutError};
use pyo3::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) struct TaskResult {
    pub(crate) value: Option<Py<PyAny>>,
    pub(crate) exception: Option<Py<PyAny>>,
}

#[pyclass]
pub struct RuntimeJoinHandle {
    pub(crate) id: u64,
    pub(crate) registry: Arc<TaskRegistry>,
    pub(crate) control: Arc<TaskControl>,
    pub(crate) receiver: Mutex<Option<Receiver<TaskResult>>>,
    pub(crate) cancelled: Arc<std::sync::atomic::AtomicBool>,
}

#[pymethods]
impl RuntimeJoinHandle {
    fn join<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.wait(py, None)
    }

    fn join_timeout<'py>(&self, py: Python<'py>, seconds: f64) -> PyResult<Bound<'py, PyAny>> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "timeout must be finite and non-negative",
            ));
        }
        self.wait(py, Some(Duration::from_secs_f64(seconds)))
    }

    fn is_finished(&self) -> PyResult<bool> {
        Ok(self.control.finished.load(Ordering::Acquire)
            || self.control.cancelled.load(Ordering::Acquire))
    }

    fn abort(&self) {
        self.cancel_internal();
    }

    fn token(&self) -> CancellationToken {
        CancellationToken {
            state: Arc::clone(&self.control.token),
        }
    }

    #[getter]
    fn task_id(&self) -> u64 {
        self.id
    }
}

impl RuntimeJoinHandle {
    fn wait<'py>(&self, py: Python<'py>, timeout: Option<Duration>) -> PyResult<Bound<'py, PyAny>> {
        let receiver = self
            .receiver
            .lock()
            .map_err(|_| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("join handle poisoned"))?
            .take()
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("task already joined")
            })?;

        let cancelled = Arc::clone(&self.cancelled);
        let deadline = timeout.map(|duration| Instant::now() + duration);
        let result = py.detach(|| {
            loop {
                let wait_for = deadline
                    .map(|deadline| {
                        deadline
                            .saturating_duration_since(Instant::now())
                            .min(Duration::from_millis(10))
                    })
                    .unwrap_or(Duration::from_millis(10));
                if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                    break Err("task timeout");
                }
                match receiver.recv_timeout(wait_for) {
                    Ok(result) => break Ok(result),
                    Err(RecvTimeoutError::Timeout)
                        if cancelled.load(std::sync::atomic::Ordering::Acquire) =>
                    {
                        break Err("task cancelled");
                    }
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected)
                        if cancelled.load(std::sync::atomic::Ordering::Acquire) =>
                    {
                        break Err("task cancelled");
                    }
                    Err(RecvTimeoutError::Disconnected) => break Err("task runtime stopped"),
                }
            }
        });
        let result = result.map_err(|message| {
            if message == "task timeout" {
                self.cancel_internal();
                let control = Arc::clone(&self.control);
                py.detach(|| wait_for_completion(&control, Duration::from_millis(100)));
                PyErr::new::<pyo3::exceptions::PyTimeoutError, _>(message)
            } else {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(message)
            }
        })?;

        if let Some(exception) = result.exception {
            return Err(PyErr::from_value(exception.into_bound(py)));
        }

        result
            .value
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("task returned no result")
            })
            .map(|value| value.into_bound(py))
    }

    fn cancel_internal(&self) {
        self.cancelled.store(true, Ordering::Release);
        self.control.cancelled.store(true, Ordering::Release);
        self.control.token.cancel();
    }
}

fn wait_for_completion(control: &TaskControl, grace: Duration) {
    let deadline = Instant::now() + grace;
    while !control.finished.load(Ordering::Acquire) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(1));
    }
}

impl Drop for RuntimeJoinHandle {
    fn drop(&mut self) {
        self.registry.remove(self.id);
    }
}
