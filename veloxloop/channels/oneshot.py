"""Tokio-backed single-value channel."""

from .._veloxloop import OneshotReceiver as Receiver
from .._veloxloop import OneshotSender as Sender
from .._veloxloop import oneshot_channel


def channel():
    """Create a ``(Sender, Receiver)`` pair for one value."""
    return oneshot_channel()
