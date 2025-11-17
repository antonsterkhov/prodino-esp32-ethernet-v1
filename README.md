# Prodino ESP32 Ethernet v1

Проект для платы Prodino ESP32 с Ethernet контроллером W5500.

## Возможности

- ✅ Ethernet подключение через W5500 SPI
- ✅ DHCP клиент для автоматического получения IP адреса
- ✅ Автоматическое переподключение при отключении кабеля
- ✅ **Ping функциональность** для проверки сетевой связности
- ✅ Поддержка MCP23S08 GPIO расширителя

## Архитектура

Проект состоит из двух основных компонентов:

- **board** - основная прошивка для ESP32
- **mcp23s08-io** - драйвер для GPIO расширителя MCP23S08

## Функция Ping

### Описание

Реализована функция проверки сетевой связности (`ping`), которая работает следующим образом:

1. Открывает UDP сокет на ESP32
2. Отправляет DNS запрос на целевой IP адрес (порт 53)
3. Ожидает ответа в течение 1 секунды
4. Измеряет время отклика (RTT)

### Использование

По умолчанию устройство пингует Google DNS (8.8.8.8) каждые 5 секунд в состоянии `Online`.

Пример вывода в консоль:
```
Link up, starting DHCP
DHCP socket ready
calling dhcp.process() at now = 0
next dhcp.process() after = 4 (delta = 4)
LEASED IP = Ipv4Addr([192, 168, 1, 100])
→ Pinging 8.8.8.8 [seq=0]
✓ Reply from 8.8.8.8: time=24ms
→ Pinging 8.8.8.8 [seq=1]
✓ Reply from 8.8.8.8: time=23ms
→ Pinging 8.8.8.8 [seq=2]
✗ Request timeout
```

### Настройка

Для изменения целевого IP адреса или интервала пингования, отредактируйте `board/src/main.rs`:

```rust
// Изменить целевой IP
let target_ip = Ipv4Addr::new(192, 168, 1, 1); // Ваш шлюз

// Изменить интервал (в main loop)
if last_ping_time.elapsed() >= Duration::from_secs(10) { // 10 секунд
    // ...
}
```

### API функции ping_host

```rust
fn ping_host<W5500: Registers + Udp>(
    w5500: &mut W5500,
    target_ip: Ipv4Addr,
    sequence: u16,
) -> Result<(bool, u32), W5500::Error>
```

**Параметры:**
- `w5500` - мутабельная ссылка на драйвер W5500
- `target_ip` - целевой IP адрес для проверки
- `sequence` - номер последовательности (для отладки)

**Возвращает:**
- `Ok((true, rtt_ms))` - успешный пинг, `rtt_ms` = время отклика в миллисекундах
- `Ok((false, 0))` - таймаут, хост недоступен
- `Err(e)` - ошибка W5500

### Технические детали

- **Протокол**: UDP запрос на порт 53 (DNS)
- **Сокет**: Sn1 (второй аппаратный сокет W5500)
- **Таймаут**: 1000 мс
- **Локальный порт**: 3333

> **Примечание**: Функция использует DNS запрос вместо ICMP Echo, так как это проще реализовать с W5500 и большинство серверов отвечают на DNS запросы. Для настоящего ICMP ping потребуется режим IPRAW и ручная обработка ICMP пакетов.

## Конфигурация оборудования

### Пины ESP32

| Функция | GPIO | Описание |
|---------|------|----------|
| SPI SCK | 18 | SPI Clock |
| SPI MOSI | 23 | Master Out Slave In |
| SPI MISO | 19 | Master In Slave Out |
| W5500 CS | 33 | Chip Select для Ethernet |
| W5500 RST | 12 | Reset для W5500 |

### Параметры SPI

- **Скорость**: 30 MHz
- **Режим**: Mode 0
- **Шина**: SPI2

## Сборка проекта

```bash
# Проверка
cargo check --manifest-path board/Cargo.toml

# Сборка release версии
cargo build --manifest-path board/Cargo.toml --release

# Прошивка
cargo espflash flash --manifest-path board/Cargo.toml --release --monitor
```

## Зависимости

- `esp-hal` v1.0.0 - HAL для ESP32
- `w5500-dhcp` v0.7.0 - DHCP клиент для W5500
- `w5500-hl` v0.12.0 - Высокоуровневые функции W5500 (UDP/TCP)
- `embedded-hal` v1.0.0 - Стандартные трейты embedded
- `esp-println` v0.16.1 - Вывод в консоль

## Состояния сети

Устройство имеет три состояния:

1. **NoLink** - Ethernet кабель не подключен
2. **DhcpInit** - Кабель подключен, получение IP адреса
3. **Online** - IP получен, сеть работает (ping активен)

## MAC адрес

По умолчанию используется MAC адрес: `C8:2B:96:AD:88:90`

Для изменения отредактируйте константу в `board/src/main.rs`:

```rust
const MAC: Eui48Addr = Eui48Addr::new(0xc8, 0x2b, 0x96, 0xad, 0x88, 0x90);
```

## Требования

- Rust 1.88+ (edition 2024)
- `xtensa-esp32-none-elf` target
- espflash для прошивки

## Лицензия

Уточните лицензию проекта.

## Автор

Anton