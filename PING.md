# Руководство по функции Ping

## Описание

Функция ping позволяет проверять сетевую связность ESP32 с удаленными хостами через Ethernet контроллер W5500.

## Принцип работы

Вместо традиционного ICMP ping, реализация использует **UDP DNS запросы** (порт 53):

1. Открывается UDP сокет на ESP32
2. Формируется минимальный DNS запрос
3. Запрос отправляется на целевой IP:53
4. Ожидается ответ в течение 1 секунды
5. Измеряется время отклика (RTT)

**Почему DNS, а не ICMP?**
- Проще реализовать с W5500 (не требуется IPRAW режим)
- Большинство серверов отвечают на DNS запросы
- DNS порт (53) редко блокируется фаерволами
- Достаточно для проверки связности

## Использование по умолчанию

В прошивке пинг выполняется автоматически:

- **Целевой хост**: 8.8.8.8 (Google DNS)
- **Интервал**: каждые 5 секунд
- **Только в состоянии**: Online (после получения IP по DHCP)

### Пример вывода консоли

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

→ Pinging 8.8.8.8 [seq=3]
✓ Reply from 8.8.8.8: time=25ms
```

## API функции

```rust
fn ping_host<W5500: Registers + Udp>(
    w5500: &mut W5500,
    target_ip: Ipv4Addr,
    sequence: u16,
) -> Result<(bool, u32), W5500::Error>
```

### Параметры

| Параметр | Тип | Описание |
|----------|-----|----------|
| `w5500` | `&mut W5500` | Мутабельная ссылка на драйвер W5500 |
| `target_ip` | `Ipv4Addr` | IP адрес целевого хоста |
| `sequence` | `u16` | Номер последовательности (для отладки) |

### Возвращаемое значение

| Результат | Описание |
|-----------|----------|
| `Ok((true, rtt_ms))` | Успешный пинг, `rtt_ms` = время отклика в мс |
| `Ok((false, 0))` | Таймаут, хост недоступен |
| `Err(e)` | Ошибка работы с W5500 |

### Пример использования

```rust
use w5500_dhcp::ll::net::Ipv4Addr;

// Пинг Google DNS
let google_dns = Ipv4Addr::new(8, 8, 8, 8);
match ping_host(&mut w5500, google_dns, 0) {
    Ok((true, rtt)) => println!("✓ Ping OK: {}ms", rtt),
    Ok((false, _)) => println!("✗ Timeout"),
    Err(e) => println!("✗ Error: {:?}", e),
}

// Пинг локального шлюза
let gateway = Ipv4Addr::new(192, 168, 1, 1);
match ping_host(&mut w5500, gateway, 0) {
    Ok((true, rtt)) => println!("✓ Gateway OK: {}ms", rtt),
    Ok((false, _)) => println!("✗ Gateway unreachable"),
    Err(e) => println!("✗ Error: {:?}", e),
}
```

## Настройка

### Изменить целевой IP

В файле `board/src/main.rs` найдите код в основном цикле:

```rust
// Было:
let dns_ip = Ipv4Addr::new(8, 8, 8, 8);

// Стало (например, пинг шлюза):
let target_ip = Ipv4Addr::new(192, 168, 1, 1);
println!("→ Pinging Gateway [seq={}]", ping_counter);
match ping_host(&mut w5500, target_ip, ping_counter) {
    // ...
}
```

### Изменить интервал

```rust
// Было: каждые 5 секунд
if last_ping_time.elapsed() >= Duration::from_secs(5) {

// Стало: каждые 10 секунд
if last_ping_time.elapsed() >= Duration::from_secs(10) {
```

### Изменить таймаут

В функции `ping_host()`:

```rust
// Было: 1 секунда
let timeout = Duration::from_millis(1000);

// Стало: 2 секунды
let timeout = Duration::from_millis(2000);
```

### Пинговать несколько хостов

```rust
if last_ping_time.elapsed() >= Duration::from_secs(5) {
    // Пинг Google DNS
    let google = Ipv4Addr::new(8, 8, 8, 8);
    println!("→ Pinging 8.8.8.8");
    if let Ok((true, rtt)) = ping_host(&mut w5500, google, ping_counter) {
        println!("✓ Google DNS: {}ms", rtt);
    }
    
    delay_ms(500); // Задержка между пингами
    
    // Пинг Cloudflare DNS
    let cloudflare = Ipv4Addr::new(1, 1, 1, 1);
    println!("→ Pinging 1.1.1.1");
    if let Ok((true, rtt)) = ping_host(&mut w5500, cloudflare, ping_counter) {
        println!("✓ Cloudflare DNS: {}ms", rtt);
    }
    
    ping_counter = ping_counter.wrapping_add(1);
    last_ping_time = Instant::now();
}
```

## Технические детали

### Используемые ресурсы

- **W5500 Socket**: Sn1 (второй из 8 аппаратных сокетов)
- **Локальный порт**: 3333
- **Протокол**: UDP
- **Целевой порт**: 53 (DNS)

### Структура DNS запроса

```
Offset | Size | Значение | Описание
-------|------|----------|----------
0x00   | 2    | 0x1234   | Transaction ID
0x02   | 2    | 0x0100   | Flags (standard query)
0x04   | 2    | 0x0001   | Questions: 1
0x06   | 2    | 0x0000   | Answer RRs: 0
0x08   | 2    | 0x0000   | Authority RRs: 0
0x0A   | 2    | 0x0000   | Additional RRs: 0
0x0C   | 1    | 0x00     | Root domain "."
0x0D   | 2    | 0x0001   | Type: A (host address)
0x0F   | 2    | 0x0001   | Class: IN (internet)
```

Общий размер пакета: **17 байт**

### Алгоритм работы

1. **Инициализация**:
   - Закрытие сокета Sn1 (если был открыт)
   - Установка режима UDP
   - Открытие сокета на порту 3333

2. **Отправка запроса**:
   - Формирование DNS запроса (17 байт)
   - Отправка на `target_ip:53`
   - Запуск таймера

3. **Ожидание ответа**:
   - Проверка RX буфера каждые 10ms
   - При получении данных → успех
   - При таймауте сокета → неудача
   - Максимальное ожидание: 1000ms

4. **Результат**:
   - Вычисление RTT
   - Закрытие сокета
   - Возврат результата

### Ограничения

1. **Не работает с хостами, блокирующими DNS**:
   - Если хост блокирует UDP:53, пинг не сработает
   - Решение: использовать другой порт (например, HTTP 80)

2. **Точность RTT**:
   - Задержка включает время обработки DNS запроса
   - Реальное сетевое RTT может быть меньше
   - Точность ±10ms из-за `delay_ms(10)` в цикле

3. **Одновременные пинги**:
   - Используется только один сокет (Sn1)
   - Нельзя пинговать несколько хостов одновременно
   - Для параллельных пингов нужны дополнительные сокеты

## Альтернативы

### Настоящий ICMP ping

Для реализации ICMP Echo потребуется:

```rust
// Режим IPRAW + протокол ICMP
w5500.set_sn_mr(socket, SocketMode::default().set_protocol(Protocol::Ipraw))?;
w5500.set_sn_proto(socket, 1)?; // ICMP

// Формирование ICMP Echo Request
let mut packet = [0u8; 32];
packet[0] = 8;  // ICMP Echo Request
packet[1] = 0;  // Code
// ... checksum, ID, sequence, payload
```

**Сложности**:
- Ручное формирование ICMP пакетов
- Вычисление Internet Checksum
- Обработка IP заголовков в ответе
- Проверка ICMP Echo Reply

### TCP проверка (SYN ping)

```rust
// Попытка подключения к порту 80 или 443
// Если SYN-ACK получен → хост доступен
```

**Плюсы**: работает через большинство фаерволов  
**Минусы**: медленнее, оставляет записи в логах

### HTTP запрос

```rust
// GET / HTTP/1.0 на порт 80
// Если ответ получен → сервис доступен
```

**Плюсы**: проверяет не только хост, но и сервис  
**Минусы**: требует обработки HTTP

## Отладка

### Включить подробные логи

```rust
fn ping_host(...) -> Result<(bool, u32), W5500::Error> {
    println!("DEBUG: Opening socket");
    w5500.set_sn_cr(PING_SOCKET, SocketCommand::Open)?;
    
    println!("DEBUG: Socket status = {:?}", w5500.sn_sr(PING_SOCKET)?);
    
    // Отправка
    println!("DEBUG: Sending {} bytes to {:?}", dns_query.len(), target_addr);
    // ...
    
    // Ожидание
    println!("DEBUG: Waiting for response...");
    while ping_start.elapsed() < timeout {
        let rx_size = w5500.sn_rx_rsr(PING_SOCKET)?;
        println!("DEBUG: RX buffer size = {}", rx_size);
        // ...
    }
}
```

### Проверка с помощью Wireshark

На ПК в той же сети запустите Wireshark с фильтром:

```
ip.addr == <ESP32_IP> && dns
```

Вы должны увидеть:
- UDP пакеты от ESP32 на порт 53
- DNS ответы (или их отсутствие)

### Частые проблемы

| Проблема | Причина | Решение |
|----------|---------|---------|
| Всегда таймаут | DNS порт заблокирован | Проверить фаервол, попробовать другой хост |
| RTT очень большой (>100ms) | Медленная сеть или перегрузка | Нормально для плохой сети |
| Ошибка W5500 | Сокет не освобожден | Добавить задержку после Close |
| Пинг не запускается | Не в состоянии Online | Проверить получение DHCP lease |

## Производительность

### Потребление ресурсов

- **RAM**: ~50 байт (буфер DNS запроса + переменные)
- **Flash**: ~2KB кода
- **Сокет W5500**: 1 из 8 (Sn1)
- **CPU**: минимальное (только проверка флагов)

### Нагрузка на сеть

При интервале 5 секунд:
- **Пакетов в минуту**: 12 (request) + 12 (reply) = 24
- **Трафик**: ~40 байт × 24 = ~960 байт/мин
- **Нагрузка**: пренебрежимо мала

## Примеры использования

### Мониторинг доступности шлюза

```rust
let gateway = Ipv4Addr::new(192, 168, 1, 1);
let mut failures = 0u8;

if last_ping_time.elapsed() >= Duration::from_secs(2) {
    match ping_host(&mut w5500, gateway, ping_counter) {
        Ok((true, rtt)) => {
            failures = 0;
            println!("✓ Gateway OK: {}ms", rtt);
        }
        Ok((false, _)) => {
            failures += 1;
            println!("✗ Gateway timeout (failures: {})", failures);
            
            if failures >= 3 {
                println!("⚠ Network problem detected!");
                // Переинициализация сети
            }
        }
        Err(_) => {
            println!("✗ W5500 error");
        }
    }
    
    ping_counter = ping_counter.wrapping_add(1);
    last_ping_time = Instant::now();
}
```

### Ping несколько хостов и выбор лучшего

```rust
let hosts = [
    Ipv4Addr::new(8, 8, 8, 8),      // Google
    Ipv4Addr::new(1, 1, 1, 1),      // Cloudflare
    Ipv4Addr::new(208, 67, 222, 222), // OpenDNS
];

let mut best_host = hosts[0];
let mut best_rtt = u32::MAX;

for host in &hosts {
    if let Ok((true, rtt)) = ping_host(&mut w5500, *host, 0) {
        println!("Host {:?}: {}ms", host, rtt);
        if rtt < best_rtt {
            best_rtt = rtt;
            best_host = *host;
        }
    }
    delay_ms(200);
}

println!("Best DNS: {:?} ({}ms)", best_host, best_rtt);
```

### Определение качества связи

```rust
let target = Ipv4Addr::new(8, 8, 8, 8);
let mut rtt_sum = 0u32;
let mut success_count = 0u8;

for i in 0..10 {
    if let Ok((true, rtt)) = ping_host(&mut w5500, target, i) {
        rtt_sum += rtt;
        success_count += 1;
    }
    delay_ms(500);
}

if success_count > 0 {
    let avg_rtt = rtt_sum / (success_count as u32);
    let packet_loss = ((10 - success_count) * 10) as u8; // %
    
    println!("Packet loss: {}%", packet_loss);
    println!("Average RTT: {}ms", avg_rtt);
    
    if packet_loss < 5 && avg_rtt < 50 {
        println!("✓ Excellent connection");
    } else if packet_loss < 20 && avg_rtt < 200 {
        println!("⚠ Fair connection");
    } else {
        println!("✗ Poor connection");
    }
}
```

## Дополнительные ресурсы

- [W5500 Datasheet](https://www.wiznet.io/product-item/w5500/)
- [DNS Protocol (RFC 1035)](https://www.rfc-editor.org/rfc/rfc1035)
- [w5500-hl Documentation](https://docs.rs/w5500-hl/)
- [ESP32 HAL Documentation](https://docs.rs/esp-hal/)

---

**Версия документа**: 1.0  
**Дата**: 2024  
**Автор**: Anton