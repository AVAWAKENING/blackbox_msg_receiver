use parking_lot::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

struct TimeWindow {
    packet_count: u64,
    start_time: Instant,
}

pub struct NetworkStats {
    total_packet_count: AtomicU64,
    window: Mutex<TimeWindow>,
    current_frequency: Mutex<f64>,
    last_update: Mutex<Instant>,
}

impl NetworkStats {
    pub fn new() -> Self {
        Self {
            total_packet_count: AtomicU64::new(0),
            window: Mutex::new(TimeWindow {
                packet_count: 0,
                start_time: Instant::now(),
            }),
            current_frequency: Mutex::new(0.0),
            last_update: Mutex::new(Instant::now()),
        }
    }

    pub fn record_packet(&self, _byte_len: usize) {
        self.total_packet_count.fetch_add(1, Ordering::Relaxed);
        self.window.lock().packet_count += 1;
    }

    pub fn update_frequency(&self) -> f64 {
        let mut window = self.window.lock();
        let mut last_update = self.last_update.lock();
        let mut current_freq = self.current_frequency.lock();

        let now = Instant::now();
        let elapsed = window.start_time.elapsed().as_secs_f64();

        if elapsed >= 1.0 {
            *current_freq = window.packet_count as f64 / elapsed;
            window.packet_count = 0;
            window.start_time = now;
        }

        *last_update = now;
        *current_freq
    }

    pub fn packet_count(&self) -> u64 {
        self.total_packet_count.load(Ordering::Relaxed)
    }
}

impl Default for NetworkStats {
    fn default() -> Self {
        Self::new()
    }
}
