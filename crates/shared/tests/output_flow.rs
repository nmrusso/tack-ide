//! The wait of a producer whose reader is slow, and every way out of it.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use shared::{OutputFlow, OutputFlows};

const LIMIT: usize = 512 * 1024;
const CHUNK: usize = 4096;
const WEIGHT: usize = CHUNK + OutputFlow::MESSAGE_OVERHEAD;
/// Only reached when a wait never ends.
const DEADLINE: Duration = Duration::from_secs(10);

/// Sends chunks until the flow is full, without ever waiting; how many it sent.
fn fill(flow: &OutputFlow) -> u32 {
    let chunks = LIMIT.div_ceil(WEIGHT);
    for _ in 0..chunks {
        assert!(flow.admit(CHUNK));
    }
    u32::try_from(chunks).expect("few chunks")
}

/// One more chunk from a thread of its own; its answer arrives once it stops waiting.
fn waiting_send(flow: &Arc<OutputFlow>) -> mpsc::Receiver<bool> {
    let (answer, answered) = mpsc::channel();
    let flow = flow.clone();
    thread::spawn(move || answer.send(flow.admit(CHUNK)));
    answered
}

fn is_waiting(answered: &mpsc::Receiver<bool>) -> bool {
    matches!(
        answered.recv_timeout(Duration::from_millis(50)),
        Err(mpsc::RecvTimeoutError::Timeout)
    )
}

#[test]
fn a_full_flow_waits_until_its_reader_takes_something() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    fill(&flow);
    let answered = waiting_send(&flow);
    assert!(is_waiting(&answered));

    flow.take(1);

    assert_eq!(answered.recv_timeout(DEADLINE), Ok(true));
}

#[test]
fn a_late_or_impossible_count_changes_nothing() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    let sent = fill(&flow);
    flow.take(2);
    assert!(flow.admit(CHUNK) && flow.admit(CHUNK));
    let answered = waiting_send(&flow);

    flow.take(1); // overtaken by the 2
    flow.take(2); // said twice
    flow.take(sent + 100); // more than was ever sent
    assert!(is_waiting(&answered));

    flow.take(3);
    assert_eq!(answered.recv_timeout(DEADLINE), Ok(true));
}

#[test]
fn a_process_that_ends_waits_no_more_and_the_rest_of_its_output_goes() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    fill(&flow);
    let answered = waiting_send(&flow);

    flow.finish();

    assert_eq!(answered.recv_timeout(DEADLINE), Ok(true));
    for _ in 0..16 {
        assert!(flow.admit(CHUNK), "what its PTY still held");
    }
}

#[test]
fn what_still_prints_after_the_end_is_limited_too() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    fill(&flow);
    flow.finish();
    fill(&flow);

    let answered = waiting_send(&flow);
    flow.finish();
    assert!(is_waiting(&answered), "the end counts once");

    flow.close();
    assert_eq!(answered.recv_timeout(DEADLINE), Ok(false));
}

#[test]
fn a_closed_flow_lets_the_waiting_send_go_and_refuses_the_next() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    fill(&flow);
    let answered = waiting_send(&flow);

    flow.close();

    assert_eq!(answered.recv_timeout(DEADLINE), Ok(false));
    assert!(!flow.admit(CHUNK));
    assert!(!flow.admit_now(CHUNK));
}

#[test]
fn a_message_larger_than_the_limit_goes_alone() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    assert!(flow.admit(LIMIT * 4));
    let answered = waiting_send(&flow);
    assert!(is_waiting(&answered));

    flow.take(1);

    assert_eq!(answered.recv_timeout(DEADLINE), Ok(true));
}

#[test]
fn a_message_that_is_not_output_never_waits() {
    let flow = OutputFlow::new(LIMIT);
    fill(&flow);

    assert!(flow.admit_now(CHUNK));
}

#[test]
fn many_tiny_messages_fill_it_as_well() {
    let flow = Arc::new(OutputFlow::new(LIMIT));
    let sent = Arc::new(AtomicUsize::new(0));
    let producer = {
        let (flow, sent) = (flow.clone(), sent.clone());
        thread::spawn(move || {
            while flow.admit(1) {
                sent.fetch_add(1, Ordering::SeqCst);
            }
        })
    };
    let most = LIMIT.div_ceil(OutputFlow::MESSAGE_OVERHEAD);
    while sent.load(Ordering::SeqCst) < LIMIT / (OutputFlow::MESSAGE_OVERHEAD + 1) {
        thread::yield_now();
    }

    flow.close();
    producer.join().expect("producer ended");

    assert!(sent.load(Ordering::SeqCst) <= most);
}

/// A reader that only answers in batches (the page) never leaves a producer waiting for the
/// rest of a batch, whatever the sizes and however small the limit asked for.
#[test]
fn a_reader_that_answers_in_batches_never_leaves_the_producer_waiting() {
    for size in [1, 700, CHUNK, 16 * 1024, 3 * 1024 * 1024] {
        let flow = Arc::new(OutputFlow::new(0));
        let (sent, arrived) = mpsc::channel();
        const MESSAGES: u32 = 2_000;
        let producer = {
            let flow = flow.clone();
            thread::spawn(move || {
                for _ in 0..MESSAGES {
                    assert!(flow.admit(size));
                    sent.send(()).expect("reader");
                }
            })
        };
        let (mut taken, mut said, mut bytes) = (0, 0, 0);
        while taken < MESSAGES {
            arrived.recv_timeout(DEADLINE).expect("the next message");
            taken += 1;
            bytes += size;
            if taken - said >= OutputFlow::TAKE_EVERY_MESSAGES
                || bytes >= OutputFlow::TAKE_EVERY_BYTES
            {
                flow.take(taken);
                (said, bytes) = (taken, 0);
            }
        }
        producer.join().expect("producer ended");
    }
}

#[test]
fn a_flow_is_found_by_its_channel_while_it_lives() {
    let flows = OutputFlows::default();
    let first = flows.open(7, LIMIT);
    let second = flows.open(8, LIMIT);
    fill(&first);
    fill(&second);
    let first_waits = waiting_send(&first);
    let second_waits = waiting_send(&second);

    flows.take(7, 1);
    flows.take(99, 1);

    assert_eq!(first_waits.recv_timeout(DEADLINE), Ok(true));
    assert!(is_waiting(&second_waits));
    assert_eq!(flows.close_all(), 2);
    assert_eq!(second_waits.recv_timeout(DEADLINE), Ok(false));
    assert_eq!(flows.close_all(), 0, "closed once");
}

#[test]
fn a_channel_opened_again_lets_the_one_before_go() {
    let flows = OutputFlows::default();
    let first = flows.open(7, LIMIT);
    fill(&first);
    let answered = waiting_send(&first);

    let second = flows.open(7, LIMIT);

    assert_eq!(answered.recv_timeout(DEADLINE), Ok(false));
    assert!(second.admit(CHUNK));
    drop(second);
    assert_eq!(flows.close_all(), 0, "a dropped flow is not kept");
}
