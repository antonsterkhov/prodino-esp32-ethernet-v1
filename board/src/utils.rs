//! Вспомогательные функции и утилиты

use esp_hal::time::{Duration, Instant};
use rand_core::{RngCore, impls};

/// Функция задержки в миллисекундах
pub fn delay_ms(ms: u64) {
    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(ms) {}
}

/// Получить монотонное время в секундах
pub fn monotonic_sec() -> u32 {
    Instant::now().duration_since_epoch().as_secs() as u32
}

/// Простой генератор случайных чисел для DHCP
pub struct CountingRng(pub u64);

impl RngCore for CountingRng {
    fn next_u32(&mut self) -> u32 {
        self.next_u64() as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }

    fn fill_bytes(&mut self, dst: &mut [u8]) {
        impls::fill_bytes_via_next(self, dst)
    }
}
