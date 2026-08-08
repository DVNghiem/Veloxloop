mod cancellation;
mod channels;
mod handle;
mod registry;
mod spawn;
mod state;
mod sync;

pub use cancellation::CancellationToken;

use pyo3::prelude::*;

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<CancellationToken>()?;
    spawn::register(m)?;
    channels::register(m)?;
    sync::register(m)
}
