# 🌐 ESP32 + W5500 + MCP23S08 HTTP Server

**Полнофункциональный TCP HTTP сервер для удаленного управления GPIO через Ethernet**

[![Version](https://img.shields.io/badge/version-1.2.0-blue.svg)](https://github.com)
[![Status](https://img.shields.io/badge/status-production%20ready-brightgreen.svg)](https://github.com)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

---

## 📋 Описание

Проект реализует HTTP сервер на ESP32 с Ethernet контроллером W5500 для управления GPIO расширителем MCP23S08 через веб-интерфейс и REST API.

### ✨ Основные возможности

- 🌐 **HTTP сервер** на порту 80 с веб-интерфейсом
- 📡 **JSON REST API** для программного управления
- 🔌 **8 GPIO пинов**: 4 входа + 4 выхода
- 🔄 **DHCP** автоматическое получение IP
- ⚡ **Real-time** обновление статуса каждые 2 секунды
- 🎨 **Эмодзи логирование** - только важные события
- 📊 **Индикаторы состояния** для входов и выходов
- 🖥️ **OLED дисплей SSD1306** - отображение статуса системы
- 🕐 **NTP синхронизация времени** - автоматическая синхронизация с time.google.com
- 🐍 **Примеры кода**: Python, JavaScript, Bash

---

## 🚀 Быстрый старт

### 1. Подключите оборудование

```
ESP32 → W5500 (Ethernet):  CS=GPIO33, RST=GPIO12
ESP32 → MCP23S08 (GPIO):   CS=GPIO32
ESP32 → SSD1306 (Display): SDA=GPIO15, SCL=GPIO13
Общие SPI: SCK=GPIO18, MOSI=GPIO23, MISO=GPIO19
```

📋 **Подробная схема**: [docs/WIRING_DIAGRAM.txt](docs/WIRING_DIAGRAM.txt)

### 2. Прошейте ESP32

```bash
cd board
cargo build --release
cargo espflash flash --release --monitor
```

### 3. Найдите IP адрес

```
✅ Got IP: Ipv4Addr([192, 168, 1, 225])
🌐 HTTP server: http://192.168.1.225/
```

### 4. Откройте веб-интерфейс

```
http://192.168.1.225/
```

🎉 **Готово!** Теперь можете управлять GPIO через браузер!

---

## 📡 REST API

### Endpoints

| Метод | URL | Описание |
|-------|-----|----------|
| GET | `/` | Веб-интерфейс (HTML) |
| GET | `/api/status` | Полный статус (JSON) |
| GET | `/api/inputs` | Входы 0-3 (JSON) |
| GET | `/api/outputs` | Выходы 4-7 (JSON) |
| GET | `/api/time` | Текущее время (JSON) |
| GET | `/api/set?pin=X&val=Y` | Управление выходом (JSON) |

### Примеры

```bash
# Получить статус
curl http://192.168.1.225/api/status

# Включить Pin 4
curl "http://192.168.1.225/api/set?pin=4&val=1"

# Выключить Pin 4
curl "http://192.168.1.225/api/set?pin=4&val=0"

# Получить текущее время
curl http://192.168.1.225/api/time
```

### Формат JSON

```json
{
  "success": true,
  "inputs": {
    "pin0": 0,
    "pin1": 0,
    "pin2": 0,
    "pin3": 0
  },
  "outputs": {
    "pin4": 1,
    "pin5": 0,
    "pin6": 0,
    "pin7": 0
  }
}
```

---

## 🔌 Конфигурация GPIO

### Входы (Pins 0-3)
- 📥 **Режим**: Input с pull-up резисторами
- 🔄 **Полярность**: Инвертированная (LOW по умолчанию)
- 🎯 **Применение**: Датчики, кнопки, выключатели

### Выходы (Pins 4-7)
- 📤 **Режим**: Output (LOW по умолчанию)
- ⚡ **Ток**: До 25mA на пин
- 🎯 **Применение**: Реле, светодиоды, управление

---

## 🖥️ OLED Дисплей SSD1306

### Информация на дисплее

Дисплей 128x64 пикселей показывает в реальном времени:

- 🌐 **Статус сети**: Connected / DHCP... / No cable
- 🔗 **IP адрес**: Полученный по DHCP
- 📥 **Входы (IN)**: Состояние пинов 0-3 (0/1)
- 📤 **Выходы (OUT)**: Состояние пинов 4-7 (0/1)
- 🕐 **Дата и время**: Синхронизированные через NTP (DD.MM HH:MM) или Uptime

### Подключение

- **Интерфейс**: I2C
- **SDA**: GPIO15
- **SCL**: GPIO13
- **Адрес**: 0x3C (стандартный)
- **Обновление**: Каждые 500ms

### Пример отображения (с NTP)

```
NET: Connected
IP:192.168.1.225
IN:0000
OUT:1010
17.11 14:35
```

### Пример отображения (без NTP)

```
NET: Connected
IP:192.168.1.225
IN:0000
OUT:1010
Up:2h 15m
```

---

## 🕐 NTP Синхронизация времени

### Возможности

- ⏰ **Автоматическая синхронизация** при получении IP адреса
- 🔄 **Ре-синхронизация** каждый час (3600 секунд)
- 🌍 **NTP сервер**: time.google.com (216.239.35.0)
- 🌐 **Часовой пояс**: UTC+3 (Москва) - настраивается
- 📊 **Отображение**: на OLED дисплее и через API

### API Endpoint

```bash
# Получить текущее время
curl http://192.168.1.225/api/time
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

### Настройка часового пояса

В файле `board/src/main.rs`:

```rust
const TIMEZONE_OFFSET: i8 = 3; // UTC+3 (Москва)
```

**Примеры**:
- Лондон (UTC+0): `0`
- Москва (UTC+3): `3`
- Екатеринбург (UTC+5): `5`
- Нью-Йорк (UTC-5): `-5`

### Логирование

```
🕐 Requesting NTP time...
✅ NTP synced: 2024-11-17 15:30:45 (UTC+3)
```

📖 **Подробная документация**: [docs/NTP_DOCUMENTATION.md](docs/NTP_DOCUMENTATION.md)

---

## 💻 Примеры использования

### Python

```python
import requests

ESP_IP = "192.168.1.225"

# Получить статус
response = requests.get(f"http://{ESP_IP}/api/status")
data = response.json()
print(f"Pin 0: {data['inputs']['pin0']}")

# Включить реле на Pin 4
requests.get(f"http://{ESP_IP}/api/set?pin=4&val=1")
```

### JavaScript

```javascript
// Получить статус
fetch('http://192.168.1.225/api/status')
  .then(r => r.json())
  .then(data => console.log(data));

// Включить Pin 5
fetch('http://192.168.1.225/api/set?pin=5&val=1');
```

### Bash

```bash
# Мониторинг входов
while true; do
  curl -s http://192.168.1.225/api/inputs | jq '.inputs'
  sleep 1
done

# Получить время с устройства
curl -s http://192.168.1.225/api/time | jq '.datetime'
```

---

## 📚 Документация

### 🎯 Для начинающих

| Документ | Описание |
|----------|----------|
| **[QUICKSTART_HTTP.md](docs/QUICKSTART_HTTP.md)** | 🚀 Пошаговая инструкция |
| **[WIRING_DIAGRAM.txt](docs/WIRING_DIAGRAM.txt)** | 🔌 ASCII схема подключения |
| **[README_HTTP_SERVER.md](docs/README_HTTP_SERVER.md)** | 📖 Обзор проекта |

### 💻 Для разработчиков

| Документ | Описание |
|----------|----------|
| **[JSON_API_DOCUMENTATION.md](docs/JSON_API_DOCUMENTATION.md)** | 📡 Полная документация API |
| **[JSON_API_EXAMPLES.md](docs/JSON_API_EXAMPLES.md)** | 💡 Готовые примеры кода |
| **[NTP_DOCUMENTATION.md](docs/NTP_DOCUMENTATION.md)** | 🕐 Документация NTP синхронизации |
| **[CHANGES_HTTP_SERVER.md](docs/CHANGES_HTTP_SERVER.md)** | 🔧 Технические детали |

### 📊 Справочная информация

| Документ | Описание |
|----------|----------|
| **[PROJECT_FINAL_SUMMARY.md](docs/PROJECT_FINAL_SUMMARY.md)** | 📈 Итоговый отчёт |
| **[HTTP_SERVER_SUMMARY.md](docs/HTTP_SERVER_SUMMARY.md)** | 📊 Общая сводка |
| **[PROJECT_CHECKLIST.md](docs/PROJECT_CHECKLIST.md)** | ✅ Чеклист проекта |
| **[INDEX.md](docs/INDEX.md)** | 🗂️ Полная навигация |

---

## 🎨 Веб-интерфейс

### Функции

- 📥 **Входы**: Отображение состояния (HIGH/LOW) с цветовой индикацией
- 📤 **Выходы**: Кнопки ON/OFF + индикатор текущего состояния
- 🔄 **Автообновление**: Каждые 2 секунды
- 📱 **Адаптивный дизайн**: Работает на любых устройствах
- ⚠️ **Обработка ошибок**: Уведомления о проблемах соединения

### Скриншот

```
┌─────────────────────────────────────┐
│  🔌 MCP23S08 GPIO Control           │
├─────────────────────────────────────┤
│  📥 Входы (Pins 0-3)                │
│  Pin 0: [LOW]   Pin 1: [LOW]        │
│  Pin 2: [HIGH]  Pin 3: [LOW]        │
├─────────────────────────────────────┤
│  📤 Выходы (Pins 4-7)               │
│  Pin 4: [ON]  [ON] [OFF]            │
│  Pin 5: [OFF] [ON] [OFF]            │
│  Pin 6: [ON]  [ON] [OFF]            │
│  Pin 7: [OFF] [ON] [OFF]            │
├─────────────────────────────────────┤
│  [🔄 Обновить статус]               │
│  ✓ Обновлено: 14:30:45              │
└─────────────────────────────────────┘
```

---

## 🔧 Техническая информация

### Оборудование

- **MCU**: ESP32 (xtensa-esp32-none-elf)
- **Ethernet**: W5500 (10/100 Mbps, SPI 10MHz)
- **GPIO Expander**: MCP23S08 (8-bit, SPI)
- **Display**: SSD1306 (128x64, I2C)
- **Память**: 98 KB heap, ~2.3 MB flash

### Сеть

- **MAC**: c8:2b:96:ad:88:90
- **DHCP**: Enabled (10 sec timeout)
- **HTTP**: Port 80
- **Hostname**: mcp23s08
- **NTP**: time.google.com, UDP port 123

### Производительность

| Операция | Время |
|----------|-------|
| HTTP запрос | ~50-100 мс |
| GPIO операция | <1 мс |
| DHCP получение | 2-5 сек |
| NTP синхронизация | 0.5-3 сек |
| Ping | <1 мс |

---

## 🐛 Troubleshooting

### Проблема: Не могу подключиться

**Решение**:
1. ✅ Проверьте Ethernet кабель
2. ✅ Убедитесь что DHCP работает
3. ✅ Найдите IP в Serial Monitor
4. ✅ Попробуйте: `ping 192.168.1.XXX`

### Проблема: MCP23S08 не отвечает

**Решение**:
1. ✅ Проверьте CS пин (GPIO5)
2. ✅ Проверьте SPI линии
3. ✅ A0, A1 на GND (Hardware Address = 0)
4. ✅ Проверьте питание 3.3V

### Проблема: Входы показывают неправильно

**Информация**:
- Pull-up резисторы включены
- Полярность инвертирована
- Неподключенный вход = LOW
- Подключение к GND = HIGH

---

## 📦 Структура проекта

```
prodino-esp32-ethernet-v1/
├── board/
│   ├── src/
│   │   └── main.rs              ← HTTP сервер (766 строк)
│   ├── Cargo.toml
│   └── build.rs
├── mcp23s08-io/                 ← Драйвер MCP23S08
│   ├── src/
│   │   ├── mcp23s08.rs
│   │   └── lib.rs
│   └── Cargo.toml
├── docs/                        ← Документация
│   ├── QUICKSTART_HTTP.md
│   ├── JSON_API_DOCUMENTATION.md
│   ├── JSON_API_EXAMPLES.md
│   ├── NTP_DOCUMENTATION.md
│   ├── WIRING_DIAGRAM.txt
│   └── ...
├── Cargo.toml                   ← Workspace
├── .gitignore
└── README.md                    ← Этот файл
```

---

## 🔄 История версий

### v1.4.0 (текущая) - 2024-11-17
- ✅ Добавлена синхронизация времени через NTP (time.google.com)
- ✅ API endpoint `/api/time` для получения текущего времени
- ✅ Отображение даты и времени на OLED дисплее
- ✅ Автоматическая ре-синхронизация каждый час
- ✅ Настраиваемый часовой пояс (UTC+3 по умолчанию)
- ✅ Полная документация NTP в docs/NTP_DOCUMENTATION.md

### v1.3.0 - 2024-11-17
- ✅ Добавлен OLED дисплей SSD1306 (I2C)
- ✅ Отображение статуса сети, IP, GPIO, uptime
- ✅ Обновление дисплея каждые 500ms

### v1.2.0 - 2024-11-17
- ✅ Добавлены индикаторы состояния выходов
- ✅ Переход на JSON API для веб-интерфейса
- ✅ Инверсия полярности входов (LOW по умолчанию)
- ✅ Оптимизация логирования

### v1.1.0 - 2024-11-17
- ✅ Event-driven логирование с эмодзи
- ✅ Уменьшение вывода на 94%
- ✅ Фильтрация шума

### v1.0.0 - 2024-11-17
- ✅ Первый релиз HTTP сервера
- ✅ JSON REST API
- ✅ Веб-интерфейс
- ✅ Полная документация

---

## 🎯 Применение

### ✅ Промышленная автоматика
- Управление реле и механизмами
- Мониторинг датчиков
- Удаленный контроль оборудования

### ✅ Умный дом
- Управление освещением
- Системы безопасности
- Климат-контроль

### ✅ IoT проекты
- REST API интеграция
- Telegram боты
- Мониторинг систем

---

## 🔮 Roadmap

### Планируется в будущем

- [ ] WebSocket для real-time обновлений
- [ ] Basic Authentication
- [ ] HTTPS/TLS поддержка
- [ ] MQTT клиент
- [ ] Веб-конфигурация через браузер
- [ ] OTA обновления прошивки
- [ ] Поддержка нескольких MCP23S08
- [ ] RTC модуль для сохранения времени
- [ ] Настройка NTP через веб-интерфейс

---

## 📄 Лицензия

MIT License - см. файл [LICENSE](LICENSE)

---

## 👤 Автор

**Anton**

- Проект: ESP32 HTTP Server для MCP23S08
- Версия: 1.2.0
- Дата: 17 ноября 2024

---

## 🙏 Благодарности

Спасибо открытым проектам:
- **esp-hal** - HAL для ESP32
- **w5500-dhcp** - DHCP клиент
- **embedded-hal** - Embedded HAL traits

---

## 📞 Поддержка

**Есть вопросы?**

1. 📖 Прочитайте [документацию](docs/)
2. 🐛 Проверьте [troubleshooting](docs/QUICKSTART_HTTP.md#решение-проблем)
3. 💡 Посмотрите [примеры](docs/JSON_API_EXAMPLES.md)

---

## ⭐ Star History

Если проект оказался полезен - поставьте звезду! ⭐

---

**Готово к использованию! 🚀**

---

<div align="center">

**[Быстрый старт](docs/QUICKSTART_HTTP.md)** • 
**[API документация](docs/JSON_API_DOCUMENTATION.md)** • 
**[Примеры](docs/JSON_API_EXAMPLES.md)** • 
**[NTP время](docs/NTP_DOCUMENTATION.md)** • 
**[Схема](docs/WIRING_DIAGRAM.txt)**

Made with ❤️ for ESP32 community

</div>