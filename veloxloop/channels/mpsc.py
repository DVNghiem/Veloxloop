"""Bounded and unbounded multi-producer, single-consumer channels."""

from .._veloxloop import MpscReceiver as Receiver
from .._veloxloop import MpscSender as Sender
from .._veloxloop import mpsc_channel
from .._veloxloop import unbounded_mpsc_channel


def channel(capacity):
    """Create a bounded ``(Sender, Receiver)`` pair."""
    return mpsc_channel(capacity)


def unbounded_channel():
    """Create an unbounded ``(Sender, Receiver)`` pair."""
    return unbounded_mpsc_channel()
