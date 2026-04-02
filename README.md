# local-p2p

**local-p2p** is a decentralized compute-renting platform that allows users to monetize their idle machine resources by renting them out to others for various computational tasks. Built around a peer-to-peer (P2P) architecture, it facilitates direct, bidirectional data streaming between clients and host machines. 

## 🚀 Key Features

- **Decentralized Compute Marketplace:** Rent out your machine or pay to execute tasks securely on other users' hardware.
- **Peer-to-Peer Data Streaming:** Rapid, symmetric data streaming directly between the host and client endpoints for task inputs and outputs.
- **Blazing Fast & Memory Safe:** Both the Host and Client applications are written entirely in **Rust** to ensure optimal speed, low latency, and guaranteed memory safety without garbage collection overhead.
- **Secure by Design:** A robust **Go** intermediary server acts as the connection distributor and network-security coordinator. It actively monitors and verifies connection contexts at the network scope to prevent malicious activities and ensure trust in the system.

## 🏗️ Architecture Overview

The platform operates using a tri-component architecture:

### 1. Host Endpoint (Rust 🦀)
The machine provider's agent. It runs securely on the host's machine, advertising its availability and computational capacity. Once an authorized connection is established, it executes tasks provisioned by the client and continuously streams back the results over the established P2P connection. 

### 2. Client Endpoint (Rust 🦀)
The user-facing agent for leasing compute power. It connects to available host peers, submits workloads/data, and directly retrieves the processed outputs. Built in Rust to ensure minimal overhead and raw execution speed.

### 3. Verification Server (Go 🐹)
While the bulk of the intensive data streams peer-to-peer, the network leverages a Go server for:
- **Connection Brokerage:** Acting as the signaling orchestrator to pair available Hosts with interested Clients.
- **Active Active Verification:** Evaluating packet contents and ensuring the P2P connection's network integrity, providing a robust security layer directly out-of-band to prevent abuse.

## 💻 Getting Started

*(Instructions on how to build and spin up the Rust endpoints and the Go server will be added here as the software pieces are completed.)*

### Prerequisites
- [Rust Toolchain](https://www.rust-lang.org/tools/install) (for building client & host endpoints)
- [Go Environment](https://go.dev/doc/install) (for building the verification server)

## 📄 License

For more information, refer to the `LICENSE` file within the repository.