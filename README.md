# local-p2p

**local-p2p** is a decentralized, cross-platform remote desktop and application streaming service. Analogous to "Steam Remote Play" but for the *entire machine*, it allows users to securely rent out or access powerful remote hardware from any client device (laptops, TVs, smartphones, etc.) with extremely low latency. 

Rather than exposing the host's active physical desktop, the service dynamically generates and streams an **isolated, private graphical session**, ensuring the host owner’s privacy and machine usability remain perfectly intact while the renter plays games, edits videos, or executes heavy computational tasks seamlessly.

## 🚀 Key Features

- **Cross-Platform Native Endpoints:** Built entirely in **Rust** to ensure memory safety, minimal overhead, and lightning-fast execution on both the Host and Client natively.
- **Isolated Private Sessions:** Uses OS-specific hooks (Wayland/Gamescope/Xvfb on Linux, RDP/Virtual Desktop on Windows) to trap the renter in a virtual display, keeping the owner's desktop untouched.
- **Peer-to-Peer Media Streaming:** Leverages native **WebRTC MediaStreamTracks** for encrypted, NAT-traversed, ultra-low-latency video and audio streaming directly between peers.
- **Absolute Hardware Control:** Captures raw hardware inputs (mouse deltas, keyboard scan-codes, gamepads) locally on the dedicated Rust Client and streams them back to the host via WebRTC DataChannels for flawless mapping.
- **Secure Go Middle-Server:** A central lightweight **Go server** acts as the connection orchestrator, validating tokens and routing SDP (Session Description Protocol) offers exclusively to negotiate the P2P connection securely.

## 🏗️ Architecture Workflow

The platform operates using three distinct nodes:

### 1. Host Provider Endpoint (Rust 🦀)
The machine provider's agent. Before signaling the network, it natively analyzes the underlying Operating System (Windows, Linux, macOS). It sets up the capture APIs (e.g. DXGI, X11/Wayland), spawns an isolated graphical session, and broadcasts its availability to the Go Server. Once connected, it continuously captures the video/audio buffers using hardware-acceleration via `ffmpeg-next` and streams it over WebRTC.

### 2. Dedicated Client Endpoint (Rust 🦀)
A highly optimized user-facing rust desktop application. It bypasses the limitations and input-lag of traditional Web Browsers by capturing raw I/O inputs natively and decoding the Host's H264 video stream efficiently using `wgpu`/`winit`. 

### 3. Verification & Signaling Proxy (Go 🐹)
Operating firmly on the network layer, the Go server uses WebSockets to route clients to appropriate hosts. It manages active verifications and exchanges WebRTC ICE candidates and SDP parameters without ever touching the raw, heavy video stream payloads.

## 💻 Getting Started

*(Instructions compiling the native Cargo workspace and the Go signaling server will be added as the platform evolves.)*

## 📄 License

For more information, refer to the `LICENSE` file within the repository.