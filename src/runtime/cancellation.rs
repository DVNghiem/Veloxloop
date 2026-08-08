use pyo3::prelude::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

pub(crate) struct CancellationState {
    cancelled: AtomicBool,
    parent: Option<Weak<CancellationState>>,
}

impl CancellationState {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            cancelled: AtomicBool::new(false),
            parent: None,
        })
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        if self.cancelled.load(Ordering::Acquire) {
            return true;
        }
        self.parent
            .as_ref()
            .and_then(Weak::upgrade)
            .is_some_and(|parent| parent.is_cancelled())
    }

    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub(crate) fn child(parent: &Arc<Self>) -> Arc<Self> {
        Arc::new(Self {
            cancelled: AtomicBool::new(false),
            parent: Some(Arc::downgrade(parent)),
        })
    }
}

thread_local! {
    pub(crate) static CURRENT_TOKEN: RefCell<Option<Arc<CancellationState>>> =
        const { RefCell::new(None) };
}

#[pyclass]
pub struct CancellationToken {
    pub(crate) state: Arc<CancellationState>,
}

#[pymethods]
impl CancellationToken {
    #[new]
    fn new() -> Self {
        Self {
            state: CancellationState::new(),
        }
    }

    fn cancel(&self) {
        self.state.cancel();
    }

    fn is_cancelled(&self) -> bool {
        self.state.is_cancelled()
    }

    fn child_token(&self) -> Self {
        Self {
            state: CancellationState::child(&self.state),
        }
    }
}

#[pyfunction]
pub fn current_token() -> PyResult<CancellationToken> {
    CURRENT_TOKEN.with(|token| {
        token
            .borrow()
            .as_ref()
            .map(|state| CancellationToken {
                state: Arc::clone(state),
            })
            .ok_or_else(|| {
                PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                    "current_token() must be called from a velox task",
                )
            })
    })
}
