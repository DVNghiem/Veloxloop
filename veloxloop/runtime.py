"""Python façade for the Tokio-backed synchronous runtime."""

import time
from functools import partial

from ._veloxloop import (
    CancellationToken,
    RuntimeJoinHandle,
    current_token,
    runtime_active_tasks,
    runtime_sleep,
    runtime_spawn,
)


def spawn(fn, *args, **kwargs):
    """Run a synchronous callable on the Tokio-backed runtime."""
    if kwargs:
        fn = partial(fn, *args, **kwargs)
        args = ()
    return runtime_spawn(fn, args)


def sleep(seconds):
    """Block the current Tokio runtime task for the requested duration."""
    return runtime_sleep(seconds)


def run(fn, *args, **kwargs):
    """Run a synchronous callable and return its result."""
    return spawn(fn, *args, **kwargs).join()


def with_timeout(seconds, fn, *args, **kwargs):
    """Run a callable and raise TimeoutError when the deadline expires."""
    return spawn(fn, *args, **kwargs).join_timeout(seconds)


def spawn_blocking(fn, *args, **kwargs):
    """Run a synchronous callable on Tokio's blocking pool."""
    return run(fn, *args, **kwargs)


def active_tasks():
    """Return the number of live tasks in the Tokio runtime registry."""
    return runtime_active_tasks()


def join(*handles):
    """Wait for all handles and return their results as a tuple."""
    results = []
    first_error = None
    for handle in handles:
        try:
            results.append(handle.join())
        except BaseException as error:
            if first_error is None:
                first_error = error
            results.append(None)
    if first_error is not None:
        raise first_error
    return tuple(results)


def try_join(*handles):
    """Wait for handles in order and raise as soon as one fails."""
    return tuple(handle.join() for handle in handles)


def select(*callables):
    """Run callables concurrently and return ``(index, result)`` for the first one."""
    if not callables:
        raise ValueError("select() requires at least one callable")

    handles = [spawn(callable_) for callable_ in callables]

    def cancel_and_wait(losers):
        for loser in losers:
            loser.abort()
        deadline = time.monotonic() + 0.1
        while time.monotonic() < deadline and any(
            not loser.is_finished() for loser in losers
        ):
            time.sleep(0.001)

    while True:
        for index, handle in enumerate(handles):
            if not handle.is_finished():
                continue

            try:
                result = handle.join()
            except BaseException:
                cancel_and_wait(loser for loser in handles if loser is not handle)
                raise

            cancel_and_wait(loser for loser in handles if loser is not handle)
            return index, result

        time.sleep(0.001)
