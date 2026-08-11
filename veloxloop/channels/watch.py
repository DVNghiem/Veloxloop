"""Tokio-backed latest-value watch channel."""

from .._veloxloop import WatchReceiver as Receiver
from .._veloxloop import WatchSender as Sender
from .._veloxloop import watch_channel


def channel(initial):
    """Create a ``(Sender, Receiver)`` pair with an initial value."""
    return watch_channel(initial)
