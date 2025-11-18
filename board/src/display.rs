//! Модуль для работы с дисплеем SSD1306

use alloc::string::String;
use core::fmt::Write;
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};
use ssd1306::{Ssd1306, mode::BufferedGraphicsMode};
use w5500_dhcp::ll::net::Ipv4Addr;

use crate::ntp::{NtpTime, TIMEZONE_OFFSET, unix_to_datetime};
use esp_hal::time::Instant;

/// Обновить содержимое дисплея
///
/// # Параметры
/// * `display` - ссылка на дисплей SSD1306
/// * `link_up` - статус сетевого подключения
/// * `ip` - IP адрес (если получен)
/// * `port_val` - значение портов GPIO (биты 0-3: входы, 4-7: выходы)
/// * `ntp_time_obj` - объект времени NTP (если синхронизировано)
pub fn update_display<DI, SIZE>(
    display: &mut Ssd1306<DI, SIZE, BufferedGraphicsMode<SIZE>>,
    link_up: bool,
    ip: Option<Ipv4Addr>,
    port_val: u8,
    ntp_time_obj: Option<&NtpTime>,
) where
    DI: ssd1306::prelude::WriteOnlyDataCommand,
    SIZE: ssd1306::prelude::DisplaySize,
{
    display.clear_buffer();

    let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    // Строка 1: Статус сети
    let status_text = if link_up {
        if ip.is_some() {
            "NET: Connected"
        } else {
            "NET: DHCP..."
        }
    } else {
        "NET: No cable"
    };
    let _ = Text::new(status_text, Point::new(0, 8), text_style).draw(display);

    // Строка 2: IP адрес
    if let Some(ip_addr) = ip {
        let octets = ip_addr.octets();
        let mut ip_str = String::new();
        let _ = write!(
            ip_str,
            "IP:{}.{}.{}.{}",
            octets[0], octets[1], octets[2], octets[3]
        );
        let _ = Text::new(&ip_str, Point::new(0, 20), text_style).draw(display);
    }

    // Строка 3: Входы (биты 0-3)
    let mut inputs_str = String::new();
    let _ = write!(
        inputs_str,
        "IN:{}{}{}{}",
        if port_val & 1 != 0 { "1" } else { "0" },
        if port_val & 2 != 0 { "1" } else { "0" },
        if port_val & 4 != 0 { "1" } else { "0" },
        if port_val & 8 != 0 { "1" } else { "0" }
    );
    let _ = Text::new(&inputs_str, Point::new(0, 32), text_style).draw(display);

    // Строка 4: Выходы (биты 4-7)
    let mut outputs_str = String::new();
    let _ = write!(
        outputs_str,
        "OUT:{}{}{}{}",
        if port_val & 16 != 0 { "1" } else { "0" },
        if port_val & 32 != 0 { "1" } else { "0" },
        if port_val & 64 != 0 { "1" } else { "0" },
        if port_val & 128 != 0 { "1" } else { "0" }
    );
    let _ = Text::new(&outputs_str, Point::new(0, 44), text_style).draw(display);

    // Строка 5: Дата и время или uptime
    // Формат с NTP: "17.11 15:30" (день.месяц час:минута)
    // Формат без NTP: "Up:2h 15m" (время работы)
    let mut time_str = String::new();
    if let Some(ntp) = ntp_time_obj {
        let unix_time = ntp.current_timestamp();
        let dt = unix_to_datetime(unix_time, TIMEZONE_OFFSET);
        // Формат: "17.11 15:30" - день.месяц час:минута с ведущими нулями
        let _ = write!(
            time_str,
            "{:02}.{:02} {:02}:{:02}",
            dt.day, dt.month, dt.hour, dt.minute
        );
    } else {
        let uptime_sec = Instant::now().duration_since_epoch().as_secs();
        let hours = uptime_sec / 3600;
        let minutes = (uptime_sec % 3600) / 60;
        // Формат: "Up:2h 15m" - время работы
        let _ = write!(time_str, "Up:{}h {}m", hours, minutes);
    }
    let _ = Text::new(&time_str, Point::new(0, 56), text_style).draw(display);

    let _ = display.flush();
}
