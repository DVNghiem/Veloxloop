use super::cancellation::{CURRENT_TOKEN, CancellationState, current_token};
use super::handle::{RuntimeJoinHandle, TaskResult};
use super::state::global_runtime;
use crossbeam_channel::bounded;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[pyfunction]
pub fn runtime_spawn(func: Py<PyAny>, args: &Bound<'_, PyTuple>) -> PyResult<RuntimeJoinHandle> {
    let runtime = Arc::clone(global_runtime()?);
    let (id, control) = runtime.registry.register();
    let args = args.clone().unbind();
    let (sender, receiver) = bounded(1);
    let cancelled = Arc::new(AtomicBool::new(false));
    let task_control = Arc::clone(&control);
    let task_registry = Arc::clone(&runtime.registry);
    let task_token = Arc::clone(&control.token);

    runtime.runtime.spawn_blocking(move || {
        if task_control.cancelled.load(Ordering::Acquire) {
            let _ = sender.send(TaskResult {
                value: None,
                exception: None,
            });
            task_control.finished.store(true, Ordering::Release);
            task_registry.remove(id);
            return;
        }
        let task_result = Python::attach(|py| {
            CURRENT_TOKEN.with(|current| {
                *current.borrow_mut() = Some(Arc::clone(&task_token));
            });
            let result = match func.call1(py, args.bind(py)) {
                Ok(value) => TaskResult {
                    value: Some(value),
                    exception: None,
                },
                Err(error) => TaskResult {
                    value: None,
                    exception: Some(error.value(py).clone().unbind().into()),
                },
            };
            CURRENT_TOKEN.with(|current| {
                *current.borrow_mut() = None;
            });
            result
        });
        let _ = sender.send(task_result);
        task_control.finished.store(true, Ordering::Release);
        task_registry.remove(id);
    });

    Ok(RuntimeJoinHandle {
        id,
        registry: Arc::clone(&runtime.registry),
        control,
        receiver: Mutex::new(Some(receiver)),
        cancelled,
    })
}

#[pyfunction]
pub fn runtime_active_tasks() -> PyResult<usize> {
    Ok(global_runtime()?.registry.active_count())
}

#[pyfunction]
pub fn runtime_sleep(py: Python<'_>, seconds: f64) -> PyResult<()> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "sleep duration must be finite and non-negative",
        ));
    }

    let runtime = Arc::clone(global_runtime()?);
    let token = CURRENT_TOKEN.with(|current| current.borrow().clone());
    py.detach(|| {
        let duration = Duration::from_secs_f64(seconds);
        runtime.runtime.block_on(async move {
            let deadline = std::time::Instant::now() + duration;
            loop {
                if token
                    .as_ref()
                    .is_some_and(|token: &Arc<CancellationState>| token.is_cancelled())
                {
                    break;
                }
                let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                if remaining.is_zero() {
                    break;
                }
                tokio::time::sleep(remaining.min(Duration::from_millis(10))).await;
            }
        });
    });
    Ok(())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RuntimeJoinHandle>()?;
    m.add_function(wrap_pyfunction!(runtime_spawn, m)?)?;
    m.add_function(wrap_pyfunction!(runtime_sleep, m)?)?;
    m.add_function(wrap_pyfunction!(runtime_active_tasks, m)?)?;
    m.add_function(wrap_pyfunction!(current_token, m)?)?;
    Ok(())
}
