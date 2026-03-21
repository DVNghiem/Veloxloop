use bytes::BytesMut;
use std::cell::RefCell;

/// Buffer size tiers for optimal reuse across different workloads
const SMALL_BUF_SIZE: usize = 8 * 1024;     // 8 KB - small requests
const MEDIUM_BUF_SIZE: usize = 64 * 1024;   // 64 KB - typical reads
const LARGE_BUF_SIZE: usize = 128 * 1024;   // 128 KB - large transfers
/// Maximum number of buffers to keep in each pool tier per thread
const MAX_POOL_SIZE: usize = 32;

thread_local! {
    static POOL_SMALL: RefCell<Vec<BytesMut>> = RefCell::new(Vec::with_capacity(MAX_POOL_SIZE));
    static POOL_MEDIUM: RefCell<Vec<BytesMut>> = RefCell::new(Vec::with_capacity(MAX_POOL_SIZE));
    static POOL_LARGE: RefCell<Vec<BytesMut>> = RefCell::new(Vec::with_capacity(MAX_POOL_SIZE));
}

/// A thread-local multi-tier buffer pool for managing BytesMut buffers.
/// Uses size-tiered pools to maximize reuse across different workload patterns.
pub struct BufferPool;

impl BufferPool {
    /// Acquire a buffer from the default (large) pool or create a new one.
    #[inline]
    pub fn acquire() -> BytesMut {
        Self::acquire_sized(LARGE_BUF_SIZE)
    }

    /// Acquire a buffer of at least the given size from the appropriate pool tier.
    #[inline]
    pub fn acquire_sized(hint: usize) -> BytesMut {
        if hint <= SMALL_BUF_SIZE {
            Self::acquire_from_pool(&POOL_SMALL, SMALL_BUF_SIZE)
        } else if hint <= MEDIUM_BUF_SIZE {
            Self::acquire_from_pool(&POOL_MEDIUM, MEDIUM_BUF_SIZE)
        } else {
            Self::acquire_from_pool(&POOL_LARGE, LARGE_BUF_SIZE)
        }
    }

    #[inline]
    fn acquire_from_pool(
        pool: &'static std::thread::LocalKey<RefCell<Vec<BytesMut>>>,
        default_cap: usize,
    ) -> BytesMut {
        pool.with(|p| {
            let mut pool = p.borrow_mut();
            if let Some(mut buf) = pool.pop() {
                buf.clear();
                buf
            } else {
                BytesMut::with_capacity(default_cap)
            }
        })
    }

    /// Release a buffer back to the appropriate pool tier.
    #[inline]
    pub fn release(buf: BytesMut) {
        let cap = buf.capacity();
        if cap >= LARGE_BUF_SIZE {
            // Large tier: accept up to 2x to avoid waste
            if cap <= LARGE_BUF_SIZE * 2 {
                Self::release_to_pool(&POOL_LARGE, buf);
            }
        } else if cap >= MEDIUM_BUF_SIZE {
            if cap <= MEDIUM_BUF_SIZE * 2 {
                Self::release_to_pool(&POOL_MEDIUM, buf);
            }
        } else if cap >= SMALL_BUF_SIZE {
            if cap <= SMALL_BUF_SIZE * 2 {
                Self::release_to_pool(&POOL_SMALL, buf);
            }
        }
        // Buffers that are too small or too large are dropped naturally
    }

    #[inline]
    fn release_to_pool(
        pool: &'static std::thread::LocalKey<RefCell<Vec<BytesMut>>>,
        buf: BytesMut,
    ) {
        pool.with(|p| {
            let mut pool = p.borrow_mut();
            if pool.len() < MAX_POOL_SIZE {
                pool.push(buf);
            }
        });
    }
}
