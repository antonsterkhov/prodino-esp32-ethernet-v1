#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use core::cell::RefCell;
use core::fmt::Write;

use esp_hal::{
    clock::CpuClock,
    i2c::master::{Config as I2cConfig, I2c},
    main,
    time::{Duration, Instant},
};
use rand_core::{RngCore, impls};
use w5500_dhcp::{Client, Hostname, ll::eh1::vdm::W5500};

use embedded_hal_bus::spi::RefCellDevice;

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

// SSD1306 дисплей
use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
};
use ssd1306::{I2CDisplayInterface, Ssd1306, prelude::*};

#[panic_handler]
fn panic(p: &core::panic::PanicInfo) -> ! {
    loop {
        println!("{}", p);
        delay_ms(5000);
    }
}

extern crate alloc;
use alloc::string::String;

// Простой NTP клиент
const NTP_SOCKET: Sn = Sn::Sn3;
const NTP_SERVER: Ipv4Addr = Ipv4Addr::new(216, 239, 35, 0); // time.google.com
const NTP_PORT: u16 = 123;
const NTP_EPOCH_OFFSET: u64 = 2208988800; // Секунды между 1900 и 1970
const TIMEZONE_OFFSET: i8 = 3; // UTC+3 (Москва), измените по необходимости
const NTP_SYNC_INTERVAL_SECS: u64 = 3600; // Синхронизация каждый час

fn get_ntp_time<W: Registers>(w5500: &mut W) -> Option<u64> {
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

// Структура для хранения времени
#[derive(Debug, Clone, Copy)]
struct DateTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

// Структура для хранения NTP времени
struct NtpTime {
    base_timestamp: u64,   // Unix timestamp при синхронизации
    sync_instant: Instant, // Момент синхронизации
}

impl NtpTime {
    fn new(timestamp: u64) -> Self {
        Self {
            base_timestamp: timestamp,
            sync_instant: Instant::now(),
        }
    }

    fn current_timestamp(&self) -> u64 {
        let elapsed = self.sync_instant.elapsed().as_secs();
        self.base_timestamp + elapsed
    }
}

// Конвертация Unix timestamp в дату и время с учетом часового пояса
// Примеры:
// - 1700234567 (UTC+3) -> 2023-11-17 15:36:07
// - 0 (UTC+0) -> 1970-01-01 00:00:00
// - 1609459200 (UTC+0) -> 2021-01-01 00:00:00
fn unix_to_datetime(timestamp: u64, timezone_offset_hours: i8) -> DateTime {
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

fn is_leap_year(year: u16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

esp_bootloader_esp_idf::esp_app_desc!();

fn monotonic_sec() -> u32 {
    Instant::now().duration_since_epoch().as_secs() as u32
}

fn delay_ms(ms: u64) {
    let delay_start = Instant::now();
    while delay_start.elapsed() < Duration::from_millis(ms) {}
}

struct CountingRng(u64);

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

const MAC: Eui48Addr = Eui48Addr::new(0xc8, 0x2b, 0x96, 0xad, 0x88, 0x90);
const HTTP_PORT: u16 = 80;
const HTTP_SOCKET: Sn = Sn::Sn2;

const HTML_PAGE: &str = r#"<!DOCTYPE html>
<html>
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>MCP23S08 Control</title>
<style>
body{font-family:Arial,sans-serif;max-width:800px;margin:20px auto;padding:20px;background:#f0f0f0}
.container{background:white;padding:20px;border-radius:10px;box-shadow:0 2px 5px rgba(0,0,0,0.1)}
h1{color:#333;text-align:center}
.section{margin:20px 0;padding:15px;border:1px solid #ddd;border-radius:5px}
.section h2{margin-top:0;color:#555;font-size:18px}
.pin-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px;margin-top:10px}
.pin-item{display:flex;align-items:center;justify-content:space-between;padding:10px;background:#f9f9f9;border-radius:5px}
.pin-name{font-weight:bold;color:#333}
.input-status{padding:5px 10px;border-radius:3px;font-size:14px;min-width:50px;text-align:center}
.input-high{background:#4CAF50;color:white}
.input-low{background:#757575;color:white}
.output-status{padding:5px 10px;border-radius:3px;font-size:12px;font-weight:bold;min-width:40px;text-align:center;display:inline-block;margin-right:5px}
.output-on{background:#4CAF50;color:white}
.output-off{background:#757575;color:white}
.btn{padding:8px 16px;border:none;border-radius:5px;cursor:pointer;font-size:14px;transition:all 0.3s}
.btn-on{background:#4CAF50;color:white}
.btn-on:hover{background:#45a049}
.btn-off{background:#f44336;color:white}
.btn-off:hover{background:#da190b}
.btn-refresh{background:#2196F3;color:white;width:100%;padding:12px;margin-top:15px;font-size:16px}
.btn-refresh:hover{background:#0b7dda}
.status-info{background:#e3f2fd;padding:10px;border-radius:5px;margin-top:15px;font-size:14px}
</style>
</head>
<body>
<div class="container">
<h1>🔌 MCP23S08 GPIO Control</h1>
<div class="section">
<h2>📥 Входы (Pins 0-3)</h2>
<div class="pin-grid" id="inputs">
<div class="pin-item"><span class="pin-name">Pin 0:</span><span class="input-status" id="in0">-</span></div>
<div class="pin-item"><span class="pin-name">Pin 1:</span><span class="input-status" id="in1">-</span></div>
<div class="pin-item"><span class="pin-name">Pin 2:</span><span class="input-status" id="in2">-</span></div>
<div class="pin-item"><span class="pin-name">Pin 3:</span><span class="input-status" id="in3">-</span></div>
</div>
</div>
<div class="section">
<h2>📤 Выходы (Pins 4-7)</h2>
<div class="pin-grid">
<div class="pin-item">
<span class="pin-name">Pin 4: <span class="output-status" id="out4">-</span></span>
<div>
<button class="btn btn-on" onclick="setPin(4,1)">ON</button>
<button class="btn btn-off" onclick="setPin(4,0)">OFF</button>
</div>
</div>
<div class="pin-item">
<span class="pin-name">Pin 5: <span class="output-status" id="out5">-</span></span>
<div>
<button class="btn btn-on" onclick="setPin(5,1)">ON</button>
<button class="btn btn-off" onclick="setPin(5,0)">OFF</button>
</div>
</div>
<div class="pin-item">
<span class="pin-name">Pin 6: <span class="output-status" id="out6">-</span></span>
<div>
<button class="btn btn-on" onclick="setPin(6,1)">ON</button>
<button class="btn btn-off" onclick="setPin(6,0)">OFF</button>
</div>
</div>
<div class="pin-item">
<span class="pin-name">Pin 7: <span class="output-status" id="out7">-</span></span>
<div>
<button class="btn btn-on" onclick="setPin(7,1)">ON</button>
<button class="btn btn-off" onclick="setPin(7,0)">OFF</button>
</div>
</div>
</div>
</div>
<button class="btn btn-refresh" onclick="updateStatus()">🔄 Обновить статус</button>
<div class="status-info" id="status">Загрузка...</div>
</div>
<script>
function setPin(pin,val){
fetch('/api/set?pin='+pin+'&val='+val)
.then(r=>r.text())
.then(()=>updateStatus())
.catch(e=>document.getElementById('status').innerText='Ошибка: '+e);
}
function updateStatus(){
fetch('/api/status')
.then(r=>r.json())
.then(data=>{
if(data.success){
for(let i=0;i<4;i++){
const el=document.getElementById('in'+i);
if(el){
const val=data.inputs['pin'+i];
el.innerText=val?'HIGH':'LOW';
el.className='input-status '+(val?'input-high':'input-low');
}
}
for(let i=4;i<8;i++){
const el=document.getElementById('out'+i);
if(el){
const val=data.outputs['pin'+i];
el.innerText=val?'ON':'OFF';
el.className='output-status '+(val?'output-on':'output-off');
}
}
document.getElementById('status').innerText='✓ Обновлено: '+new Date().toLocaleTimeString();
}
})
.catch(e=>document.getElementById('status').innerText='Ошибка: '+e);
}
setInterval(updateStatus,2000);
updateStatus();
</script>
</body>
</html>"#;

fn send_http_response<W5500: Registers>(
    w5500: &mut W5500,
    socket: Sn,
    content: &str,
    content_type: &str,
) -> Result<(), W5500::Error> {
    let mut response = String::new();
    let _ = write!(
        response,
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        content_type,
        content.len(),
        content
    );

    let bytes = response.as_bytes();
    let mut offset = 0;

    while offset < bytes.len() {
        let tx_free = w5500.sn_tx_fsr(socket)?;
        if tx_free == 0 {
            delay_ms(1);
            continue;
        }

        let chunk_size = core::cmp::min(tx_free as usize, bytes.len() - offset);
        let chunk = &bytes[offset..offset + chunk_size];

        let ptr = w5500.sn_tx_wr(socket)?;
        w5500.set_sn_tx_buf(socket, ptr, chunk)?;
        w5500.set_sn_tx_wr(socket, ptr.wrapping_add(chunk.len() as u16))?;
        w5500.set_sn_cr(socket, SocketCommand::Send)?;

        offset += chunk_size;
        delay_ms(1);
    }

    Ok(())
}

fn parse_http_request(buffer: &[u8]) -> Option<(&str, &str)> {
    let request = core::str::from_utf8(buffer).ok()?;
    let lines: alloc::vec::Vec<&str> = request.lines().collect();
    if lines.is_empty() {
        return None;
    }

    let first_line = lines[0];
    let parts: alloc::vec::Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return None;
    }

    Some((parts[0], parts[1]))
}

fn parse_query_param<'a>(path: &'a str, param_name: &str) -> Option<&'a str> {
    let query_start = path.find('?')?;
    let query = &path[query_start + 1..];

    for pair in query.split('&') {
        if let Some(eq_pos) = pair.find('=') {
            let key = &pair[..eq_pos];
            let value = &pair[eq_pos + 1..];
            if key == param_name {
                return Some(value);
            }
        }
    }
    None
}

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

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

    // Инициализация I2C для SSD1306
    let i2c = I2c::new(_peripherals.I2C0, I2cConfig::default())
        .unwrap()
        .with_sda(_peripherals.GPIO15)
        .with_scl(_peripherals.GPIO13);

    // Инициализация SSD1306 дисплея
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    match display.init() {
        Ok(_) => println!("🖥️ SSD1306 initialized"),
        Err(_) => println!("❌ SSD1306 init failed"),
    }
    display.clear_buffer();
    let _ = display.flush();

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

    let mut w5500 = W5500::new(spi_net);

    // Инициализация MCP23S08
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

    // Настройка пинов: 0-3 входы (1), 4-7 выходы (0)
    // IODIR: 1 = input, 0 = output
    // Биты: 7 6 5 4 3 2 1 0
    //       0 0 0 0 1 1 1 1 = 0x0F
    // IPOL: инверсия входов (0x0F = инвертировать пины 0-3)
    // Pull-up включен -> физически HIGH, но читается как LOW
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

    let mut rng = CountingRng(5348u64);
    const HOSTNAME: Hostname = Hostname::new_unwrapped("mcp23s08");
    let mut dhcp: Client = Client::new(Sn::Sn0, rng.next_u64(), MAC, HOSTNAME);

    rst_net.set_low();
    delay_ms(1);
    rst_net.set_high();
    delay_ms(100);

    match w5500.set_shar(&MAC) {
        Ok(_) => println!("🔧 W5500 ready"),
        Err(e) => println!("❌ W5500 MAC error: {:?}", e),
    }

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

    let mut last_link_state = false;
    let mut last_display_update = Instant::now();
    let mut current_ip: Option<Ipv4Addr> = None;
    let mut ntp_time: Option<NtpTime> = None;
    let mut last_ntp_sync = Instant::now();

    // Функция обновления дисплея
    let update_display = |display: &mut Ssd1306<_, _, _>,
                          link_up: bool,
                          ip: Option<Ipv4Addr>,
                          port_val: u8,
                          ntp_time_obj: Option<&NtpTime>| {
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

        // Строка 3-4: Входы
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

        // Строка 5-6: Выходы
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

        // Строка 7: Дата и время или uptime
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
    };

    loop {
        let phy = match w5500.phycfgr() {
            Ok(p) => p,
            Err(_) => {
                delay_ms(100);
                continue;
            }
        };

        let link_up = matches!(phy.lnk(), LinkStatus::Up);

        // Вывод только при изменении состояния линка
        if link_up != last_link_state {
            if link_up {
                println!("📡 Ethernet link UP");
            } else {
                println!("📡 Ethernet link DOWN");
            }
            last_link_state = link_up;
        }

        match (net_state, link_up) {
            (NetState::NoLink, false) => {
                // Нет кабеля
            }

            (NetState::NoLink, true) => {
                println!("🔄 Starting DHCP...");
                call_after = 0;
                net_state = NetState::DhcpInit;
                http_initialized = false;
            }

            (NetState::DhcpInit, true) | (NetState::Online, true) => {
                let now = monotonic_sec();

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

                if dhcp.has_lease() {
                    if let Some(ip) = dhcp.leased_ip() {
                        if net_state != NetState::Online {
                            println!("✅ Got IP: {:?}", ip);
                            println!("🌐 HTTP server: http://{}/", ip);
                            current_ip = Some(ip);

                            // Запрашиваем время по NTP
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
                            match w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Close) {
                                Ok(_) => {
                                    delay_ms(10);

                                    if let Ok(_) = w5500.set_sn_mr(
                                        HTTP_SOCKET,
                                        SocketMode::default().set_protocol(Protocol::Tcp),
                                    ) {
                                        if let Ok(_) = w5500.set_sn_port(HTTP_SOCKET, HTTP_PORT) {
                                            if let Ok(_) =
                                                w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Open)
                                            {
                                                delay_ms(10);
                                                if let Ok(_) = w5500
                                                    .set_sn_cr(HTTP_SOCKET, SocketCommand::Listen)
                                                {
                                                    println!(
                                                        "🚀 HTTP server listening on port {}",
                                                        HTTP_PORT
                                                    );
                                                    http_initialized = true;
                                                } else {
                                                    println!("❌ Failed to listen");
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(_) => {}
                            }
                        }

                        // Обработка HTTP запросов
                        if http_initialized {
                            let status = match w5500.sn_sr(HTTP_SOCKET) {
                                Ok(s) => s,
                                Err(_) => continue,
                            };

                            match status {
                                Ok(SocketStatus::Established) => {
                                    // ESTABLISHED
                                    match w5500.sn_rx_rsr(HTTP_SOCKET) {
                                        Ok(rx_size) => {
                                            if rx_size > 0 {
                                                let mut buffer = [0u8; 512];
                                                let read_size =
                                                    core::cmp::min(rx_size as usize, buffer.len());

                                                match w5500.sn_rx_rd(HTTP_SOCKET) {
                                                    Ok(ptr) => {
                                                        match w5500.sn_rx_buf(
                                                            HTTP_SOCKET,
                                                            ptr,
                                                            &mut buffer[..read_size],
                                                        ) {
                                                            Ok(_) => {
                                                                match w5500.set_sn_rx_rd(
                                                                    HTTP_SOCKET,
                                                                    ptr.wrapping_add(
                                                                        read_size as u16,
                                                                    ),
                                                                ) {
                                                                    Ok(_) => {
                                                                        let _ = w5500.set_sn_cr(
                                                                            HTTP_SOCKET,
                                                                            SocketCommand::Recv,
                                                                        );

                                                                        if let Some((
                                                                            method,
                                                                            path,
                                                                        )) = parse_http_request(
                                                                            &buffer[..read_size],
                                                                        ) {
                                                                            // Вывод только для управляющих запросов
                                                                            if method == "GET"
                                                                                && !path
                                                                                    .starts_with(
                                                                                        "/status",
                                                                                    )
                                                                            {
                                                                                println!(
                                                                                    "🌐 {} {}",
                                                                                    method, path
                                                                                );
                                                                            }

                                                                            if method == "GET" {
                                                                                if path == "/" {
                                                                                    let _ = send_http_response(&mut w5500, HTTP_SOCKET, HTML_PAGE, "text/html");
                                                                                } else if path.starts_with("/api/status") {
                                                                                    // JSON API: Получить полный статус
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
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                        }
                                                                                        Err(_) => {
                                                                                            let json = "{\"success\":false,\"error\":\"Failed to read port\"}";
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                        }
                                                                                    }
                                                                                } else if path.starts_with("/api/inputs") {
                                                                                    // JSON API: Получить только входы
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
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                        }
                                                                                        Err(_) => {
                                                                                            let json = "{\"success\":false,\"error\":\"Failed to read inputs\"}";
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                        }
                                                                                    }
                                                                                } else if path.starts_with("/api/outputs") {
                                                                                    // JSON API: Получить состояние выходов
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
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                        }
                                                                                        Err(_) => {
                                                                                            let json = "{\"success\":false,\"error\":\"Failed to read outputs\"}";
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                        }
                                                                                    }
                                                                                } else if path.starts_with("/api/time") {
                                                                                    // JSON API: Получить текущее время
                                                                                    if let Some(ref ntp) = ntp_time {
                                                                                        let unix_time = ntp.current_timestamp();
                                                                                        let dt = unix_to_datetime(unix_time, TIMEZONE_OFFSET);
                                                                                        let mut json = String::new();
                                                                                        let _ = write!(
                                                                                            json,
                                                                                            "{{\"success\":true,\"timestamp\":{},\"datetime\":{{\"year\":{},\"month\":{},\"day\":{},\"hour\":{},\"minute\":{},\"second\":{}}},\"timezone\":\"UTC{:+}\"}}",
                                                                                            unix_time,
                                                                                            dt.year,
                                                                                            dt.month,
                                                                                            dt.day,
                                                                                            dt.hour,
                                                                                            dt.minute,
                                                                                            dt.second,
                                                                                            TIMEZONE_OFFSET
                                                                                        );
                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                    } else {
                                                                                        let json = "{\"success\":false,\"error\":\"NTP time not available\"}";
                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                    }
                                                                                } else if path.starts_with("/api/set?") {
                                                                                    // JSON API: Установить пин
                                                                                    if let (Some(pin_str), Some(val_str)) = (
                                                                                        parse_query_param(path, "pin"),
                                                                                        parse_query_param(path, "val"),
                                                                                    ) {
                                                                                        if let (Ok(pin_num), Ok(val)) = (
                                                                                            pin_str.parse::<u8>(),
                                                                                            val_str.parse::<u8>(),
                                                                                        ) {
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
                                                                                                        println!("⚡ Pin {} → {}", pin_num, if val != 0 { "HIGH" } else { "LOW" });
                                                                                                        let mut json = String::new();
                                                                                                        let _ = write!(json, "{{\"success\":true,\"pin\":{},\"value\":{}}}", pin_num, val);
                                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                                    }
                                                                                                    Err(_) => {
                                                                                                        let mut json = String::new();
                                                                                                        let _ = write!(json, "{{\"success\":false,\"error\":\"Failed to set pin {}\"}}", pin_num);
                                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, &json, "application/json");
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                let json = "{\"success\":false,\"error\":\"Invalid pin number (4-7)\"}";
                                                                                                let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                            }
                                                                                        } else {
                                                                                            let json = "{\"success\":false,\"error\":\"Invalid parameters\"}";
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                        }
                                                                                    } else {
                                                                                        let json = "{\"success\":false,\"error\":\"Missing pin or val parameter\"}";
                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json");
                                                                                    }
                                                                                } else if path
                                                                                    .starts_with(
                                                                                        "/gpio?",
                                                                                    )
                                                                                {
                                                                                    if let (
                                                                                        Some(pin_str),
                                                                                        Some(val_str),
                                                                                    ) = (
                                                                                        parse_query_param(path, "pin"),
                                                                                        parse_query_param(path, "val"),
                                                                                    ) {
                                                                                        if let (
                                                                                            Ok(pin_num),
                                                                                            Ok(val),
                                                                                        ) = (
                                                                                            pin_str
                                                                                                .parse::<u8>(),
                                                                                            val_str
                                                                                                .parse::<u8>(),
                                                                                        ) {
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
                                                                                                        println!("⚡ Pin {} → {}", pin_num, if val != 0 { "HIGH" } else { "LOW" });
                                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, "OK", "text/plain");
                                                                                                    }
                                                                                                    Err(e) => {
                                                                                                        println!("❌ Pin {} error: {:?}", pin_num, e);
                                                                                                        let _ = send_http_response(&mut w5500, HTTP_SOCKET, "ERROR", "text/plain");
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                let _ = send_http_response(&mut w5500, HTTP_SOCKET, "Invalid pin", "text/plain");
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                } else if path
                                                                                    .starts_with(
                                                                                        "/status",
                                                                                    )
                                                                                {
                                                                                    match mcp
                                                                                        .read_port()
                                                                                    {
                                                                                        Ok(
                                                                                            port_val,
                                                                                        ) => {
                                                                                            let mut status = String::new();
                                                                                            for i in
                                                                                                0..4
                                                                                            {
                                                                                                let val = if port_val & (1 << i) != 0 { 1 } else { 0 };
                                                                                                let _ = writeln!(status, "in{}: {}", i, val);
                                                                                            }
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, &status, "text/plain");
                                                                                        }
                                                                                        Err(e) => {
                                                                                            println!(
                                                                                                "❌ Read error: {:?}",
                                                                                                e
                                                                                            );
                                                                                            let _ = send_http_response(&mut w5500, HTTP_SOCKET, "ERROR", "text/plain");
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    let _ = send_http_response(&mut w5500, HTTP_SOCKET, "404 Not Found", "text/plain");
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    Err(e) => println!(
                                                                        "Failed to set RX ptr: {:?}",
                                                                        e
                                                                    ),
                                                                }
                                                            }
                                                            Err(_) => {}
                                                        }
                                                    }
                                                    Err(_) => {}
                                                }

                                                delay_ms(50);
                                                let _ = w5500
                                                    .set_sn_cr(HTTP_SOCKET, SocketCommand::Close);
                                            }
                                        }
                                        Err(_) => {}
                                    }
                                }
                                Ok(SocketStatus::CloseWait) => {
                                    // CLOSE_WAIT
                                    let _ = w5500.set_sn_cr(HTTP_SOCKET, SocketCommand::Close);
                                }
                                Ok(SocketStatus::Closed) => {
                                    // CLOSED
                                    println!("🔌 HTTP socket closed");
                                    http_initialized = false;
                                }
                                _ => {}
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

        // Обновление дисплея каждые 500ms
        if last_display_update.elapsed() >= Duration::from_millis(500) {
            let port_val = mcp.read_port().unwrap_or(0);

            // Синхронизация NTP каждые 1 час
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

            update_display(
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
