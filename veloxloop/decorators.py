"""Decorators for the synchronous VeloxRT runtime."""

import time
from functools import wraps

from .runtime import current_token, run, sleep, spawn


def task(fn):
    """Decorate a synchronous function so calls return a JoinHandle."""

    @wraps(fn)
    def invoke(*args, **kwargs):
        return spawn(fn, *args, **kwargs)

    return invoke


def main(fn):
    """Decorate a synchronous entry point and run it through Tokio."""

    @wraps(fn)
    def invoke(*args, **kwargs):
        return run(fn, *args, **kwargs)

    return invoke


def timeout(seconds):
    """Decorate a callable with a Tokio-backed execution deadline."""

    def decorate(fn):
        @wraps(fn)
        def invoke(*args, **kwargs):
            return spawn(fn, *args, **kwargs).join_timeout(seconds)

        return invoke

    return decorate


class PeriodicHandle:
    """Handle for a cooperative periodic task."""

    def __init__(self, fn, seconds, args, kwargs):
        if not isinstance(seconds, (int, float)) or seconds <= 0:
            raise ValueError("period must be positive")
        self._fn = fn
        self._seconds = float(seconds)
        self._args = args
        self._kwargs = kwargs
        self._task = None

    def _run(self):
        token = current_token()
        while not token.is_cancelled():
            sleep(self._seconds)
            if not token.is_cancelled():
                self._fn(*self._args, **self._kwargs)

    def start(self):
        if self._task is None or self._task.is_finished():
            self._task = spawn(self._run)
        return self

    def stop(self):
        if self._task is not None:
            self._task.abort()
            deadline = time.monotonic() + 0.2
            while not self._task.is_finished() and time.monotonic() < deadline:
                time.sleep(0.001)
            try:
                self._task.join()
            except (RuntimeError, TimeoutError):
                pass

    def is_running(self):
        return self._task is not None and not self._task.is_finished()


def periodic(seconds=None, *, minutes=None, name=None):
    """Decorate a callable as a cooperative periodic task."""
    if seconds is None:
        if minutes is None:
            raise TypeError("periodic() requires seconds or minutes")
        seconds = minutes * 60

    def decorate(fn):
        @wraps(fn)
        def invoke(*args, **kwargs):
            return PeriodicHandle(fn, seconds, args, kwargs)

        if name is not None:
            invoke.__name__ = name
        return invoke

    return decorate
