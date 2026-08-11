"""Asyncio adapter for the Rust-backed VeloxLoop implementation."""

import asyncio
import threading

from ._veloxloop import (
    VeloxLoop as _VeloxLoopImpl,
    VeloxLoopPolicy as _VeloxLoopPolicyImpl,
    StreamReader,
    StreamWriter,
)


class VeloxLoop(_VeloxLoopImpl, asyncio.AbstractEventLoop):
    """An asyncio-compatible event loop implemented in Rust."""

    def get_debug(self):
        return getattr(self, "_debug", False)

    def set_debug(self, enabled):
        self._debug = enabled

    def create_task(self, coro, *, name=None, context=None):
        return asyncio.Task(coro, loop=self, name=name, context=context)

    def run_until_complete(self, future):
        future = asyncio.ensure_future(future, loop=self)
        future.add_done_callback(lambda f: self.stop())
        self.run_forever()
        if not future.done():
            raise RuntimeError("Event loop stopped before Future completed.")
        return future.result()

    def run_forever(self):
        events = asyncio.events
        events._set_running_loop(self)
        try:
            super().run_forever()
        finally:
            events._set_running_loop(None)

    def call_soon(self, callback, *args, context=None):
        return super().call_soon(callback, *args, context=context)

    def create_future(self):
        return asyncio.Future(loop=self)

    def call_later(self, delay, callback, *args, context=None):
        timer_id = super().call_later(delay, callback, *args, context=context)
        when = self.time() + delay
        return VeloxTimerHandle(timer_id, when, self, callback, args, context)

    def call_at(self, when, callback, *args, context=None):
        timer_id = super().call_at(when, callback, *args, context=context)
        return VeloxTimerHandle(timer_id, when, self, callback, args, context)

    async def shutdown_asyncgens(self):
        return await super().shutdown_asyncgens()

    async def shutdown_default_executor(self, timeout=None):
        return None

    async def create_datagram_endpoint(
        self, protocol_factory, local_addr=None, remote_addr=None, **kwargs
    ):
        return await super().create_datagram_endpoint(
            protocol_factory, local_addr=local_addr, remote_addr=remote_addr, **kwargs
        )

    def _timer_handle_cancelled(self, handle):
        pass

    async def sock_recv(self, sock, nbytes):
        data = self._sock_recv_try(sock, nbytes)
        if data is not None:
            return data
        return await self._sock_recv_wait(sock, nbytes)

    async def sock_sendall(self, sock, data):
        result = self._sock_sendall_try(sock, data)
        if result is None:
            return
        return await result


class VeloxTimerHandle(asyncio.TimerHandle):
    def __init__(self, timer_id, when, loop, callback, args, context):
        super().__init__(when, callback, args, loop, context)
        self._timer_id = timer_id

    def cancel(self):
        super().cancel()
        self._loop._cancel_timer(self._timer_id)

    def close(self):
        pass

    def _check_running(self):
        if self.is_running():
            raise RuntimeError("This event loop is already running")


class VeloxLoopPolicy(_VeloxLoopPolicyImpl, asyncio.AbstractEventLoopPolicy):
    """An asyncio-compatible event loop policy for VeloxLoop."""

    def __init__(self):
        self._local = threading.local()

    def get_event_loop(self):
        loop = getattr(self._local, "loop", None)
        if loop is None:
            loop = self.new_event_loop()
            self.set_event_loop(loop)
        return loop

    def set_event_loop(self, loop):
        self._local.loop = loop

    def new_event_loop(self):
        return VeloxLoop(debug=False)


def install():
    asyncio.set_event_loop_policy(VeloxLoopPolicy())


def new_event_loop():
    return VeloxLoop(debug=False)
