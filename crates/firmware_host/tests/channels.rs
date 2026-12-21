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
//! What the desktop cannot show is the reason for the module, one core with strict priorities:
//! channels.rs's notes argue it from std's source.

use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use firmware_host::channels::{
    self, RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError,
};

/// A little longer than a thread takes to start and block: the waits below are about order,
/// not speed.
const MOMENT: Duration = Duration::from_millis(50);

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
    const EACH: usize = 10_000;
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
