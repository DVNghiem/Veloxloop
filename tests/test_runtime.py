import time

import pytest

import veloxloop as velox
from veloxloop.channels import mpsc
from veloxloop.channels import oneshot
from veloxloop.channels import broadcast
from veloxloop.channels import watch


def test_tokio_runtime_spawn_and_join():
    @velox.task
    def worker(value):
        return value * 2

    assert worker(21).join() == 42


def test_tokio_runtime_sleep_does_not_spin():
    started = time.monotonic()
    assert velox.run(lambda: (velox.sleep(0.02), "done")[1]) == "done"
    assert time.monotonic() - started >= 0.015


def test_tokio_runtime_propagates_exception():
    def worker():
        raise ValueError("boom")

    with pytest.raises(ValueError, match="boom"):
        velox.run(worker)


def test_join_handle_cannot_be_joined_twice():
    handle = velox.spawn(lambda: 1)
    assert handle.join() == 1
    with pytest.raises(RuntimeError, match="already joined"):
        handle.join()


def test_abort_unblocks_join():
    handle = velox.spawn(lambda: velox.sleep(10))
    handle.abort()
    with pytest.raises(RuntimeError, match="cancelled"):
        handle.join()
    assert handle.is_finished()


def test_join_and_try_join():
    handles = [velox.spawn(lambda value=value: value) for value in range(3)]
    assert velox.join(*handles) == (0, 1, 2)

    handles = [velox.spawn(lambda value=value: value) for value in range(3)]
    assert velox.try_join(*handles) == (0, 1, 2)


def test_main_and_spawn_blocking():
    @velox.main
    def entry(value):
        return value + 1

    assert entry(41) == 42
    assert velox.spawn_blocking(lambda: "done") == "done"


def test_task_and_runtime_support_keyword_arguments():
    @velox.task
    def worker(*, value):
        return value * 2

    assert worker(value=21).join() == 42
    assert velox.run(lambda *, value: value + 1, value=2) == 3
    assert velox.with_timeout(0.2, lambda *, value: value, value="ok") == "ok"

    @velox.timeout(0.2)
    def timed(*, value):
        return value

    assert timed(value="timed") == "timed"


def test_task_registry_assigns_ids_and_cleans_up():
    handle = velox.spawn(lambda: 42)
    assert handle.task_id > 0
    assert velox.active_tasks() >= 1
    assert handle.join() == 42
    assert handle.is_finished()


def test_cancellation_token_children_and_task_context():
    parent = velox.CancellationToken()
    child = parent.child_token()
    assert not parent.is_cancelled()
    assert not child.is_cancelled()
    parent.cancel()
    assert parent.is_cancelled()
    assert child.is_cancelled()

    def read_current_token():
        token = velox.current_token()
        return token.is_cancelled()

    assert velox.run(read_current_token) is False


def test_bounded_mpsc_channel():
    sender, receiver = mpsc.channel(1)

    producer = velox.spawn(lambda: (sender.send("a"), sender.send("b")))
    consumer = velox.spawn(lambda: [receiver.recv(), receiver.recv()])

    assert consumer.join() == ["a", "b"]


def test_unbounded_mpsc_channel():
    sender, receiver = mpsc.unbounded_channel()
    for value in range(3):
        sender.send(value)
    assert [receiver.recv(), receiver.recv(), receiver.recv()] == [0, 1, 2]
    producer.join()


def test_oneshot_channel():
    sender, receiver = oneshot.channel()
    producer = velox.spawn(lambda: sender.send({"ok": True}))
    assert receiver.recv() == {"ok": True}
    producer.join()

    with pytest.raises(RuntimeError, match="already consumed"):
        receiver.recv()


def test_broadcast_channel():
    sender = broadcast.channel(4)
    receiver_a = sender.subscribe()
    receiver_b = sender.subscribe()
    publisher = velox.spawn(lambda: sender.send("event"))
    assert receiver_a.recv() == "event"
    assert receiver_b.recv() == "event"
    assert publisher.join() == 2


def test_watch_channel():
    sender, receiver = watch.channel({"version": 0})
    assert receiver.borrow() == {"version": 0}
    updater = velox.spawn(lambda: sender.send({"version": 1}))
    assert receiver.changed() == {"version": 1}
    updater.join()


def test_timeout_function_and_decorator():
    with pytest.raises(TimeoutError):
        velox.with_timeout(0.01, lambda: velox.sleep(1))

    @velox.timeout(0.01)
    def slow():
        velox.sleep(1)

    with pytest.raises(TimeoutError):
        slow()


def test_periodic_handle_start_and_stop():
    calls = []

    @velox.periodic(0.01)
    def tick():
        calls.append(1)

    handle = tick().start()
    velox.sleep(0.04)
    handle.stop()
    assert calls
    assert not handle.is_running()


def test_periodic_supports_keyword_arguments():
    calls = []

    @velox.periodic(0.01)
    def tick(*, value):
        calls.append(value)

    handle = tick(value="ok").start()
    velox.sleep(0.025)
    handle.stop()
    assert calls and all(value == "ok" for value in calls)


def test_mpsc_close_semantics():
    sender, receiver = mpsc.channel(1)
    receiver.close()
    with pytest.raises(RuntimeError, match="closed"):
        sender.send("ignored")

    sender, receiver = mpsc.channel(1)
    del sender
    assert receiver.recv() is None


def test_oneshot_send_once_and_sender_drop():
    sender, receiver = oneshot.channel()
    sender.send("value")
    with pytest.raises(RuntimeError, match="already sent"):
        sender.send("second")
    assert receiver.recv() == "value"

    sender, receiver = oneshot.channel()
    del sender
    with pytest.raises(RuntimeError, match="sender dropped"):
        receiver.recv()


def test_broadcast_lagged_receiver():
    sender = broadcast.channel(1)
    receiver = sender.subscribe()
    assert sender.send(1) == 1
    assert sender.send(2) == 1
    with pytest.raises(RuntimeError, match="lagged"):
        receiver.recv()


def test_watch_coalesces_updates():
    sender, receiver = watch.channel(0)
    sender.send(1)
    sender.send(2)
    assert receiver.changed() == 2


def test_tokio_mutex_context_manager():
    mutex = velox.Mutex({"count": 0})
    with mutex.lock() as value:
        value["count"] += 1
    with mutex.lock() as value:
        assert value == {"count": 1}


def test_tokio_mutex_set_and_try_lock():
    mutex = velox.Mutex("old")
    guard = mutex.try_lock()
    assert guard.get() == "old"
    guard.set("new")
    guard.release()
    with mutex.lock() as value:
        assert value == "new"


def test_tokio_rwlock_read_and_write_guards():
    lock = velox.RwLock({"version": 1})
    with lock.read() as value:
        assert value == {"version": 1}
    with lock.write() as value:
        assert value == {"version": 1}
    writer = lock.try_write()
    writer.set({"version": 2})
    writer.release()
    with lock.read() as value:
        assert value == {"version": 2}


def test_tokio_semaphore():
    semaphore = velox.Semaphore(1)
    permit = semaphore.try_acquire()
    assert permit is not None
    assert semaphore.available_permits() == 0
    assert semaphore.try_acquire() is None
    permit.release()
    assert semaphore.available_permits() == 1

    with semaphore.acquire_many(1):
        assert semaphore.available_permits() == 0


def test_tokio_notify():
    notify = velox.Notify()
    waiter = velox.spawn(notify.wait)
    velox.sleep(0.01)
    notify.notify_one()
    waiter.join()


def test_tokio_barrier():
    barrier = velox.Barrier(3)
    handles = [velox.spawn(barrier.wait) for _ in range(3)]
    leaders = [handle.join() for handle in handles]
    assert sum(leaders) == 1


def test_select_returns_first_completed_task():
    index, result = velox.select(
        lambda: (velox.sleep(0.03), "slow")[1],
        lambda: (velox.sleep(0.01), "fast")[1],
    )
    assert (index, result) == (1, "fast")

    with pytest.raises(ValueError, match="at least one"):
        velox.select()


def test_select_cancels_losers_when_first_task_fails():
    def fail():
        raise ValueError("select failure")

    with pytest.raises(ValueError, match="select failure"):
        velox.select(fail, lambda: (velox.sleep(0.2), "late")[1])


def test_interval_ticks_without_accumulating_work_delay():
    ticks = velox.interval(0.01)
    started = time.monotonic()
    assert next(ticks) == 0
    assert next(ticks) == 1
    assert next(ticks) == 2
    assert time.monotonic() - started < 0.04


def test_interval_rejects_non_positive_duration():
    with pytest.raises(ValueError, match="greater than zero"):
        velox.interval(0)


def test_cancel_on_drop_cancels_token_on_exit():
    token = velox.CancellationToken()
    with velox.cancel_on_drop(token) as scoped_token:
        assert scoped_token is token
        assert not token.is_cancelled()
    assert token.is_cancelled()
