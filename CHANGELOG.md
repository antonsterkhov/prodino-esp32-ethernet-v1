# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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