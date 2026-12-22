//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's channels.rs on the desktop**: std's `mpsc` interface on a lock and a
//! condition variable, which the firmware uses in place of std's spinning channels. Each test is
//! one of std's promises the firmware relies on: the order kept; a bounded channel's room; a
//! message handed back to its sender when nobody can take it; the end of a channel when its
//! last sender goes, seen by `try_recv`, `recv`, `recv_timeout` and a `for` loop alike; and the
//! messages a receiver leaves dropped as it goes, which is how a card job dropped unrun gives
//! its recordings back.
//!
//! **Both ends on threads of their own**, as the board's main loop on core 1 and its card's thread
//! on core 0 are: on a desktop of several cores the threads run at once, so the steps of a push and
//! a look can meet in every order, which the tests below drive many thousands of times: a
//! receiver that polls with `try_recv` sees every message once, in order, and the end only after
//! the last; a request and its answer cross between two threads with no wake lost; a receiver
//! waiting in `recv` is woken when the last sender goes; a sender waiting for room is let go when
//! the receiver goes. That checks the order of the steps.
//!
//! **The memory orderings need Miri**, Rust's interpreter: an x86 desktop keeps loads and stores in
//! order whatever the code asks, so these tests pass there with every `Acquire` and `Release` of
//! channels.rs made `Relaxed`, which the P4's RISC-V cores would not forgive. Miri runs the same
//! tests against Rust's own memory model, where a `Relaxed` load may still return an older value,
//! and decides at random which thread takes each next step; each test then runs a few rounds
//! (`rounds`), and a wake lost shows as a deadlock, which Miri reports, or as a wait run to its
//! timeout. channels.rs's notes say which of its orderings Miri catches. Its seed picks the
//! interleaving, so several seeds look further:
//!
//! ```text
//! MIRIFLAGS="-Zmiri-many-seeds=0..8" cargo +nightly miri test --test channels
//! ```
//!
//! What neither can show is the reason for the module, a core's threads taking turns by strict
//! priority: channels.rs's notes argue it from std's source.

use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use firmware_host::channels::{
    self, RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError,
};

/// A little longer than a thread takes to start and block: the waits below are about order,
/// not speed.
const MOMENT: Duration = Duration::from_millis(50);

/// **How many times a test meets its two threads**: many thousands on the desktop, where the
/// threads run at once and two steps meet in a rare order only now and then; a few under Miri,
/// which runs every step itself, slowly, and picks at random which thread takes the next, so that
/// a few rounds already meet the steps in many orders. `cfg!(miri)` is `true` only when Miri runs
/// the test; a `const fn`, so that a count can size a constant.
const fn rounds(desktop: u32, under_miri: u32) -> u32 {
    match cfg!(miri) {
        true => under_miri,
        false => desktop,
    }
}

#[test]
fn messages_come_out_in_the_order_they_went_in() {
    let (sender, receiver) = channels::channel();
    for number in 0..100 {
        assert!(sender.send(number).is_ok());
    }
    for number in 0..100 {
        assert_eq!(receiver.try_recv(), Ok(number));
    }
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
}

#[test]
fn a_bounded_channel_refuses_a_message_past_its_bound_and_hands_it_back() {
    let (sender, receiver) = channels::sync_channel(2);
    assert_eq!(sender.try_send("first"), Ok(()));
    assert_eq!(sender.try_send("second"), Ok(()));
    assert_eq!(sender.try_send("third"), Err(TrySendError::Full("third")));
    assert_eq!(receiver.try_recv(), Ok("first"));
    assert_eq!(sender.try_send("third"), Ok(()));
    assert_eq!(receiver.try_recv(), Ok("second"));
    assert_eq!(receiver.try_recv(), Ok("third"));
}

#[test]
fn a_bound_of_zero_holds_one_message() {
    let (sender, receiver) = channels::sync_channel(0);
    assert_eq!(sender.try_send(1), Ok(()));
    assert_eq!(sender.try_send(2), Err(TrySendError::Full(2)));
    assert_eq!(receiver.try_recv(), Ok(1));
}

#[test]
fn a_message_to_a_receiver_that_has_gone_comes_back_in_the_error() {
    let (sender, receiver) = channels::channel::<String>();
    drop(receiver);
    assert_eq!(
        sender.send("lost".to_string()),
        Err(SendError("lost".to_string()))
    );

    let (sender, receiver) = channels::sync_channel::<String>(1);
    drop(receiver);
    assert_eq!(
        sender.try_send("lost".to_string()),
        Err(TrySendError::Disconnected("lost".to_string()))
    );
    assert_eq!(
        sender.send("lost".to_string()),
        Err(SendError("lost".to_string()))
    );
}

#[test]
fn a_channel_is_empty_while_a_sender_is_there_and_disconnected_once_drained_after_the_last() {
    let (sender, receiver) = channels::channel();
    let second = sender.clone();
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
    assert!(second.send(7).is_ok());
    drop(second);
    drop(sender);
    // What was sent before the last sender went still comes out first.
    assert_eq!(receiver.try_recv(), Ok(7));
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Disconnected));
}

#[test]
fn recv_waits_for_a_message_sent_from_another_thread() {
    let (sender, receiver) = channels::channel();
    let started = Instant::now();
    let sending = thread::spawn(move || {
        thread::sleep(MOMENT);
        sender.send(42).is_ok()
    });
    assert_eq!(receiver.recv(), Ok(42));
    assert!(started.elapsed() >= MOMENT);
    assert!(matches!(sending.join(), Ok(true)));
}

#[test]
fn recv_ends_when_the_last_sender_goes() {
    let (sender, receiver) = channels::channel::<u32>();
    let clones: Vec<_> = (0..3).map(|_| sender.clone()).collect();
    drop(sender);
    let dropping = thread::spawn(move || {
        thread::sleep(MOMENT);
        drop(clones);
    });
    assert_eq!(receiver.recv(), Err(RecvError));
    assert!(dropping.join().is_ok());
}

#[test]
fn recv_timeout_times_out_and_then_takes_a_late_message() {
    let (sender, receiver) = channels::sync_channel(1);
    let started = Instant::now();
    assert_eq!(
        receiver.recv_timeout(MOMENT),
        Err(RecvTimeoutError::Timeout)
    );
    assert!(started.elapsed() >= MOMENT);
    let sending = thread::spawn(move || {
        thread::sleep(MOMENT);
        let sent = sender.send("late").is_ok();
        // Held until after the receive, so that the end of the channel is not what it sees.
        thread::sleep(MOMENT);
        sent
    });
    assert_eq!(receiver.recv_timeout(Duration::from_secs(5)), Ok("late"));
    assert!(matches!(sending.join(), Ok(true)));
    assert_eq!(
        receiver.recv_timeout(MOMENT),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn a_timeout_too_long_for_the_clock_waits_with_no_deadline() {
    // `Duration::MAX` from now is past what an `Instant` holds: std waits with no deadline then,
    // where a plain `+` would panic.
    let (sender, receiver) = channels::channel();
    assert!(sender.send(7).is_ok());
    assert_eq!(receiver.recv_timeout(Duration::MAX), Ok(7));
    drop(sender);
    assert_eq!(
        receiver.recv_timeout(Duration::MAX),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn a_for_loop_over_the_receiver_runs_every_message_then_ends_with_the_senders() {
    // As the card's thread runs its jobs: `for job in incoming` until every sender has gone.
    let (sender, receiver) = channels::channel::<u32>();
    let running = thread::spawn(move || {
        let mut sum = 0;
        for number in receiver {
            sum += number;
        }
        sum
    });
    for number in 1..=10 {
        assert!(sender.send(number).is_ok());
    }
    drop(sender);
    assert!(matches!(running.join(), Ok(55)));
}

#[test]
fn try_iter_takes_what_is_there_and_stops() {
    let (sender, receiver) = channels::sync_channel(64);
    for number in 0..5 {
        assert!(sender.try_send(number).is_ok());
    }
    let taken: Vec<u32> = receiver.try_iter().collect();
    assert_eq!(taken, vec![0, 1, 2, 3, 4]);
    assert_eq!(receiver.try_iter().count(), 0);
    // The sender is still there: the channel is empty, not ended.
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
}

#[test]
fn a_receiver_that_goes_drops_the_messages_left_in_it_at_once() {
    // A card job holds the receiving end of its recordings' hand-over (journal.rs, `save`): when
    // the card's thread goes, its queue of jobs goes with it, and the hand-over must then fail,
    // so that the recordings come home. Here a queued message holds a receiver in the same way.
    let (jobs, incoming) = channels::channel::<channels::Receiver<&str>>();
    let (hand_over, handed) = channels::channel::<&str>();
    assert!(jobs.send(handed).is_ok());
    drop(incoming);
    assert_eq!(hand_over.send("recordings"), Err(SendError("recordings")));
    // The jobs' sender, still held, is refused too.
    let (_, spare) = channels::channel::<&str>();
    assert!(jobs.send(spare).is_err());
}

#[test]
fn a_full_channel_makes_send_wait_for_room() {
    let (sender, receiver) = channels::sync_channel(1);
    assert!(sender.send(1).is_ok());
    let started = Instant::now();
    let sending = thread::spawn(move || {
        // Waits until the receiver below takes the first message.
        let sent = sender.send(2).is_ok();
        (sent, started.elapsed())
    });
    thread::sleep(MOMENT);
    assert_eq!(receiver.recv(), Ok(1));
    assert_eq!(receiver.recv(), Ok(2));
    match sending.join() {
        Ok((sent, waited)) => {
            assert!(sent);
            assert!(waited >= MOMENT);
        }
        Err(_) => panic!("the sending thread panicked"),
    }
}

#[test]
fn many_senders_on_many_threads_each_message_arrives_once() {
    const THREADS: usize = 8;
    // `as usize`: a count of messages, far inside either type.
    const EACH: usize = rounds(10_000, 20) as usize;
    let (sender, receiver) = channels::sync_channel::<usize>(16);
    // All start together, so that they meet in the channel as much as they can.
    let barrier = Arc::new(Barrier::new(THREADS));
    let mut threads = Vec::new();
    for thread_number in 0..THREADS {
        let sender = sender.clone();
        let barrier = barrier.clone();
        threads.push(thread::spawn(move || {
            barrier.wait();
            for index in 0..EACH {
                if sender.send(thread_number * EACH + index).is_err() {
                    return false;
                }
            }
            true
        }));
    }
    drop(sender);
    let mut seen = vec![false; THREADS * EACH];
    // Each thread's own messages in its own order: the last seen from each, to compare with.
    let mut last = [None; THREADS];
    for message in &receiver {
        assert!(!seen[message], "{message} arrived twice");
        seen[message] = true;
        let thread_number = message / EACH;
        if let Some(previous) = last[thread_number] {
            assert!(
                message > previous,
                "thread {thread_number}'s messages out of order"
            );
        }
        last[thread_number] = Some(message);
    }
    for joined in threads {
        assert!(matches!(joined.join(), Ok(true)));
    }
    assert!(seen.iter().all(|arrived| *arrived));
}

/// **A receiver that polls with `try_recv`, while the sender sends on another thread**, as the
/// main loop polls the card's answers: every message arrives once and in order, and
/// `Disconnected` comes only after the last, though the counts it looks at first are read without
/// the lock.
#[test]
fn polling_on_one_thread_while_another_sends_sees_every_message_then_the_end() {
    const MESSAGES: u32 = rounds(200_000, 200);
    let (sender, receiver) = channels::channel::<u32>();
    let sending = thread::spawn(move || {
        for number in 0..MESSAGES {
            if sender.send(number).is_err() {
                return false;
            }
        }
        // The sender goes here, its last message already queued.
        true
    });
    let mut next = 0;
    loop {
        match receiver.try_recv() {
            Ok(number) => {
                assert_eq!(number, next, "a message out of order, or lost");
                next += 1;
            }
            Err(TryRecvError::Empty) => std::hint::spin_loop(),
            Err(TryRecvError::Disconnected) => break,
        }
    }
    assert_eq!(next, MESSAGES, "the end came before the last message");
    assert!(matches!(sending.join(), Ok(true)));
}

/// **The end never overtakes the last message**: a sender that sends once and goes, on a thread
/// of its own, again and again, each time against a receiver polling on this one. A
/// `Disconnected` read before the message would lose it; channels.rs's notes say why it cannot.
#[test]
fn the_end_never_overtakes_the_last_message() {
    for round in 0..rounds(100_000, 30) {
        let (sender, receiver) = channels::channel::<u32>();
        let sending = thread::spawn(move || {
            let _ = sender.send(round);
        });
        let mut got = None;
        loop {
            match receiver.try_recv() {
                Ok(number) => got = Some(number),
                Err(TryRecvError::Empty) => std::hint::spin_loop(),
                Err(TryRecvError::Disconnected) => break,
            }
        }
        assert_eq!(
            got,
            Some(round),
            "round {round}: the end before the message"
        );
        assert!(sending.join().is_ok());
    }
}

/// **A request and its answer, across two threads**, as the main loop asks the card's thread
/// and waits for its answer: each request on a bounded channel of one, each answer back on a
/// channel of its own kind; no wake is lost, so no wait comes near its timeout.
#[test]
fn requests_and_answers_cross_between_two_threads_with_no_wake_lost() {
    const ROUNDS: u32 = rounds(20_000, 50);
    let (requests, incoming) = channels::sync_channel::<u32>(1);
    let (answers, answered) = channels::sync_channel::<u32>(1);
    let worker = thread::spawn(move || {
        // A `for` over the receiver: each request in turn, until the asker goes.
        for request in &incoming {
            if answers.send(request * 2).is_err() {
                return;
            }
        }
    });
    for round in 0..ROUNDS {
        assert!(requests.send(round).is_ok());
        match answered.recv_timeout(Duration::from_secs(5)) {
            Ok(answer) => assert_eq!(answer, round * 2),
            Err(error) => panic!("round {round}: no answer ({error:?})"),
        }
    }
    drop(requests);
    assert!(worker.join().is_ok());
}

/// **The last sender going on another thread wakes a receiver waiting for a message**, as the
/// card's thread waits in `for job in incoming` for the main loop's next job. channels.rs's
/// `sender_gone` sends that wake under the queue's lock: sent without it, it could fall between
/// the receiver's look at the count of senders and its wait, and be lost. The window is a few
/// instructions wide, so both threads leave a barrier together, each a step from its part, to
/// meet in it as often as they can; the desktop still meets it rarely, Miri over several seeds.
/// **A lost wake shows as time**: the wait then runs to its timeout, and `recv_timeout`, looking
/// again, finds the end all the same, so the test asks for the end well before the timeout, never
/// hanging as a wait with none would.
#[test]
fn a_waiting_receiver_is_woken_when_the_last_sender_goes_on_another_thread() {
    const PATIENCE: Duration = Duration::from_secs(5);
    for round in 0..rounds(20_000, 40) {
        let (sender, receiver) = channels::channel::<u32>();
        let start = Arc::new(Barrier::new(2));
        let receiver_start = start.clone();
        let waiting = thread::spawn(move || {
            receiver_start.wait();
            let started = Instant::now();
            let answer = receiver.recv_timeout(PATIENCE);
            (answer, started.elapsed())
        });
        start.wait();
        drop(sender);
        // `join` hands back what the thread answered, in an `Ok`, or its panic, in an `Err`.
        match waiting.join() {
            Ok((Err(RecvTimeoutError::Disconnected), waited)) if waited < PATIENCE => {}
            Ok((Err(RecvTimeoutError::Disconnected), waited)) => {
                panic!("round {round}: the end came only after {waited:?}, the wake lost")
            }
            other => panic!("round {round}: {other:?} in place of the end"),
        }
    }
}

/// **A sender waiting for room is let go when the receiver goes**, on another thread, its message
/// handed back: a full channel never holds a sender for good.
#[test]
fn a_sender_waiting_for_room_is_let_go_when_the_receiver_goes() {
    let (sender, receiver) = channels::sync_channel(1);
    assert!(sender.send("first").is_ok());
    let sending = thread::spawn(move || sender.send("second"));
    // Long enough for the sender to be waiting for room.
    thread::sleep(MOMENT);
    drop(receiver);
    match sending.join() {
        Ok(sent) => assert_eq!(sent, Err(SendError("second"))),
        Err(_) => panic!("the sending thread panicked"),
    }
}
