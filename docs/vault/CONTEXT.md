# local-p2p Architecture & Progress Context

## Memory & Context Maintenance
This document serves as the persistent memory state for the **local-p2p** decentralized compute platform. By recording critical architectural decisions and state progressions here, both the human developer and any AI tooling (like myself) can rapidly synchronize context without suffering from runtime memory "bleed" or token saturation across long sessions. 

You can pull this directory directly into your **Obsidian Vault** for visual graphing and tag management.

### Current Architecture State
* **Transport Protocol:** WebRTC Data Channels (UDP streaming, implicit NAT traversal, natively encrypted).
* **Execution Environment:** Docker (MVP phase uses strict Alpine micro-images and API-enforced resource bounds). WebAssembly is planned as a fast/lite unloader alternative for the future.
* **Go Middle Server:** Gorilla WebSockets server routing P2P peer requests and distributing verification.

### Active Checkpoints
- [x] Complete system parsing and initial build-error correction (Rust traits/macros/pathings).
- [x] Initialize Central Go Signaling Server.
- [x] Formulate initial Signaling Payloads (Rust/JSON).
- [ ] Scaffold WebRTC (RTCPeerConnection) initialization directly on Host/Client endpoints.
- [ ] Implement Docker Engine REST API wrappers strictly restricting image sizes and usages.

## Quick Notes
- **To-Do:** Keep tasks lightweight to keep overhead extremely low, respecting the Host's compute resources.
- **Future Scale:** Prepare hooks so when we deploy `wasmtime` (WebAssembly), it mirrors the Docker API signatures we are creating now.
