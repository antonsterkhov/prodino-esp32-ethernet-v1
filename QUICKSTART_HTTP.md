# Быстрый старт HTTP сервера для MCP23S08

## 🚀 Быстрая настройка

### 1. Подключение оборудования

#### ESP32 + W5500 (Ethernet)
- CS (W5500): GPIO33
- RST (W5500): GPIO12
- SCK: GPIO18
- MOSI: GPIO23
- MISO: GPIO19

#### MCP23S08 (GPIO Expander)
- CS (MCP23S08): GPIO5
- SCK: GPIO18 (общая с W5500)
- MOSI: GPIO23 (общая с W5500)
- MISO: GPIO19 (общая с W5500)
- A0, A1: GND (Hardware Address = 0)

### 2. Прошивка ESP32

```bash
cd board
cargo build --release
cargo espflash flash --release --monitor
```

### 3. Получение IP адреса

Откройте Serial Monitor и найдите строки:
```
LEASED IP = Ipv4Addr([192, 168, 1, 100])
HTTP server will be available at http://192.168.1.100/
HTTP server listening on port 80
```

### 4. Открытие веб-интерфейса

Откройте браузер и перейдите по адресу из лога (например: `http://192.168.1.100`)

## 📋 Конфигурация GPIO

По умолчанию настроены:
- **Пины 0-3**: Входы с pull-up резисторами
- **Пины 4-7**: Выходы (изначально LOW)

## 🎮 Использование веб-интерфейса

### Чтение входов
Статус входов обновляется автоматически каждые 2 секунды:
- **Зеленый (HIGH)**: на входе +3.3V или не подключен (pull-up)
- **Серый (LOW)**: вход подключен к GND

### Управление выходами
Нажмите кнопки:
- **ON**: установить выход в HIGH (+3.3V)
- **OFF**: установить выход в LOW (GND)

## 🔌 API для программного доступа

### Установить выход
```bash
curl "http://192.168.1.100/gpio?pin=4&val=1"  # Pin 4 = HIGH
curl "http://192.168.1.100/gpio?pin=5&val=0"  # Pin 5 = LOW
```

### Прочитать входы
```bash
curl "http://192.168.1.100/status"
```
Ответ:
```
in0: 1
in1: 0
in2: 1
in3: 0
```

## 🐛 Решение проблем

### Нет связи с устройством
1. ✅ Проверьте Ethernet кабель
2. ✅ Убедитесь что DHCP сервер работает
3. ✅ Проверьте что компьютер и ESP32 в одной сети
4. ✅ Попробуйте пропинговать IP адрес: `ping 192.168.1.100`

### MCP23S08 не отвечает
В логах должна быть строка:
```
MCP23S08 initialized successfully
MCP23S08 configured: pins 0-3=inputs, pins 4-7=outputs
```

Если видите ошибку:
1. ✅ Проверьте подключение CS пина (GPIO5)
2. ✅ Проверьте общие SPI линии (SCK, MOSI, MISO)
3. ✅ Убедитесь что Hardware Address = 0 (A0=GND, A1=GND)
4. ✅ Проверьте питание MCP23S08

### Входы показывают всегда HIGH
Это нормально! Pull-up резисторы включены по умолчанию.
- Для получения LOW подключите вход к GND
- Для получения HIGH оставьте вход неподключенным или подключите к +3.3V

## 📊 Примеры использования

### Python скрипт управления
```python
import requests

ESP_IP = "192.168.1.100"

# Включить реле на Pin 4
requests.get(f"http://{ESP_IP}/gpio?pin=4&val=1")

# Выключить реле на Pin 5
requests.get(f"http://{ESP_IP}/gpio?pin=5&val=0")

# Прочитать состояние входов
response = requests.get(f"http://{ESP_IP}/status")
print(response.text)
```

### JavaScript в браузере
```javascript
// Включить Pin 6
fetch('http://192.168.1.100/gpio?pin=6&val=1')
  .then(r => r.text())
  .then(data => console.log('OK:', data));

// Прочитать статус
fetch('http://192.168.1.100/status')
  .then(r => r.text())
  .then(data => console.log('Status:', data));
```

### Bash скрипт мониторинга
```bash
#!/bin/bash
ESP_IP="192.168.1.100"

while true; do
  echo "=== $(date) ==="
  curl -s "http://$ESP_IP/status"
  echo ""
  sleep 2
done
```

## 🔧 Изменение конфигурации

### Изменить конфигурацию пинов

Откройте `board/src/main.rs` и найдите:
```rust
// Настройка пинов: 0-3 входы (1), 4-7 выходы (0)
// IODIR: 1 = input, 0 = output
// Биты: 7 6 5 4 3 2 1 0
//       0 0 0 0 1 1 1 1 = 0x0F
match mcp.set_port_direction(0x0F) {
```

Примеры:
- Все входы: `0xFF`
- Все выходы: `0x00`
- Pin 0-1 входы, 2-7 выходы: `0x03`
- Pin 0-5 входы, 6-7 выходы: `0x3F`

### Изменить HTTP порт

В `board/src/main.rs`:
```rust
const HTTP_PORT: u16 = 80;  // Измените на нужный порт
```

### Изменить MAC адрес

В `board/src/main.rs`:
```rust
const MAC: Eui48Addr = Eui48Addr::new(0xc8, 0x2b, 0x96, 0xad, 0x88, 0x90);
```

## 📚 Дополнительная информация

Полная документация: [HTTP_SERVER_README.md](HTTP_SERVER_README.md)

Standalone HTML для тестирования: [web_interface.html](web_interface.html)