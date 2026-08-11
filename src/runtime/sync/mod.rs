mod mutex;
mod barrier;
mod notify;
mod rwlock;
mod semaphore;

use pyo3::prelude::*;

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    barrier::register(m)?;
    notify::register(m)?;
    mutex::register(m)?;
    rwlock::register(m)?;
    semaphore::register(m)
}
