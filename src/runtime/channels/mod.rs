mod broadcast;
mod mpsc;
mod oneshot;
mod watch;

use pyo3::prelude::*;

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    broadcast::register(m)?;
    mpsc::register(m)?;
    oneshot::register(m)?;
    watch::register(m)
}
