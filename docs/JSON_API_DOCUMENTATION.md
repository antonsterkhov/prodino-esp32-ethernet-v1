# 📡 JSON API Documentation

## Версия: 1.2.0
## Дата: 17 ноября 2024

---

## 🎯 Обзор

JSON API предоставляет программный интерфейс для управления GPIO и получения информации о состоянии устройства в формате JSON.

**Base URL**: `http://192.168.1.XXX/api/`

---

## 📋 Endpoints

### 1. GET /api/status

Получить полное состояние всех входов и выходов.

#### Request
```http
GET /api/status HTTP/1.1
Host: 192.168.1.100
```

#### Response (Success)
```json
{
  "success": true,
  "inputs": {
    "pin0": 1,
    "pin1": 1,
    "pin2": 0,
    "pin3": 1
  },
  "outputs": {
    "pin4": 0,
    "pin5": 1,
    "pin6": 0,
    "pin7": 1
  }
}
```

#### Response (Error)
```json
{
  "success": false,
  "error": "Failed to read port"
}
```

#### Примеры использования

**curl**:
```bash
curl http://192.168.1.100/api/status
```

**Python**:
```python
import requests
response = requests.get('http://192.168.1.100/api/status')
data = response.json()
print(f"Pin 0: {data['inputs']['pin0']}")
```

**JavaScript**:
```javascript
fetch('http://192.168.1.100/api/status')
  .then(r => r.json())
  .then(data => console.log(data));
```

---

### 2. GET /api/inputs

Получить состояние только входных пинов (0-3).

#### Request
```http
GET /api/inputs HTTP/1.1
Host: 192.168.1.100
```

#### Response (Success)
```json
{
  "success": true,
  "inputs": {
    "pin0": 1,
    "pin1": 1,
    "pin2": 0,
    "pin3": 1
  }
}
```

#### Response (Error)
```json
{
  "success": false,
  "error": "Failed to read inputs"
}
```

#### Примеры использования

**curl**:
```bash
curl http://192.168.1.100/api/inputs
```

**Python**:
```python
import requests
response = requests.get('http://192.168.1.100/api/inputs')
inputs = response.json()['inputs']
for pin, value in inputs.items():
    print(f"{pin}: {'HIGH' if value else 'LOW'}")
```

**JavaScript**:
```javascript
const response = await fetch('http://192.168.1.100/api/inputs');
const data = await response.json();
console.log('Inputs:', data.inputs);
```

---

### 3. GET /api/time

Получить текущее время с сервера NTP.

#### Request
```http
GET /api/time HTTP/1.1
Host: 192.168.1.100
```

#### Response (Success)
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

#### Response (Error - NTP Not Available)
```json
{
  "success": false,
  "error": "NTP time not available"
}
```

#### Описание полей

| Поле | Тип | Описание |
|------|-----|----------|
| `timestamp` | integer | Unix timestamp (секунды с 1 января 1970) |
| `datetime.year` | integer | Год |
| `datetime.month` | integer | Месяц (1-12) |
| `datetime.day` | integer | День месяца (1-31) |
| `datetime.hour` | integer | Час (0-23) |
| `datetime.minute` | integer | Минуты (0-59) |
| `datetime.second` | integer | Секунды (0-59) |
| `timezone` | string | Часовой пояс (UTC+X) |

#### Примеры использования

**curl**:
```bash
curl http://192.168.1.100/api/time
```

**Python**:
```python
import requests
from datetime import datetime

response = requests.get('http://192.168.1.100/api/time')
data = response.json()

if data['success']:
    dt = data['datetime']
    print(f"Current time: {dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}")
    print(f"Timezone: {data['timezone']}")
    print(f"Unix timestamp: {data['timestamp']}")
else:
    print(f"Error: {data['error']}")
```

**JavaScript**:
```javascript
fetch('http://192.168.1.100/api/time')
  .then(r => r.json())
  .then(data => {
    if (data.success) {
      const dt = data.datetime;
      console.log(`Time: ${dt.year}-${dt.month}-${dt.day} ${dt.hour}:${dt.minute}:${dt.second}`);
      console.log(`Timezone: ${data.timezone}`);
    }
  });
```

#### Особенности

- Время синхронизируется с NTP сервером (time.google.com) при получении IP адреса
- Автоматическая ре-синхронизация каждый час
- Часовой пояс настраивается в прошивке (по умолчанию UTC+3 для Москвы)
- Если NTP не доступен, endpoint вернёт ошибку

---

### 4. GET /api/outputs

Получить текущее состояние выходных пинов (4-7).

#### Request
```http
GET /api/outputs HTTP/1.1
Host: 192.168.1.100
```

#### Response (Success)
```json
{
  "success": true,
  "outputs": {
    "pin4": 0,
    "pin5": 1,
    "pin6": 0,
    "pin7": 1
  }
}
```

#### Response (Error)
```json
{
  "success": false,
  "error": "Failed to read outputs"
}
```

#### Примеры использования

**curl**:
```bash
curl http://192.168.1.100/api/outputs
```

**Python**:
```python
import requests
response = requests.get('http://192.168.1.100/api/outputs')
outputs = response.json()['outputs']
print(f"Pin 4 is {'ON' if outputs['pin4'] else 'OFF'}")
```

---

### 5. GET /api/set?pin=X&val=Y

Установить состояние выходного пина.

#### Parameters

| Параметр | Тип | Диапазон | Описание |
|----------|-----|----------|----------|
| `pin` | integer | 4-7 | Номер пина |
| `val` | integer | 0 или 1 | Значение (0=LOW, 1=HIGH) |

#### Request
```http
GET /api/set?pin=4&val=1 HTTP/1.1
Host: 192.168.1.100
```

#### Response (Success)
```json
{
  "success": true,
  "pin": 4,
  "value": 1
}
```

#### Response (Error - Invalid Pin)
```json
{
  "success": false,
  "error": "Invalid pin number (4-7)"
}
```

#### Response (Error - Missing Parameters)
```json
{
  "success": false,
  "error": "Missing pin or val parameter"
}
```

#### Response (Error - Invalid Parameters)
```json
{
  "success": false,
  "error": "Invalid parameters"
}
```

#### Response (Error - Hardware)
```json
{
  "success": false,
  "error": "Failed to set pin 4"
}
```

#### Примеры использования

**curl**:
```bash
# Включить Pin 4
curl "http://192.168.1.100/api/set?pin=4&val=1"

# Выключить Pin 5
curl "http://192.168.1.100/api/set?pin=5&val=0"
```

**Python**:
```python
import requests

def set_pin(pin, value):
    url = f'http://192.168.1.100/api/set?pin={pin}&val={value}'
    response = requests.get(url)
    result = response.json()
    if result['success']:
        print(f"Pin {pin} set to {value}")
    else:
        print(f"Error: {result['error']}")

# Включить Pin 4
set_pin(4, 1)

# Выключить Pin 4
set_pin(4, 0)
```

**JavaScript**:
```javascript
async function setPin(pin, value) {
  const url = `http://192.168.1.100/api/set?pin=${pin}&val=${value}`;
  const response = await fetch(url);
  const data = await response.json();
  
  if (data.success) {
    console.log(`Pin ${pin} set to ${value}`);
  } else {
    console.error(`Error: ${data.error}`);
  }
}

// Использование
await setPin(4, 1);  // Включить
await setPin(4, 0);  // Выключить
```

---

## 📊 Формат данных

### Структура ответа

Все ответы имеют поле `success`:
- `true` - операция выполнена успешно
- `false` - произошла ошибка (см. поле `error`)

### Значения пинов

- `0` = LOW (0V, GND)
- `1` = HIGH (+3.3V, VCC)

### Входные пины (0-3)

- Pull-up резисторы включены по умолчанию
- Неподключенный вход = `1` (HIGH)
- Подключение к GND = `0` (LOW)

### Выходные пины (4-7)

- Управляются программно
- Изначально все в состоянии `0` (LOW)
- Максимальный ток: 25mA на пин

---

## 🔄 Примеры сценариев

### Сценарий 1: Мониторинг входов

```python
import requests
import time

ESP_IP = "192.168.1.100"

while True:
    response = requests.get(f'http://{ESP_IP}/api/inputs')
    data = response.json()
    
    if data['success']:
        inputs = data['inputs']
        print(f"Inputs: {inputs}")
        
        # Реакция на изменение
        if inputs['pin0'] == 0:
            print("⚠️ Alert: Pin 0 triggered!")
    
    time.sleep(1)
```

### Сценарий 2: Управление релейным модулем

```python
import requests
import time

ESP_IP = "192.168.1.100"

def relay_on(relay_num):
    """Включить реле (pin 4-7)"""
    url = f'http://{ESP_IP}/api/set?pin={relay_num}&val=1'
    response = requests.get(url)
    return response.json()['success']

def relay_off(relay_num):
    """Выключить реле (pin 4-7)"""
    url = f'http://{ESP_IP}/api/set?pin={relay_num}&val=0'
    response = requests.get(url)
    return response.json()['success']

# Включить реле 1 (Pin 4)
relay_on(4)
time.sleep(2)
relay_off(4)

# Включить реле 2 (Pin 5)
relay_on(5)
time.sleep(2)
relay_off(5)
```

### Сценарий 3: Синхронизация с датчиком

```python
import requests
import time

ESP_IP = "192.168.1.100"

def check_sensor_and_control_light():
    # Читаем датчик движения на Pin 0
    response = requests.get(f'http://{ESP_IP}/api/inputs')
    data = response.json()
    
    if data['success']:
        motion_detected = data['inputs']['pin0'] == 0  # Active LOW
        
        if motion_detected:
            # Включаем свет на Pin 4
            requests.get(f'http://{ESP_IP}/api/set?pin=4&val=1')
            print("💡 Свет включен (движение обнаружено)")
        else:
            # Выключаем свет
            requests.get(f'http://{ESP_IP}/api/set?pin=4&val=0')
            print("💡 Свет выключен")

while True:
    check_sensor_and_control_light()
    time.sleep(0.5)
```

### Сценарий 4: Синхронизация времени с устройством

```python
import requests
from datetime import datetime

ESP_IP = "192.168.1.100"

def get_device_time():
    """Получить текущее время с устройства"""
    response = requests.get(f'http://{ESP_IP}/api/time')
    data = response.json()
    
    if data['success']:
        dt = data['datetime']
        print(f"Device time: {dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}")
        print(f"Timezone: {data['timezone']}")
        print(f"Unix timestamp: {data['timestamp']}")
        
        # Сравнение с локальным временем
        local_time = datetime.now()
        device_time = datetime(dt['year'], dt['month'], dt['day'], 
                              dt['hour'], dt['minute'], dt['second'])
        time_diff = abs((device_time - local_time).total_seconds())
        print(f"Time difference: {time_diff:.1f} seconds")
        
        return data['timestamp']
    else:
        print(f"Error: {data['error']}")
        return None

# Использование
timestamp = get_device_time()
```

### Сценарий 5: Веб-дашборд с автообновлением

```html
<!DOCTYPE html>
<html>
<head>
    <title>GPIO Monitor</title>
</head>
<body>
    <h1>GPIO Status</h1>
    <div id="status"></div>
    
    <script>
        const ESP_IP = '192.168.1.100';
        
        async function updateStatus() {
            try {
                const response = await fetch(`http://${ESP_IP}/api/status`);
                const data = await response.json();
                
                if (data.success) {
                    let html = '<h2>Inputs:</h2>';
                    for (let [pin, value] of Object.entries(data.inputs)) {
                        html += `<p>${pin}: ${value ? 'HIGH' : 'LOW'}</p>`;
                    }
                    
                    html += '<h2>Outputs:</h2>';
                    for (let [pin, value] of Object.entries(data.outputs)) {
                        html += `<p>${pin}: ${value ? 'ON' : 'OFF'}</p>`;
                    }
                    
                    document.getElementById('status').innerHTML = html;
                }
            } catch (error) {
                console.error('Error:', error);
            }
        }
        
        // Обновлять каждые 2 секунды
        setInterval(updateStatus, 2000);
        updateStatus();
    </script>
</body>
</html>
```

### Сценарий 6: Логирование событий с временными метками

```python
import requests
import time

ESP_IP = "192.168.1.100"

def log_event_with_timestamp(event_description):
    """Логирование события с временной меткой от устройства"""
    time_response = requests.get(f'http://{ESP_IP}/api/time')
    time_data = time_response.json()
    
    if time_data['success']:
        dt = time_data['datetime']
        timestamp_str = f"{dt['year']}-{dt['month']:02d}-{dt['day']:02d} {dt['hour']:02d}:{dt['minute']:02d}:{dt['second']:02d}"
        print(f"[{timestamp_str}] {event_description}")
    else:
        print(f"[NO TIME] {event_description}")

# Мониторинг входов с временными метками
while True:
    response = requests.get(f'http://{ESP_IP}/api/inputs')
    data = response.json()
    
    if data['success']:
        if data['inputs']['pin0'] == 0:
            log_event_with_timestamp("⚠️ Motion detected on Pin 0")
        if data['inputs']['pin1'] == 0:
            log_event_with_timestamp("🚪 Door opened on Pin 1")
    
    time.sleep(1)
```

### Сценарий 7: Node.js сервер-прокси с временем

```javascript
const express = require('express');
const axios = require('axios');

const app = express();
const ESP_IP = '192.168.1.100';

// Получить текущее время
app.get('/time', async (req, res) => {
    try {
        const response = await axios.get(`http://${ESP_IP}/api/time`);
        res.json(response.data);
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Получить статус
app.get('/status', async (req, res) => {
    try {
        const response = await axios.get(`http://${ESP_IP}/api/status`);
        res.json(response.data);
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Управление пином
app.get('/control/:pin/:value', async (req, res) => {
    const { pin, value } = req.params;
    try {
        const response = await axios.get(
            `http://${ESP_IP}/api/set?pin=${pin}&val=${value}`
        );
        res.json(response.data);
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

app.listen(3000, () => {
    console.log('Proxy server running on port 3000');
});
```

---

## 🔒 Безопасность

### Текущая реализация

⚠️ **API не защищен аутентификацией**

Любой, кто имеет доступ к сети, может управлять устройством.

### Рекомендации

1. **Используйте в закрытой сети** - не выставляйте в интернет
2. **Firewall** - ограничьте доступ на уровне роутера
3. **VPN** - для удаленного доступа используйте VPN
4. **VLAN** - изолируйте IoT устройства в отдельный VLAN

### Будущие улучшения

- [ ] Basic Authentication
- [ ] API ключи
- [ ] HTTPS/TLS
- [ ] Rate limiting

---

## 🎯 Коды ответов HTTP

| Код | Значение |
|-----|----------|
| 200 | OK - запрос выполнен успешно |
| 404 | Not Found - endpoint не найден |

Все ошибки бизнес-логики возвращаются с кодом 200 и полем `"success": false`.

---

## 📊 Производительность

| Операция | Время отклика |
|----------|---------------|
| GET /api/status | ~50-100 мс |
| GET /api/inputs | ~30-60 мс |
| GET /api/outputs | ~30-60 мс |
| GET /api/time | ~20-40 мс |
| GET /api/set | ~40-80 мс |

---

## 🔧 Troubleshooting

### Проблема: CORS ошибка в браузере

**Решение**: Сервер не поддерживает CORS. Используйте:
- Прокси-сервер (Node.js, Python)
- Расширение браузера для отключения CORS
- Серверный код для запросов (не браузер)

### Проблема: Timeout

**Возможные причины**:
- Устройство не в сети
- Неверный IP адрес
- Сетевые проблемы

**Решение**:
```bash
ping 192.168.1.100
curl http://192.168.1.100/api/status
```

### Проблема: {"success":false}

**Решение**: Проверьте:
- Параметры запроса (pin, val)
- Диапазон пинов (4-7 для выходов)
- Состояние MCP23S08

### Проблема: /api/time возвращает "NTP time not available"

**Возможные причины**:
- Устройство только что подключилось к сети
- NTP сервер недоступен
- Проблемы с DNS
- Firewall блокирует UDP порт 123

**Решение**:
```bash
# Проверьте связь с устройством
ping 192.168.1.100

# Подождите 5-10 секунд после подключения
# Попробуйте снова
curl http://192.168.1.100/api/time
```

**Примечание**: Время синхронизируется автоматически при получении IP адреса и затем каждый час.

---

## 📚 Совместимость со старым API

### Старые endpoints (по-прежнему работают)

| Старый | Новый JSON |
|--------|------------|
| GET /status | GET /api/inputs |
| GET /gpio?pin=X&val=Y | GET /api/set?pin=X&val=Y |

Старые endpoints возвращают text/plain, новые - application/json.

---

## 🚀 Миграция с текстового API

### Было (text/plain):
```bash
curl http://192.168.1.100/status
# Ответ:
# in0: 1
# in1: 0
# ...
```

### Стало (application/json):
```bash
curl http://192.168.1.100/api/status
# Ответ:
# {"success":true,"inputs":{"pin0":1,"pin1":0,...},...}
```

### Парсинг в Python

**Старый способ**:
```python
response = requests.get('http://192.168.1.100/status')
lines = response.text.strip().split('\n')
for line in lines:
    pin, value = line.split(': ')
    print(f"{pin} = {value}")
```

**Новый способ**:
```python
response = requests.get('http://192.168.1.100/api/status')
data = response.json()
for pin, value in data['inputs'].items():
    print(f"{pin} = {value}")
```

---

## 💡 Best Practices

### 1. Проверяйте поле success

```python
response = requests.get('http://192.168.1.100/api/status')
data = response.json()

if data['success']:
    # Обрабатываем данные
    print(data['inputs'])
else:
    # Обрабатываем ошибку
    print(f"Error: {data['error']}")
```

### 2. Используйте timeout

```python
try:
    response = requests.get(
        'http://192.168.1.100/api/status',
        timeout=5
    )
except requests.Timeout:
    print("Request timeout")
```

### 3. Обрабатывайте исключения

```python
try:
    response = requests.get('http://192.168.1.100/api/status')
    data = response.json()
except requests.ConnectionError:
    print("Connection error")
except requests.Timeout:
    print("Timeout")
except ValueError:
    print("Invalid JSON")
```

### 4. Кэшируйте статус

```python
import time

class GPIOCache:
    def __init__(self, ttl=1):
        self.ttl = ttl
        self.cache = {}
        self.timestamp = 0
    
    def get_status(self):
        now = time.time()
        if now - self.timestamp > self.ttl:
            response = requests.get('http://192.168.1.100/api/status')
            self.cache = response.json()
            self.timestamp = now
        return self.cache

cache = GPIOCache(ttl=2)  # Обновлять каждые 2 секунды
```

---

## 📞 Поддержка

**Документация**: [README_HTTP_SERVER.md](README_HTTP_SERVER.md)

**Troubleshooting**: [TROUBLESHOOTING_CONNECTION.md](TROUBLESHOOTING_CONNECTION.md)

**Примеры**: См. раздел "Примеры сценариев" выше

---

**Версия**: 1.2.0  
**Дата**: 17 ноября 2024  
**Автор**: Anton  
**Статус**: ✅ Production Ready