# Обзор модулей проекта

## 📁 Структура проекта

Проект разбит на 5 модулей для лучшей организации кода:

```
src/
├── main.rs      (695 строк) - главная логика, координация модулей
├── ntp.rs       (183 строки) - синхронизация времени через NTP
├── http.rs      (215 строк) - веб-сервер и API
├── display.rs   (110 строк) - управление OLED дисплеем
└── utils.rs     (33 строки)  - вспомогательные функции
```

**Итого:** ~1236 строк (было 1128 строк в одном файле)

---

## 🔧 utils.rs - Утилиты

Базовые функции, используемые во всех модулях.

### Функции:
- `delay_ms(ms: u64)` - блокирующая задержка
- `monotonic_sec() -> u32` - монотонное время с момента запуска

### Типы:
- `CountingRng` - генератор случайных чисел для DHCP

**Зависимости:** `esp_hal`, `rand_core`

---

## ⏰ ntp.rs - NTP клиент

Синхронизация времени с NTP сервером и работа с датой/временем.

### Публичные типы:
```rust
pub struct NtpTime {
    base_timestamp: u64,   // время синхронизации
    sync_instant: Instant, // момент синхронизации
}

pub struct DateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}
```

### Публичные функции:
- `get_ntp_time(&mut W5500) -> Option<u64>` - запрос времени с сервера
- `unix_to_datetime(timestamp: u64, tz: i8) -> DateTime` - конвертация в дату
- `NtpTime::new(timestamp: u64) -> Self` - создать объект времени
- `NtpTime::current_timestamp(&self) -> u64` - текущий timestamp

### Константы:
- `NTP_SERVER` - time.google.com (216.239.35.0)
- `NTP_SOCKET` - Sn::Sn3
- `TIMEZONE_OFFSET` - UTC+3 (Москва)
- `NTP_SYNC_INTERVAL_SECS` - 3600 (1 час)

**Зависимости:** `utils`, `w5500_dhcp`, `esp_hal`

---

## 🌐 http.rs - HTTP сервер

Веб-интерфейс и JSON API для управления GPIO.

### API Endpoints:

#### Веб-интерфейс:
- `GET /` - HTML страница с кнопками управления

#### JSON API:
- `GET /api/status` - полный статус (входы + выходы)
- `GET /api/inputs` - только входы (pins 0-3)
- `GET /api/outputs` - только выходы (pins 4-7)
- `GET /api/time` - текущее время (если синхронизировано)
- `GET /api/set?pin=X&val=Y` - установить выход (X=4-7, Y=0/1)

#### Legacy endpoints:
- `GET /gpio?pin=X&val=Y` - управление GPIO (текстовый ответ)
- `GET /status` - статус входов (текстовый формат)

### Публичные функции:
- `send_http_response(w5500, socket, content, type)` - отправка ответа
- `parse_http_request(buffer) -> Option<(method, path)>` - парсинг запроса
- `parse_query_param(path, param) -> Option<value>` - получить параметр

### Константы:
- `HTML_PAGE` - веб-интерфейс (~3.5 KB)
- `HTTP_PORT` - 80
- `HTTP_SOCKET` - Sn::Sn2

**Зависимости:** `utils`, `w5500_dhcp`, `alloc`

**Пример JSON ответа:**
```json
{
  "success": true,
  "inputs": {"pin0": 1, "pin1": 0, "pin2": 1, "pin3": 0},
  "outputs": {"pin4": 0, "pin5": 1, "pin6": 0, "pin7": 1}
}
```

---

## 🖥️ display.rs - Управление дисплеем

Отображение информации на OLED дисплее SSD1306 128x64.

### Публичные функции:
```rust
pub fn update_display<DI, SIZE>(
    display: &mut Ssd1306<DI, SIZE, BufferedGraphicsMode<SIZE>>,
    link_up: bool,
    ip: Option<Ipv4Addr>,
    port_val: u8,
    ntp_time_obj: Option<&NtpTime>,
)
```

### Формат отображения:
```
┌──────────────────┐
│ NET: Connected   │  - строка 1: статус сети
│ IP:192.168.1.100 │  - строка 2: IP адрес
│ IN:1010          │  - строка 3: входы (pins 0-3)
│ OUT:0101         │  - строка 4: выходы (pins 4-7)
│ 17.11 15:30      │  - строка 5: время или uptime
└──────────────────┘
```

### Варианты отображения времени:
- С NTP: `"17.11 15:30"` (день.месяц час:минута)
- Без NTP: `"Up:2h 15m"` (время работы)

**Зависимости:** `ntp`, `ssd1306`, `embedded_graphics`, `alloc`

---

## 🎯 main.rs - Главная логика

Координация всех модулей, инициализация периферии, главный цикл.

### Основные секции:

#### Инициализация (строки 72-200):
- GPIO (CS, Reset пины)
- I2C для дисплея
- SPI для W5500 и MCP23S08
- DHCP клиент
- Состояния сети

#### Главный цикл (строки 205-343):
1. Проверка Ethernet линка
2. Управление состояниями сети (NoLink → DHCP → Online)
3. Обработка DHCP запросов
4. Синхронизация NTP времени
5. Инициализация HTTP сервера
6. Обработка HTTP запросов
7. Обновление дисплея (каждые 500ms)
8. Ресинхронизация NTP (каждый час)

#### HTTP обработчики (строки 345-695):
- `init_http_server()` - открытие TCP сокета на порту 80
- `handle_http_requests()` - диспетчеризация запросов
- `handle_get_request()` - роутинг по путям
- `handle_api_status()` - /api/status
- `handle_api_inputs()` - /api/inputs
- `handle_api_outputs()` - /api/outputs
- `handle_api_time()` - /api/time
- `handle_api_set()` - /api/set
- `handle_legacy_gpio()` - /gpio (legacy)
- `handle_legacy_status()` - /status (legacy)

### Константы:
- `MAC` - MAC адрес устройства
- `HOSTNAME` - имя хоста для DHCP ("mcp23s08")

**Использует:** все модули (`ntp`, `http`, `display`, `utils`)

---

## 🔄 Зависимости между модулями

```
main.rs
  ├─── ntp.rs
  │     └─── utils.rs (delay_ms)
  ├─── http.rs
  │     └─── utils.rs (delay_ms)
  ├─── display.rs
  │     └─── ntp.rs (DateTime, unix_to_datetime, TIMEZONE_OFFSET)
  └─── utils.rs
```

**Правило:** Модули не зависят друг от друга напрямую (кроме utils и ntp).

---

## 🚀 Как использовать модули

### Пример 1: Получить время с NTP
```rust
use ntp::{get_ntp_time, NtpTime, unix_to_datetime, TIMEZONE_OFFSET};

if let Some(timestamp) = get_ntp_time(&mut w5500) {
    let ntp = NtpTime::new(timestamp);
    let dt = unix_to_datetime(timestamp, TIMEZONE_OFFSET);
    println!("{:04}-{:02}-{:02} {:02}:{:02}", 
             dt.year, dt.month, dt.day, dt.hour, dt.minute);
}
```

### Пример 2: Отправить HTTP ответ
```rust
use http::{send_http_response, HTTP_SOCKET};

let json = r#"{"status":"ok"}"#;
send_http_response(&mut w5500, HTTP_SOCKET, json, "application/json")?;
```

### Пример 3: Обновить дисплей
```rust
use display::update_display;

let port_val = mcp.read_port()?;
update_display(&mut display, link_up, Some(ip), port_val, ntp_time.as_ref());
```

---

## 📊 Статистика модулей

| Модуль     | Строки | Функций | Типов | Роль                    |
|------------|--------|---------|-------|-------------------------|
| main.rs    | 695    | 12      | 1     | Координация, HTTP       |
| ntp.rs     | 183    | 4       | 2     | Синхронизация времени   |
| http.rs    | 215    | 3       | 0     | Веб-сервер, API         |
| display.rs | 110    | 1       | 0     | Визуализация            |
| utils.rs   | 33     | 2       | 1     | Утилиты                 |
| **ИТОГО**  | 1236   | 22      | 4     |                         |

---

## ✅ Преимущества разделения

1. **Читаемость** - каждый модуль имеет четкую цель
2. **Поддерживаемость** - изменения локализованы
3. **Тестируемость** - можно тестировать модули отдельно
4. **Переиспользование** - модули можно использовать в других проектах
5. **Документация** - каждый модуль документирован отдельно

---

## 📝 Рекомендации по разработке

### Добавление нового функционала:
1. Определите, к какому модулю относится функция
2. Если не подходит ни один - создайте новый модуль
3. Добавьте документацию к публичным функциям
4. Обновите этот файл

### Изменение существующего кода:
1. Найдите нужный модуль
2. Внесите изменения
3. Проверьте, что не сломали зависимости
4. Обновите документацию при необходимости

### Создание нового модуля:
1. Создайте `src/new_module.rs`
2. Добавьте `mod new_module;` в `main.rs`
3. Экспортируйте нужные функции/типы
4. Добавьте описание в этот файл