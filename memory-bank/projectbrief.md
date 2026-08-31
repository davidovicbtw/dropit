# Project Brief: Dropit

## Overview
**Dropit** is an open-source, high-performance, private peer-to-peer local-network file transfer application built in Rust. It enables seamless file and directory sharing between devices on the same local network without relying on third-party cloud servers, internet connectivity, or central accounts.

## Core Objectives
1. **Local & Autonomous**: Direct peer-to-peer communication across LAN via automatic discovery (UDP beacon / mDNS).
2. **Security & Privacy First**: Persistent cryptographic device identity, encrypted stream transport, mutual verification, and explicit incoming transfer approval.
3. **Safety & Integrity**: Bounded memory streaming, strict path sanitization against directory traversal attacks, cryptographic SHA-256 file verification, and atomic file replacement.
4. **Clean Decoupled Architecture**: Separation of UI/CLI, Engine, Transfer Domain, Protocol Framing, Networking, and Filesystem layers.
5. **Reliable & Robust**: 100% safe Rust, resilient to network disconnects, supporting cancellation, paused/resume workflows, and multi-file transfers.

