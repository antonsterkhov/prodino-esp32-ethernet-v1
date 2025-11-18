//! NTP клиент для синхронизации времени

use crate::utils::delay_ms;
use esp_hal::time::{Duration, Instant};
use w5500_dhcp::ll::net::Ipv4Addr;
use w5500_dhcp::ll::{Protocol, Registers, Sn, SocketCommand, SocketMode};

/// Сокет для NTP
pub const NTP_SOCKET: Sn = Sn::Sn3;

/// NTP сервер (time.google.com)
pub const NTP_SERVER: Ipv4Addr = Ipv4Addr::new(216, 239, 35, 0);

/// Порт NTP
pub const NTP_PORT: u16 = 123;

/// Смещение эпохи NTP (секунды между 1900 и 1970)
const NTP_EPOCH_OFFSET: u64 = 2208988800;

/// Часовой пояс (UTC+3 для Москвы)
pub const TIMEZONE_OFFSET: i8 = 3;

/// Интервал синхронизации NTP (1 час)
pub const NTP_SYNC_INTERVAL_SECS: u64 = 3600;

/// Структура для хранения даты и времени
#[derive(Debug, Clone, Copy)]
pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// Структура для хранения NTP времени
pub struct NtpTime {
    base_timestamp: u64,   // Unix timestamp при синхронизации
    sync_instant: Instant, // Момент синхронизации
}

impl NtpTime {
    /// Создать новый экземпляр NtpTime
    pub fn new(timestamp: u64) -> Self {
        Self {
            base_timestamp: timestamp,
            sync_instant: Instant::now(),
        }
    }

    /// Получить текущий timestamp с учетом прошедшего времени
    pub fn current_timestamp(&self) -> u64 {
        let elapsed = self.sync_instant.elapsed().as_secs();
        self.base_timestamp + elapsed
    }
}

/// Получить время с NTP сервера
pub fn get_ntp_time<W: Registers>(w5500: &mut W) -> Option<u64> {
    // NTP пакет запроса (48 байт)
    let mut ntp_packet = [0u8; 48];
    ntp_packet[0] = 0x1B; // LI=0, Version=3, Mode=3 (client)

    // Закрываем сокет если открыт
    let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Close);
    delay_ms(10);

    // Открываем UDP сокет
    let _ = w5500.set_sn_mr(
        NTP_SOCKET,
        SocketMode::default().set_protocol(Protocol::Udp),
    );
    let _ = w5500.set_sn_port(NTP_SOCKET, 12345);
    let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Open);
    delay_ms(10);

    // Устанавливаем адрес NTP сервера
    let _ = w5500.set_sn_dipr(NTP_SOCKET, &NTP_SERVER);
    let _ = w5500.set_sn_dport(NTP_SOCKET, NTP_PORT);

    // Отправляем NTP запрос
    if let Ok(ptr) = w5500.sn_tx_wr(NTP_SOCKET) {
        let _ = w5500.set_sn_tx_buf(NTP_SOCKET, ptr, &ntp_packet);
        let _ = w5500.set_sn_tx_wr(NTP_SOCKET, ptr.wrapping_add(48));
        let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Send);
    } else {
        return None;
    }

    // Ждем ответа (таймаут 3 секунды)
    let timeout = Instant::now();
    while timeout.elapsed() < Duration::from_secs(3) {
        if let Ok(rx_size) = w5500.sn_rx_rsr(NTP_SOCKET) {
            if rx_size >= 48 {
                let mut response = [0u8; 48];
                if let Ok(ptr) = w5500.sn_rx_rd(NTP_SOCKET) {
                    let _ = w5500.sn_rx_buf(NTP_SOCKET, ptr, &mut response);
                    let _ = w5500.set_sn_rx_rd(NTP_SOCKET, ptr.wrapping_add(48));
                    let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Recv);

                    // Извлекаем время из ответа (байты 40-43 - Transmit Timestamp, seconds)
                    let timestamp = ((response[40] as u64) << 24)
                        | ((response[41] as u64) << 16)
                        | ((response[42] as u64) << 8)
                        | (response[43] as u64);

                    let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Close);

                    // Конвертируем из NTP epoch (1900) в Unix epoch (1970)
                    if timestamp > NTP_EPOCH_OFFSET {
                        return Some(timestamp - NTP_EPOCH_OFFSET);
                    }
                }
            }
        }
        delay_ms(100);
    }

    let _ = w5500.set_sn_cr(NTP_SOCKET, SocketCommand::Close);
    None
}

/// Конвертация Unix timestamp в дату и время с учетом часового пояса
///
/// # Примеры
/// - 1700234567 (UTC+3) -> 2023-11-17 15:36:07
/// - 0 (UTC+0) -> 1970-01-01 00:00:00
/// - 1609459200 (UTC+0) -> 2021-01-01 00:00:00
pub fn unix_to_datetime(timestamp: u64, timezone_offset_hours: i8) -> DateTime {
    let mut seconds = timestamp as i64 + (timezone_offset_hours as i64 * 3600);

    let days = seconds / 86400;
    seconds %= 86400;

    let hour = (seconds / 3600) as u8;
    let minute = ((seconds % 3600) / 60) as u8;
    let second = (seconds % 60) as u8;

    // Простой алгоритм для даты
    let mut year = 1970u16;
    let mut remaining_days = days;

    loop {
        let days_in_year = if is_leap_year(year) { 366 } else { 365 };
        if remaining_days < days_in_year {
            break;
        }
        remaining_days -= days_in_year;
        year += 1;
    }

    let days_in_months = if is_leap_year(year) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };

    let mut month = 1u8;
    for &days_in_month in &days_in_months {
        if remaining_days < days_in_month {
            break;
        }
        remaining_days -= days_in_month;
        month += 1;
    }

    let day = (remaining_days + 1) as u8;

    DateTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}

/// Проверка високосного года
fn is_leap_year(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}
