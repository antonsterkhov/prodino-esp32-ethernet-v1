# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.4.0] - 2024-11-17

### Added
- **NTP Time Synchronization** - Automatic time synchronization from network
  - NTP client implementation using time.google.com (216.239.35.0)
  - Automatic synchronization on IP acquisition
  - Auto re-synchronization every hour (3600 seconds)
  - Configurable timezone offset (default: UTC+3 for Moscow)
  - UDP socket Sn3 for NTP operations
  - 3-second timeout for NTP requests
  - NTP epoch to Unix timestamp conversion
  
- **API Endpoint `/api/time`** - Get current synchronized time
  - Returns JSON with timestamp and datetime components
  - Includes year, month, day, hour, minute, second
  - Shows configured timezone
  - Handles NTP unavailable state gracefully
  
- **OLED Display Time** - Real-time clock display
  - Shows date and time when NTP is synchronized (DD.MM HH:MM format)
  - Falls back to uptime display (Xh Ym) when NTP unavailable
  - Updates every 500ms along with other status info
  
- **NTP Time Structure** - Efficient time tracking
  - `NtpTime` struct stores base timestamp and sync instant
  - Calculates current time by adding elapsed seconds
  - Prevents time drift accumulation between syncs
  
- **Comprehensive NTP Documentation**
  - `docs/NTP_DOCUMENTATION.md` - Complete NTP feature guide
  - Configuration instructions for timezone and NTP server
  - Troubleshooting section for common issues
  - Python, JavaScript, and Bash usage examples
  - Monitoring and logging examples
  
- **Updated API Documentation**
  - Added `/api/time` endpoint to JSON API docs
  - Examples for time retrieval in multiple languages
  - Scenarios for event logging with timestamps
  - Time synchronization verification scripts

### Changed
- OLED display now shows synchronized time instead of only uptime
- Main loop includes NTP sync check and re-sync logic
- Enhanced logging with NTP sync status messages
- Updated README.md with NTP features section
- Updated JSON_API_DOCUMENTATION.md with time endpoint

### Configuration
- `TIMEZONE_OFFSET` constant for timezone configuration (default: 3 for UTC+3)
- `NTP_SYNC_INTERVAL_SECS` constant for sync interval (default: 3600)
- `NTP_SERVER` constant for NTP server address (default: time.google.com)
- `NTP_SOCKET` uses Sn3 for UDP operations
- `NTP_PORT` set to 123 (standard NTP port)

### Technical Details
- NTP packet format: LI=0, Version=3, Mode=3 (client)
- Extracts Transmit Timestamp from bytes 40-43 of response
- Converts from NTP epoch (1900) to Unix epoch (1970)
- Local time calculation: base_timestamp + elapsed_seconds
- Timezone applied during datetime conversion

### Performance
- NTP synchronization: 0.5-3 seconds typical
- API `/api/time` response: 20-40ms
- No impact on GPIO or HTTP performance

## [1.3.0] - 2024-11-17

### Added
- **OLED Display SSD1306** - Real-time status display
  - 128x64 pixel I2C display support
  - Shows network status, IP address, GPIO states
  - Updates every 500ms
  - SDA on GPIO15, SCL on GPIO13
  - Address 0x3C (standard)

### Dependencies
- `ssd1306` v0.9.0 - OLED display driver
- `embedded-graphics` v0.8.1 - Graphics library

## [1.2.0] - 2024-11-17

### Added
- **JSON REST API** - Complete JSON-based API
  - `/api/status` - Full system status
  - `/api/inputs` - Input pins state
  - `/api/outputs` - Output pins state
  - `/api/set` - Control output pins
  
- **Web Interface** - Interactive HTML interface
  - Real-time status updates every 2 seconds
  - Button controls for outputs
  - Status indicators for inputs and outputs
  - Error handling and notifications

- **Output State Indicators** - Visual feedback
  - Shows current state of output pins in web UI
  - Green indicator for HIGH, Gray for LOW
  
- **Event-driven Logging** - Efficient console output
  - Emoji-based status messages
  - Only logs important events (state changes)
  - 94% reduction in console spam
  - Filters repetitive status polls

### Changed
- Web interface now uses JSON API instead of text endpoints
- Input pins polarity inverted (LOW by default with pull-ups)
- Optimized logging to show only significant events
- MCP23S08 CS pin corrected to GPIO32

## [1.1.0] - 2024-11-17

### Added
- **Ping functionality** for network connectivity testing
  - UDP-based connectivity check using DNS queries (port 53)
  - RTT (Round-Trip Time) measurement in milliseconds
  - Automatic ping every 5 seconds in Online state
  - Default target: 8.8.8.8 (Google DNS)
  - Configurable timeout (default: 1000ms)
  - Returns success status and response time
  
- **Dependencies**
  - `w5500-hl` v0.12.0 - High-level W5500 functions for UDP operations
  
- **Documentation**
  - `README.md` - Project overview and hardware configuration
  - `PING.md` - Detailed ping feature documentation with examples
  - `QUICKSTART.md` - Quick start guide for new users
  - `CHANGELOG.md` - This file

### Changed
- Main loop now includes ping functionality in Online state
- Console output enhanced with ping results and timing
- Improved network state monitoring with connectivity checks

### Technical Details
- Uses W5500 socket Sn1 for ping operations
- Local port: 3333
- DNS query packet size: 17 bytes
- Ping cycle: every 5 seconds (configurable)
- Sequence numbering for debugging

## [0.1.0] - Initial Release

### Added
- ESP32 HAL initialization with CpuClock::max()
- W5500 Ethernet controller support via SPI
- DHCP client for automatic IP configuration
- Network state machine (NoLink, DhcpInit, Online)
- Automatic cable connect/disconnect detection
- Link status monitoring
- MAC address configuration (C8:2B:96:AD:88:90)
- MCP23S08 GPIO expander support
- Hardware configuration:
  - SPI2 interface at 30 MHz
  - GPIO18: SPI SCK
  - GPIO23: SPI MOSI
  - GPIO19: SPI MISO
  - GPIO33: W5500 CS
  - GPIO12: W5500 RST

### Dependencies
- `esp-hal` v1.0.0
- `esp-bootloader-esp-idf` v0.4.0
- `w5500-dhcp` v0.7.0
- `embedded-hal` v1.0.0
- `embedded-hal-bus` v0.3.0
- `esp-println` v0.16.1
- `esp-alloc` v0.9.0
- `rand_core` v0.9.3
- `log` v0.4.28

### Configuration
- Rust edition: 2024
- Rust version: 1.88+
- Target: xtensa-esp32-none-elf
- Optimization: size-optimized ('s') for both dev and release
- Heap size: 98768 bytes

---

## Notes

### Ping Implementation Choice

The ping function uses **UDP DNS queries** instead of traditional ICMP Echo:

**Advantages:**
- Simpler implementation with W5500 (no IPRAW mode required)
- Most servers respond to DNS queries
- DNS port (53) rarely blocked by firewalls
- Sufficient for connectivity testing

**Limitations:**
- Does not work with hosts blocking UDP:53
- RTT includes DNS processing overhead
- Not a true ICMP ping

For true ICMP implementation, see `PING.md` documentation.

### Future Improvements

Potential enhancements for future versions:

- [ ] ICMP Echo Request/Reply implementation
- [ ] Multiple simultaneous pings using additional sockets
- [ ] Ping statistics (min/max/avg RTT, packet loss)
- [ ] Configurable ping targets via runtime API
- [ ] Web interface for ping configuration
- [ ] NTP time synchronization
- [ ] MQTT connectivity with ping status reporting
- [ ] TCP connectivity checks
- [ ] HTTP/HTTPS endpoint monitoring

---

**Maintainer**: Anton  
**License**: TBD  
**Repository**: TBD