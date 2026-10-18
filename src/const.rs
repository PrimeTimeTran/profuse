use std::sync::atomic::AtomicU64;

pub static EVENT_ID: AtomicU64 = AtomicU64::new(1);
pub static NEXT_RECEIVER_ID: AtomicU64 = AtomicU64::new(0);
