use super::registry::TaskRegistry;
use pyo3::prelude::*;
use std::sync::{Arc, OnceLock};

static RUNTIME: OnceLock<Result<Arc<RuntimeState>, String>> = OnceLock::new();
pub(crate) struct RuntimeState {
    pub(crate) runtime: tokio::runtime::Runtime,
    pub(crate) registry: Arc<TaskRegistry>,
}

impl RuntimeState {
    fn new() -> PyResult<Self> {
        tokio::runtime::Builder::new_multi_thread()
            .enable_time()
            .enable_io()
            .build()
            .map(|runtime| Self {
                runtime,
                registry: Arc::new(TaskRegistry::new()),
            })
            .map_err(|err| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(err.to_string()))
    }
}

pub(crate) fn global_runtime() -> PyResult<&'static Arc<RuntimeState>> {

    match RUNTIME.get_or_init(|| {
        RuntimeState::new()
            .map(Arc::new)
            .map_err(|error| error.to_string())
    }) {
        Ok(runtime) => Ok(runtime),
        Err(message) => Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
            message.clone(),
        )),
    }
}
