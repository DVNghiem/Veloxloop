"""Tokio-backed broadcast channel."""

from .._veloxloop import BroadcastReceiver as Receiver
from .._veloxloop import BroadcastSender as Sender
from .._veloxloop import broadcast_channel


def channel(capacity):
    """Create a broadcast sender with the requested ring capacity."""
    return broadcast_channel(capacity)
