# 🕐 NTP Time Synchronization Documentation

## Версия: 1.0.0
## Дата: 17 ноября 2024

---

## 🎯 Обзор

Устройство автоматически синхронизирует время с NTP (Network Time Protocol) сервером при подключении к сети. Это обеспечивает точные временные метки для событий, логирования и отображения на OLED дисплее.

---

## 🚀 Быстрый старт

### Получение текущего времени

```bash
curl http://192.168.1.100/api/time
```

**Ответ**:
```json
{
  "success": true,
  "timestamp": 1700234567,
  "datetime": {
    "year": 2024,
    "month": 11,
    "day": 17,
    "hour": 15,
    "minute": 30,
    "second": 45
  },
  "timezone": "UTC+3"
}
```

---

## 📋 Основные характеристики

| Характеристика | Значение |
|----------------|----------|
| **NTP Сервер** | time.google.com (216.239.35.0) |
| **Порт** | 123 (UDP) |
| **Часовой пояс** | UTC+3 (Москва) - настраивается |
| **Первая синхронизация** | При получении IP адреса |
| **Автоматическая ре-синхронизация** | Каждый час (3600 секунд) |
| **Таймаут запроса** | 3 секунды |
| **Точность** | ±1 секунда |

---

## ⚙️ Конфигурация

### Настройка часового пояса

Часовой пояс настраивается в файле `board/src/main.rs`:

```rust
const TIMEZONE_OFFSET: i8 = 3; // UTC+3 (Москва)
```

#### Примеры для разных часовых поясов:

| Город | Часовой пояс | Значение |
|-------|--------------|----------|
| Лондон | UTC+0 | `0` |
| Москва | UTC+3 | `3` |
| Екатеринбург | UTC+5 | `5` |
| Владивосток | UTC+10 | `10` |
| Нью-Йорк | UTC-5 | `-5` |
| Лос-Анджелес | UTC-8 | `-8` |

### Изменение NTP сервера

```rust
const NTP_SERVER: Ipv4Addr = Ipv4Addr::new(216, 239, 35, 0); // time.google.com
```

#### Альтернативные NTP серверы:

| Сервер | IP адрес | Описание |
|--------|----------|----------|
| time.google.com | 216.239.35.0 | Google NTP |
| pool.ntp.org | Varies | NTP Pool Project |
| time.nist.gov | 129.6.15.28 | NIST Time Server |
| time.windows.com | Varies | Microsoft NTP |
| ru.pool.ntp.org | Varies | Российский NTP пул |

### Изменение интервала синхронизации

```rust
const NTP_SYNC_INTERVAL_SECS: u64 = 3600; // 1 час
```

**Рекомендуемые значения**:
- Минимум: 600 секунд (10 минут)
- Оптимально: 3600 секунд (1 час)
- Максимум: 86400 секунд (24 часа)

---

## 🔄 Процесс синхронизации

### Последовательность событий

```mermaid
graph TD
    A[Устройство получает IP] --> B[Отправка NTP запроса]
    B --> C{Ответ получен?}
    C -->|Да| D[Сохранение времени]
    C -->|Нет| E[Таймаут через 3 сек]
    D --> F[Отображение на дисплее]
    E --> G[Использование uptime]
    F --> H[Ожидание 1 час]
    H --> I[Автоматическая ре-синхронизация]
    I --> B
```

### Логирование

При успешной синхронизации в консоли отображается:

```
🕐 Requesting NTP time...
✅ NTP synced: 2024-11-17 15:30:45 (UTC+3)
```

При ре-синхронизации:

```
🔄 Re-syncing NTP time...
✅ NTP re-synced: 15:30:45
```

При ошибке:

```
🕐 Requesting NTP time...
❌ Failed to get NTP time
```

Или при ре-синхронизации:

```
🔄 Re-syncing NTP time...
⚠️ NTP re-sync failed, keeping current time
```

---

## 📊 Отображение времени

### На OLED дисплее

**Когда NTP синхронизировано**:
```
NET: Connected
IP:192.168.1.100
IN:0000
OUT:0000
17.11 15:30
```

**Когда NTP недоступно** (отображается uptime):
```
NET: Connected
IP:192.168.1.100
IN:0000
OUT:0000
Up:2h 15m
```

### Через API

```bash
curl http://192.168.1.100/api/time
```

**Формат ответа**:
```json
{
  "success": true,
  "timestamp": 1700234567,
  "datetime": {
    "year": 2024,
    "month": 11,
    "day": 17,
    "hour": 15,
    "minute": 30,
    "second": 45
  },
  "timezone": "UTC+3"
}
```

---

## 💻 Примеры использования

### Python: Получение и форматирование времени

```python
import requests
from datetime import datetime

def get_device_time(ip):
    """Получить время с устройства"""
    response = requests.get(f'http://{ip}/api/time')
    data = response.json()
    
    if data['success']:
        dt = data['datetime']
        # Форматирование времени
        time_str = f"{dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}"
        print(f"Device time: {time_str} ({data['timezone']})")
        return data['timestamp']
    else:
        print(f"Error: {data['error']}")
        return None

# Использование
timestamp = get_device_time("192.168.1.100")
```

### Python: Синхронизация локального времени

```python
import requests
from datetime import datetime, timedelta

def sync_with_device(ip):
    """Синхронизировать локальное время с устройством"""
    response = requests.get(f'http://{ip}/api/time')
    data = response.json()
    
    if data['success']:
        dt = data['datetime']
        device_time = datetime(dt['year'], dt['month'], dt['day'],
                              dt['hour'], dt['minute'], dt['second'])
        local_time = datetime.now()
        
        diff = (device_time - local_time).total_seconds()
        
        print(f"Device time: {device_time}")
        print(f"Local time:  {local_time}")
        print(f"Difference:  {diff:.1f} seconds")
        
        if abs(diff) > 10:
            print("⚠️ Warning: Time difference > 10 seconds!")
        else:
            print("✅ Time is synchronized")
    else:
        print(f"Error: {data['error']}")

sync_with_device("192.168.1.100")
```

### JavaScript: Отображение времени на веб-странице

```javascript
async function displayDeviceTime(ip) {
    try {
        const response = await fetch(`http://${ip}/api/time`);
        const data = await response.json();
        
        if (data.success) {
            const dt = data.datetime;
            const timeString = `${dt.year}-${String(dt.month).padStart(2,'0')}-${String(dt.day).padStart(2,'0')} ` +
                             `${String(dt.hour).padStart(2,'0')}:${String(dt.minute).padStart(2,'0')}:${String(dt.second).padStart(2,'0')}`;
            
            console.log(`Device time: ${timeString} (${data.timezone})`);
            console.log(`Unix timestamp: ${data.timestamp}`);
            
            // Отображение на странице
            document.getElementById('device-time').textContent = timeString;
            document.getElementById('timezone').textContent = data.timezone;
        } else {
            console.error(`Error: ${data.error}`);
            document.getElementById('device-time').textContent = 'N/A';
        }
    } catch (error) {
        console.error('Failed to fetch time:', error);
    }
}

// Обновление каждую секунду
setInterval(() => displayDeviceTime('192.168.1.100'), 1000);
```

### Python: Логирование событий с временными метками

```python
import requests
import time

class DeviceLogger:
    def __init__(self, device_ip):
        self.device_ip = device_ip
    
    def get_timestamp(self):
        """Получить временную метку с устройства"""
        try:
            response = requests.get(f'http://{self.device_ip}/api/time', timeout=2)
            data = response.json()
            
            if data['success']:
                dt = data['datetime']
                return f"{dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}"
        except:
            pass
        
        # Fallback на локальное время
        return time.strftime("%Y-%m-%d %H:%M:%S")
    
    def log(self, message):
        """Логировать сообщение с временной меткой"""
        timestamp = self.get_timestamp()
        print(f"[{timestamp}] {message}")

# Использование
logger = DeviceLogger("192.168.1.100")
logger.log("Device started")
logger.log("Monitoring inputs...")
```

### Bash: Проверка синхронизации времени

```bash
#!/bin/bash

DEVICE_IP="192.168.1.100"

echo "Checking NTP time synchronization..."

# Получить время с устройства
RESPONSE=$(curl -s "http://${DEVICE_IP}/api/time")

# Проверить успех
SUCCESS=$(echo $RESPONSE | jq -r '.success')

if [ "$SUCCESS" = "true" ]; then
    YEAR=$(echo $RESPONSE | jq -r '.datetime.year')
    MONTH=$(echo $RESPONSE | jq -r '.datetime.month')
    DAY=$(echo $RESPONSE | jq -r '.datetime.day')
    HOUR=$(echo $RESPONSE | jq -r '.datetime.hour')
    MINUTE=$(echo $RESPONSE | jq -r '.datetime.minute')
    SECOND=$(echo $RESPONSE | jq -r '.datetime.second')
    TIMEZONE=$(echo $RESPONSE | jq -r '.timezone')
    
    printf "Device time: %04d-%02d-%02d %02d:%02d:%02d (%s)\n" \
        $YEAR $MONTH $DAY $HOUR $MINUTE $SECOND "$TIMEZONE"
    
    echo "✅ NTP is synchronized"
else
    ERROR=$(echo $RESPONSE | jq -r '.error')
    echo "❌ Error: $ERROR"
fi
```

---

## 🔧 Troubleshooting

### Проблема: "NTP time not available"

**Причины**:
1. Устройство только что получило IP адрес
2. NTP сервер недоступен
3. Проблемы с DNS
4. Firewall блокирует UDP порт 123
5. Проблемы с сетью

**Решения**:

1. **Подождите 5-10 секунд** после подключения устройства к сети:
   ```bash
   sleep 10
   curl http://192.168.1.100/api/time
   ```

2. **Проверьте связь с устройством**:
   ```bash
   ping 192.168.1.100
   ```

3. **Проверьте доступность NTP сервера**:
   ```bash
   ping time.google.com
   ```

4. **Проверьте firewall**:
   - Убедитесь, что UDP порт 123 не заблокирован
   - Проверьте правила firewall на роутере

5. **Проверьте логи устройства**:
   - Подключитесь через serial monitor
   - Проверьте сообщения о NTP

### Проблема: Неправильное время (смещение)

**Причина**: Неверно настроен часовой пояс

**Решение**: Измените константу `TIMEZONE_OFFSET` в `board/src/main.rs`:

```rust
const TIMEZONE_OFFSET: i8 = 3; // Ваш часовой пояс
```

### Проблема: Время отстает или убегает

**Причина**: Время обновляется локально между синхронизациями

**Решение**: Это нормально. Время автоматически корректируется при следующей синхронизации (каждый час).

**Точность**: ±1-2 секунды в час (зависит от кристалла ESP32)

### Проблема: Частые сбои синхронизации

**Причины**:
1. Нестабильное сетевое соединение
2. Проблемы с NTP сервером
3. Проблемы с DNS

**Решения**:

1. **Используйте IP адрес вместо доменного имени**:
   ```rust
   const NTP_SERVER: Ipv4Addr = Ipv4Addr::new(216, 239, 35, 0);
   ```

2. **Используйте ближайший NTP сервер**:
   - Для России: `ru.pool.ntp.org`
   - Для Европы: `europe.pool.ntp.org`
   - Для Азии: `asia.pool.ntp.org`

3. **Увеличьте таймаут** (в `get_ntp_time()` функции):
   ```rust
   while timeout.elapsed() < Duration::from_secs(5) { // Было 3
   ```

---

## 📈 Мониторинг синхронизации

### Python скрипт для мониторинга

```python
import requests
import time
from datetime import datetime

def monitor_ntp_sync(device_ip, interval=60):
    """Мониторинг синхронизации NTP"""
    print(f"Monitoring NTP synchronization on {device_ip}")
    print("Press Ctrl+C to stop\n")
    
    last_timestamp = None
    
    try:
        while True:
            try:
                response = requests.get(f'http://{device_ip}/api/time', timeout=5)
                data = response.json()
                
                if data['success']:
                    timestamp = data['timestamp']
                    dt = data['datetime']
                    
                    time_str = f"{dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}"
                    
                    if last_timestamp:
                        drift = timestamp - last_timestamp - interval
                        print(f"[{datetime.now().strftime('%H:%M:%S')}] Time: {time_str} | Drift: {drift:+.1f}s")
                    else:
                        print(f"[{datetime.now().strftime('%H:%M:%S')}] Time: {time_str} | Initial sync")
                    
                    last_timestamp = timestamp
                else:
                    print(f"[{datetime.now().strftime('%H:%M:%S')}] Error: {data['error']}")
                    
            except Exception as e:
                print(f"[{datetime.now().strftime('%H:%M:%S')}] Connection error: {e}")
            
            time.sleep(interval)
            
    except KeyboardInterrupt:
        print("\nMonitoring stopped")

# Запуск мониторинга (проверка каждые 60 секунд)
monitor_ntp_sync("192.168.1.100", interval=60)
```

---

## 🔒 Безопасность

### Текущая реализация

- ✅ Использует UDP (легковесный протокол)
- ✅ Таймаут 3 секунды (защита от зависания)
- ✅ Проверка валидности ответа
- ⚠️ Не проверяется подлинность сервера (не критично для NTP)

### Рекомендации

1. **Используйте доверенные NTP серверы**:
   - Google (time.google.com)
   - Cloudflare (time.cloudflare.com)
   - NIST (time.nist.gov)

2. **Используйте локальный NTP сервер** в корпоративной сети для лучшей безопасности

3. **Мониторьте аномалии** во времени (резкие изменения могут указывать на проблемы)

---

## 📊 Технические детали

### Формат NTP пакета

```
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|LI | VN  |Mode |    Stratum    |     Poll      |   Precision   |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                         Root Delay                            |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                         Root Dispersion                       |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                          Reference ID                         |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                     Reference Timestamp (64)                  +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                      Origin Timestamp (64)                    +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                      Receive Timestamp (64)                   +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                                                               |
+                      Transmit Timestamp (64)                  +
|                                                               |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
```

### Реализация в коде

Используется упрощенная версия NTP клиента:
- Отправка запроса с флагами LI=0, Version=3, Mode=3 (client)
- Получение Transmit Timestamp из ответа (байты 40-43)
- Конвертация из NTP epoch (1900) в Unix epoch (1970)

### Структура хранения времени

```rust
struct NtpTime {
    base_timestamp: u64,  // Unix timestamp при синхронизации
    sync_instant: Instant, // Момент синхронизации
}
```

Текущее время вычисляется как:
```rust
current_time = base_timestamp + (now - sync_instant)
```

Это позволяет избежать накопления ошибок и обеспечивает плавное течение времени между синхронизациями.

---

## 🎯 Best Practices

### 1. Обрабатывайте отсутствие NTP

```python
response = requests.get('http://192.168.1.100/api/time')
data = response.json()

if data['success']:
    # Используем время с устройства
    timestamp = data['timestamp']
else:
    # Используем локальное время
    timestamp = int(time.time())
```

### 2. Кэшируйте время

Не запрашивайте время слишком часто. Оптимально - раз в минуту или реже.

```python
class TimeCache:
    def __init__(self, device_ip, ttl=60):
        self.device_ip = device_ip
        self.ttl = ttl
        self.cached_time = None
        self.cache_timestamp = 0
    
    def get_time(self):
        now = time.time()
        if now - self.cache_timestamp > self.ttl:
            response = requests.get(f'http://{self.device_ip}/api/time')
            data = response.json()
            if data['success']:
                self.cached_time = data['timestamp']
                self.cache_timestamp = now
        return self.cached_time
```

### 3. Учитывайте часовой пояс

При сравнении времени учитывайте часовой пояс устройства:

```python
import pytz
from datetime import datetime

response = requests.get('http://192.168.1.100/api/time')
data = response.json()

if data['success']:
    # Устройство возвращает время в UTC+3
    dt = datetime(data['datetime']['year'], 
                  data['datetime']['month'],
                  data['datetime']['day'],
                  data['datetime']['hour'],
                  data['datetime']['minute'],
                  data['datetime']['second'],
                  tzinfo=pytz.timezone('Europe/Moscow'))
```

### 4. Мониторьте качество синхронизации

Регулярно проверяйте расхождение времени между устройством и эталонным источником.

---

## 📚 Дополнительные ресурсы

### Документация

- [NTP RFC 5905](https://tools.ietf.org/html/rfc5905) - Официальная спецификация NTP
- [JSON API Documentation](JSON_API_DOCUMENTATION.md) - Полное описание API
- [HTTP Server README](README_HTTP_SERVER.md) - Общая документация сервера

### Полезные ссылки

- [NTP Pool Project](https://www.ntppool.org/) - Глобальный пул NTP серверов
- [Time.is](https://time.is/) - Проверка точности времени
- [TimeZoneDB](https://timezonedb.com/) - База данных часовых поясов

---

## 📝 Changelog

### Version 1.0.0 (17 ноября 2024)

- ✅ Реализация NTP клиента
- ✅ Автоматическая синхронизация при подключении
- ✅ Ре-синхронизация каждый час
- ✅ API endpoint `/api/time`
- ✅ Отображение времени на OLED дисплее
- ✅ Поддержка часовых поясов
- ✅ Обработка ошибок и таймаутов

---

## 🔮 Планы на будущее

- [ ] Поддержка SNTP (Simple NTP)
- [ ] Возможность установки времени вручную через API
- [ ] Сохранение времени в RTC (если доступен)
- [ ] Автоматическое определение часового пояса
- [ ] Поддержка летнего/зимнего времени
- [ ] Статистика качества синхронизации
- [ ] Webhook для уведомления о проблемах с NTP

---

**Версия**: 1.0.0  
**Дата**: 17 ноября 2024  
**Автор**: Anton  
**Статус**: ✅ Production Ready