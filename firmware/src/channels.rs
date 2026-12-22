//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's channels between threads**: std's `mpsc` interface -- `channel`,
//! `sync_channel`, `Sender`, `SyncSender`, `Receiver` and std's own error types -- built on a
//! `Mutex` and a `Condvar`, so that no thread ever spins waiting for another.
//!
//! ## Why not std's `mpsc`
//!
//! **std's channels wait for each other by spinning**, which is right on a desktop and wrong on
//! a core whose threads take turns by strict priority, as each of this board's two does. A
//! message goes in two steps: the sender claims a slot (an atomic compare-and-swap moves the
//! tail), then writes the message and marks the slot written. A receiver that finds a slot
//! claimed but not yet marked spins until it is. The unbounded channel's (std's
//! `sync/mpmc/list.rs`, `Slot::wait_write`) backs off into `thread::yield_now`, which ESP-IDF
//! answers with `vTaskDelay(0)`: it gives the core only to a task of the same priority or
//! higher. The bounded channel's (`array.rs`, `start_recv`) does not even yield.
//!
//! So when a thread of higher priority preempts a lower one **on the same core** between its two
//! steps and then reads the same channel, it spins for good: the lower thread, the only one that
//! can finish the message, never runs again. On this board the microphones' threads (10) and the
//! tower's (19) read the requests the main loop (6) sends them, all three on core 1. A spinning
//! tower or microphone thread starves everything under it on its core, the idle task too, and
//! the task watchdog restarts the board three seconds later.
//!
//! **Across the two cores** the spin ends, but only when the other core runs the lower thread
//! again, and it burns its own core meanwhile. The main loop, on core 1, reads every answer the
//! card's thread, on core 0, sends -- the telemetry block coming home after each write and a
//! save's answer among them -- and the card's thread runs under the Wi-Fi's tasks there: a
//! download's burst of them would hold the main loop spinning, its limits with it, for as long
//! as it lasts.
//!
//! **Seen on the stand** (2026-12-21, two dry runs on the firmware's single core of then, each
//! restarted by the task watchdog in its first minutes): in the second, the dump had the main loop
//! running in `vPortYield`, and on its stack the return addresses into `Slot::wait_write` from
//! `try_recv` on a save's answer channel, and into `yield_now` from `Slot::wait_write`. The card's
//! thread rarely sits between the two steps when the main loop's tick comes; both restarts
//! followed a window's end or a save, whose megabytes of PSRAM traffic likely leave the code
//! between the two steps to be fetched again from flash, which widens the gap.
//!
//! ## What is used instead
//!
//! **A `Mutex` around a queue, and a `Condvar` to wait on.** On ESP-IDF a std `Mutex` is a
//! pthread mutex, which is a FreeRTOS mutex with **priority inheritance**: a thread that finds
//! it held blocks, and lends its priority to the holder, which then finishes its few
//! instructions in the queue, lets go and drops back. Nobody spins; the worst a high thread
//! waits is a low one's push or pop, on its own core.
//!
//! **Across the two cores** the mutex works the same, and the wait can be longer. FreeRTOS's
//! dual-core kernel keeps its queues and their lists under its own lock, and lends a waiting
//! thread's priority to a holder on the other core as on its own: **the waiter's own priority, no
//! more**. A main loop (6) that finds a channel's lock held by the card's thread (5) lifts that
//! thread to 6 on core 0, above the card's, the web server's and the display's threads, but still
//! below ESP-Hosted's and lwIP's tasks (18) and esp_timer's (22); and the kernel does not interrupt
//! core 0 for it at once, so the holder runs again at core 0's next switch. So the main loop can
//! wait out a burst of the Wi-Fi's work there before the push or pop it waits for is done, as on
//! one core it waited out the same burst running on its own core. The threads above it on core 1,
//! the DShot line's, the tower's, the microphones' and the cell's, share no channel with core 0:
//! theirs run to and from the main loop alone (main.rs, "Two cores").
//!
//! **What crosses the cores, and in what order.** A message moves only under the lock, whose
//! take and release order every access to the queue on both cores, as a lock's acquire and
//! release do in Rust's memory model. The counts read without it are [`Receiver::try_recv`]'s:
//! `queued`, changed under the lock with `Release`, and `senders`, changed without it with
//! `AcqRel`. **`queued` is only a hint**: a count a step behind costs a look, never a message, as
//! the queue itself is read under the lock; its `Acquire` carries nothing that answer rests on.
//! **`senders` carries the one answer the counts give alone**, `Disconnected`, across the cores:
//! the senders' count is read first, with `Acquire`, and every sender's pushes happen before its
//! count goes down, with `Release` (the decrement's `AcqRel`); a read that finds the count's last
//! value, 0, sees every one of those pushes, as each change of the count is a read-modify-write
//! that carries the ones before it along (Rust's "release sequence"). `queued` read after it then
//! counts every message the senders left. With `Relaxed` in place of either `Acquire` or
//! `Release` there, `try_recv` could answer `Disconnected` with the last message still queued.
//!
//! **How it is tested** (crates/firmware_host, tests/channels.rs): both ends on threads of their
//! own, on a desktop's several cores, many thousands of times, check the order of the steps -- the
//! two loads of `try_recv` swapped fail there. They cannot check the orderings: an x86 desktop
//! keeps its loads and stores in order whatever the code asks, and the tests pass there with
//! `Relaxed` everywhere. **Miri**, Rust's interpreter, runs the same tests against Rust's own
//! memory model, where a `Relaxed` load may still return an older value
//! (`cargo +nightly miri test --test channels`): it fails them, in every one of 32 seeds tried,
//! with `try_recv`'s load of `senders` made `Relaxed`, and with the lock left out of
//! [`Shared::sender_gone`], a wake lost. The decrement's `Release` it does not catch: made
//! `Relaxed`, the tests still passed every seed tried, so that one rests on the argument above.
//!
//! **An empty channel is answered without the lock**: [`Receiver::try_recv`] reads two atomic
//! counts first, so the threads that look at a channel on every pass -- the tower's thousands
//! of times a second, each microphone's every 10 ms -- pay two loads while nothing waits, as
//! they did with std's.
//!
//! **Nothing allocates once the channel is made, for a bounded one**: its queue is reserved to
//! its bound, and the lock and the condition variables, which std allocates at their first use,
//! are used once here, so that a microphone's thread, whose loop never allocates, does not
//! allocate them at its first look either.
//!
//! **std's behaviour is kept where the firmware relies on it**: a send to a receiver that has
//! gone hands the message back in its error, and a receiver that goes drops the messages still
//! queued at once, as std's does -- a card job dropped unrun drops the channel inside it, so
//! that its sender gets the recordings back (crate::journal, `save`).

use std::collections::VecDeque;
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

// std's error types, re-exported: the firmware's `match` arms and its `{error}` words stay as
// they were. They are plain public types, which any code may build.
pub use std::sync::mpsc::{RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError};

/// **What both ends share**: the queue under its lock, the two conditions threads wait for, and
/// the counts read without the lock.
struct Shared<T> {
    queue: Mutex<VecDeque<T>>,
    /// A message arrived, or the last sender went: a waiting receiver looks again.
    ready: Condvar,
    /// Room came free in a bounded channel, or the receiver went: a waiting sender looks again.
    room: Condvar,
    /// The most messages a bounded channel holds; `None` for an unbounded one.
    bound: Option<usize>,
    /// Messages queued, kept beside the queue so that an empty channel is seen without the lock.
    queued: AtomicUsize,
    /// Senders still there, every clone counted.
    senders: AtomicUsize,
    /// Whether the receiver is still there.
    receiving: AtomicBool,
}

impl<T> Shared<T> {
    /// A channel's shared part, its lock and conditions used once (see the module's notes).
    fn new(bound: Option<usize>) -> Arc<Shared<T>> {
        let capacity = match bound {
            Some(bound) => bound,
            None => 0,
        };
        let shared = Arc::new(Shared {
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            ready: Condvar::new(),
            room: Condvar::new(),
            bound,
            queued: AtomicUsize::new(0),
            senders: AtomicUsize::new(1),
            receiving: AtomicBool::new(true),
        });
        // std makes a pthread mutex and condition variable at their first use: made here, on
        // the thread that makes the channel, rather than inside a loop that must not allocate.
        drop(shared.lock());
        shared.ready.notify_one();
        shared.room.notify_one();
        shared
    }

    /// **The queue, locked**: a poisoned lock is taken anyway, as readings.rs takes its own. A
    /// panic restarts this board, and a queue's push or pop cannot be left half done.
    fn lock(&self) -> MutexGuard<'_, VecDeque<T>> {
        match self.queue.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    /// **A message in**, the lock held: counted, and a waiting receiver woken.
    fn push(&self, queue: &mut VecDeque<T>, message: T) {
        queue.push_back(message);
        self.queued.fetch_add(1, Ordering::Release);
        self.ready.notify_one();
    }

    /// **The oldest message out**, the lock held: counted, and a waiting sender woken.
    fn pop(&self, queue: &mut VecDeque<T>) -> Option<T> {
        let Some(message) = queue.pop_front() else {
            return None;
        };
        self.queued.fetch_sub(1, Ordering::Release);
        self.room.notify_one();
        Some(message)
    }

    /// Whether a bounded channel has no room: an unbounded one always has.
    fn full(&self, queue: &VecDeque<T>) -> bool {
        match self.bound {
            Some(bound) => queue.len() >= bound,
            None => false,
        }
    }

    /// **One sender fewer**: the last one wakes a receiver waiting in `recv`, which then
    /// answers that every sender has gone. The lock is taken around the wake, so that it cannot
    /// fall between a receiver's look at the count and its wait.
    fn sender_gone(&self) {
        if self.senders.fetch_sub(1, Ordering::AcqRel) == 1 {
            let _queue = self.lock();
            self.ready.notify_all();
        }
    }

    /// **The receiver has gone**: senders are refused from now on, the messages still queued
    /// are dropped -- after the lock is let go, as dropping one may reach another channel --
    /// and a sender waiting for room is woken.
    fn receiver_gone(&self) {
        self.receiving.store(false, Ordering::Release);
        let left: VecDeque<T> = {
            let mut queue = self.lock();
            self.queued.store(0, Ordering::Release);
            self.room.notify_all();
            // `std::mem::take` moves the queue out, leaving an empty one in its place.
            std::mem::take(&mut *queue)
        };
        drop(left);
    }

    /// **A message sent**, waiting for room in a bounded channel; `Err` with the message when
    /// the receiver has gone.
    fn send(&self, message: T) -> Result<(), SendError<T>> {
        let mut queue = self.lock();
        loop {
            if !self.receiving.load(Ordering::Acquire) {
                return Err(SendError(message));
            }
            if !self.full(&queue) {
                self.push(&mut queue, message);
                return Ok(());
            }
            // `wait` lets the lock go while the thread sleeps, and takes it again before it
            // returns: the loop then looks again, as a wake is a reason to look, not a promise.
            queue = match self.room.wait(queue) {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    /// **A message sent if there is room now**; never waits for any.
    fn try_send(&self, message: T) -> Result<(), TrySendError<T>> {
        let mut queue = self.lock();
        if !self.receiving.load(Ordering::Acquire) {
            return Err(TrySendError::Disconnected(message));
        }
        if self.full(&queue) {
            return Err(TrySendError::Full(message));
        }
        self.push(&mut queue, message);
        Ok(())
    }
}

/// **The sending end of an unbounded channel**; cloned for a second sender. Sending never waits
/// for room.
pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

/// **The sending end of a bounded channel**; cloned for a second sender.
pub struct SyncSender<T> {
    shared: Arc<Shared<T>>,
}

/// **The receiving end**, one per channel.
pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
}

/// **An unbounded channel**, as std's `mpsc::channel`.
pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let shared = Shared::new(None);
    (Sender { shared: shared.clone() }, Receiver { shared })
}

/// **A channel of at most `bound` messages**, as std's `mpsc::sync_channel`. A bound of 0,
/// std's rendezvous, which nothing in the firmware asks for, holds one message here.
pub fn sync_channel<T>(bound: usize) -> (SyncSender<T>, Receiver<T>) {
    let shared = Shared::new(Some(bound.max(1)));
    (SyncSender { shared: shared.clone() }, Receiver { shared })
}

impl<T> Sender<T> {
    /// **Send a message**; `Err` with it when the receiver has gone.
    pub fn send(&self, message: T) -> Result<(), SendError<T>> {
        self.shared.send(message)
    }
}

impl<T> SyncSender<T> {
    /// **Send a message**, waiting while the channel is full; `Err` with it when the receiver
    /// has gone.
    pub fn send(&self, message: T) -> Result<(), SendError<T>> {
        self.shared.send(message)
    }

    /// **Send a message if there is room now**: `Full` or `Disconnected` with it otherwise.
    pub fn try_send(&self, message: T) -> Result<(), TrySendError<T>> {
        self.shared.try_send(message)
    }
}

impl<T> Receiver<T> {
    /// **The oldest message, if one is there now**; never waits. `Disconnected` once the
    /// channel is empty and every sender has gone.
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        // The count of senders first, then the queue's: a sender queues its message before it
        // goes, so a channel seen empty after every sender has gone stays empty.
        let senders = self.shared.senders.load(Ordering::Acquire);
        if self.shared.queued.load(Ordering::Acquire) == 0 {
            return match senders {
                0 => Err(TryRecvError::Disconnected),
                _ => Err(TryRecvError::Empty),
            };
        }
        let mut queue = self.shared.lock();
        match self.shared.pop(&mut queue) {
            Some(message) => Ok(message),
            None => match self.shared.senders.load(Ordering::Acquire) {
                0 => Err(TryRecvError::Disconnected),
                _ => Err(TryRecvError::Empty),
            },
        }
    }

    /// **The oldest message, waiting for one**; `Err` once the channel is empty and every
    /// sender has gone.
    pub fn recv(&self) -> Result<T, RecvError> {
        let mut queue = self.shared.lock();
        loop {
            if let Some(message) = self.shared.pop(&mut queue) {
                return Ok(message);
            }
            if self.shared.senders.load(Ordering::Acquire) == 0 {
                return Err(RecvError);
            }
            queue = match self.shared.ready.wait(queue) {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
        }
    }

    /// **The oldest message, waiting at most `timeout`** for one: `Timeout` when none came,
    /// `Disconnected` once the channel is empty and every sender has gone.
    pub fn recv_timeout(&self, timeout: Duration) -> Result<T, RecvTimeoutError> {
        // The deadline on the monotonic clock: a wait may end early or late (ESP-IDF's times
        // a condition variable's wait by the wall clock, which `time` sets), so each wake
        // measures what is left. A timeout past what `Instant` can hold waits with no deadline,
        // as std's does: `+` would panic there, `checked_add` answers `None`.
        let deadline = match Instant::now().checked_add(timeout) {
            Some(deadline) => deadline,
            None => {
                return match self.recv() {
                    Ok(message) => Ok(message),
                    Err(RecvError) => Err(RecvTimeoutError::Disconnected),
                };
            }
        };
        let mut queue = self.shared.lock();
        loop {
            if let Some(message) = self.shared.pop(&mut queue) {
                return Ok(message);
            }
            if self.shared.senders.load(Ordering::Acquire) == 0 {
                return Err(RecvTimeoutError::Disconnected);
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(RecvTimeoutError::Timeout);
            }
            queue = match self.shared.ready.wait_timeout(queue, deadline - now) {
                Ok((guard, _)) => guard,
                Err(poisoned) => poisoned.into_inner().0,
            };
        }
    }

    /// **Every message there now**, oldest first, without waiting: std's `try_iter`.
    pub fn try_iter(&self) -> TryIter<'_, T> {
        TryIter { receiver: self }
    }

    /// **Every message as it comes**, waiting for each, until every sender has gone.
    #[allow(dead_code)]
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { receiver: self }
    }
}

/// [`Receiver::try_iter`]'s iterator: it ends at the first look that finds nothing.
pub struct TryIter<'a, T> {
    receiver: &'a Receiver<T>,
}

impl<T> Iterator for TryIter<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        match self.receiver.try_recv() {
            Ok(message) => Some(message),
            Err(_) => None,
        }
    }
}

/// [`Receiver::iter`]'s iterator: it ends when every sender has gone.
pub struct Iter<'a, T> {
    receiver: &'a Receiver<T>,
}

impl<T> Iterator for Iter<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        match self.receiver.recv() {
            Ok(message) => Some(message),
            Err(_) => None,
        }
    }
}

/// The iterator a `for` loop over a `Receiver` itself takes, as the card's thread runs its
/// jobs: it owns the receiver and ends when every sender has gone.
pub struct IntoIter<T> {
    receiver: Receiver<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        match self.receiver.recv() {
            Ok(message) => Some(message),
            Err(_) => None,
        }
    }
}

// `IntoIterator` is what a `for` loop calls on what it is given: `for job in incoming` takes the
// receiver by value, `for job in &incoming` borrows it.
impl<T> IntoIterator for Receiver<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        IntoIter { receiver: self }
    }
}

impl<'a, T> IntoIterator for &'a Receiver<T> {
    type Item = T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        Iter { receiver: self }
    }
}

// A clone is one more sender of the same channel, counted, so that the receiver knows when the
// last has gone. `#[derive(Clone)]` would ask `T: Clone`, which a sender does not need.
impl<T> Clone for Sender<T> {
    fn clone(&self) -> Sender<T> {
        self.shared.senders.fetch_add(1, Ordering::AcqRel);
        Sender { shared: self.shared.clone() }
    }
}

impl<T> Clone for SyncSender<T> {
    fn clone(&self) -> SyncSender<T> {
        self.shared.senders.fetch_add(1, Ordering::AcqRel);
        SyncSender { shared: self.shared.clone() }
    }
}

// `Drop` runs when an end goes out of scope: each sender counts itself out, the receiver
// closes the channel.
impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.shared.sender_gone();
    }
}

impl<T> Drop for SyncSender<T> {
    fn drop(&mut self) {
        self.shared.sender_gone();
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.shared.receiver_gone();
    }
}

// Printed as std prints its own, without the messages: a struct that derives `Debug` may hold
// an end.
impl<T> fmt::Debug for Sender<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Sender { .. }")
    }
}

impl<T> fmt::Debug for SyncSender<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SyncSender { .. }")
    }
}

impl<T> fmt::Debug for Receiver<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Receiver { .. }")
    }
}
