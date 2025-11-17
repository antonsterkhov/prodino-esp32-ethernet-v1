# 📚 JSON API - Готовые примеры

## Быстрый старт с JSON API

---

## 🐍 Python примеры

### Пример 1: Простое управление реле

```python
import requests
import time

ESP_IP = "192.168.1.225"  # Замените на ваш IP

def set_relay(pin, state):
    """Управление реле"""
    url = f"http://{ESP_IP}/api/set?pin={pin}&val={state}"
    response = requests.get(url)
    data = response.json()
    
    if data['success']:
        print(f"✅ Реле {pin} {'включено' if state else 'выключено'}")
    else:
        print(f"❌ Ошибка: {data['error']}")

# Включить реле на Pin 4
set_relay(4, 1)
time.sleep(2)

# Выключить реле
set_relay(4, 0)
```

### Пример 2: Мониторинг всех входов

```python
import requests
import time

ESP_IP = "192.168.1.225"

def monitor_inputs():
    """Постоянный мониторинг входов"""
    print("🔍 Мониторинг входов... (Ctrl+C для выхода)")
    
    while True:
        try:
            response = requests.get(f"http://{ESP_IP}/api/inputs", timeout=2)
            data = response.json()
            
            if data['success']:
                inputs = data['inputs']
                status = " | ".join([
                    f"Pin {i}: {'HIGH' if inputs[f'pin{i}'] else 'LOW'}"
                    for i in range(4)
                ])
                print(f"\r{status}", end='', flush=True)
            
            time.sleep(0.5)
            
        except requests.Timeout:
            print("\r⚠️ Timeout                    ", end='', flush=True)
        except KeyboardInterrupt:
            print("\n\n👋 Завершено")
            break

monitor_inputs()
```

### Пример 3: Датчик движения + свет

```python
import requests
import time

ESP_IP = "192.168.1.225"
MOTION_SENSOR_PIN = 0  # Вход
LIGHT_PIN = 4          # Выход

def check_motion():
    """Проверка датчика движения"""
    response = requests.get(f"http://{ESP_IP}/api/inputs")
    data = response.json()
    
    if data['success']:
        # Active LOW датчик (0 = движение обнаружено)
        return data['inputs'][f'pin{MOTION_SENSOR_PIN}'] == 0
    return False

def control_light(state):
    """Управление светом"""
    requests.get(f"http://{ESP_IP}/api/set?pin={LIGHT_PIN}&val={state}")

print("🚶 Система освещения с датчиком движения")
print("Движение обнаружено → Свет включается")
print()

while True:
    try:
        if check_motion():
            print("💡 Движение! Свет включен")
            control_light(1)
            time.sleep(30)  # Свет горит 30 секунд
        else:
            control_light(0)
        
        time.sleep(1)
        
    except KeyboardInterrupt:
        control_light(0)
        print("\n\n👋 Выход")
        break
```

### Пример 4: Класс для удобной работы

```python
import requests
from typing import Optional, Dict

class MCP23S08:
    def __init__(self, ip: str):
        self.base_url = f"http://{ip}/api"
    
    def get_status(self) -> Optional[Dict]:
        """Получить полный статус"""
        try:
            response = requests.get(f"{self.base_url}/status", timeout=2)
            data = response.json()
            return data if data['success'] else None
        except:
            return None
    
    def get_inputs(self) -> Optional[Dict]:
        """Получить только входы"""
        try:
            response = requests.get(f"{self.base_url}/inputs", timeout=2)
            data = response.json()
            return data['inputs'] if data['success'] else None
        except:
            return None
    
    def get_outputs(self) -> Optional[Dict]:
        """Получить только выходы"""
        try:
            response = requests.get(f"{self.base_url}/outputs", timeout=2)
            data = response.json()
            return data['outputs'] if data['success'] else None
        except:
            return None
    
    def set_pin(self, pin: int, value: int) -> bool:
        """Установить пин"""
        try:
            url = f"{self.base_url}/set?pin={pin}&val={value}"
            response = requests.get(url, timeout=2)
            data = response.json()
            return data['success']
        except:
            return False
    
    def relay_on(self, relay_num: int) -> bool:
        """Включить реле (pin 4-7)"""
        return self.set_pin(relay_num, 1)
    
    def relay_off(self, relay_num: int) -> bool:
        """Выключить реле (pin 4-7)"""
        return self.set_pin(relay_num, 0)
    
    def read_input(self, pin_num: int) -> Optional[int]:
        """Прочитать вход (pin 0-3)"""
        inputs = self.get_inputs()
        if inputs:
            return inputs.get(f'pin{pin_num}')
        return None

# Использование
device = MCP23S08("192.168.1.225")

# Включить реле 1
if device.relay_on(4):
    print("✅ Реле 1 включено")

# Проверить вход 0
value = device.read_input(0)
if value is not None:
    print(f"Вход 0: {'HIGH' if value else 'LOW'}")

# Получить полный статус
status = device.get_status()
if status:
    print("Входы:", status['inputs'])
    print("Выходы:", status['outputs'])
```

### Пример 5: Telegram бот для управления

```python
import requests
from telegram import Update
from telegram.ext import ApplicationBuilder, CommandHandler, ContextTypes

ESP_IP = "192.168.1.225"
TELEGRAM_TOKEN = "YOUR_BOT_TOKEN"

async def status_command(update: Update, context: ContextTypes.DEFAULT_TYPE):
    """Команда /status"""
    response = requests.get(f"http://{ESP_IP}/api/status")
    data = response.json()
    
    if data['success']:
        msg = "🔌 Статус GPIO:\n\n"
        msg += "📥 Входы:\n"
        for pin, val in data['inputs'].items():
            msg += f"  {pin}: {'🟢 HIGH' if val else '⚫ LOW'}\n"
        msg += "\n📤 Выходы:\n"
        for pin, val in data['outputs'].items():
            msg += f"  {pin}: {'🟢 ON' if val else '⚫ OFF'}\n"
    else:
        msg = "❌ Ошибка получения статуса"
    
    await update.message.reply_text(msg)

async def relay_on_command(update: Update, context: ContextTypes.DEFAULT_TYPE):
    """Команда /on <номер>"""
    if context.args:
        pin = int(context.args[0])
        response = requests.get(f"http://{ESP_IP}/api/set?pin={pin}&val=1")
        data = response.json()
        
        if data['success']:
            await update.message.reply_text(f"✅ Реле {pin} включено")
        else:
            await update.message.reply_text(f"❌ Ошибка: {data['error']}")
    else:
        await update.message.reply_text("Использование: /on <4-7>")

async def relay_off_command(update: Update, context: ContextTypes.DEFAULT_TYPE):
    """Команда /off <номер>"""
    if context.args:
        pin = int(context.args[0])
        response = requests.get(f"http://{ESP_IP}/api/set?pin={pin}&val=0")
        data = response.json()
        
        if data['success']:
            await update.message.reply_text(f"✅ Реле {pin} выключено")
        else:
            await update.message.reply_text(f"❌ Ошибка: {data['error']}")
    else:
        await update.message.reply_text("Использование: /off <4-7>")

if __name__ == '__main__':
    app = ApplicationBuilder().token(TELEGRAM_TOKEN).build()
    
    app.add_handler(CommandHandler("status", status_command))
    app.add_handler(CommandHandler("on", relay_on_command))
    app.add_handler(CommandHandler("off", relay_off_command))
    
    print("🤖 Telegram бот запущен")
    app.run_polling()
```

---

## 🟨 JavaScript / Node.js примеры

### Пример 1: Простой GET запрос

```javascript
const axios = require('axios');

const ESP_IP = '192.168.1.225';

async function getStatus() {
    try {
        const response = await axios.get(`http://${ESP_IP}/api/status`);
        const data = response.data;
        
        if (data.success) {
            console.log('📥 Входы:', data.inputs);
            console.log('📤 Выходы:', data.outputs);
        } else {
            console.error('❌ Ошибка:', data.error);
        }
    } catch (error) {
        console.error('❌ Ошибка соединения:', error.message);
    }
}

getStatus();
```

### Пример 2: Управление реле

```javascript
const axios = require('axios');

const ESP_IP = '192.168.1.225';

async function setRelay(pin, state) {
    try {
        const url = `http://${ESP_IP}/api/set?pin=${pin}&val=${state}`;
        const response = await axios.get(url);
        const data = response.data;
        
        if (data.success) {
            console.log(`✅ Pin ${pin} → ${state ? 'HIGH' : 'LOW'}`);
            return true;
        } else {
            console.error(`❌ Ошибка: ${data.error}`);
            return false;
        }
    } catch (error) {
        console.error('❌ Ошибка:', error.message);
        return false;
    }
}

// Использование
(async () => {
    await setRelay(4, 1);  // Включить
    await new Promise(r => setTimeout(r, 2000));
    await setRelay(4, 0);  // Выключить
})();
```

### Пример 3: Express.js веб-сервер

```javascript
const express = require('express');
const axios = require('axios');
const cors = require('cors');

const app = express();
const ESP_IP = '192.168.1.225';

app.use(cors());
app.use(express.json());

// Получить статус
app.get('/api/status', async (req, res) => {
    try {
        const response = await axios.get(`http://${ESP_IP}/api/status`);
        res.json(response.data);
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Управление пином
app.post('/api/control', async (req, res) => {
    const { pin, value } = req.body;
    
    try {
        const response = await axios.get(
            `http://${ESP_IP}/api/set?pin=${pin}&val=${value}`
        );
        res.json(response.data);
    } catch (error) {
        res.status(500).json({ error: error.message });
    }
});

// Веб-интерфейс
app.get('/', (req, res) => {
    res.send(`
        <!DOCTYPE html>
        <html>
        <head>
            <title>GPIO Control</title>
            <style>
                body { font-family: Arial; max-width: 600px; margin: 50px auto; }
                button { padding: 10px 20px; margin: 5px; }
                .on { background: green; color: white; }
                .off { background: red; color: white; }
            </style>
        </head>
        <body>
            <h1>GPIO Control Panel</h1>
            <div id="status"></div>
            
            <h2>Relay 1 (Pin 4)</h2>
            <button class="on" onclick="setPin(4, 1)">ON</button>
            <button class="off" onclick="setPin(4, 0)">OFF</button>
            
            <script>
                async function setPin(pin, val) {
                    const response = await fetch('/api/control', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ pin, value: val })
                    });
                    const data = await response.json();
                    console.log(data);
                    updateStatus();
                }
                
                async function updateStatus() {
                    const response = await fetch('/api/status');
                    const data = await response.json();
                    document.getElementById('status').innerHTML = 
                        '<pre>' + JSON.stringify(data, null, 2) + '</pre>';
                }
                
                setInterval(updateStatus, 2000);
                updateStatus();
            </script>
        </body>
        </html>
    `);
});

app.listen(3000, () => {
    console.log('🚀 Сервер запущен на http://localhost:3000');
});
```

### Пример 4: WebSocket сервер для real-time

```javascript
const WebSocket = require('ws');
const axios = require('axios');

const ESP_IP = '192.168.1.225';
const wss = new WebSocket.Server({ port: 8080 });

// Отправка статуса всем подключенным клиентам
async function broadcastStatus() {
    try {
        const response = await axios.get(`http://${ESP_IP}/api/status`);
        const data = response.data;
        
        const message = JSON.stringify(data);
        wss.clients.forEach(client => {
            if (client.readyState === WebSocket.OPEN) {
                client.send(message);
            }
        });
    } catch (error) {
        console.error('Ошибка:', error.message);
    }
}

wss.on('connection', (ws) => {
    console.log('👤 Новое подключение');
    
    // Отправить статус сразу
    broadcastStatus();
    
    ws.on('message', async (message) => {
        try {
            const data = JSON.parse(message);
            
            if (data.action === 'set') {
                const response = await axios.get(
                    `http://${ESP_IP}/api/set?pin=${data.pin}&val=${data.value}`
                );
                ws.send(JSON.stringify(response.data));
                broadcastStatus();
            }
        } catch (error) {
            ws.send(JSON.stringify({ error: error.message }));
        }
    });
    
    ws.on('close', () => {
        console.log('👋 Отключение');
    });
});

// Обновлять статус каждые 2 секунды
setInterval(broadcastStatus, 2000);

console.log('🚀 WebSocket сервер на ws://localhost:8080');
```

---

## 🌐 Browser JavaScript примеры

### Пример 1: Vanilla JavaScript

```html
<!DOCTYPE html>
<html>
<head>
    <title>GPIO Control</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            max-width: 800px;
            margin: 20px auto;
            padding: 20px;
        }
        .status {
            background: #f0f0f0;
            padding: 15px;
            border-radius: 5px;
            margin: 10px 0;
        }
        button {
            padding: 10px 20px;
            margin: 5px;
            border: none;
            border-radius: 5px;
            cursor: pointer;
            font-size: 14px;
        }
        .btn-on {
            background: #4CAF50;
            color: white;
        }
        .btn-off {
            background: #f44336;
            color: white;
        }
    </style>
</head>
<body>
    <h1>🔌 GPIO Control</h1>
    
    <div class="status" id="status">Загрузка...</div>
    
    <h2>Управление</h2>
    <div>
        <button class="btn-on" onclick="setPin(4, 1)">Pin 4 ON</button>
        <button class="btn-off" onclick="setPin(4, 0)">Pin 4 OFF</button>
    </div>
    <div>
        <button class="btn-on" onclick="setPin(5, 1)">Pin 5 ON</button>
        <button class="btn-off" onclick="setPin(5, 0)">Pin 5 OFF</button>
    </div>
    
    <script>
        const ESP_IP = '192.168.1.225';
        
        async function updateStatus() {
            try {
                const response = await fetch(`http://${ESP_IP}/api/status`);
                const data = await response.json();
                
                if (data.success) {
                    let html = '<h3>Входы:</h3>';
                    for (let [pin, val] of Object.entries(data.inputs)) {
                        html += `<div>${pin}: ${val ? '🟢 HIGH' : '⚫ LOW'}</div>`;
                    }
                    html += '<h3>Выходы:</h3>';
                    for (let [pin, val] of Object.entries(data.outputs)) {
                        html += `<div>${pin}: ${val ? '🟢 ON' : '⚫ OFF'}</div>`;
                    }
                    document.getElementById('status').innerHTML = html;
                }
            } catch (error) {
                document.getElementById('status').innerHTML = 
                    `❌ Ошибка: ${error.message}`;
            }
        }
        
        async function setPin(pin, value) {
            try {
                const response = await fetch(
                    `http://${ESP_IP}/api/set?pin=${pin}&val=${value}`
                );
                const data = await response.json();
                
                if (data.success) {
                    console.log(`✅ Pin ${pin} установлен в ${value}`);
                    updateStatus();
                } else {
                    console.error(`❌ Ошибка: ${data.error}`);
                }
            } catch (error) {
                console.error('❌ Ошибка:', error.message);
            }
        }
        
        // Автообновление каждые 2 секунды
        setInterval(updateStatus, 2000);
        updateStatus();
    </script>
</body>
</html>
```

---

## 🐚 Bash / curl примеры

### Пример 1: Простые команды

```bash
#!/bin/bash

ESP_IP="192.168.1.225"

# Получить статус
curl -s "http://${ESP_IP}/api/status" | jq '.'

# Включить Pin 4
curl -s "http://${ESP_IP}/api/set?pin=4&val=1" | jq '.'

# Выключить Pin 4
curl -s "http://${ESP_IP}/api/set?pin=4&val=0" | jq '.'

# Получить только входы
curl -s "http://${ESP_IP}/api/inputs" | jq '.inputs'
```

### Пример 2: Мониторинг с циклом

```bash
#!/bin/bash

ESP_IP="192.168.1.225"

echo "🔍 Мониторинг входов (Ctrl+C для выхода)"
echo ""

while true; do
    STATUS=$(curl -s "http://${ESP_IP}/api/inputs")
    
    if [ $? -eq 0 ]; then
        echo -ne "\r$(date '+%H:%M:%S') | "
        echo -ne "Pin0: $(echo $STATUS | jq -r '.inputs.pin0') | "
        echo -ne "Pin1: $(echo $STATUS | jq -r '.inputs.pin1') | "
        echo -ne "Pin2: $(echo $STATUS | jq -r '.inputs.pin2') | "
        echo -ne "Pin3: $(echo $STATUS | jq -r '.inputs.pin3')   "
    else
        echo -ne "\r❌ Ошибка соединения    "
    fi
    
    sleep 1
done
```

### Пример 3: Управление реле через меню

```bash
#!/bin/bash

ESP_IP="192.168.1.225"

function show_menu() {
    clear
    echo "================================"
    echo "   GPIO Control Menu"
    echo "================================"
    echo "1. Включить Relay 1 (Pin 4)"
    echo "2. Выключить Relay 1 (Pin 4)"
    echo "3. Включить Relay 2 (Pin 5)"
    echo "4. Выключить Relay 2 (Pin 5)"
    echo "5. Показать статус"
    echo "0. Выход"
    echo "================================"
    echo -n "Выберите опцию: "
}

function set_pin() {
    local pin=$1
    local val=$2
    
    RESULT=$(curl -s "http://${ESP_IP}/api/set?pin=${pin}&val=${val}")
    SUCCESS=$(echo $RESULT | jq -r '.success')
    
    if [ "$SUCCESS" = "true" ]; then
        echo "✅ Команда выполнена"
    else
        ERROR=$(echo $RESULT | jq -r '.error')
        echo "❌ Ошибка: $ERROR"
    fi
    
    read -p "Нажмите Enter для продолжения..."
}

function show_status() {
    STATUS=$(curl -s "http://${ESP_IP}/api/status")
    echo ""
    echo "📊 Текущий статус:"
    echo ""
    echo $STATUS | jq '.'
    echo ""
    read -p "Нажмите Enter для продолжения..."
}

while true; do
    show_menu
    read choice
    
    case $choice in
        1) set_pin 4 1 ;;
        2) set_pin 4 0 ;;
        3) set_pin 5 1 ;;
        4) set_pin 5 0 ;;
        5) show_status ;;
        0) echo "👋 Выход"; exit 0 ;;
        *) echo "❌ Неверный выбор"; sleep 1 ;;
    esac
done
```

---

## 🔧 Готово к использованию!

Просто скопируйте нужный пример и замените IP адрес на ваш!

**Версия**: 1.2.0  
**Дата**: 17 ноября 2024