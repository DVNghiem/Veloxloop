"""Cancellation helpers for the VeloxRT API."""

from contextlib import contextmanager


@contextmanager
def cancel_on_drop(token):
    """Cancel ``token`` when the context exits, including on exceptions."""
    try:
        yield token
    finally:
        token.cancel()
