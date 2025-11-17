# Quick Start Guide - ESP32 Ethernet Ping

Быстрый старт для использования функции ping на ESP32 с W5500.

## 🚀 За 5 минут

### 1. Соберите проект

```bash
cd prodino-esp32-ethernet-v1
cargo build --manifest-path board/Cargo.toml --release
```

### 2. Прошейте ESP32

```bash
cargo espflash flash --manifest-path board/Cargo.toml --release --monitor
```

### 3. Подключите Ethernet кабель

Подключите кабель к плате. Вы увидите:

```
Link up, starting DHCP
DHCP socket ready
LEASED IP = Ipv4Addr([192, 168, 1, 100])
→ Pinging 8.8.8.8 [seq=0]
✓ Reply from 8.8.8.8: time=24ms
```

**Готово!** 🎉 Ping работает автоматически каждые 5 секунд.

---

## 📝 Настройка

### Пинговать свой шлюз

Откройте `board/src/main.rs` и найдите (~строка 275):

```rust
let dns_ip = Ipv4Addr::new(8, 8, 8, 8);
```

Замените на:

```rust
let gateway_ip = Ipv4Addr::new(192, 168, 1, 1); // Ваш шлюз
```

### Изменить интервал

Найдите (~строка 276):

```rust
if last_ping_time.elapsed() >= Duration::from_secs(5) {
```

Замените `5` на нужное количество секунд.

### Изменить таймаут

В функции `ping_host()` (~строка 126):

```rust
let timeout = Duration::from_millis(1000); // 1 секунда
```

---

## 🔧 Распиновка

| Функция | GPIO | Описание |
|---------|------|----------|
| SPI SCK | 18 | Clock |
| SPI MOSI | 23 | Data Out |
| SPI MISO | 19 | Data In |
| W5500 CS | 33 | Chip Select |
| W5500 RST | 12 | Reset |

---

## 🐛 Проблемы?

### Всегда таймаут

```
✗ Request timeout
```

**Решения:**
1. Проверьте кабель Ethernet
2. Убедитесь что IP получен по DHCP
3. Попробуйте пинговать шлюз вместо 8.8.8.8
4. Проверьте фаервол

### Не получает IP

```
no lease yet (dhcp.has_lease() == false)
```

**Решения:**
1. Проверьте подключение кабеля
2. Убедитесь что DHCP сервер работает
3. Перезагрузите ESP32

### Кабель не определяется

```
no LAN cable
```

**Решения:**
1. Проверьте физическое подключение
2. Попробуйте другой кабель
3. Проверьте пины W5500 RST (GPIO 12)

---

## 📊 Что дальше?

- **Подробная документация**: см. [PING.md](PING.md)
- **Полное README**: см. [README.md](README.md)
- **Примеры кода**: см. `board/src/main.rs`

---

## 💡 Примеры использования

### Пинг с подсчетом ошибок

```rust
let mut failures = 0;

match ping_host(&mut w5500, target_ip, seq) {
    Ok((true, rtt)) => {
        failures = 0;
        println!("✓ OK: {}ms", rtt);
    }
    Ok((false, _)) => {
        failures += 1;
        println!("✗ Fail #{}", failures);
    }
    Err(e) => println!("Error: {:?}", e),
}
```

### Пинг нескольких хостов

```rust
let hosts = [
    Ipv4Addr::new(8, 8, 8, 8),    // Google
    Ipv4Addr::new(1, 1, 1, 1),    // Cloudflare
];

for host in &hosts {
    if let Ok((true, rtt)) = ping_host(&mut w5500, *host, 0) {
        println!("{:?}: {}ms", host, rtt);
    }
    delay_ms(200);
}
```

---

**Версия**: 1.0  
**Поддержка**: см. [PING.md](PING.md) для деталей