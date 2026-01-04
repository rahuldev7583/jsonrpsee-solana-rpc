# jsonrpsee-solana-rpc

A minimal Solana-like JSON-RPC server built with jsonrpsee to understand async RPC internals and migrate Agave RPC from the deprecated jsonrpc_http_server

## Motivation

Solana Agave currently relies on the deprecated `jsonrpc_http_server` crate for its RPC implementation.
As the ecosystem moves toward fully async, scalable infrastructure, `jsonrpsee` is the recommended
replacement.

This repository:

- Understand **jsonrpsee internals**
- Build a **Solana-style RPC server** (HTTP + WebSocket)
- Explore **async handler execution, shared state, and subscriptions**
- Serve as a **migration reference** for moving Agave RPC to `jsonrpsee`

## Scope

- A **learning and experimentation** for jsonrpsee
- A **mini Solana RPC server**, not a full validator
- A reference implementation for:
  - async RPC methods
  - WebSocket subscriptions
  - shared state access
  - graceful shutdown

## Architecture Overview

```text
┌───────────────┐
│   Clients     │
│  HTTP / WS    │
└───────┬───────┘
        │
┌───────▼────────────┐
│ jsonrpsee Servers  │
│   HTTP + WS        │
└───────┬────────────┘
        │
┌───────▼────────────┐
│   RPC Modules      │
│ Methods + Subs     │
└───────┬────────────┘
        │
┌───────▼────────────┐
│   Shared State     │
│ Bank / Slot Model  │
└────────────────────┘
```

## Features

- HTTP JSON-RPC server
- WebSocket subscription support
- Async RPC handlers
- Shared state (Bank-like model)
- Backpressure-aware subscriptions
- Graceful shutdown

## Example

```bash
curl -X POST http://127.0.0.1:4000 \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "say_hello"      
  }'
```
