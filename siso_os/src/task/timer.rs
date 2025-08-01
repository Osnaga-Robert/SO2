use core::sync::atomic::{AtomicU64, Ordering};
use conquer_once::spin::OnceCell;
use crossbeam_queue::ArrayQueue;
use futures_util::stream::Stream;
use futures_util::task::AtomicWaker;
use core::task::{Poll, Context};
use core::pin::Pin;

static TIMER_QUEUE: OnceCell<ArrayQueue<u64>> = OnceCell::uninit();
static WAKER: AtomicWaker = AtomicWaker::new();
static TICK_COUNT: AtomicU64 = AtomicU64::new(0);

pub fn init_timer_queue() {
    TIMER_QUEUE.try_init_once(|| ArrayQueue::new(100)).unwrap();
}

pub fn add_timer_tick() {
    let tick = TICK_COUNT.fetch_add(1, Ordering::SeqCst);
    if let Ok(queue) = TIMER_QUEUE.try_get() {
        if queue.push(tick).is_ok() {
            WAKER.wake();
        }
    }
}

pub fn get_ticks() -> u64 {
    TICK_COUNT.load(Ordering::Relaxed)
}

pub struct TimerStream;

impl TimerStream {
    pub fn new() -> Self {
        init_timer_queue();
        TimerStream
    }
}

impl Stream for TimerStream {
    type Item = u64;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let queue = TIMER_QUEUE.try_get().unwrap();

        if let Some(tick) = queue.pop() {
            return Poll::Ready(Some(tick));
        }

        WAKER.register(cx.waker());

        match queue.pop() {
            Some(tick) => {
                WAKER.take();
                Poll::Ready(Some(tick))
            }
            None => Poll::Pending,
        }
    }
}
