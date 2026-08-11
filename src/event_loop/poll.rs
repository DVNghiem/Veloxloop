use crate::event_loop::VeloxLoop;
use crate::handles::{Handle, IoCallback};
use crate::poller::{PlatformEvent, PollerEvent};
use crate::utils::VeloxResult;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::os::fd::RawFd;
use std::time::Duration;

/// Platform events - on all platforms we use native events
pub(crate) struct PlatformEvents;

impl PlatformEvents {
    pub fn new() -> Self {
        Self
    }
}

impl VeloxLoop {
    /// single iteration of the event loop
    #[inline(always)]
    pub(crate) fn _run_once(
        &self,
        py: Python<'_>,
        _events: &mut PlatformEvents,
    ) -> VeloxResult<()> {
        let has_callbacks = !self.callbacks.is_empty();

        // Calculate timeout
        let timeout = if has_callbacks {
            Some(Duration::ZERO)
        } else {
            let mut timers = self.timers.borrow_mut();
            if let Some(next) = timers.next_expiry() {
                let now_ns = (self.time() * 1_000_000_000.0) as u64;
                if next > now_ns {
                    Some(Duration::from_nanos(next - now_ns))
                } else {
                    Some(Duration::ZERO)
                }
            } else {
                Some(Duration::from_millis(10))
            }
        };

        self.atomic_state.set_polling(true);

        // Release GIL during blocking poll to allow other threads to run
        let events = py.detach(|| self.poller.borrow_mut().poll_native(timeout));
        self.atomic_state.set_polling(false);

        match events {
            Ok(evs) => {
                self._process_native_events(py, evs)?;
            }
            Err(e) => return Err(e),
        }

        // Process Timers
        let now_ns = (self.time() * 1_000_000_000.0) as u64;
        let expired = self.timers.borrow_mut().pop_expired(now_ns, 0);
        for entry in expired {
            unsafe {
                crate::ffi_utils::call_callback_ignore_err(
                    entry.callback.as_ptr(),
                    &entry.args,
                );
            }
        }

        // Process Callbacks (call_soon) - lock-free drain via crossbeam
        let mut cb_batch = self.callback_buffer.borrow_mut();
        cb_batch.clear();
        self.callbacks.swap_into(&mut *cb_batch);

        for cb in cb_batch.drain(..) {
            unsafe {
                if let Err(e) = crate::ffi_utils::call_callback(py, cb.callback.as_ptr(), &cb.args) {
                    let context = PyDict::new(py);
                    context.set_item("message", "Exception in callback")?;
                    context.set_item("exception", e.value(py))?;
                    self.call_exception_handler(py, context.unbind())?;
                }
            }
        }

        Ok(())
    }

    /// Process io-uring completion events
    /// Optimized: batches all FD re-arming into a single poller borrow
    #[inline(always)]
    fn _process_native_events(
        &self,
        py: Python<'_>,
        events: Vec<PlatformEvent>,
    ) -> VeloxResult<()> {
        if events.is_empty() {
            return Ok(());
        }

        if events.len() == 1 {
            let event = &events[0];
            let fd = event.fd;

            #[cfg(target_os = "linux")]
            if event.error {
                let mut handles = self.handles.borrow_mut();
                handles.remove_reader(fd);
                handles.remove_writer(fd);
                let _ = self.poller.borrow_mut().delete(fd);
                return Ok(());
            }

              {
                  let handles = self.handles.borrow();
                  if let Some(guard) = handles.get_reader(fd) {
                      if let Some(cb) = guard.0.as_ref() {
                          cb.execute(py)?;
                      }
                  }
                  if let Some(guard) = handles.get_writer(fd) {
                      if let Some(cb) = guard.1.as_ref() {
                          cb.execute(py)?;
                      }
                  }
              }

            let (still_has_reader, still_has_writer) = {
                let handles = self.handles.borrow();
                handles.get_states(fd)
            };

            if still_has_reader || still_has_writer {
                let ev = PollerEvent::new(fd as usize, still_has_reader, still_has_writer);
                let mut poller = self.poller.borrow_mut();

                #[cfg(target_os = "linux")]
                {
                    if self.oneshot_disabled.borrow().contains(&fd) {
                        poller.rearm_oneshot(fd, ev)?;
                    } else {
                        poller.register_oneshot(fd, ev)?;
                    }
                }
            }

            return Ok(());
        }

        let mut pending = self.pending_ios.borrow_mut();
        pending.clear();

        let event_count = events.len();
        let capacity = pending.capacity();
        if capacity < event_count {
            pending.reserve(event_count - capacity);
        }

        {
            let handles = self.handles.borrow();
            for event in events.iter() {
                let fd = event.fd;

                #[cfg(target_os = "linux")]
                if event.error {
                    // Will handle error FDs after
                    pending.push((fd, None, None, false, false));
                    continue;
                }

                  if let Some(guard) = handles.get_state_ref(fd) {
                      let r_handle = &guard.0;
                      let w_handle = &guard.1;
                      let has_reader = r_handle.is_some();
                      let has_writer = w_handle.is_some();

                      let reader_cb = if event.readable {
                          r_handle.as_ref().filter(|h| !h.cancelled).cloned()
                      } else {
                          None
                      };
                      let writer_cb = if event.writable {
                          w_handle.as_ref().filter(|h| !h.cancelled).cloned()
                      } else {
                          None
                      };

                    pending.push((
                        fd,
                        reader_cb,
                        writer_cb,
                        has_reader,
                        has_writer,
                    ));
                }
            }
        }

        let mut python_callbacks: Vec<Handle> = Vec::new();
        // Collect FDs that need re-arming to batch the poller borrow
        let mut rearm_batch: Vec<(RawFd, PollerEvent)> = Vec::with_capacity(pending.len());

        for (fd, r_h, w_h, _has_r, _has_w) in pending.drain(..) {
            // Handle error FDs
            #[cfg(target_os = "linux")]
            if r_h.is_none() && w_h.is_none() && !_has_r && !_has_w {
                let mut handles = self.handles.borrow_mut();
                handles.remove_reader(fd);
                handles.remove_writer(fd);
                // Mark for deletion instead of immediate poller borrow
                continue;
            }

            if let Some(h) = r_h {
                match &h.callback {
                    IoCallback::Native(cb) => { let _ = cb(py); }
                    _ => python_callbacks.push(h),
                }
            }
            if let Some(h) = w_h {
                match &h.callback {
                    IoCallback::Native(cb) => { let _ = cb(py); }
                    _ => python_callbacks.push(h),
                }
            }

            // Collect re-arm info instead of borrowing poller per-FD
            let (still_has_reader, still_has_writer) = {
                let handles = self.handles.borrow();
                handles.get_states(fd)
            };

            if still_has_reader || still_has_writer {
                let ev = PollerEvent::new(fd as usize, still_has_reader, still_has_writer);
                rearm_batch.push((fd, ev));
            }
        }

        // Execute batched Python callbacks
        for cb in python_callbacks {
            if let Err(e) = cb.execute(py) {
                e.print(py);
            }
        }

        // Batch re-arm: single poller borrow for all FDs
        if !rearm_batch.is_empty() {
            let mut poller = self.poller.borrow_mut();
            for (fd, ev) in rearm_batch {
                let _ = poller.rearm_oneshot(fd, ev);
            }
        }

        Ok(())
    }
}
