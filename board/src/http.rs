//! HTTP сервер и веб-интерфейс для управления GPIO

use crate::utils::delay_ms;
use alloc::string::String;
use core::fmt::Write;
use w5500_dhcp::ll::{Registers, Sn, SocketCommand};

/// Порт HTTP сервера
pub const HTTP_PORT: u16 = 80;

/// Сокет для HTTP
pub const HTTP_SOCKET: Sn = Sn::Sn2;

/// HTML страница для управления GPIO
pub const HTML_PAGE: &str = r#"<!DOCTYPE html>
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

/// Отправить HTTP ответ через W5500
pub fn send_http_response<W5500: Registers>(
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

/// Парсинг HTTP запроса
///
/// Возвращает (метод, путь) из первой строки запроса
pub fn parse_http_request(buffer: &[u8]) -> Option<(&str, &str)> {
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

/// Парсинг параметра из query string
///
/// # Пример
/// ```
/// let path = "/api/set?pin=4&val=1";
/// let pin = parse_query_param(path, "pin"); // Some("4")
/// let val = parse_query_param(path, "val"); // Some("1")
/// ```
pub fn parse_query_param<'a>(path: &'a str, param_name: &str) -> Option<&'a str> {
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
