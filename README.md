# 🐠 Full-Stack Intelligent Fish Tank Control System
# 🐠 全栈智能鱼缸控制系统

A production-grade IoT fish tank automation system with hardware safety interlocks, private network penetration, and real-time monitoring.

一套具备高可用冗余、物理安全联锁、私有网络穿透和实时视觉监控功能的鱼缸自动化控制系统。

## Architecture Overview
## 系统架构

```
┌─────────────────────────────────────────────────────────────┐
│                    Cloud (Public Internet)                   │
│                    云端（公网）                              │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Tunnel Hub (Rust)                                   │   │
│  │  隧道中枢 (Rust)                                      │   │
│  │  - Port 8000: Control channel (mTLS)                 │   │
│  │  - 端口 8000: 控制通道 (mTLS)                         │   │
│  │  - Port 8080: API forwarding                         │   │
│  │  - 端口 8080: API 转发                               │   │
│  │  - Port 8081: Video forwarding                       │   │
│  │  - 端口 8081: 视频转发                               │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                            ↕ mTLS Tunnel
┌─────────────────────────────────────────────────────────────┐
│                  Local Network (Private)                     │
│                  本地网络（私网）                            │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Tunnel Agent (Rust)                                 │   │
│  │  隧道代理 (Rust)                                      │   │
│  │  - Connects to Hub via mTLS                          │   │
│  │  - 通过 mTLS 连接到中枢                              │   │
│  │  - Forwards local traffic through tunnel             │   │
│  │  - 通过隧道转发本地流量                              │   │
│  └──────────────────────────────────────────────────────┘   │
│                            ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Backend (Rust/Axum)                                 │   │
│  │  后端 (Rust/Axum)                                    │   │
│  │  - REST API on :3000                                 │   │
│  │  - REST API 监听 :3000                               │   │
│  │  - MQTT client                                       │   │
│  │  - MQTT 客户端                                       │   │
│  │  - State management                                  │   │
│  │  - 状态管理                                          │   │
│  └──────────────────────────────────────────────────────┘   │
│                            ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  MQTT Broker (Mosquitto)                             │   │
│  │  MQTT 代理 (Mosquitto)                               │   │
│  │  - Topics: fishtank/*                                │   │
│  │  - 主题: fishtank/*                                  │   │
│  └──────────────────────────────────────────────────────┘   │
│                            ↕                                 │
│  ┌──────────────────────────────────────────────────────┐   │
│  │  Hardware Nodes (ESP32)                              │   │
│  │  硬件节点 (ESP32)                                    │   │
│  │  - Node A: Primary control (temp, water level)       │   │
│  │  - 节点 A: 主控（温度、水位）                        │   │
│  │  - Node B: Safety supervisor (relay, buzzer)         │   │
│  │  - 节点 B: 安全监护（继电器、蜂鸣器）               │   │
│  │  - Node C: Vision (ESP32-CAM, MJPEG stream)          │   │
│  │  - 节点 C: 视觉（ESP32-CAM、MJPEG 流）              │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

## Hardware Setup
## 硬件配置

### Node A (Primary Control)
### 节点 A（业务主控）
- **Microcontroller:** ESP32
- **微控制器:** ESP32
- **Sensors:**
- **传感器:**
  - DS18B20 temperature (GPIO 4)
  - DS18B20 温度传感器 (GPIO 4)
  - XKC-Y25 water level low (GPIO 32)
  - XKC-Y25 低水位传感器 (GPIO 32)
  - XKC-Y25 water level high (GPIO 33)
  - XKC-Y25 高水位传感器 (GPIO 33)
- **Actuators:**
- **执行器:**
  - MOSFET pump control (GPIO 13)
  - MOSFET 水泵控制 (GPIO 13)
- **Functionality:** Autonomous water level management, temperature monitoring
- **功能:** 自动水位管理、温度监测

### Node B (Safety Supervisor)
### 节点 B（安全监护）
- **Microcontroller:** ESP32
- **微控制器:** ESP32
- **Sensors:**
- **传感器:**
  - XKC-Y25 extreme high water (GPIO 32)
  - XKC-Y25 极限高水位传感器 (GPIO 32)
- **Actuators:**
- **执行器:**
  - Relay NC (GPIO 26) - cuts 12V positive line
  - 继电器常闭 (GPIO 26) - 切断 12V 正极
  - Active buzzer (GPIO 27)
  - 有源蜂鸣器 (GPIO 27)
- **Functionality:** Hardware safety override, emergency shutdown
- **功能:** 硬件安全联锁、紧急断电

### Node C (Vision)
### 节点 C（视觉）
- **Microcontroller:** ESP32-CAM (OV2640)
- **微控制器:** ESP32-CAM (OV2640)
- **Functionality:** MJPEG video stream on port 81
- **功能:** 端口 81 MJPEG 视频流

## Quick Start
## 快速开始

### Prerequisites
### 前置要求
- Docker & Docker Compose
- Rust 1.70+ (for local development)
- Rust 1.70+ (本地开发)
- Node.js 18+ (for frontend development)
- Node.js 18+ (前端开发)
- PlatformIO (for hardware flashing)
- PlatformIO (硬件烧录)

### 1. Hardware Flashing
### 1. 硬件烧录

```bash
# Flash Node A
# 烧录节点 A
cd hardware/node-a
platformio run --target upload

# Flash Node B
# 烧录节点 B
cd ../node-b
platformio run --target upload

# Flash Node C
# 烧录节点 C
cd ../node-c
platformio run --target upload
```

Update WiFi credentials in each `main.cpp` before flashing.
烧录前更新每个 `main.cpp` 中的 WiFi 凭证。

### 2. Generate Tunnel Certificates
### 2. 生成隧道证书

```bash
cd tunnel/certs
chmod +x generate.sh
./generate.sh
```

This creates:
生成以下文件:
- `ca.crt` - Certificate Authority
- `ca.crt` - 证书颁发机构
- `hub.crt` / `hub.key` - Hub certificates
- `hub.crt` / `hub.key` - 中枢证书
- `agent.crt` / `agent.key` - Agent certificates
- `agent.crt` / `agent.key` - 代理证书

### 3. Deploy with Docker Compose
### 3. 使用 Docker Compose 部署

```bash
# Copy environment files
# 复制环境文件
cp backend/.env.example backend/.env
cp tunnel/.env.example tunnel/.env

# Start all services
# 启动所有服务
docker-compose up -d

# Verify services
# 验证服务
docker-compose ps
```

Services will be available at:
服务可在以下地址访问:
- **Frontend:** http://localhost:5173
- **Backend API:** http://localhost:3000/api/state
- **Tunnel Hub:** localhost:8000 (control), 8080 (API), 8081 (video)

### 4. Local Development
### 4. 本地开发

**Backend:**
```bash
cd backend
cargo run
```

**Frontend:**
```bash
cd frontend
npm install
npm run dev
```

**Tunnel Hub:**
```bash
cd tunnel
cargo run -- hub --cert certs/hub.crt --key certs/hub.key
```

**Tunnel Agent (from local network):**
**隧道代理（从本地网络）:**
```bash
cd tunnel
cargo run -- agent --hub-addr <hub-ip> --ca-cert certs/ca.crt --cert certs/agent.crt --key certs/agent.key
```

## API Endpoints

### GET /api/state
Returns current system state:
```json
{
  "success": true,
  "data": {
    "temp": 26.5,
    "level": "normal",
    "pump_active": true,
    "auto_mode": true,
    "nodes": {
      "A": {"status": "online", "last_seen": "2024-01-15T10:30:00Z"},
      "B": {"status": "online", "last_seen": "2024-01-15T10:30:00Z"},
      "C": {"status": "online", "last_seen": "2024-01-15T10:30:00Z"}
    },
    "emergency_locked": false
  }
}
```

### POST /api/command
Send control commands:
```json
{
  "action": "pump_force_off|pump_force_on|emergency_lock|auto_mode",
  "token": "secret123"
}
```

## MQTT Topics

| Topic | Type | Description |
|-------|------|-------------|
| `fishtank/temp` | float | Temperature in °C |
| `fishtank/level` | string | Water level (low/normal/high/critical) |
| `fishtank/pump/state` | string | Pump state (ON/OFF) |
| `fishtank/nodeA/heartbeat` | timestamp | Node A alive signal |
| `fishtank/nodeB/heartbeat` | timestamp | Node B alive signal |
| `fishtank/nodeC/heartbeat` | timestamp | Node C alive signal |

## Safety Features

1. **Hardware Interlock:** Node B has physical relay control independent of software
2. **Autonomous Operation:** Node A continues water level management if WiFi drops
3. **Node Monitoring:** Backend detects offline nodes (30s timeout)
4. **Emergency Lock:** Frontend button triggers system-wide shutdown
5. **mTLS Tunnel:** All remote connections require certificate authentication

## Troubleshooting

### Nodes not connecting to MQTT
- Verify MQTT broker is running: `docker-compose logs mqtt`
- Check WiFi credentials in hardware code
- Verify network connectivity from ESP32

### Backend not receiving sensor data
- Check MQTT subscriptions: `docker-compose logs backend`
- Verify nodes are publishing to correct topics
- Check firewall rules for port 1883

### Tunnel connection fails
- Verify certificates are in `tunnel/certs/`
- Check hub and agent are using correct certificate paths
- Ensure firewall allows ports 8000, 8080, 8081

### Frontend not updating
- Check browser console for API errors
- Verify backend is running: `curl http://localhost:3000/health`
- Check CORS settings if accessing from different domain

## Production Deployment

1. **Use proper certificates:** Replace test certs with CA-signed certificates
2. **Secure API token:** Change `API_TOKEN` in `.env` to strong random value
3. **Enable HTTPS:** Use reverse proxy (nginx) with SSL/TLS
4. **Monitor logs:** Set up centralized logging for all services
5. **Backup state:** Implement persistent storage for critical data
6. **Rate limiting:** Add rate limiting to API endpoints
7. **Network isolation:** Run tunnel hub on separate server from backend

## Development Notes

- All code is minimal and production-ready
- Hardware code uses Arduino framework via PlatformIO
- Backend uses Axum web framework with Tokio async runtime
- Frontend uses Vue 3 Composition API with TailwindCSS
- Tunnel uses Tokio with rustls for mTLS
- MQTT broker is Eclipse Mosquitto

## License

MIT
