"""Public Veloxloop and VeloxRT interfaces."""

from .decorators import PeriodicHandle, main, periodic, task, timeout
from . import channels
from .cancellation import cancel_on_drop
from .loop import (
    StreamReader,
    StreamWriter,
    VeloxLoop,
    VeloxLoopPolicy,
    VeloxTimerHandle,
    install,
    new_event_loop,
)
from .runtime import (
    CancellationToken,
    RuntimeJoinHandle,
    active_tasks,
    current_token,
    join,
    run,
    select,
    sleep,
    spawn,
    spawn_blocking,
    try_join,
    with_timeout,
)
from .sync import (
    Mutex,
    MutexGuard,
    Barrier,
    Notify,
    RwLock,
    RwLockReadGuard,
    RwLockWriteGuard,
    Semaphore,
    SemaphorePermit,
)
from .timers import Interval, interval

__version__ = "0.2.0"

__all__ = [
    "StreamReader",
    "StreamWriter",
    "VeloxLoop",
    "VeloxLoopPolicy",
    "VeloxTimerHandle",
    "__version__",
    "install",
    "new_event_loop",
    "RuntimeJoinHandle",
    "CancellationToken",
    "cancel_on_drop",
    "current_token",
    "spawn",
    "sleep",
    "task",
    "run",
    "select",
    "spawn_blocking",
    "active_tasks",
    "join",
    "try_join",
    "main",
    "timeout",
    "periodic",
    "PeriodicHandle",
    "with_timeout",
    "channels",
    "Mutex",
    "MutexGuard",
    "RwLock",
    "RwLockReadGuard",
    "RwLockWriteGuard",
    "Semaphore",
    "SemaphorePermit",
    "Notify",
    "Barrier",
    "Interval",
    "interval",
]
