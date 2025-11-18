#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

// Модули
mod display;
mod http;
mod ntp;
mod utils;

use core::cell::RefCell;
use core::fmt::Write;

use esp_hal::{
    clock::CpuClock,
    i2c::master::{Config as I2cConfig, I2c},
    main,
    time::{Duration, Instant},
};

use rand_core::RngCore;

use embedded_hal_bus::spi::RefCellDevice;
use w5500_dhcp::{Client, Hostname, ll::eh1::vdm::W5500};

use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config, Spi};
use esp_hal::time::Rate;

use esp_println as _;
use esp_println::println;

use w5500_dhcp::ll::net::{Eui48Addr, Ipv4Addr};
use w5500_dhcp::ll::{
    LinkStatus, Protocol, Registers, Sn, SocketCommand, SocketMode, SocketStatus,
};

use mcp23s08_io::mcp23s08::{Mcp23s08, Pin};

use ssd1306::{I2CDisplayInterface, Ssd1306, prelude::*};

// Импорт из модулей
use http::{
    HTML_PAGE, HTTP_PORT, HTTP_SOCKET, parse_http_request, parse_query_param, send_http_response,
};
use ntp::{NTP_SYNC_INTERVAL_SECS, NtpTime, TIMEZONE_OFFSET, get_ntp_time, unix_to_datetime};
use utils::{CountingRng, delay_ms, monotonic_sec};

extern crate alloc;
use alloc::string::String;

#[panic_handler]
fn panic(p: &core::panic::PanicInfo) -> ! {
    loop {
        println!("{}", p);
        delay_ms(5000);
    }
}

esp_bootloader_esp_idf::esp_app_desc!();

// Константы сети
const MAC: Eui48Addr = Eui48Addr::new(0xc8, 0x2b, 0x96, 0xad, 0x88, 0x90);

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    // === Инициализация GPIO ===
    let cs_net = Output::new(
        _peripherals.GPIO33,
        Level::High,
        OutputConfig::default().with_drive_mode(esp_hal::gpio::DriveMode::PushPull),
    );

    let cs_mcp = Output::new(
        _peripherals.GPIO32,
        Level::High,
        OutputConfig::default().with_drive_mode(esp_hal::gpio::DriveMode::PushPull),
    );

    let mut rst_net = Output::new(
        _peripherals.GPIO12,
        Level::High,
        OutputConfig::default().with_drive_mode(esp_hal::gpio::DriveMode::PushPull),
    );

    // === Инициализация I2C для SSD1306 ===
    let i2c = I2c::new(_peripherals.I2C0, I2cConfig::default())
        .unwrap()
        .with_sda(_peripherals.GPIO15)
        .with_scl(_peripherals.GPIO13);

    // === Инициализация SSD1306 дисплея ===
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    match display.init() {
        Ok(_) => println!("🖥️ SSD1306 initialized"),
        Err(_) => println!("❌ SSD1306 init failed"),
    }
    display.clear_buffer();
    let _ = display.flush();

    // === Инициализация SPI ===
    let spi_conf = Config::default()
        .with_mode(Mode::_0)
        .with_frequency(Rate::from_mhz(10));

    let spi = Spi::new(_peripherals.SPI2, spi_conf)
        .unwrap()
        .with_sck(_peripherals.GPIO18)
        .with_mosi(_peripherals.GPIO23)
        .with_miso(_peripherals.GPIO19);

    let ref_spi = RefCell::new(spi);
    let spi_net = RefCellDevice::new_no_delay(&ref_spi, cs_net).unwrap();
    let spi_mcp = RefCellDevice::new_no_delay(&ref_spi, cs_mcp).unwrap();

    // === Инициализация W5500 ===
    let mut w5500 = W5500::new(spi_net);

    // === Инициализация MCP23S08 ===
    let mut mcp = match Mcp23s08::new(spi_mcp, 0) {
        Ok(m) => {
            println!("🔧 MCP23S08 initialized");
            m
        }
        Err(e) => {
            println!("❌ MCP23S08 init failed: {:?}", e);
            loop {
                delay_ms(1000);
            }
        }
    };

    // Настройка пинов: 0-3 входы (инвертированные), 4-7 выходы
    if mcp.set_port_direction(0x0F).is_ok()
        && mcp.set_port_pullups(0x0F).is_ok()
        && mcp
            .set_pin_polarity(Pin::P0, mcp23s08_io::mcp23s08::Polarity::Inverted)
            .is_ok()
        && mcp
            .set_pin_polarity(Pin::P1, mcp23s08_io::mcp23s08::Polarity::Inverted)
            .is_ok()
        && mcp
            .set_pin_polarity(Pin::P2, mcp23s08_io::mcp23s08::Polarity::Inverted)
            .is_ok()
        && mcp
            .set_pin_polarity(Pin::P3, mcp23s08_io::mcp23s08::Polarity::Inverted)
            .is_ok()
        && mcp.write_port(0x00).is_ok()
    {
        println!("✅ GPIO configured: IN(0-3 inverted) OUT(4-7)");
    } else {
        println!("❌ GPIO configuration error");
    }

    // === Инициализация DHCP клиента ===
    let mut rng = CountingRng(5348u64);
    const HOSTNAME: Hostname = Hostname::new_unwrapped("mcp23s08");
    let mut dhcp: Client = Client::new(Sn::Sn0, rng.next_u64(), MAC, HOSTNAME);

    // Сброс W5500
    rst_net.set_low();
    delay_ms(1);
    rst_net.set_high();
    delay_ms(100);

    match w5500.set_shar(&MAC) {
        Ok(_) => println!("🔧 W5500 ready"),
        Err(e) => println!("❌ W5500 MAC error: {:?}", e),
    }

    // === Состояние сети ===
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    enum NetState {
        NoLink,
        DhcpInit,
        Online,
    }

    let mut net_state = NetState::NoLink;
    let mut call_after: u32 = 0;
    let mut http_initialized = false;

    dhcp.set_timeout_secs(10);
    dhcp.setup_socket(&mut w5500).unwrap();

    // === Переменные состояния ===
    let mut last_link_state = false;
    let mut last_display_update = Instant::now();
    let mut current_ip: Option<Ipv4Addr> = None;
    let mut ntp_time: Option<NtpTime> = None;
    let mut last_ntp_sync = Instant::now();

    // === Главный цикл ===
    loop {
        let phy = match w5500.phycfgr() {
            Ok(p) => p,
            Err(_) => {
                delay_ms(100);
                continue;
            }
        };

        let link_up = matches!(phy.lnk(), LinkStatus::Up);

        // Вывод изменения состояния линка
        if link_up != last_link_state {
            if link_up {
                println!("📡 Ethernet link UP");
            } else {
                println!("📡 Ethernet link DOWN");
            }
            last_link_state = link_up;
        }

        // === Обработка состояний сети ===
        match (net_state, link_up) {
            (NetState::NoLink, false) => {
                // Нет кабеля - ожидание
            }

            (NetState::NoLink, true) => {
                println!("🔄 Starting DHCP...");
                call_after = 0;
                net_state = NetState::DhcpInit;
                http_initialized = false;
            }

            (NetState::DhcpInit, true) | (NetState::Online, true) => {
                let now = monotonic_sec();

                // Обработка DHCP
                if now >= call_after {
                    match dhcp.process(&mut w5500, now) {
                        Ok(delta) => {
                            call_after = now.saturating_add(delta);
                        }
                        Err(e) => {
                            println!("❌ DHCP error: {:?}", e);
                            net_state = NetState::NoLink;
                            http_initialized = false;
                        }
                    }
                }

                // Проверка получения IP адреса
                if dhcp.has_lease() {
                    if let Some(ip) = dhcp.leased_ip() {
                        if net_state != NetState::Online {
                            println!("✅ Got IP: {:?}", ip);
                            println!("🌐 HTTP server: http://{}/", ip);
                            current_ip = Some(ip);

                            // Синхронизация времени по NTP
                            println!("🕐 Requesting NTP time...");
                            if let Some(timestamp) = get_ntp_time(&mut w5500) {
                                ntp_time = Some(NtpTime::new(timestamp));
                                last_ntp_sync = Instant::now();
                                let dt = unix_to_datetime(timestamp, TIMEZONE_OFFSET);
                                println!(
                                    "✅ NTP synced: {:04}-{:02}-{:02} {:02}:{:02}:{:02} (UTC{:+})",
                                    dt.year,
                                    dt.month,
                                    dt.day,
                                    dt.hour,
                                    dt.minute,
                                    dt.second,
                                    TIMEZONE_OFFSET
                                );
                            } else {
                                println!("❌ Failed to get NTP time");
                            }
                        }
                        net_state = NetState::Online;

                        // Инициализация HTTP сервера
                        if !http_initialized {
                            http_initialized = init_http_server(&mut w5500);
                        }

                        // Обработка HTTP запросов
                        if http_initialized {
                            let should_reset =
                                handle_http_requests(&mut w5500, &mut mcp, &ntp_time);
                            if should_reset {
                                http_initialized = false;
                            }
                        }
                    }
                }
            }

            (NetState::DhcpInit, false) | (NetState::Online, false) => {
                if net_state == NetState::Online {
                    println!("📡 Connection lost");
                    current_ip = None;
                }
                net_state = NetState::NoLink;
                http_initialized = false;
            }
        }

        // === Обновление дисплея и NTP ===
        if last_display_update.elapsed() >= Duration::from_millis(500) {
            let port_val = mcp.read_port().unwrap_or(0);

            // Периодическая ресинхронизация NTP
            if net_state == NetState::Online
                && ntp_time.is_some()
                && last_ntp_sync.elapsed() >= Duration::from_secs(NTP_SYNC_INTERVAL_SECS)
            {
                println!("🔄 Re-syncing NTP time...");
                if let Some(timestamp) = get_ntp_time(&mut w5500) {
                    ntp_time = Some(NtpTime::new(timestamp));
                    last_ntp_sync = Instant::now();
                    let dt = unix_to_datetime(timestamp, TIMEZONE_OFFSET);
                    println!(
                        "✅ NTP re-synced: {:02}:{:02}:{:02}",
                        dt.hour, dt.minute, dt.second
                    );
                } else {
                    println!("⚠️ NTP re-sync failed, keeping current time");
                }
            }

            display::update_display(
                &mut display,
                link_up,
                current_ip,
                port_val,
                ntp_time.as_ref(),
            );
            last_display_update = Instant::now();
        }

        delay_ms(10);
    }
}

/// Инициализация HTTP сервера
fn init_http_server<W: Registers>(w5500: &mut W) -> bool {
    match w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Close) {
        Ok(_) => {
            delay_ms(10);

            if w5500
                .set_sn_mr(
                    HTTP_SOCKET,
                    SocketMode::default().set_protocol(Protocol::Tcp),
                )
                .is_ok()
                && w5500.set_sn_port(HTTP_SOCKET, HTTP_PORT).is_ok()
                && w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Open).is_ok()
            {
                delay_ms(10);
                if w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Listen).is_ok() {
                    println!("🚀 HTTP server listening on port {}", HTTP_PORT);
                    return true;
                }
            }
        }
        Err(_) => {}
    }
    false
}

/// Обработка HTTP запросов
fn handle_http_requests<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
    ntp_time: &Option<NtpTime>,
) -> bool {
    let status = match w5500.sn_sr(HTTP_SOCKET) {
        Ok(s) => s,
        Err(_) => return false,
    };

    match status {
        Ok(SocketStatus::Established) => {
            // Соединение установлено
            if let Ok(rx_size) = w5500.sn_rx_rsr(HTTP_SOCKET) {
                if rx_size > 0 {
                    let mut buffer = [0u8; 512];
                    let read_size = core::cmp::min(rx_size as usize, buffer.len());

                    if let Ok(ptr) = w5500.sn_rx_rd(HTTP_SOCKET) {
                        if w5500
                            .sn_rx_buf(HTTP_SOCKET, ptr, &mut buffer[..read_size])
                            .is_ok()
                        {
                            if w5500
                                .set_sn_rx_rd(HTTP_SOCKET, ptr.wrapping_add(read_size as u16))
                                .is_ok()
                            {
                                let _ = w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Recv);

                                if let Some((method, path)) =
                                    parse_http_request(&buffer[..read_size])
                                {
                                    // Логирование запросов (кроме status)
                                    if method == "GET" && !path.starts_with("/api/status") {
                                        println!("🌐 {} {}", method, path);
                                    }

                                    if method == "GET" {
                                        handle_get_request(w5500, mcp, ntp_time, path);
                                    }
                                }
                            }
                        }
                    }

                    delay_ms(50);
                    let _ = w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Close);
                }
            }
        }
        Ok(SocketStatus::CloseWait) => {
            let _ = w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Close);
        }
        Ok(SocketStatus::Closed) => {
            println!("🔌 HTTP socket closed");
            return true;
        }
        _ => {}
    }
    false
}

/// Обработка GET запросов
fn handle_get_request<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
    ntp_time: &Option<NtpTime>,
    path: &str,
) {
    if path == "/" {
        // Главная страница
        let _ = send_http_response(w5500, HTTP_SOCKET, HTML_PAGE, "text/html");
    } else if path.starts_with("/api/status") {
        // API: Полный статус
        handle_api_status(w5500, mcp);
    } else if path.starts_with("/api/inputs") {
        // API: Только входы
        handle_api_inputs(w5500, mcp);
    } else if path.starts_with("/api/outputs") {
        // API: Только выходы
        handle_api_outputs(w5500, mcp);
    } else if path.starts_with("/api/time") {
        // API: Текущее время
        handle_api_time(w5500, ntp_time);
    } else if path.starts_with("/api/set?") {
        // API: Установить выход
        handle_api_set(w5500, mcp, path);
    } else if path.starts_with("/gpio?") {
        // Legacy: Установить GPIO
        handle_legacy_gpio(w5500, mcp, path);
    } else if path.starts_with("/status") {
        // Legacy: Статус в текстовом формате
        handle_legacy_status(w5500, mcp);
    } else {
        // 404
        let _ = send_http_response(w5500, HTTP_SOCKET, "404 Not Found", "text/plain");
    }
}

/// API: Получить полный статус (входы и выходы)
fn handle_api_status<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
) {
    match mcp.read_port() {
        Ok(port_val) => {
            let mut json = String::new();
            let _ = write!(json, "{{\"success\":true,\"inputs\":{{");
            for i in 0..4 {
                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                let _ = write!(json, "\"pin{}\":{}", i, val);
                if i < 3 {
                    let _ = write!(json, ",");
                }
            }
            let _ = write!(json, "}},\"outputs\":{{");
            for i in 4..8 {
                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                let _ = write!(json, "\"pin{}\":{}", i, val);
                if i < 7 {
                    let _ = write!(json, ",");
                }
            }
            let _ = write!(json, "}}}}");
            let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
        }
        Err(_) => {
            let json = "{\"success\":false,\"error\":\"Failed to read port\"}";
            let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
        }
    }
}

/// API: Получить только входы
fn handle_api_inputs<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
) {
    match mcp.read_port() {
        Ok(port_val) => {
            let mut json = String::new();
            let _ = write!(json, "{{\"success\":true,\"inputs\":{{");
            for i in 0..4 {
                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                let _ = write!(json, "\"pin{}\":{}", i, val);
                if i < 3 {
                    let _ = write!(json, ",");
                }
            }
            let _ = write!(json, "}}}}");
            let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
        }
        Err(_) => {
            let json = "{\"success\":false,\"error\":\"Failed to read inputs\"}";
            let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
        }
    }
}

/// API: Получить только выходы
fn handle_api_outputs<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
) {
    match mcp.read_port() {
        Ok(port_val) => {
            let mut json = String::new();
            let _ = write!(json, "{{\"success\":true,\"outputs\":{{");
            for i in 4..8 {
                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                let _ = write!(json, "\"pin{}\":{}", i, val);
                if i < 7 {
                    let _ = write!(json, ",");
                }
            }
            let _ = write!(json, "}}}}");
            let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
        }
        Err(_) => {
            let json = "{\"success\":false,\"error\":\"Failed to read outputs\"}";
            let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
        }
    }
}

/// API: Получить текущее время
fn handle_api_time<W: Registers>(w5500: &mut W, ntp_time: &Option<NtpTime>) {
    if let Some(ntp) = ntp_time {
        let unix_time = ntp.current_timestamp();
        let dt = unix_to_datetime(unix_time, TIMEZONE_OFFSET);
        let mut json = String::new();
        let _ = write!(
            json,
            "{{\"success\":true,\"timestamp\":{},\"datetime\":{{\"year\":{},\"month\":{},\"day\":{},\"hour\":{},\"minute\":{},\"second\":{}}},\"timezone\":\"UTC{:+}\"}}",
            unix_time, dt.year, dt.month, dt.day, dt.hour, dt.minute, dt.second, TIMEZONE_OFFSET
        );
        let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
    } else {
        let json = "{\"success\":false,\"error\":\"NTP time not available\"}";
        let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
    }
}

/// API: Установить состояние выхода
fn handle_api_set<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
    path: &str,
) {
    if let (Some(pin_str), Some(val_str)) = (
        parse_query_param(path, "pin"),
        parse_query_param(path, "val"),
    ) {
        if let (Ok(pin_num), Ok(val)) = (pin_str.parse::<u8>(), val_str.parse::<u8>()) {
            if pin_num >= 4 && pin_num <= 7 {
                let pin = match pin_num {
                    4 => Pin::P4,
                    5 => Pin::P5,
                    6 => Pin::P6,
                    7 => Pin::P7,
                    _ => Pin::P4,
                };

                match mcp.write_pin(pin, val != 0) {
                    Ok(_) => {
                        println!(
                            "⚡ Pin {} → {}",
                            pin_num,
                            if val != 0 { "HIGH" } else { "LOW" }
                        );
                        let mut json = String::new();
                        let _ = write!(
                            json,
                            "{{\"success\":true,\"pin\":{},\"value\":{}}}",
                            pin_num, val
                        );
                        let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
                    }
                    Err(_) => {
                        let mut json = String::new();
                        let _ = write!(
                            json,
                            "{{\"success\":false,\"error\":\"Failed to set pin {}\"}}",
                            pin_num
                        );
                        let _ = send_http_response(w5500, HTTP_SOCKET, &json, "application/json");
                    }
                }
            } else {
                let json = "{\"success\":false,\"error\":\"Invalid pin number (4-7)\"}";
                let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
            }
        } else {
            let json = "{\"success\":false,\"error\":\"Invalid parameters\"}";
            let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
        }
    } else {
        let json = "{\"success\":false,\"error\":\"Missing pin or val parameter\"}";
        let _ = send_http_response(w5500, HTTP_SOCKET, json, "application/json");
    }
}

/// Legacy: Управление GPIO через /gpio?pin=X&val=Y
fn handle_legacy_gpio<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
    path: &str,
) {
    if let (Some(pin_str), Some(val_str)) = (
        parse_query_param(path, "pin"),
        parse_query_param(path, "val"),
    ) {
        if let (Ok(pin_num), Ok(val)) = (pin_str.parse::<u8>(), val_str.parse::<u8>()) {
            if pin_num >= 4 && pin_num <= 7 {
                let pin = match pin_num {
                    4 => Pin::P4,
                    5 => Pin::P5,
                    6 => Pin::P6,
                    7 => Pin::P7,
                    _ => Pin::P4,
                };

                match mcp.write_pin(pin, val != 0) {
                    Ok(_) => {
                        println!(
                            "⚡ Pin {} → {}",
                            pin_num,
                            if val != 0 { "HIGH" } else { "LOW" }
                        );
                        let _ = send_http_response(w5500, HTTP_SOCKET, "OK", "text/plain");
                    }
                    Err(e) => {
                        println!("❌ Pin {} error: {:?}", pin_num, e);
                        let _ = send_http_response(w5500, HTTP_SOCKET, "ERROR", "text/plain");
                    }
                }
            } else {
                let _ = send_http_response(w5500, HTTP_SOCKET, "Invalid pin", "text/plain");
            }
        }
    }
}

/// Legacy: Получить статус в текстовом формате
fn handle_legacy_status<W: Registers>(
    w5500: &mut W,
    mcp: &mut Mcp23s08<impl embedded_hal::spi::SpiDevice>,
) {
    match mcp.read_port() {
        Ok(port_val) => {
            let mut status = String::new();
            for i in 0..4 {
                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                let _ = writeln!(status, "in{}: {}", i, val);
            }
            let _ = send_http_response(w5500, HTTP_SOCKET, &status, "text/plain");
        }
        Err(e) => {
            println!("❌ Read error: {:?}", e);
            let _ = send_http_response(w5500, HTTP_SOCKET, "ERROR", "text/plain");
        }
    }
}
