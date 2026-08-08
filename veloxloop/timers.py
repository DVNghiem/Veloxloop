"""Timer primitives for the synchronous VeloxRT API."""

import time

from .runtime import sleep


class Interval:
    """Yield monotonically increasing ticks at a fixed interval.

    The first tick is available immediately, matching Tokio's interval
    behavior. Subsequent ticks are scheduled from the original start time so
    work performed between ticks does not accumulate drift.
    """

    def __init__(self, seconds):
        if seconds <= 0:
            raise ValueError("interval duration must be greater than zero")
        self.seconds = float(seconds)
        self._next_deadline = time.monotonic()
        self._tick = 0

    def __iter__(self):
        return self

    def __next__(self):
        deadline = self._next_deadline
        delay = deadline - time.monotonic()
        if delay > 0:
            sleep(delay)

        tick = self._tick
        self._tick += 1
        self._next_deadline = deadline + self.seconds
        return tick


def interval(seconds):
    """Return an iterator that yields a tick at each interval boundary."""
    return Interval(seconds)
